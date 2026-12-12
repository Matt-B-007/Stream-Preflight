// SPDX-License-Identifier: GPL-3.0-or-later
//! Turning a reading into advice, and the scan itself.

use super::*;

pub(super) fn hit_of(hits: &[Hit], k: Kind) -> Option<&Hit> {
    hits.iter().find(|h| h.kind == k)
}

pub fn to_game_result(loc: &Located, rd: Reading, running: bool) -> GameResult {
    let name = loc.name.clone();
    let gfx = format!("{name} › Settings › Graphics");
    let video = format!("{name} › Settings › Video / Display");
    let menu_for = |k: Kind| match k {
        Kind::FpsLimit
        | Kind::VSync
        | Kind::Resolution
        | Kind::ResWidth
        | Kind::ResHeight
        | Kind::RefreshRate
        | Kind::DisplayMode
        | Kind::RenderScale
        | Kind::Upscaler
        | Kind::FrameGen
        | Kind::Reflex => video.clone(),
        _ => gfx.clone(),
    };
    let hits = &rd.hits;
    let mut findings: Vec<Finding> = Vec::new();
    let mut current: Vec<CurrentSetting> = Vec::new();
    let mut tunables: Vec<TunableState> = Vec::new();
    let mut fps_cap = None;
    let finding = |effect: &str, label: &str, h: &Hit, to: Option<&str>, menu: String| Finding {
        rule_id: format!("auto_{}", norm(h.kind.name())),
        effect: effect.into(),
        label: label.into(),
        menu,
        key: h.key.clone(),
        value: h.raw.clone(),
        change_to: to.map(|s| s.to_string()),
        gain: None,
        cost: None,
    };

    if let Some(h) = hit_of(hits, Kind::FpsLimit) {
        match num(&h.raw) {
            Some(n) if n > 0.0 && n < 999.0 => fps_cap = Some(n as u32),
            Some(_) => findings.push(finding(
                "uncapped_fps",
                "FPS limit is off (unlimited)",
                h,
                None,
                menu_for(Kind::FpsLimit),
            )),
            None if on(&h.raw) == Some(false) || h.raw.to_lowercase().contains("unlimit") => {
                findings.push(finding(
                    "uncapped_fps",
                    "FPS limit is off (unlimited)",
                    h,
                    None,
                    menu_for(Kind::FpsLimit),
                ))
            }
            None => {}
        }
    }
    if let Some(h) = hit_of(hits, Kind::RayTracing)
        && (on(&h.raw) == Some(true)
            || level_of(&h.key, &h.raw)
                .map(|l| l.rank >= 1)
                .unwrap_or(false))
    {
        let mut f = finding(
            "rt_on",
            "Ray tracing is on",
            h,
            Some("Off"),
            menu_for(Kind::RayTracing),
        );
        f.gain = Some("Large GPU headroom".into());
        f.cost = Some("Less realistic lighting and reflections".into());
        findings.push(f);
    }
    let ups: Vec<&Hit> = hits.iter().filter(|h| h.kind == Kind::Upscaler).collect();
    if !ups.is_empty()
        && ups
            .iter()
            .all(|h| on(&h.raw) == Some(false) || h.raw.eq_ignore_ascii_case("off"))
    {
        findings.push(finding(
            "upscaler_off",
            "Upscaling is off",
            ups[0],
            Some("Quality"),
            menu_for(Kind::Upscaler),
        ));
    }
    if let Some(h) = hit_of(hits, Kind::VSync)
        && on(&h.raw) == Some(true)
    {
        findings.push(finding(
            "vsync_on",
            "V-Sync is on",
            h,
            None,
            menu_for(Kind::VSync),
        ));
    }

    // Heavy settings, most GPU saved first.
    for h in hits.iter().filter(|h| h.kind.heavy()) {
        let Some(l) = level_of(&h.key, &h.raw) else {
            continue;
        };
        let change_to = (l.rank > 3).then(|| l.high.clone());
        let (gain, cost) = match h.kind {
            Kind::Shadows => (
                "Often the biggest single GPU saving",
                "Softer, shorter shadows",
            ),
            Kind::Volumetrics => (
                "Big GPU saving in foggy or cloudy scenes",
                "Less detailed fog and clouds",
            ),
            Kind::GlobalIllum => ("Big GPU saving", "Flatter indirect lighting"),
            Kind::Reflections => ("Good GPU saving", "Blurrier reflections"),
            Kind::AmbientOcclusion => ("Some GPU saving", "Slightly flatter contact shadows"),
            Kind::AntiAliasing => ("Some GPU saving", "Slightly more jagged edges"),
            _ => ("Some GPU saving", "A small drop in detail"),
        };
        tunables.push(TunableState {
            id: format!("auto_{}", norm(h.kind.name())),
            setting: h.kind.name().into(),
            menu: menu_for(h.kind),
            now: l.label.clone(),
            change_to,
            gain: gain.into(),
            cost: cost.into(),
        });
    }

    // The preset: a named level, or Unreal's groups when they all match.
    let preset = hit_of(hits, Kind::Preset)
        .and_then(|h| {
            if let Some(l) = level_of(&h.key, &h.raw) {
                let lower = WORDS
                    .iter()
                    .filter(|(_, r)| *r == l.rank.saturating_sub(1) && *r > 0)
                    .map(|(w, _)| crate::games::pretty_value(w))
                    .next();
                return Some(PresetState {
                    setting: "Graphics preset".into(),
                    menu: gfx.clone(),
                    value: l.label,
                    custom: false,
                    lower,
                });
            }
            let n = num(&h.raw)? as i64;
            (0..=10).contains(&n).then(|| PresetState {
                setting: "Graphics preset".into(),
                menu: gfx.clone(),
                value: format!("Level {n}"),
                custom: false,
                lower: (n > 0).then(|| format!("Level {} (one step lower)", n - 1)),
            })
        })
        .or_else(|| {
            let sg: Vec<Level> = hits
                .iter()
                .filter(|h| h.key.to_lowercase().contains("sg.") && h.kind != Kind::RenderScale)
                .filter_map(|h| level_of(&h.key, &h.raw))
                .collect();
            if sg.len() < 3 {
                return None;
            }
            let same = sg.iter().all(|l| l.rank == sg[0].rank);
            let lower = ["Low", "Medium", "High", "Epic", "Cinematic"]
                .get((sg[0].rank as usize).saturating_sub(2))
                .filter(|_| sg[0].rank > 1)
                .map(|s| s.to_string());
            Some(PresetState {
                setting: "Graphics preset".into(),
                menu: gfx.clone(),
                value: if same {
                    sg[0].label.clone()
                } else {
                    "Custom".into()
                },
                custom: !same,
                lower: if same { lower } else { None },
            })
        });

    // Display mode.
    let (w, hgt) = (
        hit_of(hits, Kind::ResWidth).and_then(|h| num(&h.raw)),
        hit_of(hits, Kind::ResHeight).and_then(|h| num(&h.raw)),
    );
    let display_res = hit_of(hits, Kind::Resolution)
        .map(|h| h.raw.replace(' ', ""))
        .or_else(|| match (w, hgt) {
            (Some(a), Some(b)) if a >= 320.0 && b >= 200.0 => {
                Some(format!("{}x{}", a as u32, b as u32))
            }
            _ => None,
        });
    let display_hz = hit_of(hits, Kind::RefreshRate)
        .and_then(|h| num(&h.raw))
        .map(|n| if n > 1000.0 { n / 1000.0 } else { n } as f32)
        .filter(|h| *h > 10.0 && *h < 1000.0);

    // Every recognised setting, for the "Your setup" table.
    let mut shown_kinds: Vec<Kind> = Vec::new();
    for h in hits {
        let k = match h.kind {
            Kind::ResWidth | Kind::ResHeight => Kind::Resolution,
            k => k,
        };
        if shown_kinds.contains(&k) {
            continue;
        }
        shown_kinds.push(k);
        // The resolution is shown as the game's display mode instead.
        if k == Kind::Resolution && display_res.is_some() {
            continue;
        }
        let value = match k {
            Kind::Resolution => display_res
                .clone()
                .unwrap_or_else(|| crate::games::pretty_value(&h.raw)),
            Kind::FpsLimit => fps_cap
                .map(|c| c.to_string())
                .unwrap_or_else(|| "Off (unlimited)".into()),
            Kind::RenderScale => num(&h.raw)
                .map(|n| {
                    if n <= 2.0 {
                        format!("{:.0}%", n * 100.0)
                    } else {
                        format!("{n:.0}%")
                    }
                })
                .unwrap_or_else(|| h.raw.clone()),
            Kind::DisplayMode => display_label(&h.key, &h.raw),
            Kind::Preset if level_of(&h.key, &h.raw).is_none() && num(&h.raw).is_some() => {
                format!("Level {}", h.raw.trim())
            }
            Kind::AntiAliasing
                if h.key.to_lowercase().contains("msaa")
                    && num(&h.raw).map(|n| n >= 2.0).unwrap_or(false) =>
            {
                format!("{}x MSAA", h.raw.trim())
            }
            _ => level_of(&h.key, &h.raw)
                .map(|l| l.label)
                .unwrap_or_else(|| crate::games::pretty_value(&h.raw)),
        };
        let effect = if findings.iter().any(|f| f.key == h.key) {
            findings
                .iter()
                .find(|f| f.key == h.key)
                .map(|f| f.effect.clone())
                .unwrap_or_default()
        } else if k.costs_bitrate() {
            "bitrate".into()
        } else if k.heavy() {
            "heavy".into()
        } else if matches!(k, Kind::FrameGen | Kind::Upscaler) {
            "info".into()
        } else {
            "setting".into()
        };
        let flagged = findings
            .iter()
            .any(|f| f.key == h.key && f.effect != "vsync_on")
            || tunables
                .iter()
                .any(|t| t.setting == k.name() && t.change_to.is_some())
            || (k.costs_bitrate() && effect_on(&h.raw));
        let change_to = if k.costs_bitrate() && effect_on(&h.raw) {
            Some("Off".to_string())
        } else {
            tunables
                .iter()
                .find(|t| t.setting == k.name())
                .and_then(|t| t.change_to.clone())
        };
        current.push(CurrentSetting {
            rule_id: format!("auto_{}", norm(k.name())),
            setting: k.name().into(),
            effect,
            menu: menu_for(k),
            value,
            flagged,
            change_to,
            gain: k
                .costs_bitrate()
                .then(|| "A cleaner stream picture at the same bitrate".to_string()),
            cost: k
                .costs_bitrate()
                .then(|| "Only a look you may like".to_string()),
        });
    }

    let used = hits.len();
    let proton = loc.prefix.is_some() && cfg!(not(windows));
    let engine_text = if rd.engine.is_empty() {
        String::new()
    } else {
        format!(", {} engine", rd.engine)
    };
    let key_names = if hits.is_empty() {
        rd.settings.keys().take(200).cloned().collect()
    } else {
        Vec::new()
    };
    GameResult {
        id: format!(
            "auto:{}",
            loc.appid
                .map(|a| a.to_string())
                .unwrap_or_else(|| exe_stem(&loc.exe))
        ),
        name,
        load: "gpu".into(),
        profile_version: 0,
        verified: format!("Read automatically{engine_text}, not hand-checked"),
        installed: true,
        install_hint: if loc.launcher.is_empty() {
            String::new()
        } else {
            loc.launcher.clone()
        },
        running,
        platform_note: None,
        files: rd.files,
        findings,
        unmatched_rules: vec![],
        key_names,
        current,
        preset,
        tunables,
        fps_cap,
        unreadable: vec![],
        has_fps_limit: hit_of(hits, Kind::FpsLimit).is_some(),
        api: None,
        proton,
        display_res,
        display_hz,
        auto: Some(if rd.engine.is_empty() {
            "automatic".into()
        } else {
            rd.engine.clone()
        }),
        processes: vec![loc.exe.clone()],
        settings_read: rd.settings.len(),
        settings_used: used,
        read_gap: rd.gap,
        launcher: loc.launcher.clone(),
        motion: "medium".into(),
    }
}

/// Finds and reads games without a profile: running ones, and ones only
/// known by program name (e.g. from the last test).
pub fn scan(
    running: &[GameProc],
    hints: &[String],
    known_exes: &[String],
    known_appids: &[u32],
    steam_roots: &[PathBuf],
    libs: &[PathBuf],
) -> Vec<GameResult> {
    let manifests = steam_manifests(libs);
    let mut cache = load_cache();
    let mut out: Vec<GameResult> = Vec::new();
    let mut done: Vec<String> = Vec::new();
    let is_known = |exe: &str, appid: Option<u32>| {
        known_exes
            .iter()
            .any(|k| crate::games::process_matches(exe, k))
            || appid.map(|a| known_appids.contains(&a)).unwrap_or(false)
    };
    let mut cache_changed = false;
    for p in running {
        if is_known(&p.exe, p.steam_appid) || done.contains(&p.exe) {
            continue;
        }
        let Some(loc) = locate_running(p, &manifests, libs) else {
            continue;
        };
        if is_known(&loc.exe, loc.appid) || out.iter().any(|g| g.name == loc.name) {
            continue;
        }
        done.push(p.exe.clone());
        if cache.get(&loc.exe) != Some(&loc) {
            cache.insert(loc.exe.clone(), loc.clone());
            cache_changed = true;
        }
        let rd = read_game(&loc, steam_roots);
        log_reading(&loc, &rd);
        out.push(to_game_result(&loc, rd, true));
    }
    for h in hints {
        let h = h.to_lowercase();
        if done.contains(&h) || is_known(&h, None) {
            continue;
        }
        done.push(h.clone());
        let Some(loc) = locate_hint(&h, &cache, &manifests, libs) else {
            continue;
        };
        if is_known(&loc.exe, loc.appid) || out.iter().any(|g| g.name == loc.name) {
            continue;
        }
        let rd = read_game(&loc, steam_roots);
        log_reading(&loc, &rd);
        out.push(to_game_result(&loc, rd, false));
    }
    if cache_changed {
        // Keep the list short: the 40 most recent games.
        while cache.len() > 40 {
            if let Some(k) = cache.keys().next().cloned() {
                cache.remove(&k);
            }
        }
        save_cache(&cache);
    }
    out
}

pub(super) fn log_reading(loc: &Located, rd: &Reading) {
    crate::logger::info_changed(
        &format!("auto:{}", loc.exe),
        format!(
            "{} (no profile, {}{}): {} file(s), {} settings, {} recognised{}",
            loc.name,
            if rd.engine.is_empty() {
                "engine unknown"
            } else {
                &rd.engine
            },
            if loc.launcher.is_empty() {
                String::new()
            } else {
                format!(", {}", loc.launcher)
            },
            rd.files.len(),
            rd.settings.len(),
            rd.hits.len(),
            rd.gap
                .as_ref()
                .map(|g| format!(" · {g}"))
                .unwrap_or_default()
        ),
    );
}
