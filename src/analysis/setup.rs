// SPDX-License-Identifier: GPL-3.0-or-later
//! "Your setup": every setting Preflight read, with what it thinks of each.

use super::*;

pub(super) fn tag_for(issue: Option<&Issue>, ok: bool, st: &Settings) -> Tag {
    match issue {
        Some(i) if st.kept_issues.contains(&i.id) => Tag::Kept,
        Some(i) => {
            if is_optional(i) {
                Tag::Optional
            } else {
                Tag::Change
            }
        }
        None => {
            if ok {
                Tag::Keep
            } else {
                Tag::Change
            }
        }
    }
}

/// Short setting-style name for an issue that has no row of its own.
pub(super) fn row_name(id: &str) -> &'static str {
    match id {
        "recording_mismatch" => "Test recording",
        "enc_load" => "Encoder load",
        "encoder_lag" => "Encoder keeping up",
        "replay_buffer" => "Replay buffer",
        "obs_old" => "OBS version",
        "heat" => "Temperatures",
        "hogs" => "Background programs",
        "net_unsteady" => "Internet steadiness",
        "disk_space" => "Recording space",
        "slow_disk" => "Recording drive",
        "cpu_high" => "CPU load",
        "net_unreachable" => "Internet test",
        "encode_budget" => "Encodes",
        "cpu_encodes" => "CPU encodes",
        "multistream" => "Several platforms",
        "enc_quality" => "NVENC quality options",
        "rec_native" => "Recording size",
        "resolution_bitrate" => "Output size",
        "audio_bitrate" => "Audio bitrate",
        "sample_rate" => "Sample rate",
        "bitrate_effects" => "In-game effects",
        _ => "Other",
    }
}

/// The game the advice is about: the tested game (by name, or by program
/// name for a game without a profile), else the one running. After a test
/// where no game was recognised, settings files aren't used to guess one:
/// the advice would be for the wrong game.
pub(super) fn target_game<'a>(c: &Ctx<'a>, any_detected: bool) -> Option<&'a GameResult> {
    let detected: Vec<&GameResult> = c.games.iter().filter(|g| g.relevant()).collect();
    if let Some(t) = c.test {
        if let Some(n) = &t.game_running
            && let Some(g) = detected.iter().find(|g| &g.name == n)
        {
            return Some(g);
        }
        if let Some(guess) = &t.game_guess
            && let Some(g) = detected.iter().find(|g| {
                g.processes
                    .iter()
                    .any(|p| p == guess || crate::games::process_matches(guess, p))
            })
        {
            return Some(g);
        }
        if t.game_running.is_none() && !detected.iter().any(|g| g.running) {
            return None;
        }
    }
    detected
        .iter()
        .find(|g| g.running)
        .copied()
        .or_else(|| {
            detected
                .iter()
                .find(|g| !g.findings.is_empty() && g.auto.is_none())
                .copied()
        })
        .or_else(|| {
            if any_detected {
                detected.iter().find(|g| g.auto.is_none()).copied()
            } else {
                None
            }
        })
}

pub(super) fn setup_view(c: &Ctx, a: &Analysis, issues: &[Issue]) -> SetupView {
    let mut v = SetupView::default();
    let st = c.st;
    let find = |id: &str| issues.iter().find(|i| i.id == id);
    let first = |ids: &[&str]| ids.iter().find_map(|id| find(id));
    let plat = st.platform.name();
    // ---- OBS
    if let Some(o) = c.obs {
        for r in &a.recommended {
            let (issue, why_ok, why_change): (Option<&Issue>, String, String) = match r
                .setting
                .as_str()
            {
                "Encoder" => (
                    first(&["encoder"]),
                    if o.encoder_kind.contains("CPU") {
                        "No hardware encoder found, so the CPU is the only choice".into()
                    } else {
                        "Uses your graphics card, so the game keeps your CPU".into()
                    },
                    "Encoding on the CPU competes with your game".into(),
                ),
                "Bitrate" => {
                    let head = c.net.filter(|n| n.ok).map(|n| {
                        let need = (o.bitrate_kbps.unwrap_or(6000) as f32 + 160.0) / 1000.0;
                        format!("; your upload has about {:.0}x headroom", n.low_mbps / need)
                    });
                    (
                        first(&["bitrate_network", "bitrate_past", "bitrate_platform"]),
                        format!("Fits {plat}{}", head.unwrap_or_default()),
                        "Too high for your connection or platform".into(),
                    )
                }
                "Rate control" => (
                    first(&["rate_control"]),
                    format!("CBR is what {plat} expects"),
                    "Bitrate spikes can cause dropped frames".into(),
                ),
                "Keyframe interval" => (
                    first(&["keyframes"]),
                    "Every 2 s is the standard".into(),
                    format!("{plat} wants a keyframe every 2 s"),
                ),
                "Preset" => (
                    first(&["preset"]),
                    "Good quality without slowing the encoder".into(),
                    "Too fast to look good, or too slow to keep up".into(),
                ),
                "Output (resolution · FPS)" => (
                    first(&["bitrate_network", "resolution_bitrate"]),
                    "Sharp for your bitrate and your game's motion".into(),
                    if find("resolution_bitrate").is_some() {
                        "A smaller picture stays sharp at your bitrate".into()
                    } else {
                        "A smaller picture keeps the stream smooth on your connection".into()
                    },
                ),
                "Downscale filter" => (
                    first(&["downscale"]),
                    "Keeps text and edges sharp".into(),
                    "Bilinear makes text and HUD blurry".into(),
                ),
                "Audio" => (
                    first(&["audio_bitrate", "sample_rate"]),
                    "Clear voice and game sound".into(),
                    "Muffled audio or extra resampling".into(),
                ),
                "Recording encoder" => {
                    let chips = crate::hardware::nvenc_chips(
                        &c.hw
                            .and_then(|h| h.main_gpu())
                            .map(|g| g.name.clone())
                            .unwrap_or_default(),
                    );
                    let ok = if o.rec_encoder_raw.is_empty() {
                        "Shares the stream encoder: no extra load".to_string()
                    } else if let Some(n) = chips.filter(|n| *n >= 2) {
                        format!(
                            "Your card has {n} encoder chips, so recording separately doesn't slow the stream"
                        )
                    } else {
                        "Light enough for your card".to_string()
                    };
                    (
                        first(&["rec_encoder", "enc_load"]),
                        ok,
                        "Adds work to the encoder".into(),
                    )
                }
                "Recording format" => (
                    first(&["rec_format"]),
                    "Survives crashes".into(),
                    "Plain MP4/MOV is lost if OBS crashes".into(),
                ),
                "Auto-record when streaming" => (
                    None,
                    if o.auto_record == Some(true) {
                        "Every stream is recorded too; Preflight watches both".into()
                    } else {
                        "Start recording yourself when you want a copy".into()
                    },
                    String::new(),
                ),
                "Enhanced Broadcasting" => (
                    first(&["multitrack"]),
                    "Your encoder has room for it".into(),
                    "Several stream versions keep your encoder busy".into(),
                ),
                _ => (None, String::new(), String::new()),
            };
            // A setting that isn't ideal but isn't causing a problem here is optional, never "Change".
            let tag = if r.ok && issue.is_none() {
                Tag::Keep
            } else if issue.is_none() {
                Tag::Optional
            } else {
                tag_for(issue, r.ok, st)
            };
            let why_change = if issue.is_none() && r.setting == "Downscale filter" {
                "Only matters when OBS shrinks your picture; Bicubic is safer if you do".to_string()
            } else {
                why_change
            };
            v.obs.push(SetupRow {
                setting: r.setting.clone(),
                now: r.yours.clone(),
                suggested: if tag == Tag::Keep || tag == Tag::Kept {
                    "Keep".into()
                } else {
                    r.suggested.clone()
                },
                why: if tag == Tag::Keep { why_ok } else { why_change },
                tag,
                menu: r.menu.clone(),
                issue_id: issue.map(|i| i.id.clone()),
            });
        }
        // Audio and capture
        let ga = find("no_game_audio");
        let doubled = o.doubled_desktop_audio() >= 2;
        if !o.connected && o.desktop_audio().is_empty() {
            // Saved OBS files don't always list global audio, so "None" could be wrong.
            v.obs.push(SetupRow {
                setting: "Game audio".into(),
                now: "Unknown".into(),
                suggested: "Connect OBS to check".into(),
                why: "OBS isn't connected, so its audio sources can't be checked".into(),
                tag: Tag::Unknown,
                menu: "OBS › Settings › Audio › Desktop Audio".into(),
                issue_id: None,
            });
        } else {
            v.obs.push(SetupRow {
                setting: "Game audio".into(),
                now: if o.desktop_audio().is_empty() {
                    "None".into()
                } else if doubled {
                    "Captured twice".into()
                } else {
                    "Captured".into()
                },
                suggested: if ga.is_some() {
                    "Add Desktop Audio".into()
                } else {
                    "Keep".into()
                },
                why: if ga.is_some() {
                    "Viewers won't hear the game".into()
                } else {
                    "Viewers hear the game".into()
                },
                tag: if ga.is_some() {
                    tag_for(ga, false, st)
                } else {
                    Tag::Keep
                },
                menu: "OBS › Settings › Audio › Desktop Audio".into(),
                issue_id: ga.map(|i| i.id.clone()),
            });
        }
        if let Some(t) = c.test
            && let Some(m) = t.mic_db
        {
            let mi = first(&["audio_balance", "mic_quiet"]);
            let now = match t.desktop_db {
                Some(d) => format!("{:.0} dB under the game", (d - m).max(0.0)),
                None => format!("Peaks at {m:.0} dB"),
            };
            // Without game sound in the test, the two can't be compared.
            let compared = t.desktop_db.is_some();
            v.obs.push(SetupRow {
                setting: "Mic level".into(),
                now: if mi.is_some() {
                    now
                } else if compared {
                    "Above the game".into()
                } else {
                    "Couldn't compare".into()
                },
                suggested: if mi.is_some() {
                    "Raise the mic".into()
                } else if compared {
                    "Keep".into()
                } else {
                    "Test with game sound".into()
                },
                why: if mi.is_some() {
                    "Viewers may not hear you over the game".into()
                } else if compared {
                    "Viewers hear you clearly".into()
                } else {
                    format!("No game sound was heard during the test; your mic peaked at {m:.0} dB")
                },
                tag: if mi.is_some() {
                    tag_for(mi, false, st)
                } else {
                    Tag::Keep
                },
                menu: "OBS › Audio Mixer › your mic".into(),
                issue_id: mi.map(|i| i.id.clone()),
            });
        }
        let cap = find("display_capture");
        if o.uses_display_capture() || o.uses_game_capture() || o.uses_portal_capture() {
            let now = if o.uses_game_capture() {
                if o.sources.iter().any(|s| s.kind.contains("vkcapture")) {
                    "Game capture (vkcapture)".to_string()
                } else {
                    "Game capture".to_string()
                }
            } else if o.uses_display_capture() {
                "Whole screen".to_string()
            } else {
                "PipeWire (screen or window)".to_string()
            };
            let portal_only = cap.is_none() && !o.uses_game_capture() && o.uses_portal_capture();
            let has_vk = o.plugins.iter().any(|p| p.contains("vkcapture"));
            v.obs.push(SetupRow {
                setting: "Game capture".into(),
                now,
                suggested: if cap.is_some() { "Capture just the game window".into() } else if portal_only && has_vk { "Keep, or try Game Capture".into() } else { "Keep".into() },
                why: if cap.is_some() {
                    "A whole-screen capture can show Discord and notifications".into()
                } else if portal_only && has_vk {
                    "Fine if you picked the game's window. You also have the vkcapture plugin: its Game Capture source shows only the game and is usually lighter".into()
                } else if portal_only {
                    "Fine if you picked the game's window, not a screen".into()
                } else {
                    "Only the game is shown".into()
                },
                tag: if cap.is_some() { tag_for(cap, false, st) } else { Tag::Keep },
                menu: "OBS › Sources › your capture › Properties".into(),
                issue_id: cap.map(|i| i.id.clone()),
            });
        }
    }

    // ---- Game
    let target = target_game(c, false);
    let gpu_issue = first(&["gpu_maxed", "gpu_maybe", "gpu_near"]);
    let need_room = gpu_issue.map(|i| !is_optional(i)).unwrap_or(false);
    if let Some(g) = target {
        v.game_name = Some(g.name.clone());
        // Did Preflight connect to the settings file? Say it first.
        let read: Vec<&crate::games::FileResult> = g.files.iter().filter(|f| f.read_ok).collect();
        v.game_file = Some(match read.first() {
            Some(f) => {
                let short = |f: &crate::games::FileResult| {
                    if f.inline_text.is_some() || f.format == "unity prefs" {
                        "Unity's saved settings".to_string()
                    } else {
                        f.shown_path
                            .rsplit(['/', '\\'])
                            .next()
                            .unwrap_or(&f.shown_path)
                            .to_string()
                    }
                };
                let newest = read.iter().filter_map(|f| f.modified).max();
                let saved = newest
                    .or(f.modified)
                    .map(|t| format!(" · saved by the game {}", crate::util::fmt_local(t)))
                    .unwrap_or_default();
                let names: Vec<String> = read.iter().map(|f| short(f)).collect();
                let total: usize = read.iter().map(|f| f.settings_count).sum();
                if names.len() == 1 {
                    format!(
                        "Read {} from {}{saved}",
                        crate::util::count(total, "setting"),
                        names[0]
                    )
                } else {
                    format!(
                        "Read {total} settings from {} files ({}){saved}",
                        names.len(),
                        names.join(", ")
                    )
                }
            }
            None => match g.files.iter().find(|f| f.found) {
                Some(f) => format!(
                    "Found {} but couldn't read it: {}",
                    f.shown_path.rsplit(['/', '\\']).next().unwrap_or(""),
                    f.error.clone().unwrap_or_else(|| "unknown error".into())
                ),
                None => format!(
                    "No settings file yet (looked in {} place{}). Launch the game once and change a setting.",
                    g.files.iter().map(|f| f.searched.len()).sum::<usize>(),
                    if g.files.iter().map(|f| f.searched.len()).sum::<usize>() == 1 {
                        ""
                    } else {
                        "s"
                    }
                ),
            },
        });
        // How much of what was read the advice actually uses.
        if g.settings_read > 0 {
            let other = g.settings_read.saturating_sub(g.settings_used);
            let uses = if other == 0 {
                format!("The advice uses all {} settings read.", g.settings_read)
            } else {
                format!(
                    "The advice uses {} of the {} settings read; Preflight couldn't check the other {other} (most are controls, audio and other non-graphics settings).",
                    g.settings_used, g.settings_read
                )
            };
            v.game_coverage = Some(if g.auto.is_some() {
                format!(
                    "Read automatically ({}), not hand-checked. {uses}",
                    g.auto.clone().unwrap_or_default()
                )
            } else {
                uses
            });
        }
        if let Some(gap) = &g.read_gap {
            v.game_coverage = Some(gap.clone());
        }
        v.report_helps = g.auto.is_some()
            || !g.unreadable.is_empty()
            || g.verified.starts_with("Unverified")
            || g.verified.starts_with("Not yet")
            || g.files.iter().any(|f| f.found && !f.read_ok);
        let kept = gpu_issue
            .map(|i| st.kept_issues.contains(&i.id))
            .unwrap_or(false);
        let mut shown: std::collections::HashSet<String> = std::collections::HashSet::new();
        // The fixes first: exactly what the Fix step suggests, from the same list.
        if let Some(i) = gpu_issue {
            let mut opts: Vec<&Opt> = i.options.iter().collect();
            opts.sort_by_key(|o| !o.suggested);
            for o in opts {
                for ch in &o.changes {
                    if !shown.insert(ch.setting.to_lowercase()) {
                        continue;
                    }
                    let tag = if kept {
                        Tag::Kept
                    } else if o.suggested && need_room {
                        Tag::Change
                    } else {
                        Tag::Optional
                    };
                    v.game.push(SetupRow {
                        setting: ch.setting.clone(),
                        now: ch.now.clone().unwrap_or_else(|| "Couldn't read".into()),
                        suggested: ch.to.clone(),
                        why: if o.suggested {
                            o.gain.clone()
                        } else {
                            "Only if the GPU is still maxed after the change above".into()
                        },
                        tag,
                        menu: ch.menu.clone(),
                        issue_id: Some(i.id.clone()),
                    });
                }
            }
        }
        // Then everything else Preflight read, as it is.
        let mut cur = g.current.clone();
        cur.sort_by_key(|s| match s.effect.as_str() {
            "uncapped_fps" => 1,
            "upscaler_off" => 2,
            "info" => 3,
            "heavy" => 4,
            "rt_on" => 5,
            _ => 6,
        });
        for s in &cur {
            if !shown.insert(s.setting.to_lowercase()) {
                continue;
            }
            let why = match (s.effect.as_str(), s.flagged) {
                ("uncapped_fps", false) => "Leaves GPU room for OBS".to_string(),
                ("uncapped_fps", true) => "Your GPU has room, so this is fine for now".to_string(),
                ("upscaler_off", false) => "Saves GPU at almost the same sharpness".to_string(),
                ("rt_on", true) | ("heavy", true) => "Your GPU handles it".to_string(),
                ("rt_on", false) | ("heavy", false) => "Off, so it costs nothing".to_string(),
                ("info", _) => {
                    let n = s.setting.to_lowercase();
                    let off = s.value.eq_ignore_ascii_case("off");
                    if n.contains("reflex") || n.contains("anti-lag") || n.contains("latency") {
                        if off {
                            "Off. Turning it on lowers input lag; it doesn't affect the stream"
                                .into()
                        } else {
                            "Lowers input lag; it doesn't affect the stream".into()
                        }
                    } else if n.contains("cmaa")
                        || n.contains("fxaa")
                        || n.contains("anti-aliasing")
                    {
                        "Light anti-aliasing that costs almost nothing".into()
                    } else if n.contains("frame gen") {
                        "Raises the FPS you see; doesn't free the GPU for OBS".into()
                    } else if off {
                        "Off: full sharpness. Turn it on only if you need more FPS".into()
                    } else {
                        "Raises the FPS you see and frees some GPU".into()
                    }
                }
                ("vsync_on", true) => "Caps FPS at your refresh rate".to_string(),
                ("bitrate", true) => {
                    // Fine noise and smear eat stream bitrate.
                    v.game.push(SetupRow { setting: s.setting.clone(), now: s.value.clone(), suggested: s.change_to.clone().unwrap_or_else(|| "Off".into()), why: "Adds fine noise or smear that costs stream bitrate. Off gives viewers a cleaner picture".into(), tag: Tag::Optional, menu: s.menu.clone(), issue_id: Some("bitrate_effects".into()) });
                    continue;
                }
                ("bitrate", false) => "Off, so viewers get a cleaner picture".to_string(),
                _ => "Fine as it is".to_string(),
            };
            v.game.push(SetupRow {
                setting: s.setting.clone(),
                now: s.value.clone(),
                suggested: "Keep".into(),
                why,
                tag: Tag::Keep,
                menu: s.menu.clone(),
                issue_id: None,
            });
        }
        if let Some(p) = &g.preset
            && shown.insert(p.setting.to_lowercase())
        {
            let why = if p.custom {
                "You've set individual settings; the heavy ones are listed here".to_string()
            } else {
                "Fine as it is".to_string()
            };
            v.game.push(SetupRow {
                setting: p.setting.clone(),
                now: p.value.clone(),
                suggested: "Keep".into(),
                why,
                tag: Tag::Keep,
                menu: p.menu.clone(),
                issue_id: None,
            });
        }
        for t in &g.tunables {
            if shown.insert(t.setting.to_lowercase()) {
                let why = match (t.change_to.is_some(), gpu_issue.is_some()) {
                    (true, true) => format!(
                        "Heavy. Lower it to {} too if the GPU is still maxed",
                        t.change_to.clone().unwrap_or_default()
                    ),
                    (true, false) => "Heavy, but your GPU has room right now".to_string(),
                    _ => "Fine as it is".to_string(),
                };
                v.game.push(SetupRow {
                    setting: t.setting.clone(),
                    now: t.now.clone(),
                    suggested: "Keep".into(),
                    why,
                    tag: Tag::Keep,
                    menu: t.menu.clone(),
                    issue_id: None,
                });
            }
        }
        // The game's own display mode next to the monitor's (inform only).
        if g.display_res.is_some() || g.display_hz.is_some() {
            let now = match (&g.display_res, g.display_hz) {
                (Some(r), Some(h)) => format!("{r} · {h:.0} Hz"),
                (Some(r), None) => r.clone(),
                (None, Some(h)) => format!("{h:.0} Hz"),
                _ => String::new(),
            };
            let mon = st.monitor_hz;
            let why = match g.display_hz {
                Some(h) if (h - mon as f32).abs() > 2.0 => format!(
                    "Your monitor runs at {mon} Hz; the game is set to {h:.0} Hz. Fine if that's on purpose"
                ),
                _ => "Matches your monitor".to_string(),
            };
            v.game.push(SetupRow {
                setting: "Game display mode".into(),
                now,
                suggested: "Keep".into(),
                why,
                tag: Tag::Keep,
                menu: format!("{} › Settings › Display", g.name),
                issue_id: None,
            });
        }
        // Settings a game update may have renamed: say so, never hide it.
        for u in &g.unreadable {
            if shown.insert(u.to_lowercase()) {
                v.game.push(SetupRow {
                    setting: u.clone(),
                    now: "Couldn't read".into(),
                    suggested: "Check it in the game".into(),
                    why: "A game update may have renamed it. Preflight's profile needs an update"
                        .into(),
                    tag: Tag::Optional,
                    menu: format!("{} › Settings", g.name),
                    issue_id: None,
                });
            }
        }
        if g.verified.starts_with("Unverified") && !v.game.is_empty() {
            v.game_note = Some(format!(
                "Preflight's {} profile is new and not checked on a real PC yet.",
                g.name
            ));
        }
        if v.game.is_empty() {
            v.game_note = Some(if g.files.iter().any(|f| f.read_ok) {
                "Preflight read this game's settings but none of the ones it checks were found."
                    .into()
            } else {
                "Not launched on this PC yet, so there are no settings to read.".into()
            });
        }
    } else if let Some(i) = gpu_issue {
        let guess = c.test.and_then(|t| t.game_guess.clone());
        v.game_name = Some(
            guess
                .map(|g| format!("Your game ({g})"))
                .unwrap_or_else(|| "Your game".into()),
        );
        v.game_note = Some(
            "Preflight doesn't know this game's settings yet, so it can't show what's set now."
                .into(),
        );
        for o in &i.options {
            v.game.push(SetupRow {
                setting: o.name.clone(),
                now: "Not readable".into(),
                suggested: if o.suggested {
                    "Do this first".into()
                } else {
                    "If still maxed".into()
                },
                why: o.gain.clone(),
                tag: if st.kept_issues.contains(&i.id) {
                    Tag::Kept
                } else if o.suggested && !is_optional(i) {
                    Tag::Change
                } else {
                    Tag::Optional
                },
                menu: o.menu.clone(),
                issue_id: Some(i.id.clone()),
            });
        }
    }

    // ---- Every other issue gets a row too, so no fix is hidden.
    let covered: std::collections::HashSet<String> = v
        .obs
        .iter()
        .chain(v.game.iter())
        .filter_map(|r| r.issue_id.clone())
        .collect();
    for i in issues.iter().filter(|i| !covered.contains(&i.id)) {
        let sug = i.options.iter().find(|o| o.suggested).or(i.options.first());
        let row = SetupRow {
            setting: row_name(&i.id).into(),
            now: i.title.trim_end_matches('.').to_string(),
            suggested: sug
                .map(|o| o.name.clone())
                .unwrap_or_else(|| "See the fix".into()),
            why: impact_of(&i.id).into(),
            tag: tag_for(Some(i), false, st),
            menu: sug.map(|o| o.menu.clone()).unwrap_or_default(),
            issue_id: Some(i.id.clone()),
        };
        match place_of(&i.id) {
            Place::Pc => v.pc.push(row),
            Place::Game => v.game.push(row),
            Place::Obs => v.obs.push(row),
        }
    }

    // ---- Summary
    let changes: Vec<&SetupRow> = v
        .game
        .iter()
        .chain(v.obs.iter())
        .chain(v.pc.iter())
        .filter(|r| r.tag == Tag::Change)
        .collect();
    // Counts come from the fix list itself, so every screen says the same number.
    let open_issues: Vec<&Issue> = issues
        .iter()
        .filter(|i| !st.kept_issues.contains(&i.id))
        .collect();
    let optional = open_issues.iter().filter(|i| is_optional(i)).count();
    let important = open_issues.len() - optional;
    v.summary = if important == 0 {
        if optional > 0 {
            format!(
                "Everything important is set well. {} below.",
                crate::util::count(optional, "optional improvement")
            )
        } else {
            "Everything is set well for a smooth stream and recording.".into()
        }
    } else {
        let names: Vec<String> = changes
            .iter()
            .take(3)
            .map(|r| {
                let s = r.suggested.to_lowercase();
                if r.suggested.starts_with("Cap at") {
                    format!(
                        "cap {} at {}",
                        v.game_name.clone().unwrap_or_default(),
                        &r.suggested[7..]
                    )
                } else {
                    format!("{} to {}", r.setting.to_lowercase(), s)
                }
            })
            .collect();
        let more = important.saturating_sub(names.len());
        format!(
            "To stream and record without stutter, change {}: {}{}.{}",
            crate::util::count(important, "thing"),
            names.join("; "),
            if more > 0 {
                format!("; and {more} more below")
            } else {
                String::new()
            },
            if optional > 0 {
                format!(" {optional} optional.")
            } else {
                " Everything else is fine.".into()
            }
        )
    };
    v
}

// ---------------------------------------------------------------------------
