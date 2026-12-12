// SPDX-License-Identifier: GPL-3.0-or-later
//! Where settings are kept: the user folders in a Wine or Proton prefix, folders named after the game, and each engine's usual places.

use super::*;

/// The user folders inside a Wine/Proton prefix (or on Windows itself).
pub(super) fn user_roots(loc: &Located) -> Vec<PathBuf> {
    let mut homes: Vec<PathBuf> = Vec::new();
    if let Some(pfx) = &loc.prefix
        && let Ok(rd) = std::fs::read_dir(pfx.join("drive_c/users"))
    {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if n != "public" && e.path().is_dir() {
                homes.push(e.path());
            }
        }
    }
    #[cfg(windows)]
    if let Ok(p) = std::env::var("USERPROFILE") {
        homes.push(PathBuf::from(p));
    }
    let mut out = Vec::new();
    for h in homes {
        for sub in [
            "AppData/Local",
            "AppData/LocalLow",
            "AppData/Roaming",
            "Documents",
            "Documents/My Games",
            "My Documents",
            "My Documents/My Games",
            "Saved Games",
            "Local Settings/Application Data",
            "Application Data",
        ] {
            let p = h.join(sub);
            if p.is_dir() && !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out
}

/// Native Linux games keep settings in these.
#[allow(unused_mut)]
pub(super) fn native_roots() -> Vec<PathBuf> {
    let mut v = Vec::new();
    #[cfg(not(windows))]
    if let Some(h) = crate::util::home_dir() {
        for s in [
            ".config",
            ".local/share",
            ".config/unity3d",
            ".config/Epic",
            ".local/share/godot/app_userdata",
        ] {
            let p = h.join(s);
            if p.is_dir() {
                v.push(p);
            }
        }
    }
    v
}

pub(super) fn tokens(loc: &Located, engine: &Engine) -> Vec<String> {
    let mut t: Vec<String> = vec![norm(&loc.name), norm(&exe_stem(&loc.exe))];
    if let Some(i) = loc.install.as_ref().and_then(|i| i.file_name()) {
        t.push(norm(&i.to_string_lossy()));
    }
    match engine {
        Engine::Unity { product, .. } if !product.is_empty() => t.push(norm(product)),
        Engine::Unreal { project } => t.push(norm(project)),
        _ => {}
    }
    // Drop "game" and similar endings that make the names differ.
    let extra: Vec<String> = t
        .iter()
        .filter_map(|x| x.strip_suffix("game").map(|s| s.to_string()))
        .collect();
    t.extend(extra);
    t.retain(|x| x.len() >= 3);
    t.sort();
    t.dedup();
    t
}

pub(super) fn name_matches(folder: &str, toks: &[String]) -> bool {
    let f = norm(folder);
    if f.len() < 3 {
        return false;
    }
    toks.iter().any(|t| {
        f == *t
            || (t.len() >= 5 && f.contains(t.as_str()))
            || (f.len() >= 6 && t.contains(f.as_str()))
    })
}

/// Folders named after the game, one or two levels down ("LocalLow/Company/Game").
pub(super) fn matching_folders(roots: &[PathBuf], toks: &[String]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for r in roots {
        let Ok(rd) = std::fs::read_dir(r) else {
            continue;
        };
        for e in rd.flatten() {
            if !e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                continue;
            }
            let n = e.file_name().to_string_lossy().to_string();
            if name_matches(&n, toks) {
                out.push(e.path());
                continue;
            }
            // One level deeper: company folders and "Packages/<pkg>/LocalCache/Local".
            if let Ok(rd2) = std::fs::read_dir(e.path()) {
                for e2 in rd2.flatten().take(200) {
                    if e2.file_type().map(|t| t.is_dir()).unwrap_or(false)
                        && name_matches(&e2.file_name().to_string_lossy(), toks)
                    {
                        out.push(e2.path());
                    }
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

pub(super) const SKIP_DIRS: [&str; 30] = [
    "logs",
    "log",
    "crashes",
    "crashdumps",
    "crashreports",
    "cache",
    "caches",
    "shadercache",
    "shadercaches",
    "pipelinecache",
    "gpucache",
    "webcache",
    "cef",
    "screenshots",
    "saves",
    "savegames",
    "savegame",
    "save",
    "savedata",
    "demos",
    "replays",
    "bepinex",
    "mods",
    "plugins",
    "movies",
    "paks",
    "localization",
    "unity",
    "il2cpp_data",
    "mono",
];

pub(super) const SKIP_NAME_PARTS: [&str; 26] = [
    "log",
    "crash",
    "achievement",
    "stats",
    "telemetry",
    "analytic",
    "account",
    "credential",
    "token",
    "auth",
    "cookie",
    "friend",
    "chat",
    "license",
    "eula",
    "readme",
    "changelog",
    "steam_api",
    "steam_emu",
    "manifest",
    "locali",
    "keybind",
    "input",
    "unins",
    "backup",
    "dump",
];

pub(super) const EXTS: [&str; 15] = [
    "ini", "cfg", "json", "xml", "txt", "yaml", "yml", "toml", "conf", "vcfg", "coc", "settings",
    "prefs", "config", "dat",
];

pub(super) fn settings_like(p: &Path) -> bool {
    let name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    // Save games are never read ("profsave" is Frostbite's settings file).
    if name.contains("save") && !name.contains("profsave") {
        return false;
    }
    if SKIP_NAME_PARTS.iter().any(|s| name.contains(s)) {
        return false;
    }
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if ext == "dat" {
        return name.contains("setting") || name.contains("config") || name.contains("option");
    }
    if ext.is_empty() {
        return ["setting", "config", "profile", "option", "prefs"]
            .iter()
            .any(|w| name.contains(w));
    }
    EXTS.contains(&ext.as_str())
}

pub(super) fn enter_dir(p: &Path) -> bool {
    let n = p
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    !SKIP_DIRS.contains(&n.as_str()) && !n.starts_with('.')
}

pub(super) fn unreal_files(project: &str, roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut bases: Vec<PathBuf> = roots.to_vec();
    #[cfg(not(windows))]
    if let Some(h) = crate::util::home_dir() {
        bases.push(h.join(".config/Epic"));
    }
    #[cfg(windows)]
    if let Ok(l) = std::env::var("LOCALAPPDATA") {
        // Game Pass: Packages/<pkg>/LocalCache/Local/<Project>
        if let Ok(rd) = std::fs::read_dir(PathBuf::from(&l).join("Packages")) {
            for e in rd.flatten() {
                bases.push(e.path().join("LocalCache/Local"));
            }
        }
    }
    for b in bases {
        let Ok(rd) = std::fs::read_dir(&b) else {
            continue;
        };
        for e in rd.flatten() {
            if !e
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(project)
            {
                continue;
            }
            let cfg = e.path().join("Saved/Config");
            for plat in [
                "Windows",
                "WindowsNoEditor",
                "WindowsClient",
                "WinGDK",
                "Linux",
                "LinuxNoEditor",
                "LinuxClient",
            ] {
                for f in ["GameUserSettings.ini", "Engine.ini"] {
                    let p = cfg.join(plat).join(f);
                    if p.is_file() {
                        out.push(p);
                    }
                }
            }
        }
    }
    out
}

pub(super) fn source_files(
    install: &Path,
    appid: Option<u32>,
    libs_roots: &[PathBuf],
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut count = 0;
    out.extend(walk(
        install,
        4,
        &mut count,
        6000,
        &mut |p, d| {
            let n = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            !d && p
                .parent()
                .and_then(|x| x.file_name())
                .map(|x| x.to_string_lossy().eq_ignore_ascii_case("cfg"))
                .unwrap_or(false)
                && (n == "video.txt"
                    || n == "config.cfg"
                    || n.ends_with("machine_convars.vcfg")
                    || n == "autoexec.cfg")
        },
        &|p| {
            enter_dir(p)
                && !p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase().ends_with("maps"))
                    .unwrap_or(false)
        },
    ));
    if let Some(id) = appid {
        for r in libs_roots {
            if let Ok(rd) = std::fs::read_dir(r.join("userdata")) {
                for u in rd.flatten() {
                    let cfg = u.path().join(format!("{id}/local/cfg"));
                    if let Ok(rd2) = std::fs::read_dir(&cfg) {
                        for f in rd2.flatten() {
                            let n = f.file_name().to_string_lossy().to_lowercase();
                            if n.contains("video") || n.contains("convars") {
                                out.push(f.path());
                            }
                        }
                    }
                }
            }
        }
    }
    out
}
