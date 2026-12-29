// SPDX-License-Identifier: GPL-3.0-or-later
//! Settings file parsers. Every parser produces a flat "name -> value" map.

use super::*;

pub fn parse(format: &str, text: &str) -> Result<BTreeMap<String, String>, String> {
    match format {
        "ini" => Ok(parse_ini(text)),
        "json" => parse_json(text),
        "kv" => Ok(parse_kv(text)),
        "lines" => Ok(parse_lines(text)),
        "xml" => Ok(parse_xml(text)),
        "coc" => parse_coc(text),
        other => Err(format!("format '{other}' can't be read yet")),
    }
}

pub(super) fn parse_ini(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let mut section = String::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with(';') || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            section = t[1..t.len() - 1].to_string();
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let key = if section.is_empty() {
                k.trim().to_string()
            } else {
                format!("{}/{}", section, k.trim())
            };
            m.insert(key, v.trim().to_string());
        }
    }
    m
}

pub(super) fn parse_json(text: &str) -> Result<BTreeMap<String, String>, String> {
    let t = text.trim_start_matches('\u{feff}');
    let v: serde_json::Value = serde_json::from_str(t).map_err(|e| format!("JSON error: {e}"))?;
    let mut m = BTreeMap::new();
    flatten_json("", &v, &mut m);
    Ok(m)
}

pub(super) fn flatten_json(prefix: &str, v: &serde_json::Value, m: &mut BTreeMap<String, String>) {
    use serde_json::Value as V;
    match v {
        V::Object(o) => {
            // {"name": "...", "value": ...} pairs (used by Cyberpunk and others)
            if let (Some(V::String(n)), Some(val)) = (o.get("name"), o.get("value")) {
                let key = if prefix.is_empty() {
                    n.clone()
                } else {
                    format!("{prefix}/{n}")
                };
                m.insert(key, scalar(val));
                return;
            }
            // {"value": ..., "version": ...} (used by Halo Infinite): the
            // setting's value belongs to the parent name.
            if o.contains_key("value")
                && o.contains_key("version")
                && !prefix.is_empty()
                && o.len() <= 3
                && let Some(val) = o.get("value")
                && !val.is_object()
                && !val.is_array()
            {
                m.insert(prefix.to_string(), scalar(val));
                return;
            }
            let group = o
                .get("group_name")
                .and_then(|g| g.as_str())
                .map(|s| s.trim_matches('/').to_string());
            for (k, val) in o {
                if k == "group_name" {
                    continue;
                }
                let p = match (&group, prefix.is_empty()) {
                    (Some(g), _) => g.clone(),
                    (None, true) => k.clone(),
                    (None, false) => format!("{prefix}/{k}"),
                };
                let p = if group.is_some() && !matches!(val, V::Array(_)) {
                    format!("{p}/{k}")
                } else {
                    p
                };
                flatten_json(&p, val, m);
            }
        }
        V::Array(a) => {
            for (i, val) in a.iter().enumerate() {
                if val.is_object() {
                    flatten_json(prefix, val, m);
                } else {
                    m.insert(format!("{prefix}[{i}]"), scalar(val));
                }
            }
        }
        _ => {
            m.insert(prefix.to_string(), scalar(v));
        }
    }
}

pub(super) fn scalar(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Cities: Skylines II "Settings.coc": a section name on its own line, then a
/// JSON object. Lists of objects tagged with "@type" are keyed by that type,
/// e.g. "Graphics Settings/DepthOfFieldQualitySettings/enabled".
pub(super) fn parse_coc(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut m = BTreeMap::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    let mut sections = 0;
    while i < lines.len() {
        let name = lines[i].trim();
        if name.is_empty() || name.starts_with('{') || name.starts_with('}') {
            i += 1;
            continue;
        }
        // Find the JSON block that follows.
        let mut j = i + 1;
        while j < lines.len() && lines[j].trim().is_empty() {
            j += 1;
        }
        if j >= lines.len() || !lines[j].trim_start().starts_with('{') {
            i += 1;
            continue;
        }
        let mut depth = 0i32;
        let mut block = String::new();
        let mut k = j;
        while k < lines.len() {
            for ch in lines[k].chars() {
                match ch {
                    '{' | '[' => depth += 1,
                    '}' | ']' => depth -= 1,
                    _ => {}
                }
            }
            block.push_str(lines[k]);
            block.push('\n');
            k += 1;
            if depth <= 0 {
                break;
            }
        }
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&block) {
            flatten_coc(name, &v, &mut m);
            sections += 1;
        }
        i = k;
    }
    if sections == 0 {
        return Err("no sections found".into());
    }
    Ok(m)
}

pub(super) fn flatten_coc(prefix: &str, v: &serde_json::Value, m: &mut BTreeMap<String, String>) {
    use serde_json::Value as V;
    match v {
        V::Object(o) => {
            for (k, val) in o {
                if k == "@type" {
                    continue;
                }
                flatten_coc(&format!("{prefix}/{k}"), val, m);
            }
        }
        V::Array(a) => {
            for (i, val) in a.iter().enumerate() {
                let typed = val
                    .get("@type")
                    .and_then(|t| t.as_str())
                    .map(|t| t.rsplit('.').next().unwrap_or(t).to_string());
                match typed {
                    // Quality groups: drop the list name, key by the group type.
                    Some(t) => flatten_coc(
                        &format!(
                            "{}/{t}",
                            prefix.rsplit_once('/').map(|x| x.0).unwrap_or(prefix)
                        ),
                        val,
                        m,
                    ),
                    None if val.is_object() => flatten_coc(&format!("{prefix}[{i}]"), val, m),
                    None => {
                        m.insert(format!("{prefix}[{i}]"), scalar(val));
                    }
                }
            }
        }
        _ => {
            m.insert(prefix.to_string(), scalar(v));
        }
    }
}

/// Simple XML: `<A><B>text</B></A>` gives "A/B" = text, and
/// `<B value="3" />` gives "A/B" = 3 (GTA V style). Enough for settings files.
pub(super) fn parse_xml(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(lt) = rest.find('<') {
        let before = &rest[..lt];
        let after = &rest[lt + 1..];
        let Some(gt) = after.find('>') else { break };
        let tag = &after[..gt];
        rest = &after[gt + 1..];
        if tag.starts_with('?') || tag.starts_with('!') {
            continue;
        }
        if let Some(name) = tag.strip_prefix('/') {
            let t = before.trim();
            if !t.is_empty() && stack.last().map(|s| s == name.trim()).unwrap_or(false) {
                m.insert(stack.join("/"), t.to_string());
            }
            stack.pop();
            continue;
        }
        let self_closing = tag.ends_with('/');
        let body = tag.trim_end_matches('/');
        let name = body.split_whitespace().next().unwrap_or("").to_string();
        let value_attr = body
            .find("value=\"")
            .map(|i| &body[i + 7..])
            .and_then(|v| v.find('"').map(|j| v[..j].to_string()));
        stack.push(name);
        if let Some(v) = value_attr {
            m.insert(stack.join("/"), v);
        }
        if self_closing {
            stack.pop();
        }
    }
    m
}

/// Valve-style "key" "value" files.
pub(super) fn parse_kv(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split('"').collect();
        if parts.len() >= 5 {
            let k = parts[1].trim();
            let v = parts[3].trim();
            if !k.is_empty() {
                m.insert(k.to_string(), v.to_string());
            }
        }
    }
    m
}

/// Loose "key: value" / "key = value" lines, with "Section {" blocks.
pub(super) fn parse_lines(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let mut section: Vec<String> = Vec::new();
    let mut pending: Option<String> = None;
    for line in text.lines() {
        let t = line.trim().trim_end_matches(',');
        if t.is_empty() {
            continue;
        }
        if t == "{" {
            if let Some(p) = pending.take() {
                section.push(p);
            }
            continue;
        }
        if t == "}" {
            section.pop();
            continue;
        }
        let split = t.find([':', '=']);
        match split {
            Some(i) => {
                let k = t[..i].trim().trim_matches('"');
                let v = t[i + 1..].trim().trim_matches('"');
                if v == "{" {
                    section.push(k.to_string());
                    continue;
                }
                let key = if section.is_empty() {
                    k.to_string()
                } else {
                    format!("{}/{}", section.join("/"), k)
                };
                m.insert(key, v.to_string());
            }
            None => {
                if let Some(stripped) = t.strip_suffix('{') {
                    section.push(stripped.trim().trim_matches('"').to_string());
                } else {
                    pending = Some(t.trim_matches('"').to_string());
                }
            }
        }
    }
    m
}
