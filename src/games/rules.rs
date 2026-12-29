// SPDX-License-Identifier: GPL-3.0-or-later
//! Matching a profile's rules against what was read.

use super::*;

/// A pattern matches if the key contains it. "a&b" needs both parts, and a
/// trailing "$" means the key must END with that text.
pub(super) fn key_matches(key: &str, pattern: &str) -> bool {
    let k = key.to_lowercase().replace([' ', '_'], "");
    pattern.split('&').all(|part| {
        let p = part.to_lowercase().replace([' ', '_'], "");
        match p.strip_suffix('$') {
            Some(end) => k.ends_with(end),
            None => k.contains(&p),
        }
    })
}

pub(super) fn num(v: &str) -> Option<f64> {
    v.trim().trim_matches('"').parse::<f64>().ok()
}

pub(super) fn truthy(v: &str) -> bool {
    let l = v.trim().trim_matches('"').to_lowercase();
    matches!(l.as_str(), "true" | "on" | "yes" | "enabled")
        || num(&l).map(|n| n != 0.0).unwrap_or(false)
}

pub(super) fn is_off(v: &str) -> bool {
    let l = v.trim().trim_matches('"').to_lowercase();
    matches!(
        l.as_str(),
        "off" | "false" | "0" | "none" | "disabled" | "native" | ""
    ) || l.ends_with("_off")
        || l.ends_with(" off")
}

pub(super) fn condition(when: &str, v: &str) -> bool {
    if let Some(n) = when.strip_prefix("gte:") {
        return matches!((num(v), n.parse::<f64>()), (Some(a), Ok(b)) if a >= b);
    }
    if let Some(n) = when.strip_prefix("lte:") {
        return matches!((num(v), n.parse::<f64>()), (Some(a), Ok(b)) if a <= b);
    }
    if let Some(n) = when.strip_prefix("eq:") {
        return v.trim().eq_ignore_ascii_case(n);
    }
    match when {
        "truthy" => truthy(v),
        "falsy" => !truthy(v),
        "off" => is_off(v),
        _ => false,
    }
}

pub(super) fn setting_name(r: &FindingRule) -> String {
    if let Some(s) = &r.setting {
        return s.clone();
    }
    let l = r.label.trim_end_matches('.');
    for suf in [" is on", " is off", " are on", " are off"] {
        if let Some(x) = l.strip_suffix(suf) {
            return x.to_string();
        }
    }
    l.to_string()
}

/// Turns raw config values into what the game's menu would say.
pub fn pretty_value(v: &str) -> String {
    let t = v.trim().trim_matches('"');
    match t.to_lowercase().as_str() {
        "true" | "1" | "on" | "yes" | "enabled" => "On".into(),
        "false" | "0" | "off" | "no" | "disabled" | "none" => "Off".into(),
        _ => {
            if let Ok(f) = t.parse::<f64>() {
                if f.fract() == 0.0 {
                    format!("{}", f as i64)
                } else {
                    format!("{f:.1}")
                }
            } else if t.starts_with("UI-") && t.contains('-') {
                // Cyberpunk stores menu text ids like "UI-Settings-Video-QualitySetting-Off".
                pretty_value(t.rsplit('-').next().unwrap_or(t))
            } else if !t.contains(' ')
                && !t.contains('_')
                && t.chars().skip(1).any(|c| c.is_uppercase())
                && t.chars().all(|c| c.is_ascii_alphabetic())
                && t.chars().filter(|c| c.is_uppercase()).count() < t.len() / 2
            {
                // "BorderlessWindowed" -> "Borderless windowed" (but leave "DLSS", "FSR" alone).
                let mut out = String::new();
                for (i, ch) in t.chars().enumerate() {
                    if i > 0 && ch.is_uppercase() {
                        out.push(' ');
                        out.extend(ch.to_lowercase());
                    } else {
                        out.push(ch);
                    }
                }
                out
            } else {
                let s = t.replace('_', " ");
                let mut c = s.chars();
                c.next()
                    .map(|f| format!("{}{}", f.to_uppercase(), c.as_str()))
                    .unwrap_or_default()
            }
        }
    }
}

/// Current value of every rule's setting, flagged or not.
pub(super) fn current_settings(
    rules: &[FindingRule],
    settings: &BTreeMap<String, String>,
    findings: &[Finding],
) -> Vec<CurrentSetting> {
    let mut out = Vec::new();
    for r in rules {
        let flagged = findings.iter().find(|f| f.rule_id == r.id);
        if !main_switch_on(r.requires.as_deref(), settings) {
            continue;
        }
        let raw = flagged.map(|f| f.value.clone()).or_else(|| {
            if r.when == "off" {
                // Upscalers: show the one that's on, if any.
                settings
                    .iter()
                    .filter(|(k, _)| r.keys.iter().any(|p| key_matches(k, p)))
                    .find(|(_, v)| !is_off(v))
                    .map(|(k, v)| {
                        let name = k.rsplit('/').next().unwrap_or(k).to_uppercase();
                        format!("{name}: {}", pretty_value(v))
                    })
            } else {
                settings
                    .iter()
                    .find(|(k, _)| r.keys.iter().any(|p| key_matches(k, p)))
                    .map(|(_, v)| v.clone())
            }
        });
        let Some(raw) = raw else { continue };
        let mut value = if raw.contains(": ") {
            raw.clone()
        } else {
            pretty_value(&raw)
        };
        // An FPS limit of 0 (or less) means unlimited.
        if r.effect == "uncapped_fps"
            && raw
                .trim()
                .trim_matches('"')
                .parse::<f64>()
                .map(|n| n <= 0.0)
                .unwrap_or(false)
        {
            value = "Off (unlimited)".into();
        }
        if r.when == "off" && flagged.is_some() {
            value = "Off".into();
        }
        // An extra number, like the FPS limit value.
        if let Some(extra) = settings
            .iter()
            .find(|(k, _)| r.value_keys.iter().any(|p| key_matches(k, p)))
            .map(|(_, v)| pretty_value(v))
            && value == "On"
        {
            value = extra;
        }
        out.push(CurrentSetting {
            rule_id: r.id.clone(),
            setting: setting_name(r),
            effect: r.effect.clone(),
            menu: r.menu.clone(),
            value,
            flagged: flagged.is_some(),
            // The fix text only applies when the rule fired (8x MSAA → 4x), never to a setting that's already fine.
            change_to: r.change_to.clone().filter(|_| flagged.is_some()),
            gain: r.gain.clone().filter(|_| flagged.is_some()),
            cost: r.cost.clone().filter(|_| flagged.is_some()),
        });
    }
    out
}

/// A setting that depends on a main switch (ray tracing) only counts when
/// the switch is on. No switch, or the switch isn't in the file: counts.
pub(super) fn main_switch_on(requires: Option<&str>, settings: &BTreeMap<String, String>) -> bool {
    match requires {
        None => true,
        Some(p) => settings
            .iter()
            .find(|(k, _)| key_matches(k, p))
            .map(|(_, v)| truthy(v))
            .unwrap_or(true),
    }
}

pub(super) fn find_value<'a>(
    settings: &'a BTreeMap<String, String>,
    pattern: &str,
) -> Option<&'a String> {
    settings
        .iter()
        .find(|(k, _)| key_matches(k, pattern))
        .map(|(_, v)| v)
}

pub(super) fn label_of(labels: &BTreeMap<String, String>, raw: &str) -> String {
    labels
        .get(raw)
        .cloned()
        .unwrap_or_else(|| pretty_value(raw))
}

/// The preset and one level lower.
pub(super) fn preset_state(
    p: &Profile,
    settings: &BTreeMap<String, String>,
) -> Option<PresetState> {
    let r = p.preset.as_ref()?;
    let raw = find_value(settings, &r.key)?;
    let custom = r.custom.iter().any(|c| c.eq_ignore_ascii_case(raw));
    let idx = r.levels.iter().position(|l| l.eq_ignore_ascii_case(raw));
    let lower = idx
        .filter(|i| *i > 0)
        .map(|i| label_of(&p.labels, &r.levels[i - 1]));
    Some(PresetState {
        setting: r.setting.clone(),
        menu: r.menu.clone(),
        value: label_of(&p.labels, raw),
        custom: custom || idx.is_none(),
        lower,
    })
}

/// Each heavy setting's level, and whether it's above the suggested one.
pub(super) fn tunable_states(
    p: &Profile,
    settings: &BTreeMap<String, String>,
) -> Vec<TunableState> {
    let mut out = Vec::new();
    for t in &p.tunables {
        if !main_switch_on(t.requires.as_deref(), settings) {
            continue;
        }
        let Some(raw) = find_value(settings, &t.key) else {
            continue;
        };
        let now = t.levels.iter().position(|l| l.eq_ignore_ascii_case(raw));
        let target = t
            .levels
            .iter()
            .position(|l| l.eq_ignore_ascii_case(&t.target));
        let change_to = match (now, target) {
            (Some(n), Some(g)) if n > g => Some(t.label(&t.levels[g], &p.labels)),
            _ => None,
        };
        out.push(TunableState {
            id: t.id.clone(),
            setting: t.setting.clone(),
            menu: t.menu.clone(),
            now: t.label(raw, &p.labels),
            change_to,
            gain: t.gain.clone(),
            cost: t.cost.clone(),
        });
    }
    out
}

/// The FPS limit number when the limit is on.
pub(super) fn fps_cap_of(
    rules: &[FindingRule],
    settings: &BTreeMap<String, String>,
) -> Option<u32> {
    let r = rules.iter().find(|r| r.effect == "uncapped_fps")?;
    let (_, on) = settings
        .iter()
        .find(|(k, _)| r.keys.iter().any(|p| key_matches(k, p)))?;
    if r.value_keys.is_empty() {
        // The key itself holds the number (0 = no limit).
        return num(on)
            .filter(|n| *n > 0.0 && *n < 1000.0)
            .map(|n| n as u32);
    }
    if !truthy(on) {
        return None;
    }
    let v = settings
        .iter()
        .find(|(k, _)| r.value_keys.iter().any(|p| key_matches(k, p)))
        .map(|(_, v)| v)?;
    num(v).filter(|n| *n > 0.0).map(|n| n as u32)
}

/// The game's own resolution and refresh rate, when its file stores them.
pub(super) fn display_of(
    p: &Profile,
    settings: &BTreeMap<String, String>,
) -> (Option<String>, Option<f32>) {
    let Some(d) = &p.display else {
        return (None, None);
    };
    let res = d
        .resolution
        .as_ref()
        .and_then(|k| find_value(settings, k))
        .map(|v| v.trim_matches('"').to_string())
        .filter(|v| v.contains('x'))
        .or_else(|| {
            let w = d
                .width
                .as_ref()
                .and_then(|k| find_value(settings, k))
                .and_then(|v| num(v))?;
            let h = d
                .height
                .as_ref()
                .and_then(|k| find_value(settings, k))
                .and_then(|v| num(v))?;
            (w >= 320.0 && h >= 200.0).then(|| format!("{}x{}", w as u32, h as u32))
        });
    let hz = d
        .refresh
        .as_ref()
        .and_then(|k| find_value(settings, k))
        .and_then(|v| num(v))
        .map(|n| (n / d.refresh_scale) as f32)
        .filter(|h| *h > 10.0 && *h < 1000.0);
    (res, hz)
}

/// Settings the profile expects but the file doesn't have.
pub(super) fn unreadable_of(
    p: &Profile,
    settings: &BTreeMap<String, String>,
    unmatched: &[String],
) -> Vec<String> {
    if p.sparse_file {
        // Missing just means "at its default".
        return Vec::new();
    }
    let mut v: Vec<String> = p
        .findings
        .iter()
        .filter(|r| unmatched.contains(&r.id) && r.effect != "info")
        .map(setting_name)
        .collect();
    if let Some(r) = &p.preset
        && find_value(settings, &r.key).is_none()
    {
        v.push(r.setting.clone());
    }
    for t in &p.tunables {
        if find_value(settings, &t.key).is_none() {
            v.push(t.setting.clone());
        }
    }
    v
}

pub(super) fn evaluate(
    rules: &[FindingRule],
    settings: &BTreeMap<String, String>,
) -> (Vec<Finding>, Vec<String>) {
    let mut findings = Vec::new();
    let mut unmatched = Vec::new();
    let mut claimed: std::collections::HashSet<String> = std::collections::HashSet::new();
    for r in rules {
        if !main_switch_on(r.requires.as_deref(), settings) {
            continue;
        }
        let matching: Vec<(&String, &String)> = settings
            .iter()
            .filter(|(k, _)| r.keys.iter().any(|p| key_matches(k, p)))
            .filter(|(k, _)| !claimed.contains(*k))
            .collect();
        if matching.is_empty() {
            unmatched.push(r.id.clone());
            continue;
        }
        let hit = if r.when == "off" {
            // "off" means: every matching key is off (no upscaler at all)
            if matching.iter().all(|(_, v)| is_off(v)) {
                matching.first().copied()
            } else {
                None
            }
        } else {
            matching
                .iter()
                .find(|(_, v)| condition(&r.when, v))
                .copied()
        };
        if let Some((k, v)) = hit {
            claimed.insert(k.clone());
            findings.push(Finding {
                rule_id: r.id.clone(),
                effect: r.effect.clone(),
                label: r.label.clone(),
                menu: r.menu.clone(),
                key: k.clone(),
                value: v.clone(),
                change_to: r.change_to.clone(),
                gain: r.gain.clone(),
                cost: r.cost.clone(),
            });
        }
    }
    (findings, unmatched)
}

/// Depth-limited search for a file name (case-insensitive). Reads folder
/// listings only.
pub(super) fn find_file(dir: &Path, name: &str, depth: u32, visited: &mut u32) -> Option<PathBuf> {
    if depth == 0 || *visited > 20_000 {
        return None;
    }
    let rd = std::fs::read_dir(dir).ok()?;
    let mut subdirs = Vec::new();
    for e in rd.flatten() {
        *visited += 1;
        let p = e.path();
        let ft = match e.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_file() && e.file_name().to_string_lossy().to_lowercase() == name {
            return Some(p);
        }
        if ft.is_dir() {
            subdirs.push(p);
        }
    }
    for d in subdirs {
        if let Some(h) = find_file(&d, name, depth - 1, visited) {
            return Some(h);
        }
    }
    None
}
