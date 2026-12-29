// SPDX-License-Identifier: GPL-3.0-or-later
//! Finding the installed and running games, and reading each one.

use super::*;

pub fn process_matches(proc_name: &str, wanted: &str) -> bool {
    let p = proc_name.to_lowercase();
    let w = wanted.to_lowercase();
    if p == w {
        return true;
    }
    // Linux truncates process names to 15 characters.
    p.len() >= 15 && w.starts_with(&p)
}

/// Reads games without a profile that are only known by program name.
pub fn read_unknown(hints: &[String]) -> Vec<GameResult> {
    let profs = profiles();
    let known_exes: Vec<String> = profs.iter().flat_map(|p| p.processes.clone()).collect();
    let known_ids: Vec<u32> = profs.iter().filter_map(|p| p.steam_appid).collect();
    crate::autoread::scan(
        &[],
        hints,
        &known_exes,
        &known_ids,
        &steam_roots(),
        &steam_libraries(),
    )
}

/// Every setting name a profile uses, so the "read vs used" count is honest.
pub(super) fn profile_patterns(p: &Profile) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for r in &p.findings {
        v.extend(r.keys.iter().cloned());
        v.extend(r.value_keys.iter().cloned());
        v.extend(r.requires.iter().cloned());
    }
    if let Some(r) = &p.preset {
        v.push(r.key.clone());
    }
    for t in &p.tunables {
        v.push(t.key.clone());
        v.extend(t.requires.iter().cloned());
    }
    if let Some(d) = &p.display {
        v.extend(d.resolution.iter().cloned());
        v.extend(d.refresh.iter().cloned());
        v.extend(d.width.iter().cloned());
        v.extend(d.height.iter().cloned());
    }
    v
}

/// Reads every game with a profile, then games without one: those running
/// now (`running`) and those only known by program name (`hints`, e.g.
/// the game from the last test).
pub fn scan(
    procs: &[(String, f32)],
    running: &[crate::hardware::GameProc],
    hints: &[String],
    sys: &mut Option<sysinfo::System>,
) -> Vec<GameResult> {
    crate::logger::activity("game scan");
    let roots = steam_roots();
    let libs = steam_libraries();
    crate::logger::info_changed(
        "steamlibs",
        format!("Steam libraries found: {}", libs.len()),
    );
    let mut out = Vec::new();
    // Minecraft has its own reader (every launcher and modpack).
    out.extend(crate::minecraft::scan(sys));
    for p in profiles().into_iter().filter(|p| p.id != "minecraft") {
        let mut installed = false;
        let mut hint = String::new();
        let mut install_lib: Option<PathBuf> = None;
        if let Some(id) = p.steam_appid
            && let Some(lib) = steam_installed(id, &libs)
        {
            installed = true;
            hint = format!("Steam library {}", shown(&lib));
            install_lib = Some(lib);
        }
        // Check the library the game is installed in first.
        let mut ordered_libs: Vec<PathBuf> = install_lib.iter().cloned().collect();
        for l in &libs {
            if !ordered_libs.contains(l) {
                ordered_libs.push(l.clone());
            }
        }
        let running = procs
            .iter()
            .any(|(n, _)| p.processes.iter().any(|w| process_matches(n, w)));
        let platform_note = if !p.linux_supported {
            Some(format!(
                "{} doesn't run on Linux yet, so Preflight can't use this profile yet.",
                p.name
            ))
        } else {
            None
        };

        let mut files = Vec::new();
        let mut settings = BTreeMap::new();
        for sf in &p.settings_files {
            let mut candidates: Vec<PathBuf> = Vec::new();
            {
                if let Some(l) = &sf.linux {
                    candidates.extend(expand(l, &roots, &ordered_libs));
                }
                if let (Some(rel), Some(id)) = (&sf.proton, p.steam_appid) {
                    for lib in &ordered_libs {
                        candidates.push(
                            lib.join(format!(
                                "steamapps/compatdata/{id}/pfx/drive_c/users/steamuser"
                            ))
                            .join(rel),
                        );
                    }
                }
            }
            let mut searched: Vec<String> = Vec::new();
            for c in candidates.iter().map(|c| shown(c)) {
                if !searched.contains(&c) {
                    searched.push(c);
                }
            }
            let mut note = None;
            let mut found = candidates.iter().find(|c| c.is_file()).cloned();
            // Fallback: look for the file by name anywhere in the game's
            // Proton user folder (some games save somewhere unexpected).
            if found.is_none()
                && let (Some(rel), Some(id)) = (&sf.proton, p.steam_appid)
            {
                let fname = std::path::Path::new(rel)
                    .file_name()
                    .map(|f| f.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                for lib in &ordered_libs {
                    let base = lib.join(format!(
                        "steamapps/compatdata/{id}/pfx/drive_c/users/steamuser"
                    ));
                    if let Some(hit) = find_file(&base, &fname, 9, &mut 0) {
                        note = Some(format!("Found in an unexpected place: {}", shown(&hit)));
                        found = Some(hit);
                        break;
                    }
                }
            }
            match found {
                Some(path) => {
                    let mut fr = FileResult {
                        shown_path: shown(&path),
                        found: true,
                        format: sf.format.clone(),
                        read_ok: false,
                        settings_count: 0,
                        error: None,
                        searched: searched.clone(),
                        note: note.clone(),
                        modified: std::fs::metadata(&path)
                            .and_then(|m| m.modified())
                            .ok()
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                            .map(|d| d.as_secs() as i64),
                        real_path: Some(path.clone()),
                        inline_text: None,
                    };
                    match std::fs::read(&path) {
                        Ok(bytes) => {
                            let text = String::from_utf8_lossy(&bytes);
                            match parse(&sf.format, &text) {
                                Ok(m) => {
                                    fr.read_ok = true;
                                    fr.settings_count = m.len();
                                    settings.extend(m);
                                }
                                Err(e) => fr.error = Some(e),
                            }
                        }
                        Err(e) => fr.error = Some(format!("could not open: {e}")),
                    }
                    crate::logger::info_changed(
                        &format!("file:{}:{}", p.id, fr.shown_path),
                        format!(
                            "{}: settings file {} ({} settings{})",
                            p.name,
                            fr.shown_path,
                            fr.settings_count,
                            fr.error
                                .as_ref()
                                .map(|e| format!(", {e}"))
                                .unwrap_or_default()
                        ),
                    );
                    files.push(fr);
                }
                None => {
                    let first = candidates
                        .first()
                        .map(|c| shown(c))
                        .unwrap_or_else(|| "(no location for this system)".into());
                    files.push(FileResult {
                        shown_path: first,
                        found: false,
                        format: sf.format.clone(),
                        read_ok: false,
                        settings_count: 0,
                        error: None,
                        searched: searched.clone(),
                        note: sf.legacy.then(|| "An older place the game no longer uses, so not finding it is normal.".to_string()),
                        modified: None,
                        real_path: None,
                        inline_text: None,
                    });
                }
            }
        }
        let (findings, unmatched) = if settings.is_empty() {
            (Vec::new(), Vec::new())
        } else {
            evaluate(&p.findings, &settings)
        };
        let unreadable = if settings.is_empty() {
            Vec::new()
        } else {
            unreadable_of(&p, &settings, &unmatched)
        };
        // Setting names only help when something couldn't be read.
        let key_names: Vec<String> = if unreadable.is_empty() {
            Vec::new()
        } else {
            settings.keys().take(400).cloned().collect()
        };
        let mut current = current_settings(&p.findings, &settings, &findings);
        // Effects that cost stream bitrate (film grain, motion blur...), found
        // by the automatic reader when the profile doesn't list them.
        let covered: Vec<String> = current
            .iter()
            .map(|c| c.setting.clone())
            .chain(p.tunables.iter().map(|t| t.setting.clone()))
            .collect();
        let extra = crate::autoread::bitrate_effects(&settings, &p.name, &covered);
        let extra_used = extra.len();
        current.extend(extra);
        let preset = preset_state(&p, &settings);
        let tunables = tunable_states(&p, &settings);
        let fps_cap = if p.fps_limit {
            fps_cap_of(&p.findings, &settings)
        } else {
            None
        };
        let proton = files.iter().any(|f| {
            f.found
                && f.real_path
                    .as_ref()
                    .map(|r| r.to_string_lossy().contains("compatdata"))
                    .unwrap_or(false)
        });
        let (display_res, display_hz) = display_of(&p, &settings);
        let pats = profile_patterns(&p);
        let settings_used = settings
            .keys()
            .filter(|k| pats.iter().any(|pt| key_matches(k, pt)))
            .count()
            + extra_used;
        if installed || running || files.iter().any(|f| f.found) {
            crate::logger::info_changed(
                &format!("game:{}", p.id),
                format!(
                    "{}: installed={} running={} findings={} unmatched rules={:?} unreadable={:?}",
                    p.name,
                    installed,
                    running,
                    findings.len(),
                    unmatched,
                    unreadable
                ),
            );
        }
        out.push(GameResult {
            id: p.id.clone(),
            name: p.name.clone(),
            load: p.load.clone(),
            profile_version: p.profile_version,
            verified: p.verified.clone(),
            installed,
            install_hint: hint,
            running,
            platform_note,
            files,
            findings,
            unmatched_rules: unmatched,
            key_names,
            current,
            preset,
            tunables,
            fps_cap,
            unreadable,
            has_fps_limit: p.fps_limit,
            api: p.api.clone(),
            proton,
            display_res,
            display_hz,
            auto: None,
            processes: p.processes.iter().map(|x| x.to_lowercase()).collect(),
            settings_read: settings.len(),
            settings_used,
            read_gap: None,
            launcher: if p.steam_appid.is_some() && installed {
                "Steam".into()
            } else {
                String::new()
            },
            motion: p.motion.clone(),
        });
    }
    // Games without a profile.
    let profs = profiles();
    let known_exes: Vec<String> = profs.iter().flat_map(|p| p.processes.clone()).collect();
    let known_ids: Vec<u32> = profs.iter().filter_map(|p| p.steam_appid).collect();
    out.extend(crate::autoread::scan(
        running,
        hints,
        &known_exes,
        &known_ids,
        &roots,
        &libs,
    ));
    out
}
