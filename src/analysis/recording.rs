// SPDX-License-Identifier: GPL-3.0-or-later
//! Recording while streaming, extra encoder jobs, disk.

use super::*;

pub(super) fn recording(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs else { return };
    let gpu_name =
        c.hw.and_then(|h| h.main_gpu())
            .map(|g| g.name.clone())
            .unwrap_or_default();
    let chips = crate::hardware::nvenc_chips(&gpu_name);
    let enc_busy = c
        .test
        .and_then(|t| t.enc_avg)
        .map(|e| e >= 85.0)
        .unwrap_or(false);
    let enc_lag = c
        .test
        .map(|t| t.output_total > 0 && t.output_skipped as f32 / t.output_total as f32 > 0.005)
        .unwrap_or(false);
    let separate = !o.rec_encoder_raw.is_empty();
    let advanced = o.output_mode.eq_ignore_ascii_case("advanced");
    let rec_menu = if advanced {
        "OBS › Settings › Output › Recording"
    } else {
        "OBS › Settings › Output › Recording Quality"
    };

    // A separate recording encoder: advice for each side.
    if separate {
        let rk = &o.rec_encoder_kind;
        let share = opt(
            "share",
            if advanced {
                "Record with the stream encoder"
            } else {
                "Set recording quality to \"Same as stream\""
            },
            if advanced {
                format!("{rec_menu} › Video Encoder › (Use stream encoder)")
            } else {
                format!("{rec_menu} › Same as stream")
            },
            "No extra encoding at all",
            "The recording is capped at your stream bitrate",
        );
        if rk.contains("CPU") && !o.encoder_kind.contains("CPU") {
            let mut opts = vec![
                share.clone(),
                opt(
                    "gpu",
                    format!("Record with {}", o.encoder_kind),
                    format!("{rec_menu} › Video Encoder"),
                    "Your CPU stays free for the game",
                    "Slightly bigger files at the same quality",
                ),
            ];
            suggest(&mut opts, "gpu");
            issues.push(Issue {
                id: "rec_encoder".into(),
                priority: if c.test.map(|t| t.cpu_avg >= 70.0).unwrap_or(false) { Priority::High } else { Priority::Medium },
                area: "OBS".into(),
                title: "Your recording uses x264 on the CPU, alongside your game.".into(),
                why: "Recording with x264 while you play makes the game, OBS and the recording fight over your CPU. Your graphics card's encoder can record almost for free.".into(),
                who: "Anyone who records and streams at the same time.".into(),
                learn: "x264 is a software encoder. A second x264 job on top of a game is one of the most common causes of stutter in both the game and the stream.".into(),
                measured: false,
                options: opts,
            });
        } else {
            let sr = preset_rank(&o.preset);
            let rr = preset_rank(&o.rec_preset);
            let one_chip = chips == Some(1) || (chips.is_none() && !o.encoder_kind.contains("CPU"));
            let rec_bigger = match (o.rec_res, o.output_res) {
                (Some(r), Some(s)) => r.1 > s.1,
                _ => false,
            };
            let heavy = match (sr, rr) {
                (Some(s), Some(r)) => (one_chip && r >= s.max(5)) || r >= 6,
                _ => false,
            };
            if heavy || enc_busy || enc_lag || (one_chip && rec_bigger) {
                let faster = if rk.contains("NVENC") {
                    "P4"
                } else if rk.contains("AMD") || rk.contains("Intel") {
                    "Balanced"
                } else {
                    "a faster preset"
                };
                let mut opts = vec![
                    share.clone(),
                    opt(
                        "faster",
                        format!("Keep it separate, use {faster} for recording"),
                        format!("{rec_menu} › Preset"),
                        "The recording barely looks different at its high bitrate",
                        "Slightly bigger files",
                    ),
                ];
                if rec_bigger {
                    opts.push(opt(
                        "same_res",
                        "Record at the stream's resolution",
                        format!("{rec_menu} › Rescale Output › off"),
                        "OBS scales once instead of twice",
                        "Recording is no sharper than the stream",
                    ));
                }
                suggest(
                    &mut opts,
                    if one_chip && (enc_busy || enc_lag) {
                        "share"
                    } else {
                        "faster"
                    },
                );
                let chip_text = match chips {
                    Some(1) => {
                        "Your card has one encoder chip, so the stream and recording share it."
                            .to_string()
                    }
                    Some(n) => format!(
                        "Your card has {n} encoder chips, which helps, but the slowest presets still add up."
                    ),
                    None => "Both encoding jobs share your graphics card's encoder.".to_string(),
                };
                let measured = c
                    .test
                    .and_then(|t| t.enc_avg)
                    .map(|e| format!(" During the test it was {e:.0}% busy."))
                    .unwrap_or_default();
                issues.push(Issue {
                    id: "rec_encoder".into(),
                    priority: if enc_busy || enc_lag { Priority::Medium } else { Priority::Low },
                    area: "OBS".into(),
                    title: format!("Your recording has its own encoder, at {}.", crate::analysis::preset_name(&o.rec_preset)),
                    why: format!("{chip_text}{measured} The stream is limited by its bitrate, so a slow preset helps it most. The recording has plenty of bitrate, so a faster preset looks the same there."),
                    who: "Anyone who records and streams at the same time.".into(),
                    learn: "Keep the slower preset (like P5) on the stream, where every bit counts, and use a faster one (like P4) for the recording. If the encoder still struggles, let the recording share the stream encoder.".into(),
                    measured: enc_busy || enc_lag,
                    options: opts,
                });
            }
        }
    }

    // Replay buffer running with its own encoder all stream long.
    if o.replay_active && separate {
        let mut opts = vec![opt(
            "off",
            "Turn the replay buffer off when you don't need it",
            "OBS › Controls › Stop Replay Buffer",
            "One less encoding job",
            "No instant replays",
        )];
        suggest(&mut opts, "off");
        issues.push(Issue {
            id: "replay_buffer".into(),
            priority: if enc_busy || enc_lag { Priority::Medium } else { Priority::Low },
            area: "OBS".into(),
            title: "Your replay buffer is running with the recording's own encoder.".into(),
            why: "That's a second encoding job for as long as it runs, even when you aren't recording.".into(),
            who: "Anyone using the replay buffer for clips.".into(),
            learn: "The replay buffer uses the recording settings. When the recording has its own encoder, the buffer keeps that encoder busy the whole time.".into(),
            measured: false,
            options: opts,
        });
    }

    // Enhanced Broadcasting: several versions of the stream at once.
    if o.multitrack == Some(true) {
        let mut opts = vec![
            opt(
                "keep",
                "Keep it on",
                "OBS › Settings › Stream › Enhanced Broadcasting",
                "Viewers get quality options (1080p, 720p, ...)",
                "Your GPU encodes several streams at once",
            ),
            opt(
                "off",
                "Turn it off",
                "OBS › Settings › Stream › Enhanced Broadcasting › off",
                "Much lighter on your encoder",
                "Viewers only get the one version you send",
            ),
        ];
        suggest(&mut opts, if enc_busy || enc_lag { "off" } else { "keep" });
        issues.push(Issue {
            id: "multitrack".into(),
            priority: if enc_busy || enc_lag { Priority::Medium } else { Priority::Low },
            area: "OBS".into(),
            title: "Enhanced Broadcasting is on, so your GPU encodes several versions of the stream.".into(),
            why: if enc_busy || enc_lag {
                "Your encoder struggled during the test. Enhanced Broadcasting can send up to 5 versions at once, which is a lot of extra work.".into()
            } else {
                format!("It's fine when your encoder has room. {} also picks your bitrate and preset while it's on.", c.st.platform.name())
            },
            who: "NVIDIA users on Twitch or YouTube.".into(),
            learn: "Enhanced Broadcasting encodes the extra quality levels on your PC instead of on the platform's servers. Viewers get quality options even if you aren't a partner, but your encoder does more work.".into(),
            measured: enc_busy || enc_lag,
            options: opts,
        });
    }

    // Measured: how busy the encoder chip was.
    if let Some(t) = c.test
        && let Some(e) = t.enc_avg.filter(|e| *e >= 85.0)
    {
        let mut opts = vec![
            opt(
                "faster",
                "Use a faster preset",
                "OBS › Settings › Output › Preset",
                "Less work per frame",
                "Slightly softer picture",
            ),
            opt(
                "lower",
                "Lower the output resolution or FPS",
                "OBS › Settings › Video",
                "Much less work",
                "Viewers get a smaller picture",
            ),
        ];
        if separate {
            opts.insert(
                0,
                opt(
                    "share",
                    "Let the recording share the stream encoder",
                    rec_menu,
                    "Removes a whole encoding job",
                    "Recording capped at stream bitrate",
                ),
            );
        }
        if o.multitrack == Some(true) {
            opts.insert(
                0,
                opt(
                    "eb_off",
                    "Turn off Enhanced Broadcasting",
                    "OBS › Settings › Stream",
                    "Removes several encoding jobs",
                    "No quality options for viewers",
                ),
            );
        }
        let first = opts[0].id.clone();
        suggest(&mut opts, &first);
        issues.push(Issue {
                id: "enc_load".into(),
                priority: if enc_lag { Priority::High } else { Priority::Medium },
                area: "OBS".into(),
                title: format!("Your encoder chip was {e:.0}% busy during the test, peaking at {:.0}%.", t.enc_max.unwrap_or(e)),
                why: "Above about 85%, it can fall behind in busy moments, and OBS skips frames on the stream and the recording.".into(),
                who: "Anyone streaming, recording or multistreaming at once.".into(),
                learn: "The video encoder is a separate part of your graphics card. Every stream version, separate recording and replay buffer adds to its work.".into(),
                measured: true,
                options: opts,
            });
    }

    // Recording format
    let f = o.rec_format.to_lowercase();
    if f == "mp4" || f == "mov" {
        let new_obs = o
            .obs_version
            .split('.')
            .next()
            .and_then(|m| m.parse::<u32>().ok())
            .map(|m| m >= 31)
            .unwrap_or(false)
            || o.obs_version.starts_with("30.2");
        let mut opts = vec![opt(
            "mkv",
            "MKV",
            format!("{rec_menu} › Recording Format › MKV"),
            "Survives crashes",
            "Remux to MP4 before editing (File › Remux Recordings)",
        )];
        if new_obs {
            opts.insert(
                0,
                opt(
                    "hybrid",
                    "Hybrid MP4",
                    format!("{rec_menu} › Recording Format › Hybrid MP4"),
                    "Survives crashes and opens everywhere",
                    "Needs OBS 30.2 or newer (you have it)",
                ),
            );
        }
        let first = opts[0].id.clone();
        suggest(&mut opts, &first);
        issues.push(Issue {
            id: "rec_format".into(),
            priority: Priority::Medium,
            area: "OBS".into(),
            title: format!("Your recordings are saved as plain {}.", f.to_uppercase()),
            why: "If OBS or your PC crashes, power cuts out, or the drive fills up, the whole recording is lost.".into(),
            who: "Anyone who keeps recordings.".into(),
            learn: "Plain MP4 only writes the index that makes the file playable at the very end. MKV and Hybrid MP4 stay playable up to the moment something goes wrong.".into(),
            measured: false,
            options: opts,
        });
    }

    // Disk space for recordings
    if let Some(free) = o.disk_free_mb {
        let (kbps, measured) = match c
            .test
            .and_then(|t| t.recording_size.map(|s| (s, t.seconds)))
        {
            Some((size, secs)) if secs > 30.0 => (size as f32 * 8.0 / 1000.0 / secs, true),
            _ if c.st.rec_kbps_seen.is_some() => (c.st.rec_kbps_seen.unwrap_or(6000.0), true),
            _ => {
                let est = if !separate {
                    o.bitrate_kbps.map(|b| b as f32)
                } else if let Some(b) = o.rec_bitrate_kbps.filter(|_| {
                    !o.rec_rate_control.to_uppercase().contains("CQ")
                        && !o.rec_rate_control.eq_ignore_ascii_case("CRF")
                }) {
                    Some(b as f32)
                } else {
                    let (w, h) = o.rec_res.or(o.output_res).unwrap_or((1920, 1080));
                    let fps = o.fps.unwrap_or(60.0);
                    Some(w as f32 * h as f32 * fps * 0.1 / 1000.0)
                };
                (est.unwrap_or(6000.0), false)
            }
        };
        let hours = free as f32 * 8.0 / (kbps / 1000.0).max(0.1) / 3600.0;
        a.checks.push(Check {
            name: "Recording space".into(),
            status: if hours < 1.5 {
                Status::Bad
            } else if hours < 3.0 {
                Status::Warn
            } else {
                Status::Ok
            },
            label: if hours < 3.0 {
                "Low".into()
            } else {
                "Plenty".into()
            },
            metric: format!("About {} of recording", fmt_hours(hours)),
            note: format!(
                "{} free, recording at about {:.0} Mbps{}.",
                crate::util::fmt_bytes((free * 1_048_576.0) as u64),
                kbps / 1000.0,
                if measured {
                    " (measured from your recordings)"
                } else {
                    " (estimated)"
                }
            ),
            measured,
        });
        if hours < 3.0 {
            let mut opts = vec![
                opt(
                    "clear",
                    "Free up space or move old recordings",
                    "Your file manager",
                    "Room for long streams",
                    "Time to sort old files",
                ),
                opt(
                    "folder",
                    "Record to a bigger drive",
                    format!("{rec_menu} › Recording Path"),
                    "Lots more room",
                    "Pick a fast drive",
                ),
            ];
            suggest(&mut opts, "clear");
            issues.push(Issue {
                id: "disk_space".into(),
                priority: if hours < 1.5 { Priority::Medium } else { Priority::Low },
                area: "PC".into(),
                title: format!("Your recording drive only has room for about {}.", fmt_hours(hours)),
                why: "If you record while streaming and the drive fills up, the recording stops (and plain MP4 files are lost).".into(),
                who: "Anyone who records their streams.".into(),
                learn: "OBS reports free space on the drive you record to. Preflight divides it by your recording bitrate.".into(),
                measured,
                options: opts,
            });
        }
    }

    // Recording to a hard drive (Linux can tell)
    if let Some(dir) = rec_folder(o, c.test)
        && crate::hardware::drive_is_hdd(&dir) == Some(true)
    {
        let same = c
            .games
            .iter()
            .filter(|g| g.running || !g.findings.is_empty())
            .flat_map(|g| g.files.iter())
            .filter_map(|f| f.real_path.clone())
            .any(|p| crate::hardware::same_drive(&p, &dir));
        let mut opts = vec![opt(
            "ssd",
            "Record to an SSD",
            format!("{rec_menu} › Recording Path"),
            "No dropped recording frames",
            "Needs free SSD space",
        )];
        suggest(&mut opts, "ssd");
        issues.push(Issue {
                id: "slow_disk".into(),
                priority: Priority::Low,
                area: "PC".into(),
                title: "Your recordings go to a hard drive, not an SSD.".into(),
                why: if same {
                    "It's also the drive your game loads from, so loading screens and the recording compete for it.".into()
                } else {
                    "Hard drives can fall behind with high-bitrate recordings, and OBS then drops recording frames.".into()
                },
                who: "Anyone recording at high quality.".into(),
                learn: "SSDs have no moving parts and handle recording and game loading at the same time easily.".into(),
                measured: false,
                options: opts,
            });
    }
}

pub(super) fn rec_folder(o: &ObsSnapshot, t: Option<&TestResult>) -> Option<std::path::PathBuf> {
    if let Some(p) = t.and_then(|t| t.recording_path.as_ref()) {
        return std::path::Path::new(p).parent().map(|p| p.to_path_buf());
    }
    if !o.rec_dir.is_empty() {
        return Some(std::path::PathBuf::from(&o.rec_dir));
    }
    None
}

pub(super) fn fmt_hours(h: f32) -> String {
    if h >= 10.0 {
        format!("{:.0} hours", h)
    } else if h >= 1.0 {
        format!("{:.1} hours", h)
    } else {
        format!("{:.0} minutes", h * 60.0)
    }
}

pub fn preset_name(p: &str) -> String {
    match p.to_lowercase().as_str() {
        "p1" | "p2" | "p3" | "p4" | "p5" | "p6" | "p7" => p.to_uppercase(),
        "" => "its default preset".into(),
        other => {
            let mut c = other.chars();
            c.next()
                .map(|f| format!("{}{}", f.to_uppercase(), c.as_str()))
                .unwrap_or_default()
        }
    }
}
