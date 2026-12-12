// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the game is installed: Steam, Heroic, Lutris, Bottles, Epic, Game Pass, or the running program's folder.

use super::*;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Located {
    pub name: String,
    pub exe: String,
    pub appid: Option<u32>,
    pub install: Option<PathBuf>,
    /// Wine/Proton prefix: the folder that holds drive_c.
    pub prefix: Option<PathBuf>,
    /// "Steam", "Heroic", "Lutris", "Bottles", "Epic", "Game Pass" or "".
    pub launcher: String,
}

#[derive(Clone, Debug)]
pub(super) struct Manifest {
    pub(super) appid: u32,
    pub(super) name: String,
    pub(super) installdir: String,
    pub(super) lib: PathBuf,
}

pub(super) fn steam_manifests(libs: &[PathBuf]) -> Vec<Manifest> {
    let mut out = Vec::new();
    for lib in libs {
        let Ok(rd) = std::fs::read_dir(lib.join("steamapps")) else {
            continue;
        };
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
                continue;
            }
            let Ok(t) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let kv = crate::games::parse("kv", &t).unwrap_or_default();
            let (Some(id), Some(name), Some(dir)) = (
                kv.get("appid").and_then(|v| v.parse().ok()),
                kv.get("name"),
                kv.get("installdir"),
            ) else {
                continue;
            };
            out.push(Manifest {
                appid: id,
                name: name.clone(),
                installdir: dir.clone(),
                lib: lib.clone(),
            });
        }
    }
    out
}

/// Lower-case letters and digits only: "Moon Sweepers" -> "moonsweepers".
pub fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// The program's name without its file ending and Unreal's build tags.
pub(super) fn exe_stem(exe: &str) -> String {
    let s = exe.to_lowercase();
    let s = s
        .trim_end_matches(".exe")
        .trim_end_matches(".x86_64")
        .trim_end_matches(".x86");
    let s = s
        .split("-win64")
        .next()
        .unwrap_or(s)
        .split("-linux")
        .next()
        .unwrap_or(s);
    s.to_string()
}

pub(super) fn pretty_name(s: &str) -> String {
    let s = s.replace(['_', '-'], " ");
    let mut out = String::new();
    let mut prev_lower = false;
    for ch in s.chars() {
        if ch.is_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = ch.is_lowercase();
        out.push(ch);
    }
    let mut c = out.trim().chars();
    c.next()
        .map(|f| format!("{}{}", f.to_uppercase(), c.as_str()))
        .unwrap_or_default()
}

pub(super) fn steam_by_installdir(
    path: &Path,
    manifests: &[Manifest],
) -> Option<(Manifest, PathBuf)> {
    let s = path.to_string_lossy().replace('\\', "/");
    let low = s.to_lowercase();
    let i = low.find("/steamapps/common/")?;
    let rest = &s[i + "/steamapps/common/".len()..];
    let dir = rest.split('/').next()?;
    let m = manifests
        .iter()
        .find(|m| m.installdir.eq_ignore_ascii_case(dir))?
        .clone();
    let install = PathBuf::from(&s[..i]).join("steamapps/common").join(dir);
    Some((m, install))
}

pub(super) fn proton_prefix(m: &Manifest, libs: &[PathBuf]) -> Option<PathBuf> {
    std::iter::once(&m.lib)
        .chain(libs.iter())
        .map(|l| l.join(format!("steamapps/compatdata/{}/pfx", m.appid)))
        .find(|p| p.join("drive_c").is_dir())
}

/// Folders that hold many games: the game's own folder is the one below it.
pub(super) fn install_from_exe(exe_path: &Path) -> Option<PathBuf> {
    const CONTAINERS: [&str; 12] = [
        "program files",
        "program files (x86)",
        "games",
        "gog games",
        "epic games",
        "drive_c",
        "xboxgames",
        "ea games",
        "heroic",
        "lutris",
        "common",
        "windowsapps",
    ];
    let mut cur = exe_path.parent()?.to_path_buf();
    for _ in 0..5 {
        let parent = cur.parent()?;
        let pname = parent
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if CONTAINERS.contains(&pname.as_str()) {
            return Some(cur);
        }
        // Unreal: <Game>/<Project>/Binaries/Win64/x.exe
        let cname = cur
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if cname == "binaries" {
            return parent.parent().map(|p| p.to_path_buf());
        }
        cur = parent.to_path_buf();
    }
    exe_path.parent().map(|p| p.to_path_buf())
}

/// Heroic (Epic and GOG) and Legendary list installed games with titles.
pub(super) fn heroic_title(install: &Path) -> Option<(String, Option<PathBuf>)> {
    let home = crate::util::home_dir()?;
    let inst = norm(&install.to_string_lossy());
    let mut configs = vec![
        home.join(".config/legendary/installed.json"),
        home.join(".config/heroic/legendaryConfig/legendary/installed.json"),
        home.join(".config/heroic/gog_store/installed.json"),
    ];
    configs.push(home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/legendaryConfig/legendary/installed.json"));
    configs.push(
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/gog_store/installed.json"),
    );
    for c in configs {
        let Ok(t) = std::fs::read_to_string(&c) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else {
            continue;
        };
        let entries: Vec<&serde_json::Value> = match &v {
            serde_json::Value::Object(o) if o.contains_key("installed") => o["installed"]
                .as_array()
                .map(|a| a.iter().collect())
                .unwrap_or_default(),
            serde_json::Value::Object(o) => o.values().collect(),
            _ => Vec::new(),
        };
        for e in entries {
            let p = e.get("install_path").and_then(|x| x.as_str()).unwrap_or("");
            if !p.is_empty() && norm(p) == inst {
                let title = e
                    .get("title")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| {
                        install
                            .file_name()
                            .map(|n| pretty_name(&n.to_string_lossy()))
                            .unwrap_or_default()
                    });
                let app = e
                    .get("app_name")
                    .or_else(|| e.get("appName"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("");
                let prefix = heroic_prefix(&home, app);
                return Some((title, prefix));
            }
        }
    }
    None
}

pub(super) fn heroic_prefix(home: &Path, app: &str) -> Option<PathBuf> {
    if app.is_empty() {
        return None;
    }
    for base in [
        home.join(".config/heroic/GamesConfig"),
        home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/GamesConfig"),
    ] {
        let Ok(t) = std::fs::read_to_string(base.join(format!("{app}.json"))) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else {
            continue;
        };
        if let Some(p) = v
            .get(app)
            .and_then(|g| g.get("winePrefix"))
            .and_then(|p| p.as_str())
        {
            let p = PathBuf::from(p);
            // Proton prefixes put drive_c inside "pfx".
            return Some(if p.join("pfx/drive_c").is_dir() {
                p.join("pfx")
            } else {
                p
            });
        }
    }
    None
}

/// Lutris game files: "exe:" and "prefix:" lines.
pub(super) fn lutris_lookup(
    exe_path: Option<&Path>,
    stem: &str,
) -> Option<(String, Option<PathBuf>, Option<PathBuf>)> {
    let home = crate::util::home_dir()?;
    for d in [
        home.join(".config/lutris/games"),
        home.join(".local/share/lutris/games"),
        home.join(".var/app/net.lutris.Lutris/data/lutris/games"),
    ] {
        let Ok(rd) = std::fs::read_dir(&d) else {
            continue;
        };
        for e in rd.flatten() {
            let Ok(t) = std::fs::read_to_string(e.path()) else {
                continue;
            };
            let field = |k: &str| {
                t.lines().find_map(|l| {
                    l.trim()
                        .strip_prefix(k)
                        .map(|v| v.trim().trim_matches(['"', '\'']).to_string())
                })
            };
            let exe = field("exe:").unwrap_or_default();
            let hit = match exe_path {
                Some(p) => {
                    !exe.is_empty()
                        && norm(&exe).ends_with(&norm(
                            &p.file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default(),
                        ))
                        && (norm(&p.to_string_lossy()).contains(&norm(&exe)) || exe.contains(stem))
                }
                None => exe_stem(exe.rsplit(['/', '\\']).next().unwrap_or("")) == stem,
            };
            if hit {
                let stem = e
                    .path()
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                let name = t
                    .lines()
                    .find_map(|l| {
                        l.strip_prefix("name:")
                            .map(|v| v.trim().trim_matches(['"', '\'']).to_string())
                    })
                    .filter(|n| !n.is_empty())
                    .unwrap_or_else(|| {
                        pretty_name(stem.rsplit_once('-').map(|x| x.0).unwrap_or(&stem))
                    });
                let prefix = field("prefix:").map(PathBuf::from);
                let install = Some(PathBuf::from(&exe))
                    .filter(|p| p.is_absolute())
                    .and_then(|p| install_from_exe(&p));
                return Some((name, prefix, install));
            }
        }
    }
    None
}

/// Bottles keep each "bottle" (a Wine prefix) in one folder.
pub(super) fn bottles_prefix(exe_path: &Path) -> Option<PathBuf> {
    let s = exe_path.to_string_lossy().replace('\\', "/");
    let i = s.find("/bottles/")?;
    let rest = &s[i + "/bottles/".len()..];
    let name = rest.split('/').next()?;
    let p = PathBuf::from(&s[..i]).join("bottles").join(name);
    p.join("drive_c").is_dir().then_some(p)
}

#[cfg(windows)]
pub(super) fn epic_title(install: &Path) -> Option<String> {
    let dir = PathBuf::from(r"C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests");
    let inst = norm(&install.to_string_lossy());
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let Ok(t) = std::fs::read_to_string(e.path()) else {
            continue;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) else {
            continue;
        };
        if v.get("InstallLocation")
            .and_then(|x| x.as_str())
            .map(|p| norm(p) == inst)
            .unwrap_or(false)
        {
            return v
                .get("DisplayName")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
        }
    }
    None
}

pub(super) fn cache_path() -> PathBuf {
    crate::util::dirs().data.join("known_games.json")
}

pub(super) fn load_cache() -> BTreeMap<String, Located> {
    std::fs::read_to_string(cache_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub(super) fn save_cache(c: &BTreeMap<String, Located>) {
    if let Ok(t) = serde_json::to_string_pretty(c) {
        let _ = crate::config::write_atomic(&cache_path(), t.as_bytes());
    }
}

/// Works out where a running game lives.
pub(super) fn locate_running(
    p: &GameProc,
    manifests: &[Manifest],
    libs: &[PathBuf],
) -> Option<Located> {
    let path = p.path.clone()?;
    let stem = exe_stem(&p.exe);
    let mut loc = Located {
        exe: p.exe.clone(),
        ..Default::default()
    };
    if let Some((m, install)) = steam_by_installdir(&path, manifests) {
        loc.name = m.name.clone();
        loc.appid = Some(m.appid);
        loc.install = Some(install);
        loc.prefix = p
            .compat
            .as_ref()
            .map(|c| c.join("pfx"))
            .filter(|x| x.join("drive_c").is_dir())
            .or_else(|| proton_prefix(&m, libs));
        loc.launcher = "Steam".into();
        return Some(loc);
    }
    if let Some(id) = p.steam_appid
        && let Some(m) = manifests.iter().find(|m| m.appid == id)
    {
        loc.name = m.name.clone();
        loc.appid = Some(id);
        loc.install = Some(m.lib.join("steamapps/common").join(&m.installdir));
        loc.prefix = proton_prefix(m, libs);
        loc.launcher = "Steam".into();
        return Some(loc);
    }
    loc.install = install_from_exe(&path);
    loc.prefix = p
        .wineprefix
        .clone()
        .or_else(|| p.compat.as_ref().map(|c| c.join("pfx")));
    if let Some((title, prefix)) = loc.install.as_deref().and_then(heroic_title) {
        loc.name = title;
        loc.prefix = loc.prefix.or(prefix);
        loc.launcher = "Heroic".into();
    } else if let Some((name, prefix, _)) = lutris_lookup(Some(&path), &stem) {
        loc.name = name;
        loc.prefix = loc.prefix.or(prefix);
        loc.launcher = "Lutris".into();
    } else if let Some(b) = bottles_prefix(&path) {
        loc.prefix = Some(b);
        loc.launcher = "Bottles".into();
    }
    #[cfg(windows)]
    if loc.name.is_empty() {
        if let Some(t) = loc.install.as_deref().and_then(epic_title) {
            loc.name = t;
            loc.launcher = "Epic".into();
        } else if path.to_string_lossy().to_lowercase().contains("xboxgames")
            || path
                .to_string_lossy()
                .to_lowercase()
                .contains("windowsapps")
        {
            loc.launcher = "Game Pass".into();
        }
    }
    if loc.name.is_empty() {
        loc.name = loc
            .install
            .as_ref()
            .and_then(|i| i.file_name())
            .map(|n| pretty_name(&n.to_string_lossy()))
            .unwrap_or_else(|| pretty_name(&stem));
    }
    Some(loc)
}

/// A game seen before (only its program name is known now, e.g. from the
/// last test): the saved location, or a Steam game with a matching name.
pub(super) fn locate_hint(
    exe: &str,
    cache: &BTreeMap<String, Located>,
    manifests: &[Manifest],
    libs: &[PathBuf],
) -> Option<Located> {
    if let Some(l) = cache.get(exe) {
        return Some(l.clone());
    }
    let stem = norm(&exe_stem(exe));
    if stem.len() < 4 {
        return None;
    }
    let m = manifests
        .iter()
        .find(|m| norm(&m.installdir) == stem || norm(&m.name) == stem)?;
    let install = m.lib.join("steamapps/common").join(&m.installdir);
    // Make sure the program really is in that folder.
    find_named(&install, exe, 4)?;
    Some(Located {
        name: m.name.clone(),
        exe: exe.to_string(),
        appid: Some(m.appid),
        install: Some(install),
        prefix: proton_prefix(m, libs),
        launcher: "Steam".into(),
    })
}

pub(super) fn find_named(dir: &Path, name: &str, depth: u32) -> Option<PathBuf> {
    let mut count = 0u32;
    walk(
        dir,
        depth,
        &mut count,
        4000,
        &mut |p, is_dir| {
            !is_dir
                && p.file_name()
                    .map(|n| n.to_string_lossy().eq_ignore_ascii_case(name))
                    .unwrap_or(false)
        },
        &|_: &Path| true,
    )
    .into_iter()
    .next()
}

/// Depth-limited folder walk. `want` picks files (or folders), `enter`
/// decides which folders to go into. Links are not followed.
pub(super) fn walk(
    dir: &Path,
    depth: u32,
    count: &mut u32,
    max: u32,
    want: &mut dyn FnMut(&Path, bool) -> bool,
    enter: &dyn Fn(&Path) -> bool,
) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if depth == 0 || *count > max {
        return out;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    let mut subdirs = Vec::new();
    for e in rd.flatten() {
        *count += 1;
        if *count > max {
            break;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let p = e.path();
        if want(&p, ft.is_dir()) {
            out.push(p.clone());
        }
        if ft.is_dir() && enter(&p) {
            subdirs.push(p);
        }
    }
    for d in subdirs {
        out.extend(walk(&d, depth - 1, count, max, want, enter));
    }
    out
}
