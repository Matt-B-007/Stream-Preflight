// SPDX-License-Identifier: GPL-3.0-or-later
//! How the game ran during the test, and its settings.

use super::*;

pub(super) fn game_load(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let target = target_game(c, true);
    let unknown_game =
        target.is_none() && c.test.map(|t| t.game_running.is_none()).unwrap_or(false);

    let gpu_avg = c.test.and_then(|t| t.gpu_avg);
    let render_drop = c
        .test
        .map(|t| t.render_total > 0 && t.render_skipped as f32 / t.render_total as f32 > 0.01)
        .unwrap_or(false);
    // How long the GPU was maxed out matters more than the average: a game
    // can sit at 98% for the busy half of the test and still average 84%.
    let maxed_frac = c
        .test
        .map(|t| {
            let v: Vec<f32> = t.samples.iter().filter_map(|s| s.gpu).collect();
            if v.is_empty() {
                0.0
            } else {
                v.iter().filter(|g| **g >= 95.0).count() as f32 / v.len() as f32
            }
        })
        .unwrap_or(0.0);
    let maxed_secs = c.test.map(|t| t.seconds * maxed_frac).unwrap_or(0.0);
    let gpu_maxed =
        gpu_avg.map(|g| g >= 92.0).unwrap_or(false) || maxed_frac >= 0.25 || render_drop;
    let maxed_text = if maxed_frac >= 0.25 && gpu_avg.map(|g| g < 92.0).unwrap_or(true) {
        format!(
            "Your GPU was maxed out (95%+) for {:.0}% of the test, about {:.0} seconds.",
            maxed_frac * 100.0,
            maxed_secs
        )
    } else {
        format!(
            "Your GPU was maxed out, at {:.0}% on average.",
            gpu_avg.unwrap_or(99.0)
        )
    };
    let skipped_frac = c
        .test
        .map(|t| {
            if t.output_total > 0 {
                t.output_skipped as f32 / t.output_total as f32
            } else {
                0.0
            }
        })
        .unwrap_or(0.0);
    let render_frac = c
        .test
        .map(|t| {
            if t.render_total > 0 {
                t.render_skipped as f32 / t.render_total as f32
            } else {
                0.0
            }
        })
        .unwrap_or(0.0);
    // OBS kept up in the test even though the GPU was busy.
    let obs_kept_up = skipped_frac < 0.001 && render_frac < 0.001;
    // On very high refresh monitors, capping at the refresh rate rarely lowers
    // the load, so suggest half of it.
    let hz = c.st.monitor_hz.max(30);
    let stream_fps = c.obs.and_then(|o| o.fps);
    let fps_game = target
        .map(|g| g.name.clone())
        .or_else(|| c.test.and_then(|t| t.game_guess.clone()))
        .unwrap_or_default();
    let game_fps = c.game_fps(&fps_game);
    let cap_to = cap_target(hz, stream_fps, c.st.style, game_fps);
    let guess = c.test.and_then(|t| t.game_guess.clone());

    let game_label = guess
        .as_deref()
        .map(|g| format!("The game ({g})"))
        .unwrap_or_else(|| "Your game".into());
    let (status, label, metric, note) = match (target, gpu_avg) {
        (None, Some(_)) if unknown_game && guess.is_none() => (
            Status::Unknown,
            "No game running".into(),
            "—".into(),
            "No game was running during the test, so the game's load wasn't measured. Start your game, then test again.".into(),
        ),
        (None, Some(ga)) if unknown_game => {
            if gpu_maxed {
                (if obs_kept_up { Status::Warn } else { Status::Bad }, "GPU maxed".into(), maxed_text.clone(), format!("{game_label} wasn't one Preflight knows, so the advice is general."))
            } else {
                (Status::Ok, "Good".into(), format!("Your GPU averaged {ga:.0}%."), "There's room left for the stream encoder.".into())
            }
        }
        (None, _) => (Status::Unknown, "No game found".to_string(), "—".to_string(), "None of the supported games were found on this PC.".to_string()),
        (Some(g), Some(_)) if c.gpu_changed => (Status::Ok, "Changed".into(), "You changed the heavy settings.".into(), format!("Run another test in {} to measure the difference.", g.name)),
        (Some(g), Some(_)) if gpu_maxed => (if obs_kept_up { Status::Warn } else { Status::Bad }, "Very busy".into(), maxed_text.clone(), if obs_kept_up { format!("OBS kept up this time, but {} leaves little room in busy scenes.", g.name) } else { format!("{} leaves no room for the stream encoder.", g.name) }),
        (Some(g), Some(ga)) => (Status::Ok, "Good".into(), format!("Your GPU averaged {ga:.0}%."), format!("{} leaves room for the stream encoder.", g.name)),
        (Some(g), None) => {
            let heavy = g.findings.iter().filter(|f| f.effect != "info").count();
            if heavy > 0 {
                (Status::Warn, "Could be heavy".into(), format!("{heavy} heavy setting{}", if heavy == 1 { "" } else { "s" }), format!("{}: some settings are known to cost a lot. Run a full test to measure.", g.name))
            } else if g.files.iter().any(|f| f.read_ok) {
                (Status::Ok, "Looks fine".into(), g.name.clone(), "No heavy settings found. Run a full test to measure.".into())
            } else {
                (Status::Unknown, "Not read".into(), g.name.clone(), "Game found, but its settings file wasn't read. Run a full test to measure.".into())
            }
        }
    };
    // Say plainly when a setting Preflight expects couldn't be read.
    let note = match target.filter(|g| !g.unreadable.is_empty()) {
        Some(g) => format!(
            "{note} Couldn't read: {}. A game update may have renamed {}.",
            g.unreadable.join(", "),
            if g.unreadable.len() == 1 {
                "it"
            } else {
                "them"
            }
        ),
        None => note,
    };
    let status =
        if status == Status::Ok && target.map(|g| !g.unreadable.is_empty()).unwrap_or(false) {
            Status::Warn
        } else {
            status
        };
    a.checks.push(Check {
        name: "Game settings".into(),
        status,
        label,
        metric,
        note,
        measured: gpu_avg.is_some(),
    });

    let st = c.st;
    if target.is_none() && unknown_game && gpu_maxed {
        let menu = "Your game › Settings › Video (Frame rate limit / Max FPS), if it has one";
        let cap_cost = if cap_to < hz {
            format!("Fewer frames than your {hz} Hz monitor can show")
        } else {
            "Nothing visible at your refresh rate".to_string()
        };
        let vendor = c.hw.and_then(|h| h.gpus.first()).map(|g| g.vendor);
        let stand_in = GameResult {
            name: guess.clone().unwrap_or_else(|| "your game".into()),
            auto: Some("unknown".into()),
            proton: cfg!(not(windows)),
            ..Default::default()
        };
        let mut out = outside_cap(&stand_in, cap_to, vendor, cap_cost.clone());
        out.id = "cap_out".into();
        let mut opts = vec![
            opt(
                "cap",
                format!("Cap your FPS at {cap_to}"),
                menu,
                "Big drop in GPU load",
                cap_cost.clone(),
            )
            .with(change("FPS limit", menu, None, cap_to.to_string())),
            out,
            opt(
                "upscale",
                "Turn on DLSS or FSR (Quality)",
                "Your game › Settings › Graphics",
                "Big FPS gain at almost the same sharpness",
                "Slightly softer image",
            ),
            opt(
                "preset",
                "Lower your graphics preset",
                "Your game › Settings › Graphics",
                "Reliable GPU headroom",
                "A small drop in visual quality",
            ),
        ];
        let pick = style_pick(st, &opts);
        suggest(&mut opts, &pick);
        issues.push(Issue {
            id: "gpu_maxed".into(),
            priority: if obs_kept_up { Priority::Medium } else { Priority::High },
            area: game_label.clone(),
            title: maxed_text.clone(),
            why: if obs_kept_up {
                "OBS kept up during the test, so this isn't hurting your stream yet. In busier scenes the encoder can fall behind; leaving 10-20% headroom avoids that.".into()
            } else {
                format!("That left no room for OBS, so it skipped {:.1}% of frames. Viewers would see stutters.", skipped_frac.max(render_frac) * 100.0)
            },
            who: "Anyone encoding with the GPU.".into(),
            learn: "Graphics cards have a separate chip for video encoding, but it still shares the GPU with the game. If the game keeps the GPU at 100%, OBS's frames can arrive late. Preflight didn't recognise the game, so it can't point to specific settings.".into(),
            measured: true,
            options: opts,
        });
    }
    let Some(g) = target else { return };
    let mut opts: Vec<Opt> = Vec::new();
    let fps_menu = g
        .findings
        .iter()
        .find(|f| f.effect == "uncapped_fps")
        .map(|f| f.menu.clone())
        .or_else(|| {
            g.current
                .iter()
                .find(|c| c.effect == "uncapped_fps")
                .map(|c| c.menu.clone())
        })
        .unwrap_or_else(|| format!("{} › Settings › Video (Max FPS / Frame rate limit)", g.name));
    let cap_cost = if cap_to < hz {
        format!("Fewer frames than your {hz} Hz monitor can show, but steadier")
    } else {
        format!("Nothing visible on a {hz} Hz monitor")
    };
    let uncapped = g.findings.iter().any(|f| f.effect == "uncapped_fps");
    if !g.has_fps_limit {
        let vendor = c.hw.and_then(|h| h.gpus.first()).map(|g| g.vendor);
        if g.auto.is_some() {
            // Read automatically and no FPS setting found: the game may still
            // have one. Suggest it first, with a limiter outside the game as
            // the fallback.
            let menu = format!(
                "{} › Settings › Video or Display (Frame rate limit / Max FPS), if it has one",
                g.name
            );
            opts.push(
                opt(
                    "cap",
                    format!("Cap your FPS at {cap_to}"),
                    menu.clone(),
                    "Big drop in GPU load, smoother frame pacing",
                    cap_cost.clone(),
                )
                .with(change("FPS limit", menu, None, cap_to.to_string())),
            );
            let mut out = outside_cap(g, cap_to, vendor, cap_cost.clone());
            out.id = "cap_out".into();
            opts.push(out);
        } else {
            // The game has no FPS limit of its own: point to one outside it.
            opts.push(outside_cap(g, cap_to, vendor, cap_cost.clone()));
        }
    } else if uncapped {
        opts.push(
            opt(
                "cap",
                format!("Cap your FPS at {cap_to}"),
                fps_menu.clone(),
                "Big drop in GPU load, smoother frame pacing",
                cap_cost.clone(),
            )
            .with(change(
                "FPS limit",
                fps_menu.clone(),
                Some("Off".into()),
                cap_to.to_string(),
            )),
        );
    } else if let Some(cur) = g.fps_cap {
        // A cap the game never reaches does nothing: the GPU still runs flat out.
        if gpu_maxed && cur > cap_to {
            opts.push(opt("cap", format!("Lower your FPS limit to {cap_to}"), fps_menu.clone(), format!("At {cur} the limit never kicks in. At {cap_to} it holds and frees GPU for the stream"), cap_cost.clone())
                .with(change("FPS limit", fps_menu.clone(), Some(cur.to_string()), cap_to.to_string())));
        }
    } else if g.unreadable.iter().any(|u| u.contains("FPS"))
        || g.current.iter().all(|c| c.effect != "uncapped_fps")
    {
        opts.push(
            opt(
                "cap",
                format!("Cap your FPS at {cap_to}"),
                fps_menu.clone(),
                "Big drop in GPU load, smoother frame pacing",
                cap_cost.clone(),
            )
            .with(change(
                "FPS limit",
                fps_menu.clone(),
                None,
                cap_to.to_string(),
            )),
        );
    }
    for f in &g.findings {
        match f.effect.as_str() {
            "rt_on" if !st.never.disable_ray_tracing => {
                let name = f.label.replace(" is on", "");
                let to = f.change_to.clone().unwrap_or_else(|| "Off".into());
                opts.push(
                    opt(
                        &format!("rt_{}", f.rule_id),
                        format!(
                            "Turn {} {}",
                            name.to_lowercase(),
                            if to.starts_with("Off") {
                                "off".to_string()
                            } else {
                                format!("to {to}")
                            }
                        ),
                        f.menu.clone(),
                        f.gain
                            .clone()
                            .unwrap_or_else(|| "Large GPU headroom".into()),
                        f.cost
                            .clone()
                            .unwrap_or_else(|| "Less realistic lighting".into()),
                    )
                    .with(change(name, f.menu.clone(), Some("On".into()), to)),
                )
            }
            "upscaler_off" if !st.never.upscaling => opts.push(
                opt(
                    "upscale",
                    "Turn on DLSS or FSR (Quality)",
                    f.menu.clone(),
                    "Big FPS gain at almost the same sharpness",
                    "Slightly softer image",
                )
                .with(change(
                    "Upscaler",
                    f.menu.clone(),
                    Some("Off".into()),
                    "DLSS or FSR: Quality",
                )),
            ),
            "heavy" => opts.push(
                opt(
                    &format!("h_{}", f.rule_id),
                    format!(
                        "{} to {}",
                        f.label,
                        f.change_to.clone().unwrap_or_else(|| "lower".into())
                    ),
                    f.menu.clone(),
                    f.gain.clone().unwrap_or_else(|| "More GPU headroom".into()),
                    f.cost
                        .clone()
                        .unwrap_or_else(|| "Slightly lower visual quality".into()),
                )
                .with(change(
                    f.label.clone(),
                    f.menu.clone(),
                    Some(crate::games::pretty_value(&f.value)),
                    f.change_to.clone().unwrap_or_else(|| "Lower".into()),
                )),
            ),
            _ => {}
        }
    }
    // The preset, or (when it's Custom) the heaviest individual settings.
    let heavy: Vec<&crate::games::TunableState> = g
        .tunables
        .iter()
        .filter(|t| t.change_to.is_some())
        .collect();
    match &g.preset {
        Some(p) if !p.custom && p.lower.is_some() => {
            let lower = p.lower.clone().unwrap_or_default();
            opts.push(
                opt(
                    "preset",
                    format!("Set {} to {lower}", p.setting),
                    p.menu.clone(),
                    "Reliable GPU headroom",
                    "A small drop in detail",
                )
                .with(change(
                    p.setting.clone(),
                    p.menu.clone(),
                    Some(p.value.clone()),
                    lower,
                )),
            );
        }
        _ if !heavy.is_empty() => {
            let top: Vec<&&crate::games::TunableState> = heavy.iter().take(3).collect();
            let name = if top.len() == 1 {
                format!(
                    "Set {} to {}",
                    top[0].setting,
                    top[0].change_to.clone().unwrap_or_default()
                )
            } else {
                format!("Lower {} heavy graphics settings", top.len())
            };
            let mut o = opt(
                "tune",
                name,
                top[0].menu.clone(),
                top[0].gain.clone(),
                top.iter()
                    .map(|t| t.cost.to_lowercase())
                    .collect::<Vec<_>>()
                    .join("; "),
            );
            for t in &top {
                o = o.with(change(
                    t.setting.clone(),
                    t.menu.clone(),
                    Some(t.now.clone()),
                    t.change_to.clone().unwrap_or_default(),
                ));
            }
            opts.push(o);
        }
        _ => {}
    }
    let cpu_game = g.load.starts_with("cpu");
    if opts.is_empty() {
        // Preflight couldn't read anything specific: say so instead of guessing.
        let menu = g
            .preset
            .as_ref()
            .map(|p| p.menu.clone())
            .unwrap_or_else(|| format!("{} › Settings › Graphics", g.name));
        opts.push(
            opt(
                "preset",
                "Lower your graphics preset",
                menu.clone(),
                "Reliable GPU headroom",
                "A small drop in detail",
            )
            .with(change(
                "Graphics preset",
                menu,
                g.preset.as_ref().map(|p| p.value.clone()),
                "One level lower",
            )),
        );
    }
    if gpu_maxed {
        let pick = style_pick(st, &opts);
        suggest(&mut opts, &pick);
        issues.push(Issue {
            id: "gpu_maxed".into(),
            priority: if obs_kept_up { Priority::Medium } else { Priority::High },
            area: g.name.clone(),
            title: maxed_text.clone(),
            why: {
                let changed = if c.gpu_changed { " You've changed settings since the test, so run another test to see the difference." } else { "" };
                if skipped_frac > 0.001 {
                    format!("That leaves no room for the stream encoder, so OBS skipped {:.1}% of frames, {}. Viewers would see stutters in busy scenes.{changed}", skipped_frac * 100.0, one_in(skipped_frac))
                } else {
                    format!("OBS kept up during the test, so this isn't hurting your stream yet. In busier scenes the encoder can fall behind; leaving 10-20% headroom avoids that.{changed}")
                }
            },
            who: "Anyone encoding with the GPU (NVENC, AMF, Quick Sync, VA-API). Matters most in busy scenes.".into(),
            learn: "Graphics cards have a separate chip for video encoding, but it still shares memory and scheduling with the game. If the game keeps the GPU at 100%, encoded frames arrive late and OBS skips them. Leaving 10–20% headroom usually fixes this.".into(),
            measured: true,
            options: opts,
        });
    } else if c.test.is_some() && maxed_frac >= 0.10 && !cpu_game {
        // Close to the limit: worth knowing, not scored.
        let pick = style_pick(st, &opts);
        suggest(&mut opts, &pick);
        issues.push(Issue {
            id: "gpu_near".into(),
            priority: Priority::Low,
            area: g.name.clone(),
            title: format!("Your GPU hit 95%+ for {:.0}% of the test, about {:.0} seconds.", maxed_frac * 100.0, maxed_secs),
            why: "Not enough to hurt the stream in this test, but busier scenes could push it over. This heads-up doesn't count against your scores.".into(),
            who: "Anyone encoding with the GPU.".into(),
            learn: "Short spikes to 100% are normal. If they get longer, OBS's encoder can fall behind and skip frames. One of these changes keeps some headroom.".into(),
            measured: true,
            options: opts.clone(),
        });
    } else if c.test.is_none()
        && g.findings
            .iter()
            .any(|f| f.effect == "uncapped_fps" || f.effect == "heavy" || f.effect == "rt_on")
        && !cpu_game
    {
        let pick = style_pick(st, &opts);
        suggest(&mut opts, &pick);
        issues.push(Issue {
            id: "gpu_maybe".into(),
            priority: Priority::Low,
            area: g.name.clone(),
            title: format!("{} has settings that often max out the GPU.", g.name),
            why: format!(
                "Found in your settings file: {}. This is an estimate, so run a test while playing to measure it.",
                g.findings.iter().filter(|f| f.effect != "info").map(|f| f.label.to_lowercase()).collect::<Vec<_>>().join(", ")
            ),
            who: "Anyone encoding with the GPU.".into(),
            learn: "An uncapped frame rate or very heavy effects keep the GPU at 100%, which can delay the stream encoder.".into(),
            measured: false,
            options: opts,
        });
    }

    // CPU-heavy games (city builders) and CPU pressure.
    if let Some(t) = c.test
        && t.cpu_avg >= 85.0
    {
        let x264 = c
            .obs
            .map(|o| o.encoder_kind.contains("CPU"))
            .unwrap_or(false);
        let mut o = Vec::new();
        if x264 {
            o.push(opt(
                "hw",
                "Switch OBS to your GPU encoder",
                "OBS › Settings › Output › Video Encoder",
                "Biggest CPU saving",
                "Very little",
            ));
        }
        o.push(opt(
            "bg",
            "Close background programs",
            "Browser tabs, launchers, cloud sync",
            "Frees CPU time",
            "Those programs stop until you reopen them",
        ));
        if cpu_game {
            o.push(opt(
                "sim",
                "Lower simulation-heavy settings or speed",
                format!("{} › Options", g.name),
                "Less CPU work per frame",
                "Slower simulation or less detail",
            ));
        } else {
            o.push(opt(
                "cap",
                format!("Cap FPS at {}", st.monitor_hz),
                format!("{} › Settings › Video", g.name),
                "Fewer frames to prepare means less CPU work",
                "Nothing visible at your refresh rate",
            ));
        }
        suggest(&mut o, if x264 { "hw" } else { "bg" });
        issues.push(Issue {
                id: "cpu_high".into(),
                priority: Priority::High,
                area: "System".into(),
                title: format!("Your CPU was nearly maxed out, at {:.0}% on average.", t.cpu_avg),
                why: format!("It peaked at {:.0}%. OBS needs some CPU too, so when it's full the stream and the game can both stutter.", t.cpu_max),
                who: if cpu_game { format!("{} leans heavily on the CPU, especially in big cities.", g.name) } else { "Anyone running heavy games with other programs open.".into() },
                learn: "When the CPU is full, OBS can't prepare frames on time and the game may stutter too. GPU encoding removes most of OBS's CPU work.".into(),
                measured: true,
                options: o,
            });
    }
}
