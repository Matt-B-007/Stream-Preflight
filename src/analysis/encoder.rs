// SPDX-License-Identifier: GPL-3.0-or-later
//! The encoder, and stream quality settings: rate control, keyframes, preset, downscale filter.

use super::*;

pub(super) fn encoder(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs else {
        a.checks.push(Check {
            name: "Encoder".into(),
            status: Status::Unknown,
            label: "Not connected".into(),
            metric: "—".into(),
            note: "Connect OBS in Settings › OBS connection to check your encoder.".into(),
            measured: false,
        });
        return;
    };
    let hw_enc = c.hw.and_then(|h| h.encoders.first().cloned());
    let cpu_enc = o.encoder_kind.contains("CPU");
    let mut status = Status::Ok;
    let mut note = format!("{} · {}", o.encoder_kind, o.codec);
    if cpu_enc {
        if let Some(he) = &hw_enc {
            status = Status::Bad;
            note = format!("OBS encodes on your CPU, but your graphics card has {he}.");
            let mut opts = vec![
                opt(
                    "hw",
                    format!("Switch to {he}"),
                    "OBS › Settings › Output › Video Encoder",
                    "Frees your CPU for the game and OBS",
                    "Very little on recent cards",
                ),
                opt(
                    "faster",
                    "Keep x264, use a faster preset",
                    "OBS › Settings › Output › CPU Usage Preset (Advanced mode)",
                    "Lighter CPU load, keeps x264",
                    "Blockier image in fast motion",
                ),
            ];
            let strong_cpu = c.hw.map(|h| h.cpu_threads >= 16).unwrap_or(false);
            let keep_x264 = c.st.style == Style::Cinematic
                && strong_cpu
                && c.test.map(|t| t.cpu_avg < 50.0).unwrap_or(false);
            suggest(&mut opts, if keep_x264 { "faster" } else { "hw" });
            issues.push(Issue {
                id: "encoder".into(),
                priority: Priority::High,
                area: "OBS".into(),
                title: format!("OBS is encoding your stream on the CPU, using {}.", o.encoder_kind.replace(" (CPU)", "")),
                why: format!("Your graphics card has {he}, which does this almost for free. Switching means the game and the stream stop competing for your CPU."),
                who: "Anyone with an NVIDIA GTX 16-series or RTX card, or a recent AMD or Intel GPU.".into(),
                learn: "x264 can look slightly better at the same bitrate, but it uses a lot of CPU. In games that also need the CPU, both the game and the stream suffer. Modern GPU encoders are close to x264 quality at almost no cost to the game.".into(),
                measured: false,
                options: opts,
            });
        } else {
            status = Status::Warn;
            note = "OBS encodes on your CPU and no hardware encoder was found.".into();
        }
    }
    a.checks.push(Check {
        name: "Encoder".into(),
        status,
        label: match status {
            Status::Ok => "Good".into(),
            Status::Bad => "Wrong choice".into(),
            _ => "Check".into(),
        },
        metric: o.encoder_kind.clone(),
        note,
        measured: o.connected,
    });

    // A deliberate separate GPU recording encoder is fine (the "Recording
    // encoder" row says so). The Test step offers the stream + record test
    // for it, so it isn't a fix to make.
    let deliberate_sep = !o.rec_encoder_kind.is_empty() && !o.rec_encoder_kind.contains("CPU");
    if o.recording_uses_stream_settings == Some(false) && !deliberate_sep {
        let advanced = o.output_mode.eq_ignore_ascii_case("advanced");
        let mut opts = vec![opt(
            "match",
            if advanced {
                "Record with the stream encoder"
            } else {
                "Set recording quality to \"Same as stream\""
            },
            if advanced {
                "OBS › Settings › Output › Recording › Video Encoder › (Use stream encoder)"
            } else {
                "OBS › Settings › Output › Recording Quality › Same as stream"
            },
            "Test results reflect your real stream",
            "Your normal recordings use stream quality while it's set",
        )];
        suggest(&mut opts, "match");
        let deliberate = !o.rec_encoder_kind.is_empty() && !o.rec_encoder_kind.contains("CPU");
        issues.push(Issue {
            id: "recording_mismatch".into(),
            priority: if deliberate { Priority::Low } else { Priority::Medium },
            area: "OBS".into(),
            title: "Your recording doesn't use your stream's settings.".into(),
            why: format!("{} The test measures a recording, so it only matches your real stream when the recording uses the same settings. If you record separately on purpose, the stream + record test on the Test step measures both together.", o.recording_note),
            who: "Only matters for the full test.".into(),
            learn: "In Advanced output mode, OBS can record with a different encoder, bitrate or resolution than it streams with. Switch recording to the stream encoder before a test, and switch back afterwards if you like.".into(),
            measured: false,
            options: opts,
        });
    }
}

// ---------------------------------------------------------------------------
// Stream quality settings: rate control, keyframes, preset, downscale filter.

pub(super) fn stream_quality(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs else { return };
    if o.encoder_raw.is_empty() {
        return;
    }
    if o.multitrack == Some(true) {
        a.checks.push(Check {
            name: "Stream quality settings".into(),
            status: Status::Ok,
            label: "Automatic".into(),
            metric: "Set by Enhanced Broadcasting".into(),
            note: format!("With Enhanced Broadcasting on, {} picks the bitrate, preset and keyframes for you.", c.st.platform.name()),
            measured: false,
        });
        return;
    }
    let advanced = o.output_mode.eq_ignore_ascii_case("advanced");
    let plat = c.st.platform.name();
    let enc_menu = "OBS › Settings › Output › Streaming";
    let before = issues.len();
    let mut parts: Vec<String> = Vec::new();

    // Rate control
    let rc = o.rate_control.to_uppercase();
    if !rc.is_empty() {
        parts.push(rc.clone());
    }
    let no_cap = matches!(
        rc.as_str(),
        "CQP" | "CRF" | "ICQ" | "LOSSLESS" | "CQVBR" | "QVBR"
    );
    if advanced && (no_cap || rc == "VBR") {
        let mut opts = vec![opt(
            "cbr",
            "Switch to CBR",
            format!("{enc_menu} › Rate Control › CBR"),
            "Steady bitrate that platforms expect",
            "Very simple scenes use the full bitrate anyway",
        )];
        suggest(&mut opts, "cbr");
        issues.push(Issue {
            id: "rate_control".into(),
            priority: if no_cap { Priority::High } else { Priority::Medium },
            area: "OBS".into(),
            title: format!("Your stream uses {rc} rate control instead of CBR."),
            why: if no_cap {
                format!("{rc} keeps quality constant with no bitrate limit, so busy scenes can jump far above what your internet or {plat} allows. That causes dropped frames and buffering for viewers.")
            } else {
                format!("VBR lets the bitrate rise in busy scenes. Spikes above your normal bitrate can cause dropped frames, and {plat} recommends CBR.")
            },
            who: "Everyone streaming live. CQP and VBR are meant for recordings.".into(),
            learn: "CBR (constant bitrate) sends the same amount of data every second. Live platforms are built around that, and it makes your upload predictable. Quality-based modes are great for recordings, where file size doesn't matter.".into(),
            measured: false,
            options: opts,
        });
    }

    // Keyframe interval
    if let Some(k) = o.keyint_sec {
        parts.push(if k == 0 {
            "auto keyframes".into()
        } else {
            format!("{k} s keyframes")
        });
        let ignoring = o.ignore_recommended == Some(true);
        if advanced && k != 2 && k != 1 {
            let mut opts = vec![opt(
                "two",
                "Set it to 2 seconds",
                format!("{enc_menu} › Keyframe Interval › 2 s"),
                format!("Matches what {plat} wants"),
                "Nothing noticeable",
            )];
            suggest(&mut opts, "two");
            let (title, why) = if k == 0 {
                (
                    "Your keyframe interval is on auto, not 2 seconds.".to_string(),
                    if ignoring {
                        format!(
                            "Auto usually means a keyframe every 4 seconds or more, and you've told OBS to ignore {plat}'s recommendations. {plat} wants one every 2 seconds, or viewers can get longer buffering and a delay when they join."
                        )
                    } else {
                        format!(
                            "OBS usually fixes this to 2 seconds for {plat} on its own, unless you use a custom server. Setting 2 seconds yourself removes the guesswork."
                        )
                    },
                )
            } else {
                (
                    format!(
                        "Your keyframe interval is {}; {plat} wants 2.",
                        crate::util::count(k, "second")
                    ),
                    format!(
                        "Longer gaps between keyframes mean longer buffering and a slower start when viewers join{}.",
                        if plat == "YouTube" {
                            ". YouTube accepts up to 4 seconds, but 2 is recommended"
                        } else {
                            ", and the stream can be rejected or show warnings"
                        }
                    ),
                )
            };
            issues.push(Issue {
                id: "keyframes".into(),
                priority: if k == 0 && !ignoring { Priority::Low } else { Priority::Medium },
                area: "OBS".into(),
                title,
                why,
                who: "Everyone streaming to Twitch, YouTube or Kick.".into(),
                learn: "A keyframe is a full picture; the frames in between only store changes. Viewers can only start watching, and the platform can only switch quality, at a keyframe. Every 2 seconds is the standard for live streaming.".into(),
                measured: false,
                options: opts,
            });
        }
    }

    // Encoder preset
    if !o.preset.is_empty() {
        parts.push(preset_label(&o.preset));
        let skipping = c
            .test
            .map(|t| t.output_total > 0 && t.output_skipped as f32 / t.output_total as f32 > 0.005)
            .unwrap_or(false);
        let cpu_busy = c.test.map(|t| t.cpu_avg >= 70.0).unwrap_or(false);
        let p = o.preset.to_lowercase();
        let kind = o.encoder_kind.as_str();
        let menu = if advanced {
            format!("{enc_menu} › Preset")
        } else {
            "OBS › Settings › Output › Encoder Preset".to_string()
        };
        let x264_menu = if advanced {
            format!("{enc_menu} › CPU Usage Preset")
        } else {
            "OBS › Settings › Output › Encoder Preset".to_string()
        };
        let mut found: Option<(Priority, String, String, Vec<Opt>, &str)> = None;
        if kind.contains("x264") {
            match p.as_str() {
                "ultrafast" | "superfast" => {
                    found = Some((
                        Priority::Medium,
                        format!("x264 is set to the {p} preset, the lowest quality."),
                        "It saves CPU, but fast motion turns blocky at the same bitrate.".into(),
                        vec![opt(
                            "veryfast",
                            "Use veryfast",
                            format!("{x264_menu} › veryfast"),
                            "Noticeably cleaner picture",
                            "A little more CPU",
                        )],
                        "veryfast",
                    ));
                }
                "slow" | "slower" | "veryslow" | "placebo" => {
                    found = Some((Priority::High, format!("x264 is set to the {p} preset, which is too heavy for live streaming."), "On most CPUs it can't keep up in real time while you play, so OBS skips frames.".into(), vec![opt("veryfast", "Use veryfast or faster", format!("{x264_menu} › veryfast"), "Encoder keeps up", "Slightly softer detail")], "veryfast"));
                }
                "fast" | "medium" if skipping || cpu_busy => {
                    found = Some((Priority::Medium, format!("x264 is set to {p}, and your CPU struggled during the test."), "Heavier presets look a bit better but need a lot more CPU. With the game also using it, the encoder fell behind.".into(), vec![opt("veryfast", "Use veryfast", format!("{x264_menu} › veryfast"), "Much lighter on the CPU", "Slightly softer detail")], "veryfast"));
                }
                _ => {}
            }
        } else if kind.contains("NVENC") {
            match p.as_str() {
                "p1" | "p2" | "hp" | "llhp" | "ll" => {
                    found = Some((Priority::Low, format!("NVENC is set to a fast preset ({}), which looks worse than it needs to.", preset_label(&p)), "P4 or P5 looks noticeably cleaner and still costs your game almost nothing.".into(), vec![opt("p5", "Use P5: Slow (Good Quality)", format!("{menu} › P5"), "Cleaner picture at the same bitrate", "Barely any extra GPU")], "p5"));
                }
                "p6" | "p7" if skipping => {
                    found = Some((Priority::Medium, format!("NVENC is set to {}, and OBS skipped frames in your test.", preset_label(&p)), "The slowest presets add work for the encoder. With a busy GPU, they can make it fall behind.".into(), vec![opt("p5", "Use P5: Slow (Good Quality)", format!("{menu} › P5"), "Encoder keeps up", "A tiny bit of detail")], "p5"));
                }
                _ => {}
            }
        } else if (kind.contains("AMD") || kind.contains("Intel"))
            && (p == "speed" || p == "tu7" || p == "tu6")
        {
            found = Some((
                Priority::Low,
                format!(
                    "{kind} is set to its fastest preset ({}).",
                    preset_label(&p)
                ),
                "Balanced or Quality looks cleaner at the same bitrate with little extra load."
                    .into(),
                vec![opt(
                    "balanced",
                    "Use Balanced or Quality",
                    menu.clone(),
                    "Cleaner picture",
                    "Slightly more GPU",
                )],
                "balanced",
            ));
        }
        if let Some((pri, title, why, mut opts, sug)) = found {
            suggest(&mut opts, sug);
            issues.push(Issue {
                id: "preset".into(),
                priority: pri,
                area: "OBS".into(),
                title,
                why,
                who: "Anyone who wants the best picture for their bitrate.".into(),
                learn: "The preset trades encoding work for quality. Slower presets squeeze more detail out of the same bitrate but need more processing. For live streaming, the middle presets are the sweet spot.".into(),
                measured: skipping || cpu_busy,
                options: opts,
            });
        }
    }

    // Downscale filter (only matters when OBS shrinks the picture)
    if let (Some(base), Some(out)) = (o.base_res, o.output_res)
        && base != out
        && out.1 < base.1
    {
        let f = o.scale_type.to_lowercase();
        parts.push(format!("{} downscale", filter_label(&f)));
        if f == "bilinear" {
            let big = base.1 as f32 / out.1 as f32 >= 1.9;
            let mut opts = vec![
                opt(
                    "lanczos",
                    "Lanczos (sharpest)",
                    "OBS › Settings › Video › Downscale Filter › Lanczos",
                    "Sharpest picture",
                    "A little more GPU work",
                ),
                opt(
                    "bicubic",
                    "Bicubic",
                    "OBS › Settings › Video › Downscale Filter › Bicubic",
                    "Sharper text and edges",
                    "Very little",
                ),
                opt(
                    "area",
                    "Area",
                    "OBS › Settings › Video › Downscale Filter › Area",
                    "Clean and smooth for big size drops",
                    "Slightly softer than Lanczos",
                ),
            ];
            suggest(
                &mut opts,
                if big {
                    "area"
                } else if c.st.q_game_stream() == 2 {
                    "lanczos"
                } else {
                    "bicubic"
                },
            );
            issues.push(Issue {
                    id: "downscale".into(),
                    priority: Priority::Low,
                    area: "OBS".into(),
                    title: format!("OBS shrinks {}p to {}p with the blurriest filter (Bilinear).", base.1, out.1),
                    why: "Text, HUDs and fine detail look softer than they need to. A better filter costs almost nothing.".into(),
                    who: "Anyone streaming at a lower resolution than their screen.".into(),
                    learn: "Your canvas (base resolution) is bigger than your stream (output resolution), so OBS shrinks every frame. Bilinear is the fastest and blurriest way to do it. Bicubic and Lanczos keep edges sharper; Area works well when the size drops by half or more.".into(),
                    measured: false,
                    options: opts,
                });
        }
    }

    let found_n = issues.len() - before;
    let worst = issues[before..].iter().map(|i| i.priority).min();
    a.checks.push(Check {
        name: "Stream quality settings".into(),
        status: match worst {
            None => Status::Ok,
            Some(Priority::High) => Status::Bad,
            _ => Status::Warn,
        },
        label: if found_n == 0 {
            "Good".into()
        } else {
            format!("{found_n} to fix")
        },
        metric: if parts.is_empty() {
            "—".into()
        } else {
            parts.join(" · ")
        },
        note: if found_n == 0 {
            format!("Rate control, keyframes, preset and scaling are set the way {plat} expects.")
        } else {
            "See the issues below.".into()
        },
        measured: false,
    });
}

pub(super) fn preset_label(p: &str) -> String {
    match p.to_lowercase().as_str() {
        "p1" => "P1: Fastest".into(),
        "p2" => "P2: Faster".into(),
        "p3" => "P3: Fast".into(),
        "p4" => "P4: Medium".into(),
        "p5" => "P5: Slow".into(),
        "p6" => "P6: Slower".into(),
        "p7" => "P7: Slowest".into(),
        "hq" => "Quality".into(),
        "llhq" => "Low-latency quality".into(),
        "hp" | "llhp" | "ll" => "Performance".into(),
        other => {
            let mut c = other.chars();
            match c.next() {
                Some(f) => format!("{}{}", f.to_uppercase(), c.as_str()),
                None => String::new(),
            }
        }
    }
}

pub(super) fn filter_label(f: &str) -> &'static str {
    match f {
        "bilinear" => "Bilinear",
        "area" => "Area",
        "lanczos" => "Lanczos",
        _ => "Bicubic",
    }
}
