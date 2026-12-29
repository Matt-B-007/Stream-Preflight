// SPDX-License-Identifier: GPL-3.0-or-later
//! Where games and their settings files are: Steam libraries, ~, {steam} and
//! * folders.

use super::*;

pub fn steam_roots() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(h) = crate::util::home_dir() {
        v.push(h.join(".steam/steam"));
        v.push(h.join(".local/share/Steam"));
        v.push(h.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"));
    }
    let mut out: Vec<PathBuf> = Vec::new();
    for p in v {
        if p.join("steamapps").exists() {
            let c = std::fs::canonicalize(&p).unwrap_or(p);
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// Every Steam library folder (the main one plus extra drives).
pub fn steam_libraries() -> Vec<PathBuf> {
    let mut libs: Vec<PathBuf> = Vec::new();
    for root in steam_roots() {
        if !libs.contains(&root) {
            libs.push(root.clone());
        }
        let vdf = root.join("steamapps/libraryfolders.vdf");
        if let Ok(s) = std::fs::read_to_string(&vdf) {
            for line in s.lines() {
                let t = line.trim();
                if t.starts_with("\"path\"") {
                    let parts: Vec<&str> = t.split('"').collect();
                    if let Some(p) = parts.get(3) {
                        let pb = PathBuf::from(p.replace("\\\\", "\\"));
                        let c = std::fs::canonicalize(&pb).unwrap_or(pb);
                        if c.join("steamapps").exists() && !libs.contains(&c) {
                            libs.push(c);
                        }
                    }
                }
            }
        }
    }
    libs
}

pub(super) fn steam_installed(appid: u32, libs: &[PathBuf]) -> Option<PathBuf> {
    libs.iter()
        .find(|l| {
            l.join(format!("steamapps/appmanifest_{appid}.acf"))
                .exists()
        })
        .cloned()
}

pub(super) fn expand(pattern: &str, steam_roots: &[PathBuf], libs: &[PathBuf]) -> Vec<PathBuf> {
    let mut bases: Vec<String> = Vec::new();
    if pattern.contains("{steam}") {
        for r in steam_roots {
            bases.push(pattern.replace("{steam}", &r.to_string_lossy()));
        }
    } else if pattern.contains("{steamlib}") {
        for l in libs {
            bases.push(pattern.replace("{steamlib}", &l.to_string_lossy()));
        }
    } else {
        bases.push(pattern.to_string());
    }
    let mut out = Vec::new();
    for b in bases {
        let mut s = b;
        for var in ["LOCALAPPDATA", "APPDATA", "USERPROFILE", "PROGRAMDATA"] {
            let tag = format!("%{var}%");
            if s.contains(&tag) {
                match std::env::var(var) {
                    Ok(v) => s = s.replace(&tag, &v),
                    Err(_) => continue,
                }
            }
        }
        if s.starts_with('%') {
            continue;
        }
        if let Some(rest) = s.strip_prefix("~/")
            && let Some(h) = crate::util::home_dir()
        {
            s = h.join(rest).to_string_lossy().to_string();
        }
        out.extend(glob(&s));
    }
    out
}

/// Expands '*' path segments by listing folders. No other wildcards.
pub(super) fn glob(path: &str) -> Vec<PathBuf> {
    let norm = path.replace('\\', "/");
    if !norm.contains('*') {
        return vec![PathBuf::from(norm)];
    }
    let mut parts = norm.split('/').peekable();
    let mut current: Vec<PathBuf> = vec![];
    let first = parts.next().unwrap_or("");
    current.push(if first.is_empty() {
        PathBuf::from("/")
    } else {
        PathBuf::from(format!("{first}/"))
    });
    for seg in parts {
        if seg.is_empty() {
            continue;
        }
        let mut next = Vec::new();
        for c in &current {
            if seg == "*" {
                if let Ok(rd) = std::fs::read_dir(c) {
                    for e in rd.flatten() {
                        if e.path().is_dir() {
                            next.push(e.path());
                        }
                    }
                }
            } else if seg.contains('*') {
                // "options*.cst": a name pattern (files or folders).
                if let Ok(rd) = std::fs::read_dir(c) {
                    let mut hits: Vec<PathBuf> = rd
                        .flatten()
                        .filter(|e| wild_match(&e.file_name().to_string_lossy(), seg))
                        .map(|e| e.path())
                        .collect();
                    hits.sort();
                    next.extend(hits);
                }
            } else {
                next.push(c.join(seg));
            }
        }
        current = next;
        if current.len() > 64 {
            current.truncate(64);
        }
    }
    current
}

/// Case-insensitive match with '*' wildcards.
pub(super) fn wild_match(name: &str, pat: &str) -> bool {
    let n = name.to_lowercase();
    let p = pat.to_lowercase();
    let parts: Vec<&str> = p.split('*').collect();
    let mut pos = 0usize;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if i == 0 {
            if !n.starts_with(part) {
                return false;
            }
            pos = part.len();
        } else if let Some(f) = n[pos..].find(part) {
            pos += f + part.len();
        } else {
            return false;
        }
    }
    parts
        .last()
        .map(|l| l.is_empty() || n.ends_with(l))
        .unwrap_or(true)
}

pub(super) fn shown(p: &Path) -> String {
    crate::util::scrub(&p.to_string_lossy())
}
