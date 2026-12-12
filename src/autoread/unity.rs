// SPDX-License-Identifier: GPL-3.0-or-later
//! Unity's PlayerPrefs, in a Wine registry file, an XML file or the Windows registry.

use super::*;

/// A decoded registry or prefs value.
#[derive(Clone, Debug, PartialEq)]
pub enum PrefValue {
    Int(i64),
    Float(f64),
    Text(String),
}

impl PrefValue {
    pub(super) fn as_setting(&self) -> String {
        match self {
            PrefValue::Int(i) => i.to_string(),
            PrefValue::Float(f) => {
                if f.fract() == 0.0 {
                    format!("{}", *f as i64)
                } else {
                    format!("{f:.3}")
                }
            }
            PrefValue::Text(s) => s.clone(),
        }
    }
}

/// Unity adds "_h12345" to every saved name.
pub(super) fn unity_key(name: &str) -> String {
    match name.rfind("_h") {
        Some(i) if name[i + 2..].chars().all(|c| c.is_ascii_digit()) && i + 2 < name.len() => {
            name[..i].to_string()
        }
        _ => name.to_string(),
    }
}

pub(super) fn decode_bytes(bytes: &[u8]) -> PrefValue {
    let trimmed: Vec<u8> = bytes.iter().copied().take_while(|b| *b != 0).collect();
    let printable = !trimmed.is_empty()
        && trimmed
            .iter()
            .all(|b| b.is_ascii_graphic() || *b == b' ' || *b >= 0x80);
    if printable && std::str::from_utf8(&trimmed).is_ok() {
        return PrefValue::Text(String::from_utf8_lossy(&trimmed).to_string());
    }
    if bytes.len() == 8 {
        let mut a = [0u8; 8];
        a.copy_from_slice(bytes);
        return PrefValue::Float(f64::from_le_bytes(a));
    }
    if bytes.len() == 4 {
        let mut a = [0u8; 4];
        a.copy_from_slice(bytes);
        return PrefValue::Float(f32::from_le_bytes(a) as f64);
    }
    PrefValue::Text(String::new())
}

/// Reads one section of a Wine registry file (user.reg). Only the lines of
/// that section are looked at.
pub fn read_wine_reg(text: &str, key: &str) -> Option<Vec<(String, PrefValue)>> {
    let want = format!("[{}]", key.replace('\\', "\\\\")).to_lowercase();
    let mut lines = text.lines();
    loop {
        let l = lines.next()?;
        if l.to_lowercase().starts_with(&want) {
            break;
        }
    }
    let mut out = Vec::new();
    let mut pending = String::new();
    for l in lines {
        if l.starts_with('[') {
            break;
        }
        if l.starts_with('#') || l.trim().is_empty() {
            continue;
        }
        // Long values continue on the next line after a backslash.
        pending.push_str(l.trim());
        if pending.ends_with('\\') {
            pending.pop();
            continue;
        }
        let line = std::mem::take(&mut pending);
        let Some(rest) = line.strip_prefix('"') else {
            continue;
        };
        let Some(end) = rest.find("\"=") else {
            continue;
        };
        let name = rest[..end].replace("\\\\", "\\");
        let val = &rest[end + 2..];
        let v = if let Some(h) = val.strip_prefix("dword:") {
            u32::from_str_radix(h, 16)
                .map(|n| PrefValue::Int(n as i32 as i64))
                .ok()
        } else if let Some(s) = val.strip_prefix('"') {
            Some(PrefValue::Text(s.trim_end_matches('"').to_string()))
        } else if let Some(i) = val.find(':').filter(|_| val.starts_with("hex")) {
            let bytes: Vec<u8> = val[i + 1..]
                .split(',')
                .filter_map(|b| u8::from_str_radix(b.trim(), 16).ok())
                .collect();
            Some(decode_bytes(&bytes))
        } else {
            None
        };
        if let Some(v) = v {
            out.push((unity_key(&name), v));
        }
    }
    Some(out)
}

/// Native Linux Unity games: ~/.config/unity3d/<Company>/<Product>/prefs
#[cfg_attr(windows, allow(dead_code))]
pub fn read_unity_prefs_xml(text: &str) -> Vec<(String, PrefValue)> {
    use base64::Engine as _;
    let mut out = Vec::new();
    for part in text.split("<pref ").skip(1) {
        let attr = |a: &str| {
            part.find(&format!("{a}=\""))
                .map(|i| &part[i + a.len() + 2..])
                .and_then(|r| r.find('"').map(|j| r[..j].to_string()))
        };
        let (Some(name), Some(ty)) = (attr("name"), attr("type")) else {
            continue;
        };
        let Some(gt) = part.find('>') else { continue };
        let body = part[gt + 1..]
            .split("</pref>")
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let v = match ty.as_str() {
            "int" => body.parse().ok().map(PrefValue::Int),
            "float" => body.parse().ok().map(PrefValue::Float),
            _ => {
                let decoded = base64::engine::general_purpose::STANDARD
                    .decode(body.as_bytes())
                    .ok()
                    .and_then(|b| String::from_utf8(b).ok());
                Some(PrefValue::Text(decoded.unwrap_or(body)))
            }
        };
        if let Some(v) = v {
            out.push((name, v));
        }
    }
    out
}

#[cfg(windows)]
pub(super) fn read_windows_reg(key: &str) -> Option<Vec<(String, PrefValue)>> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, RegType};
    let k = RegKey::predef(HKEY_CURRENT_USER).open_subkey(key).ok()?;
    let mut out = Vec::new();
    for (name, v) in k.enum_values().flatten().take(2000) {
        let pv = match v.vtype {
            RegType::REG_DWORD if v.bytes.len() >= 4 => {
                PrefValue::Int(
                    i32::from_le_bytes([v.bytes[0], v.bytes[1], v.bytes[2], v.bytes[3]]) as i64,
                )
            }
            RegType::REG_QWORD if v.bytes.len() >= 8 => {
                let mut a = [0u8; 8];
                a.copy_from_slice(&v.bytes[..8]);
                PrefValue::Float(f64::from_le_bytes(a))
            }
            RegType::REG_SZ => PrefValue::Text(
                String::from_utf16_lossy(
                    &v.bytes
                        .chunks(2)
                        .map(|c| u16::from_le_bytes([c[0], *c.get(1).unwrap_or(&0)]))
                        .collect::<Vec<_>>(),
                )
                .trim_end_matches('\0')
                .to_string(),
            ),
            _ => decode_bytes(&v.bytes),
        };
        out.push((unity_key(&name), pv));
    }
    Some(out)
}

/// Long numbers in setting names (Steam IDs, account numbers) are hidden.
pub fn hide_numbers(name: &str) -> String {
    let mut out = String::new();
    let mut digits = String::new();
    for ch in name.chars().chain(std::iter::once('\0')) {
        if ch.is_ascii_digit() {
            digits.push(ch);
            continue;
        }
        if digits.len() >= 8 {
            out.push_str("<number>");
        } else {
            out.push_str(&digits);
        }
        digits.clear();
        if ch != '\0' {
            out.push(ch);
        }
    }
    out
}

/// A text value that is really a bundle of settings (JSON, or key=value
/// lines). Returns the settings inside, flattened ("Graphics/Shadows").
pub(super) fn unpack_text(t: &str) -> Option<BTreeMap<String, String>> {
    let s = t.trim();
    let parsed = if s.starts_with('{') || s.starts_with('[') {
        crate::games::parse("json", s).ok()
    } else if s.lines().count() >= 3 && s.lines().filter(|l| l.contains('=')).count() >= 3 {
        crate::games::parse("ini", s).ok()
    } else {
        None
    }?;
    (!parsed.is_empty()).then_some(parsed)
}

/// Text values are only kept when they look like a setting (short, no
/// spaces in odd places); anything else could be a player name, so it's
/// replaced before it reaches the settings list or a report.
pub(super) fn safe_pref(name: &str, v: &PrefValue) -> String {
    match v {
        PrefValue::Text(s) => {
            let low = name.to_lowercase();
            let private = [
                "name", "user", "player", "account", "email", "steam", "lobby", "friend", "clan",
                "token", "id", "server", "ip", "host", "chat", "nick", "tag",
            ]
            .iter()
            .any(|w| low.contains(w));
            let looks_setting = s.len() <= 24
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-x: ".contains(c));
            if private || !looks_setting {
                "(text removed by Preflight)".into()
            } else {
                s.clone()
            }
        }
        other => other.as_setting(),
    }
}

/// Reads a Unity game's saved settings (PlayerPrefs). Returns a file entry,
/// the settings and a redacted text copy for bug reports.
pub(super) fn unity_prefs(
    company: &str,
    product: &str,
    loc: &Located,
) -> Option<(FileResult, BTreeMap<String, String>, String)> {
    if product.is_empty() {
        return None;
    }
    let key = format!("Software\\{company}\\{product}");
    // (where it was read, the settings, the file if there is one)
    type Found = (String, Vec<(String, PrefValue)>, Option<PathBuf>);
    let mut found: Option<Found> = None;
    if let Some(pfx) = &loc.prefix {
        let reg = pfx.join("user.reg");
        if let Ok(t) = std::fs::read_to_string(&reg)
            && let Some(v) = read_wine_reg(&t, &key)
        {
            found = Some((
                format!(
                    "{} [{}]",
                    crate::util::scrub(&reg.to_string_lossy()),
                    key.replace('\\', "\\\\")
                ),
                v,
                Some(reg),
            ));
        }
    }
    #[cfg(not(windows))]
    if found.is_none()
        && let Some(h) = crate::util::home_dir()
    {
        let p = h
            .join(".config/unity3d")
            .join(company)
            .join(product)
            .join("prefs");
        if let Ok(t) = std::fs::read_to_string(&p) {
            found = Some((
                crate::util::scrub(&p.to_string_lossy()),
                read_unity_prefs_xml(&t),
                Some(p),
            ));
        }
    }
    #[cfg(windows)]
    if found.is_none() {
        if let Some(v) = read_windows_reg(&key) {
            found = Some((format!("Registry: HKEY_CURRENT_USER\\{key}"), v, None));
        }
    }
    let (shown, values, real) = found?;
    let mut map = BTreeMap::new();
    let mut text = String::new();
    for (k, v) in &values {
        let k = &hide_numbers(k);
        // Some games pack all their settings into one text value (JSON):
        // unpack it, keep the settings, drop private fields inside.
        if let PrefValue::Text(t) = v
            && let Some(inner) = unpack_text(t)
        {
            for (ik, iv) in inner {
                let full = format!("{k}/{}", hide_numbers(&ik));
                let safe = safe_pref(&ik, &PrefValue::Text(iv.clone()));
                let safe = if safe.starts_with('(') && iv.parse::<f64>().is_ok() {
                    iv.clone()
                } else {
                    safe
                };
                if !safe.starts_with('(') {
                    map.insert(full.clone(), safe.clone());
                }
                text.push_str(&format!("{full} = {safe}\n"));
            }
            continue;
        }
        let safe = safe_pref(k, v);
        if !safe.starts_with('(') {
            map.insert(k.clone(), safe.clone());
        }
        text.push_str(&format!("{k} = {safe}\n"));
    }
    let modified = real.as_ref().and_then(|p| modified_of(p));
    let fr = FileResult {
        shown_path: shown,
        found: true,
        format: "unity prefs".into(),
        read_ok: true,
        settings_count: map.len(),
        error: None,
        searched: vec![],
        note: Some(format!("Unity saved settings for {product}")),
        modified,
        real_path: None,
        inline_text: Some(text.clone()),
    };
    Some((fr, map, text))
}

pub(super) fn modified_of(p: &Path) -> Option<i64> {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
}
