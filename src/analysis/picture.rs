// SPDX-License-Identifier: GPL-3.0-or-later
//! Picture quality: resolution for the bitrate, encoder quality options, full-resolution recording, and the encoder budget.

use super::*;

/// Bitrate an H.264 stream needs to stay clean at this size and frame rate.
/// 1080p60 with fast motion needs about 6000 kbps (Twitch's standard), and
/// the need grows a little slower than the pixel count.
pub fn needed_kbps(w: u32, h: u32, fps: f32, motion: &str, codec: &str) -> u32 {
    let px = (w as f64 * h as f64) / (1920.0 * 1080.0);
    let fps_f = (fps.clamp(24.0, 120.0) as f64 / 60.0).powf(0.7);
    let motion_f = match motion {
        "high" => 1.0,
        "low" => 0.7,
        _ => 0.85,
    };
    let codec_f = match codec.to_lowercase().as_str() {
        c if c.contains("av1") => 0.6,
        c if c.contains("hevc") || c.contains("265") => 0.7,
        _ => 1.0,
    };
    (6000.0 * px.powf(0.8) * fps_f * motion_f * codec_f) as u32
}

/// The biggest standard stream size (same shape as the canvas) that this
/// bitrate keeps clean.
pub fn best_height(
    base: (u32, u32),
    bitrate: u32,
    fps: f32,
    motion: &str,
    codec: &str,
    max_h: u32,
) -> (u32, u32) {
    let aspect = base.0 as f64 / base.1.max(1) as f64;
    let size = |h: u32| (((h as f64 * aspect) / 2.0).round() as u32 * 2, h);
    for h in [2160u32, 1440, 1080, 936, 720] {
        if h > base.1 || h > max_h {
            continue;
        }
        let (w, hh) = size(h);
        if needed_kbps(w, hh, fps, motion, codec) as f32 <= bitrate as f32 * 1.05 {
            return (w, hh);
        }
    }
    size(720.min(base.1))
}

pub(super) fn picture_quality(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs.filter(|o| o.connected || !o.encoder_raw.is_empty()) else {
        return;
    };
    let plat = c.st.platform;
    let pname = plat.name();
    let fps = o.fps.unwrap_or(60.0);
    let fps_n = fps.round() as u32;
    let target = target_game(c, true);
    // With several tested games, the stream setup suits the fastest one, so
    // OBS doesn't need changing per game.
    let mrank = |m: &str| match m {
        "high" => 3,
        "medium" => 2,
        "low" => 1,
        _ => 0,
    };
    let own = target
        .map(|g| g.motion.clone())
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| "medium".into());
    let motion = if mrank(&c.st.fleet_motion) > mrank(&own) {
        c.st.fleet_motion.clone()
    } else {
        own
    };
    let gname = target
        .map(|g| g.name.clone())
        .unwrap_or_else(|| "your game".into());
    // Does the GPU have room for heavier encoder settings?
    let skipped = c
        .test
        .map(|t| t.output_total > 0 && t.output_skipped as f32 / t.output_total as f32 > 0.001)
        .unwrap_or(false);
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
    let headroom = !c.st.fleet_busy
        && c.test
            .map(|t| t.gpu_avg.map(|g| g < 85.0).unwrap_or(false) && maxed_frac < 0.10 && !skipped)
            .unwrap_or(false);
    let safe_upload = c.net.filter(|n| n.ok).map(|n| n.safe_video_kbps());
    let upload_text = |need: u32| match safe_upload {
        Some(s) if s >= need => format!("Your upload can carry it (safe up to about {s} kbps)"),
        Some(s) => format!(
            "Your upload is only safe up to about {s} kbps, so this needs a faster connection"
        ),
        None => {
            "Preflight hasn't measured your upload yet, so check it first (Quick scan)".to_string()
        }
    };
    let upload_ok = |need: u32| safe_upload.map(|s| s >= need).unwrap_or(false);

    // ---- Resolution for the bitrate
    if let (Some(b), Some(base), Some(out)) = (o.bitrate_kbps, o.base_res, o.output_res) {
        let multitrack = o.multitrack == Some(true);
        let max_h = if plat == crate::config::Platform::Kick {
            1080
        } else {
            2160
        };
        let need_now = needed_kbps(out.0, out.1, fps, &motion, &o.codec);
        let best = best_height(base, b, fps, &motion, &o.codec, max_h);
        let per_px = |r: (u32, u32)| b as f64 / (r.0 as f64 * r.1 as f64);
        let note: String;
        if multitrack {
            note =
                format!("Enhanced Broadcasting picks the stream sizes and bitrates for {pname}.");
        } else if out.1 > best.1 {
            let more = ((per_px(best) / per_px(out) - 1.0) * 100.0).round() as i64;
            let kick_cap = plat == crate::config::Platform::Kick && out.1 > 1080;
            let mut opts = Vec::new();
            let mut down = opt(
                "res_down",
                format!("Stream at {}p{fps_n}, keep your {}p canvas", best.1, base.1),
                "OBS › Settings › Video › Output (Scaled) Resolution",
                format!("About {more}% more data per pixel, so fast motion stays sharp"),
                "A little less fine detail in still scenes",
            )
            .with(change(
                "Output (Scaled) Resolution",
                "OBS › Settings › Video",
                Some(format!("{}x{}", out.0, out.1)),
                format!("{}x{}", best.0, best.1),
            ));
            if o.scale_type.to_lowercase() != "lanczos" {
                down = down.with(change(
                    "Downscale Filter",
                    "OBS › Settings › Video",
                    Some(filter_label(&o.scale_type.to_lowercase()).to_string()),
                    "Lanczos (sharpest)",
                ));
            }
            opts.push(down);
            let need_up = ((need_now as f32 / 500.0).ceil() * 500.0) as u32;
            let yt = plat == crate::config::Platform::YouTube;
            if yt {
                let to = need_up.clamp(12000, 30000);
                opts.push(
                    opt(
                        "bitrate_up",
                        format!("Raise your bitrate to {to} kbps"),
                        "OBS › Settings › Output › Video Bitrate",
                        "Keeps your resolution. YouTube recommends about 24 Mbps for 1440p60",
                        upload_text(to + 160),
                    )
                    .with(change(
                        "Video Bitrate",
                        "OBS › Settings › Output",
                        Some(format!("{b} kbps")),
                        format!("{to} kbps"),
                    )),
                );
            }
            if plat == crate::config::Platform::Twitch && out.1 >= 1440 {
                opts.push(
                    opt(
                        "eb",
                        "Turn on Enhanced Broadcasting",
                        "OBS › Settings › Stream › Enhanced Broadcasting",
                        "Twitch gets several versions, up to 1440p (about 9 Mbps in total)",
                        format!("For Affiliates and Partners. {}", upload_text(9000)),
                    )
                    .with(change(
                        "Enhanced Broadcasting",
                        "OBS › Settings › Stream",
                        Some("Off".into()),
                        "On",
                    )),
                );
            }
            let pick = if yt && upload_ok(need_up.max(12000) + 160) {
                "bitrate_up"
            } else {
                "res_down"
            };
            suggest(&mut opts, pick);
            if !issues.iter().any(|i| i.id == "bitrate_network") {
                let s = opts
                    .iter()
                    .find(|o| o.suggested)
                    .map(|o| o.id.clone())
                    .unwrap_or_default();
                a.recommended_output = if s == "bitrate_up" {
                    format!("{}p{fps_n} · {} kbps", out.1, need_up.clamp(12000, 30000))
                } else {
                    format!("{}p{fps_n} · {b} kbps", best.1)
                };
            }
            let ratio = need_now as f32 / b as f32;
            issues.push(Issue {
                id: "resolution_bitrate".into(),
                priority: if ratio >= 1.4 || kick_cap { Priority::Medium } else { Priority::Low },
                area: "OBS".into(),
                title: if kick_cap { format!("Kick streams top out at 1080p, but yours is set to {}p.", out.1) } else { format!("At {b} kbps, {}p{fps_n} turns blocky in fast motion.", out.1) },
                why: format!(
                    "{}p{fps_n} with {} motion like {gname} needs about {need_now} kbps to stay clean. {}p{fps_n} gets about {more}% more data per pixel from the same {b} kbps. Keep your canvas (base) at {}p: OBS shrinks it cleanly, and your own screen doesn't change.",
                    out.1,
                    if motion == "high" { "fast" } else if motion == "low" { "slow" } else { "moderate" },
                    best.1,
                    base.1
                ),
                who: format!("Anyone streaming to {pname} at {b} kbps."),
                learn: "Bitrate is shared by every pixel in every frame. A bigger picture spreads it thinner, and fast motion needs the most data, so busy moments break into blocks first. A slightly smaller, sharp stream looks better than a big, blocky one. Lowering the frame rate isn't the fix: viewers notice 30 FPS in games more than a little less detail.".into(),
                measured: false,
                options: opts,
            });
            note = format!(
                "At {b} kbps, {}p{fps_n} is the sharpest size for {} motion.",
                best.1, motion
            );
        } else if plat == crate::config::Platform::YouTube && out.1 >= 1440 {
            note = "1440p on YouTube gets a better encode on YouTube's side, so it looks sharper even to viewers watching at 1080p.".into();
        } else if out.1 < best.1 && out.1 < base.1 {
            note = format!(
                "You could stream at {}p{fps_n} at this bitrate if you want more detail.",
                best.1
            );
        } else {
            note = format!("{}p{fps_n} at {b} kbps suits {} motion.", out.1, motion);
        }
        a.checks.push(Check {
            name: "Picture for viewers".into(),
            status: if issues
                .iter()
                .any(|i| i.id == "resolution_bitrate" && i.priority == Priority::Medium)
            {
                Status::Warn
            } else {
                Status::Ok
            },
            label: if issues.iter().any(|i| i.id == "resolution_bitrate") {
                "Too big for the bitrate".into()
            } else {
                "Sharp".into()
            },
            metric: format!("{}p{fps_n} · {b} kbps", out.1),
            note,
            measured: false,
        });
    }

    // ---- In-game effects that cost stream bitrate (heads-up, not scored)
    if let Some(g) = target {
        let fx: Vec<&crate::games::CurrentSetting> = g
            .current
            .iter()
            .filter(|s| s.effect == "bitrate" && s.flagged)
            .collect();
        if !fx.is_empty() && o.multitrack != Some(true) {
            let mut o2 = opt(
                "fx_off",
                format!(
                    "Turn off {}",
                    fx.iter()
                        .map(|f| f.setting.to_lowercase())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                fx[0].menu.clone(),
                "A cleaner stream at the same bitrate",
                "Only a look you may like (your game still runs the same)",
            );
            for f in &fx {
                o2 = o2.with(change(
                    f.setting.clone(),
                    f.menu.clone(),
                    Some(f.value.clone()),
                    "Off",
                ));
            }
            let mut opts = vec![o2];
            suggest(&mut opts, "fx_off");
            issues.push(Issue {
                id: "bitrate_effects".into(),
                priority: Priority::Low,
                area: g.name.clone(),
                title: format!("{} {} on in {}: {} the stream's bitrate.", fx.iter().map(|f| f.setting.clone()).collect::<Vec<_>>().join(", "), if fx.len() == 1 { "is" } else { "are" }, g.name, if fx.len() == 1 { "it eats into" } else { "they eat into" }),
                why: "Film grain, motion blur, depth of field and chromatic aberration add fine noise or smear to every frame. The encoder spends bits on that instead of the game, so the stream looks blockier. This heads-up doesn't count against your scores.".into(),
                who: "Anyone streaming at a fixed bitrate (Twitch, Kick, YouTube).".into(),
                learn: "Encoders save bits by reusing what didn't change between frames. Grain changes every pixel every frame, and blur smears motion, so there's less to reuse.".into(),
                measured: false,
                options: opts,
            });
        }
    }

    // ---- NVENC quality options (scaled to how busy the GPU is)
    if o.encoder_kind.contains("NVENC") && o.multitrack != Some(true) {
        let menu = "OBS › Settings › Output › Streaming";
        let mut ch: Vec<Change> = Vec::new();
        let preset_issue = issues.iter().any(|i| i.id == "preset");
        let (want_preset, want_mp, want_mp_label) = if headroom {
            ("p7", "fullres", "Two Passes (Full Resolution)")
        } else {
            ("p5", "qres", "Two Passes (Quarter Resolution)")
        };
        // P6 and P7 look almost the same: with headroom, only presets below P6
        // are worth changing (to P7); otherwise below P5.
        let floor = if headroom { 6 } else { 5 };
        if !preset_issue && preset_rank(&o.preset).map(|r| r < floor).unwrap_or(false) {
            ch.push(change(
                "Preset",
                menu,
                Some(preset_label(&o.preset)),
                preset_label(want_preset),
            ));
        }
        let mp_rank = |m: &str| match m {
            "fullres" => 2,
            "qres" => 1,
            _ => 0,
        };
        if mp_rank(&o.enc_multipass) < mp_rank(want_mp) {
            let now = match o.enc_multipass.as_str() {
                "qres" => "Two Passes (Quarter Resolution)",
                "fullres" => "Two Passes (Full Resolution)",
                _ => "Single Pass",
            };
            ch.push(change(
                "Multipass Mode",
                menu,
                Some(now.into()),
                want_mp_label,
            ));
        }
        if !o.enc_tune.is_empty() && o.enc_tune != "hq" {
            let now = match o.enc_tune.as_str() {
                "ll" => "Low Latency",
                "ull" => "Ultra Low Latency",
                x => x,
            };
            ch.push(change("Tuning", menu, Some(now.into()), "High Quality"));
        }
        if o.enc_bframes == Some(0) {
            ch.push(change("Max B-frames", menu, Some("0".into()), "2"));
        }
        if matches!(o.enc_profile.as_str(), "baseline" | "main") {
            ch.push(change(
                "Profile",
                menu,
                Some(super_cap(&o.enc_profile)),
                "High",
            ));
        }
        if !ch.is_empty() {
            let mut opts = vec![Opt {
                changes: ch,
                ..opt(
                    "nvenc_hq",
                    "Use NVENC's high-quality options",
                    menu,
                    "A cleaner picture at the same bitrate",
                    if headroom {
                        "A little more encoder work; your GPU had room in the test"
                    } else {
                        "A little more encoder work"
                    },
                )
            }];
            suggest(&mut opts, "nvenc_hq");
            issues.push(Issue {
                id: "enc_quality".into(),
                priority: Priority::Low,
                area: "OBS".into(),
                title: "NVENC could give a cleaner picture at the same bitrate.".into(),
                why: if headroom {
                    "Your GPU had room to spare in the test, so the slowest preset and full-resolution two-pass are free quality.".into()
                } else if c.test.is_some() {
                    "Your GPU was busy in the test, so these are the lighter high-quality options. Preflight checks for encoding lag after you change them (run a Quick check).".into()
                } else {
                    "These are safe on most cards. Run a test and Preflight can tell whether your GPU has room for the slowest options.".into()
                },
                who: "NVIDIA users who want the most out of their bitrate.".into(),
                learn: "NVENC runs on its own chip, but heavier options still add work. Two-pass looks at each frame twice to spend bits where they matter; High Quality tuning and B-frames squeeze more detail from the same bitrate. Low-latency tuning only matters for game streaming services, not Twitch or YouTube.".into(),
                measured: c.test.is_some(),
                options: opts,
            });
        }
    }

    // ---- Recording at full resolution while the stream is downscaled
    if let (Some(base), Some(out)) = (o.base_res, o.output_res) {
        let has_hw = c.hw.map(|h| !h.encoders.is_empty()).unwrap_or(false);
        if out.1 < base.1 && o.rec_encoder_raw.is_empty() && has_hw && o.multitrack != Some(true) {
            let chips = crate::hardware::nvenc_chips(
                &c.hw
                    .and_then(|h| h.main_gpu())
                    .map(|g| g.name.clone())
                    .unwrap_or_default(),
            )
            .unwrap_or(1);
            let rec_menu = if o.output_mode.eq_ignore_ascii_case("advanced") {
                "OBS › Settings › Output › Recording"
            } else {
                "OBS › Settings › Output › Recording Quality"
            };
            let mut opts = vec![
                opt(
                    "rec_native",
                    format!("Record separately at {}p", base.1),
                    rec_menu,
                    format!(
                        "Your recordings keep the full {}p detail for YouTube uploads and clips",
                        base.1
                    ),
                    if chips >= 2 {
                        format!(
                            "Your card has {chips} encoder chips, so this doesn't slow the stream"
                        )
                    } else {
                        "Adds encoder work: use P4 or faster for the recording".to_string()
                    },
                )
                .with(change(
                    "Recording encoder",
                    rec_menu,
                    Some("Same as stream".into()),
                    "Separate GPU encoder, CQP 18–20",
                ))
                .with(change(
                    "Rescale output",
                    rec_menu,
                    None,
                    format!("Off ({}p)", base.1),
                )),
            ];
            suggest(&mut opts, "rec_native");
            issues.push(Issue {
                id: "rec_native".into(),
                priority: Priority::Low,
                area: "OBS".into(),
                title: format!("Your recordings are shrunk to {}p like the stream.", out.1),
                why: format!("The stream is downscaled to fit your bitrate, but recordings don't have that limit. Recording separately keeps the full {}p.", base.1),
                who: "Anyone who uploads recordings or makes clips.".into(),
                learn: "OBS can record with its own encoder settings while it streams. For the full test, Preflight's stream + record test measures both together.".into(),
                measured: false,
                options: opts,
            });
        }
    }
}

/// Every encode the setup runs (stream, separate recording, plugin outputs,
/// Source Record, extra platforms), against the card's encoder chips.
pub fn encode_list(o: &ObsSnapshot, extra_platforms: usize) -> Vec<(String, bool)> {
    // (what, uses the CPU)
    let mut v: Vec<(String, bool)> = vec![(
        "Stream".into(),
        o.encoder_kind.contains("CPU") || o.encoder_kind.contains("x264"),
    )];
    if o.recording_uses_stream_settings == Some(false) && !o.rec_encoder_kind.is_empty() {
        v.push((
            "Recording (its own encoder)".into(),
            o.rec_encoder_kind.contains("CPU") || o.rec_encoder_kind.contains("x264"),
        ));
    }
    for out in o
        .outputs
        .iter()
        .filter(|x| x.plugin && x.label != "Source Record" && x.kind != "virtualcam_output")
    {
        v.push((out.label.clone(), false));
    }
    for (i, sr) in o
        .source_records
        .iter()
        .filter(|s| s.enabled && s.mode != "Off")
        .enumerate()
    {
        v.push((
            format!("Source Record {} ({})", i + 1, sr.mode.to_lowercase()),
            sr.encoder.contains("CPU") || sr.encoder.contains("x264"),
        ));
    }
    // Extra platforms streamed through a plugin, when no plugin output shows them.
    let shown = o
        .outputs
        .iter()
        .filter(|x| x.plugin && x.label.starts_with("Extra stream"))
        .count();
    for i in shown..extra_platforms {
        v.push((format!("Extra stream {}", i + 1), false));
    }
    v
}

pub(super) fn encode_budget(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs.filter(|o| o.connected) else {
        return;
    };
    let extra = if c.st.multistream_how == "plugin" {
        c.st.platforms.len().saturating_sub(1)
    } else {
        0
    };
    let list = encode_list(o, extra);
    // Without a readable GPU the chip count is a guess: count, don't warn.
    let Some(gpu_name) = c.hw.and_then(|h| h.main_gpu()).map(|g| g.name.clone()) else {
        return;
    };
    let nvenc = o.encoder_kind.contains("NVENC");
    let chips = if nvenc {
        crate::hardware::nvenc_chips(&gpu_name).unwrap_or(1) as usize
    } else {
        1
    };
    let gpu_encodes = list.iter().filter(|(_, cpu)| !cpu).count();
    let cpu_encodes: Vec<&String> = list
        .iter()
        .filter(|(_, cpu)| *cpu)
        .map(|(n, _)| n)
        .collect();
    if list.len() > 1 || !o.plugins.is_empty() {
        a.checks.push(Check {
            name: "Encodes".into(),
            status: if gpu_encodes > chips * 2 {
                Status::Warn
            } else {
                Status::Ok
            },
            label: if gpu_encodes > chips * 2 {
                "More encodes than the chips handle well".into()
            } else {
                "Fits".into()
            },
            metric: format!(
                "{} encode{} · {chips} encoder chip{}",
                list.len(),
                if list.len() == 1 { "" } else { "s" },
                if chips == 1 { "" } else { "s" }
            ),
            note: format!(
                "{}{}",
                list.iter()
                    .map(|(n, _)| n.clone())
                    .collect::<Vec<_>>()
                    .join(", "),
                if o.plugins.is_empty() {
                    String::new()
                } else {
                    format!(". Plugins: {}", o.plugins.join(", "))
                }
            ),
            measured: false,
        });
    }
    // One chip comfortably runs two encodes. More than that per chip, or an
    // encoder that fell behind in the test with more encodes than chips, is a problem.
    let measured_lag = c
        .test
        .map(|t| {
            (t.output_total > 0 && t.output_skipped as f32 / t.output_total as f32 > 0.001)
                || t.enc_avg.map(|e| e >= 85.0).unwrap_or(false)
        })
        .unwrap_or(false);
    let over = gpu_encodes > chips * 2 || (gpu_encodes > chips && measured_lag);
    if over && nvenc {
        let mut opts = vec![
            opt(
                "share",
                "Let extra outputs share the stream's encoder",
                "Your plugin's settings (e.g. \"use stream encoder\")",
                "One encode instead of two for that output",
                "That output gets the stream's quality",
            ),
            opt(
                "fewer",
                "Turn off outputs you don't use",
                "OBS › your plugin, or the Source Record filter",
                "Frees an encoder chip",
                "Fewer separate files",
            ),
            opt(
                "lighter",
                "Use a faster preset for recordings (P4 or lower)",
                "OBS › Settings › Output › Recording",
                "Each recording uses less of the encoder",
                "Slightly bigger files at the same quality",
            ),
        ];
        suggest(
            &mut opts,
            if list.iter().any(|(n, _)| n.starts_with("Source Record")) {
                "fewer"
            } else {
                "share"
            },
        );
        issues.push(Issue {
            id: "encode_budget".into(),
            priority: if measured_lag { Priority::High } else { Priority::Medium },
            area: "OBS".into(),
            title: format!("Your setup runs {gpu_encodes} GPU encodes, but your card has {chips} encoder chip{}.", if chips == 1 { "" } else { "s" }),
            why: format!("{}. When there are more encodes than chips, they take turns, and the stream can skip frames.{}", list.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>().join(", "), if measured_lag { " Your test already showed skipped frames." } else { " Run the stream + record test to see whether it keeps up." }),
            who: "Anyone streaming and recording with plugins or to several platforms.".into(),
            learn: "Each encoder chip runs about two encodes comfortably; beyond that they take turns. Cards like the RTX 5090 have three chips, most have one or two.".into(),
            measured: measured_lag,
            options: opts,
        });
    }
    if !cpu_encodes.is_empty() {
        let mut opts = vec![opt(
            "gpu",
            "Switch them to the GPU encoder",
            "OBS › the output's or plugin's encoder setting",
            "Frees your CPU for the game",
            "Nothing noticeable",
        )];
        suggest(&mut opts, "gpu");
        issues.push(Issue {
            id: "cpu_encodes".into(),
            priority: Priority::Low,
            area: "OBS".into(),
            title: format!("{} {} on your CPU (x264).", cpu_encodes.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "), if cpu_encodes.len() == 1 { "encodes" } else { "encode" }),
            why: "CPU encoding competes with the game. Your GPU encoder does the same job almost for free.".into(),
            who: "Anyone with a GPU encoder.".into(),
            learn: "x264 can look great but needs a lot of CPU. NVENC, AMF and Quick Sync run on separate chips.".into(),
            measured: false,
            options: opts,
        });
    }
}

/// What each platform should get when it has its own encode.
pub fn platform_target(name: &str, base_h: u32, fps: u32, codecs: &[String]) -> (String, u32) {
    match name {
        "YouTube" if base_h >= 1440 => {
            if codecs.iter().any(|c| c == "AV1" || c == "HEVC") {
                (
                    format!(
                        "1440p{fps} · about 24000 kbps · {} (or H.264 at 34000)",
                        if codecs.iter().any(|c| c == "AV1") {
                            "AV1"
                        } else {
                            "HEVC"
                        }
                    ),
                    24000,
                )
            } else {
                (format!("1440p{fps} · 34000 kbps · H.264"), 34000)
            }
        }
        // YouTube's live encoder page (checked December 2026): 1080p60 H.264
        // recommended 17 Mbps; AV1 or HEVC 12 Mbps.
        "YouTube" if codecs.iter().any(|c| c == "AV1" || c == "HEVC") => {
            (format!("1080p{fps} · 12000 kbps · AV1 or HEVC"), 12000)
        }
        "YouTube" => (format!("1080p{fps} · 17000 kbps · H.264"), 17000),
        "Kick" => (format!("1080p{fps} · 8000 kbps · H.264"), 8000),
        _ => (format!("1080p{fps} · 6000 kbps · H.264"), 6000),
    }
}
