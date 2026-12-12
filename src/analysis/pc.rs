// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio sources, hardware and heat, the scene, and other programs.

use super::*;

pub(super) fn audio(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs.filter(|o| o.connected || !o.audio.is_empty()) else {
        a.checks.push(Check {
            name: "Audio".into(),
            status: Status::Unknown,
            label: "Not connected".into(),
            metric: "—".into(),
            note: "Connect OBS to check your mic and game audio.".into(),
            measured: false,
        });
        return;
    };
    let mics = o.mics();
    if mics.is_empty() && o.connected {
        a.checks.push(Check {
            name: "Audio".into(),
            status: Status::Warn,
            label: "No mic".into(),
            metric: "—".into(),
            note: "OBS has no microphone input.".into(),
            measured: true,
        });
        return;
    }
    let (mic, desk) = (
        c.test.and_then(|t| t.mic_db),
        c.test.and_then(|t| t.desktop_db),
    );
    if o.connected && o.desktop_audio().is_empty() {
        let linux = !cfg!(windows);
        let mut opts = vec![opt(
            "desktop",
            "Turn on Desktop Audio",
            "OBS › Settings › Audio › Global Audio Devices › Desktop Audio › Default",
            "Viewers hear the game (and everything else your PC plays)",
            "Discord and music are included too",
        )];
        if linux {
            opts.push(opt(
                "app",
                "Capture just the game (Application Audio Capture)",
                "Install the obs-pipewire-audio-capture plugin, then Sources › + › Application Audio Capture (PipeWire) › pick the game",
                "Only the game's sound, no Discord or music",
                "A plugin to install",
            ));
        } else {
            opts.push(opt(
                "app",
                "Capture just the game (Application Audio Capture)",
                "OBS › Sources › + › Application Audio Capture › pick the game",
                "Only the game's sound, no Discord or music",
                "Pick the game again if its window changes",
            ));
        }
        suggest(&mut opts, "desktop");
        issues.push(Issue {
            id: "no_game_audio".into(),
            priority: Priority::Medium,
            area: "Audio".into(),
            title: "OBS has no game audio source, so viewers won't hear your game.".into(),
            why: if linux {
                "Screen Capture (PipeWire) only captures the picture. Game sound needs its own audio source in OBS.".into()
            } else {
                "Your scene has no desktop or game audio source. Game sound needs its own audio source in OBS.".into()
            },
            who: "Anyone who wants viewers to hear the game.".into(),
            learn: "OBS captures picture and sound separately. Desktop Audio sends everything your PC plays; an application capture sends one program.".into(),
            measured: false,
            options: opts,
        });
    }
    let doubled = o.doubled_desktop_audio();
    if o.connected && doubled >= 2 {
        let mut opts = vec![
            opt(
                "mute",
                "Mute or remove one of them",
                "OBS › Audio Mixer › the extra Desktop Audio › mute (or Settings › Audio › Global Audio Devices › Desktop Audio 2 › Disabled)",
                "The game is heard once, at the level you set",
                "None",
            ),
            opt(
                "keep",
                "Keep both",
                "Nothing to change",
                "Fine if one is only in a scene you don't use while gaming",
                "If both are live, game sound is louder and can echo",
            ),
        ];
        suggest(&mut opts, "mute");
        issues.push(Issue {
            id: "double_desktop_audio".into(),
            priority: Priority::Low,
            area: "Audio".into(),
            title: format!("{doubled} Desktop Audio sources capture the same sound, so viewers may hear the game twice."),
            why: "Both are unmuted and set to the same output device. Game sound gets louder and can sound doubled or echoey.".into(),
            who: "Anyone with more than one Desktop Audio source.".into(),
            learn: "OBS mixes every unmuted source. Two captures of the same speakers add the same sound together.".into(),
            measured: false,
            options: opts,
        });
    }
    if let (Some(m), None) = (mic, desk)
        && m < -40.0
    {
        let mut opts = vec![
            opt(
                "gain",
                "Raise the mic's level",
                "OBS › Audio Mixer › your mic (or your system's input volume)",
                "Your voice comes through clearly",
                "Background noise gets louder too",
            ),
            opt(
                "filter",
                "Add a Gain filter",
                "OBS › Audio Mixer › your mic › ⋮ › Filters › + › Gain",
                "Boosts only the stream, not other apps",
                "One more setting to manage",
            ),
        ];
        suggest(&mut opts, "gain");
        issues.push(Issue {
                id: "mic_quiet".into(),
                priority: Priority::Low,
                area: "Audio".into(),
                title: format!("Your mic peaked at only about {m:.0} dB during the test."),
                why: "Speech usually peaks around -20 to -10 dB. If you were talking, viewers will struggle to hear you. If you were quiet during the test, you can ignore this.".into(),
                who: "Anyone who talks on stream.".into(),
                learn: "OBS meters show loudness in dB below the maximum (0 dB). A voice around -20 to -10 dB is easy to hear without distorting.".into(),
                measured: true,
                options: opts,
            });
    }
    match (mic, desk) {
        (Some(m), Some(d)) if m < d - 3.0 => {
            let diff = d - m;
            a.checks.push(Check {
                name: "Audio".into(),
                status: Status::Warn,
                label: "Mic quiet".into(),
                metric: format!(
                    "Your mic is quieter than the game, by about {:.0} dB.",
                    diff
                ),
                note: mic_gap_meaning(diff).into(),
                measured: true,
            });
            let mut opts = vec![
                opt(
                    "mic_up",
                    format!("Raise your mic about {:.0} dB", diff.round()),
                    "OBS › Audio Mixer › your mic",
                    "Voice clearly on top",
                    "Background noise gets louder too",
                ),
                opt(
                    "desk_down",
                    format!("Lower game audio about {:.0} dB", diff.round()),
                    "OBS › Audio Mixer › Desktop Audio",
                    "Voice on top, no extra noise",
                    "Game sounds quieter for viewers",
                ),
            ];
            suggest(&mut opts, "mic_up");
            issues.push(Issue {
                id: "audio_balance".into(),
                priority: Priority::Low,
                area: "Audio".into(),
                title: format!("Your mic is quieter than the game, by about {diff:.0} dB."),
                why: mic_gap_meaning(diff).into(),
                who: "Anyone who talks to chat while playing.".into(),
                learn: "Viewers usually want your voice on top. Raising the mic is better if your mic is clean; if it picks up background noise, lowering the game avoids boosting that noise.".into(),
                measured: true,
                options: opts,
            });
        }
        (Some(_), Some(_)) => a.checks.push(Check {
            name: "Audio".into(),
            status: Status::Ok,
            label: "Balanced".into(),
            metric: "Voice on top".into(),
            note: "Your voice sits above game audio.".into(),
            measured: true,
        }),
        _ => {
            let muted = mics.iter().any(|m| m.muted == Some(true));
            a.checks.push(Check {
                name: "Audio".into(),
                status: if muted { Status::Warn } else { Status::Ok },
                label: if muted {
                    "Mic muted".into()
                } else {
                    "Found".into()
                },
                metric: format!(
                    "{} mic{}",
                    mics.len(),
                    if mics.len() == 1 { "" } else { "s" }
                ),
                note: if muted {
                    "Your mic is muted in OBS.".into()
                } else {
                    "Run a full test to compare mic and game volume.".into()
                },
                measured: false,
            });
        }
    }
}

pub(super) fn hardware_and_heat(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    if let Some(h) = c.hw {
        let gpu = h
            .main_gpu()
            .map(|g| g.name.clone())
            .unwrap_or_else(|| "No GPU found".into());
        let good = h.ram_gb >= 15.0 && h.cpu_threads >= 8 && h.has_hw_encoder();
        a.checks.push(Check {
            name: "Hardware".into(),
            status: if good { Status::Ok } else { Status::Warn },
            label: if good {
                "Good".into()
            } else {
                "Limited".into()
            },
            metric: gpu,
            note: format!(
                "{} · {} threads · {:.0} GB RAM",
                h.cpu, h.cpu_threads, h.ram_gb
            ),
            measured: true,
        });
    }
    if let Some(t) = c.test {
        let hot = t.gpu_temp_max.map(|x| x >= 87.0).unwrap_or(false)
            || t.gpu_throttle.is_some()
            || t.cpu_temp_max.map(|x| x >= 95.0).unwrap_or(false);
        if hot {
            let mut opts = vec![
                opt(
                    "air",
                    "Improve airflow and clean dust",
                    "Case fans, filters and the GPU cooler",
                    "Lower temperatures, full speed",
                    "A little time and effort",
                ),
                opt(
                    "cap",
                    format!("Cap FPS at {}", c.st.monitor_hz),
                    "In the game's video settings",
                    "Less heat from less work",
                    "Nothing visible at your refresh rate",
                ),
                opt(
                    "fans",
                    "Use a more aggressive fan curve",
                    "GPU vendor software (e.g. MSI Afterburner, AMD Adrenalin)",
                    "Cooler under load",
                    "Louder fans",
                ),
            ];
            suggest(&mut opts, "cap");
            issues.push(Issue {
                id: "heat".into(),
                priority: Priority::Medium,
                area: "System".into(),
                title: format!(
                    "Your PC got hot{}.",
                    t.gpu_temp_max.map(|x| format!(", with the GPU reaching {x:.0}°C")).unwrap_or_default()
                ),
                why: format!(
                    "Hot parts slow themselves down to stay safe, which settings can't fully fix. Peaks: GPU {}, CPU {}{}.",
                    t.gpu_temp_max.map(|x| format!("{x:.0}°C")).unwrap_or_else(|| "unknown".into()),
                    t.cpu_temp_max.map(|x| format!("{x:.0}°C")).unwrap_or_else(|| "unknown".into()),
                    if t.gpu_throttle.is_some() { ", and the GPU reported thermal slowdown" } else { "" }
                ),
                who: "Laptops and small or dusty cases especially.".into(),
                learn: "Hot parts lower their own speed to stay safe. Settings changes can't fully fix that; cooling can.".into(),
                measured: true,
                options: opts,
            });
        }
    }
}

pub(super) fn scene(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs.filter(|o| o.connected) else {
        a.checks.push(Check {
            name: "OBS scene".into(),
            status: Status::Unknown,
            label: "Not connected".into(),
            metric: "—".into(),
            note: "Connect OBS to check your scene.".into(),
            measured: false,
        });
        return;
    };
    // Only a definite whole-screen capture, and only when the game isn't captured on its own.
    let display = o.uses_display_capture() && !o.uses_game_capture();
    a.checks.push(Check {
        name: "OBS scene".into(),
        status: if display { Status::Warn } else { Status::Ok },
        label: if display {
            (if cfg!(windows) {
                "Privacy risk"
            } else {
                "Check capture"
            })
            .into()
        } else {
            "Good".into()
        },
        metric: format!(
            "{} source{}",
            o.sources.len(),
            if o.sources.len() == 1 { "" } else { "s" }
        ),
        note: if display {
            if cfg!(windows) {
                "Display capture can show messages and notifications to viewers.".into()
            } else {
                "Screen capture may show your whole screen to viewers.".into()
            }
        } else {
            "Scene sources look fine.".into()
        },
        measured: true,
    });
    if display {
        let linux = cfg!(not(windows));
        let mut opts = if linux {
            vec![
                opt(
                    "pw_window",
                    "Capture only the game window",
                    "OBS › Sources › your Screen Capture (PipeWire) › Properties › Open Selector › pick the game's Window",
                    "Only the game is shown",
                    "Pick the window again if the game restarts",
                ),
                opt(
                    "vkcapture",
                    "Use the obs-vkcapture plugin (Game Capture for Linux)",
                    "Install obs-vkcapture, then OBS › Sources › + › Game Capture, and launch the game with obs-gamecapture %command% in Steam's launch options",
                    "Only the game is shown, with low overhead",
                    "A plugin to install and a launch option per game",
                ),
                opt(
                    "dnd",
                    "Keep it, turn on Do Not Disturb",
                    "KDE: system tray › Notifications › Do not disturb  ·  GNOME: top bar › Do Not Disturb",
                    "Fewer surprises on stream",
                    "Still shows anything you open, like Discord",
                ),
            ]
        } else {
            vec![
                opt(
                    "game_capture",
                    "Use Game Capture (or Window Capture) instead",
                    "OBS › Sources › + › Game Capture",
                    "Only the game is shown",
                    "Need to set it up once per game",
                ),
                opt(
                    "dnd",
                    "Keep Display Capture, turn on Do Not Disturb",
                    "Windows › Settings › System › Notifications › Do not disturb",
                    "Fewer surprises on stream",
                    "Still shows anything you open, like Discord",
                ),
            ]
        };
        suggest(&mut opts, if linux { "pw_window" } else { "game_capture" });
        issues.push(Issue {
            id: "display_capture".into(),
            priority: Priority::Medium,
            area: "Privacy".into(),
            title: if linux { "Your scene may show your whole screen".into() } else { "Your whole screen is on stream".into() },
            why: if linux {
                "Your scene uses Screen Capture (PipeWire). If it was set to a whole screen rather than one window, Discord messages, notifications and any window you open will be visible to viewers. Preflight can't tell which one you picked.".into()
            } else {
                "Your current scene uses Display Capture, so Discord messages, notifications and any window you open will be visible to viewers.".into()
            },
            who: "Everyone capturing a whole screen for games.".into(),
            learn: if linux {
                "On Wayland, OBS captures through PipeWire, which can share a whole screen or a single window. Capturing just the game window (or using obs-vkcapture) keeps everything else private.".into()
            } else {
                "Game Capture only shows the game window, which is safer and often lighter on performance.".into()
            },
            measured: true,
            options: opts,
        });
    }
}

pub(super) fn background(c: &Ctx, issues: &mut Vec<Issue>) {
    if let Some(t) = c.test {
        let names: Vec<String> = t.hogs.iter().map(|h| h.label.clone()).collect();
        if !names.is_empty() {
            let mut opts = vec![opt(
                "close",
                "Pause or close them while you stream",
                names.join(", "),
                "More bandwidth and CPU for the stream",
                "Updates and syncing wait until later",
            )];
            suggest(&mut opts, "close");
            issues.push(Issue {
                id: "hogs".into(),
                priority: Priority::Low,
                area: "System".into(),
                title: format!("{} background program{} ran during the test.", names.len(), if names.len() == 1 { "" } else { "s" }),
                why: format!("{}. They can use upload bandwidth or CPU, which shows up as dropped frames.", names.join(", ")),
                who: "Anyone with launchers, cloud sync or updates running.".into(),
                learn: "Launchers, cloud sync and updates can quietly use upload bandwidth or CPU, which shows up as dropped frames.".into(),
                measured: true,
                options: opts,
            });
        }
        if t.output_total > 0 && t.output_skipped as f32 / t.output_total as f32 > 0.01 {
            let pct = t.output_skipped as f32 * 100.0 / t.output_total as f32;
            // Only suggest the GPU encoder when OBS isn't already using one.
            let kind = c.obs.map(|o| o.encoder_kind.as_str()).unwrap_or("Unknown");
            let on_gpu = matches!(
                kind,
                "NVIDIA NVENC" | "AMD AMF" | "Intel Quick Sync" | "VA-API"
            );
            let first = if on_gpu {
                opt(
                    "hw",
                    "Use a faster encoder preset",
                    "OBS › Settings › Output › Preset",
                    "Encoder keeps up",
                    "Slightly lower quality at the same bitrate",
                )
            } else {
                opt(
                    "hw",
                    "Use your GPU encoder, or a faster preset",
                    "OBS › Settings › Output",
                    "Encoder keeps up",
                    "Slightly lower quality at the same bitrate",
                )
            };
            let mut opts = vec![
                first,
                opt(
                    "res",
                    "Lower output resolution or FPS",
                    "OBS › Settings › Video",
                    "Less work per second",
                    "Softer or less smooth video",
                ),
            ];
            suggest(&mut opts, "hw");
            issues.push(Issue {
                id: "encoder_lag".into(),
                priority: Priority::High,
                area: "OBS".into(),
                title: format!("OBS skipped {pct:.1}% of stream frames, {}.", one_in(pct / 100.0)),
                why: "The encoder couldn't keep up, so viewers would see stutters.".into(),
                who: "Anyone whose encoder is overloaded.".into(),
                learn: "\"Skipped due to encoding lag\" means the encoder couldn't keep up. Viewers see this as stutter.".into(),
                measured: true,
                options: opts,
            });
        }
    }
    if let Some(o) = c.obs
        && let Some(major) = o
            .obs_version
            .split('.')
            .next()
            .and_then(|m| m.parse::<u32>().ok())
        && major < 30
    {
        let mut opts = vec![opt(
            "update",
            "Update OBS",
            "obsproject.com",
            "Newer encoders and fixes",
            "A few minutes to install",
        )];
        suggest(&mut opts, "update");
        issues.push(Issue {
            id: "obs_old".into(),
            priority: Priority::Low,
            area: "OBS".into(),
            title: format!("OBS {} is out of date.", o.obs_version),
            why: "Newer OBS versions include encoder improvements and bug fixes.".into(),
            who: "Everyone.".into(),
            learn: "Updating OBS keeps your scenes and settings.".into(),
            measured: false,
            options: opts,
        });
    }
}
