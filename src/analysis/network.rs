// SPDX-License-Identifier: GPL-3.0-or-later
//! Your upload and the connection to the platform.

use super::*;

pub(super) fn network(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let limits = crate::network::limits(c.st.platform);
    let cur_bitrate = c.obs.and_then(|o| o.bitrate_kbps);
    let out_res = c.obs.and_then(|o| o.output_res);
    let fps = c.obs.and_then(|o| o.fps).unwrap_or(60.0);
    if c.obs.is_none() {
        a.current_output = "Connect OBS to see your stream settings".into();
        a.recommended_output = "—".into();
    }
    a.current_output = if c.obs.is_none() {
        a.current_output.clone()
    } else {
        format!(
            "{}{} · {}",
            res_label(out_res),
            fps.round() as u32,
            cur_bitrate
                .map(|b| format!("{b} kbps"))
                .unwrap_or_else(|| "bitrate unknown".into())
        )
    };
    if c.obs.is_some() {
        a.recommended_output = a.current_output.clone();
    }

    let Some(n) = c.net.filter(|n| n.ok) else {
        a.checks.push(Check {
            name: "Network".into(),
            status: Status::Unknown,
            label: "Not tested".into(),
            metric: "—".into(),
            note: c
                .net
                .and_then(|n| n.error.clone())
                .unwrap_or_else(|| "Run a quick scan to test your upload speed.".into()),
            measured: false,
        });
        return;
    };
    let safe = n.safe_video_kbps();
    let cap = safe.min(limits.max_kbps_1080p60);
    let unsteady = n.unsteady_for(cur_bitrate.unwrap_or(limits.max_kbps_1080p60));
    let mut status = if unsteady { Status::Warn } else { Status::Ok };
    let mut label = if unsteady {
        "Unsteady".to_string()
    } else {
        "Good".to_string()
    };
    let note;
    if let Some(b) = cur_bitrate {
        if b > safe {
            status = Status::Bad;
            label = "Too tight".into();
            note = format!(
                "Upload dips to {:.1} Mbps. That's too tight for {b} kbps.",
                n.low_mbps
            );
            let mut opts = Vec::new();
            let at_1080 = out_res.map(|(_, h)| h >= 1080).unwrap_or(true);
            let keep_res_ok = cap >= 6000 || !at_1080;
            opts.push(opt(
                "keep_res",
                format!("{} kbps at {}", cap, res_label(out_res)),
                "OBS › Settings › Output › Bitrate",
                if keep_res_ok {
                    "Keeps your resolution; no dropped frames"
                } else {
                    "Keeps your resolution"
                },
                if keep_res_ok {
                    "Slightly less detail in fast motion"
                } else {
                    "Blockier image in fast motion"
                },
            ));
            if at_1080 && !c.st.never.lower_below_1080p {
                opts.push(opt(
                    "936",
                    format!("{} kbps at 936p", cap.min(6000)),
                    "OBS › Settings › Output › Bitrate  ·  Video › Output (Scaled) Resolution › 1664x936",
                    "Sharp image at a lower bitrate",
                    "Slightly lower resolution",
                ));
                if cap < 4500 {
                    opts.push(opt(
                        "720",
                        format!("{} kbps at 720p", cap.min(4500)),
                        "OBS › Settings › Output › Bitrate  ·  Video › Output (Scaled) Resolution › 1280x720",
                        "Safest on a slow or unsteady connection",
                        "Noticeably softer image",
                    ));
                }
            }
            let pick = if cap < 4500 && opts.iter().any(|o| o.id == "720") {
                "720"
            } else if c.st.smooth_vs_stream >= 60 || keep_res_ok || c.st.never.lower_below_1080p {
                "keep_res"
            } else {
                "936"
            };
            suggest(&mut opts, pick);
            if let Some(s) = opts.iter().find(|o| o.suggested) {
                a.recommended_output = format!(
                    "{}{} · {} kbps",
                    if s.id == "keep_res" {
                        res_label(out_res)
                    } else {
                        format!("{}p", s.id)
                    },
                    fps.round() as u32,
                    if s.id == "720" {
                        cap.min(4500)
                    } else if s.id == "936" {
                        cap.min(6000)
                    } else {
                        cap
                    }
                );
            }
            issues.push(Issue {
                id: "bitrate_network".into(),
                priority: if b as f32 > safe as f32 * 1.3 { Priority::High } else { Priority::Medium },
                area: "OBS".into(),
                title: format!("Your upload dips to {:.1} Mbps, too low for {b} kbps.", n.low_mbps),
                why: format!(
                    "It averaged {:.1} Mbps, but at its slowest moments the stream wouldn't fit, so OBS would drop frames and viewers would buffer.",
                    n.avg_mbps
                ),
                who: "Everyone on Wi-Fi or shared home internet. A wired connection may let you keep a higher bitrate.".into(),
                learn: "Bitrate is how much video data you send each second. If your connection briefly can't keep up, frames are dropped. A good rule is to stream at no more than about 75% of your lowest measured upload.".into(),
                measured: true,
                options: opts,
            });
        } else if b > limits.max_kbps_1080p60 {
            status = Status::Warn;
            label = "Above limit".into();
            note = format!(
                "{} kbps is above {}'s usual limit.",
                b,
                c.st.platform.name()
            );
            let mut opts = vec![opt(
                "platform_max",
                format!("Lower to {} kbps", limits.max_kbps_1080p60),
                "OBS › Settings › Output › Bitrate",
                "Stream is accepted reliably",
                "Nothing, if the platform would cap it anyway",
            )];
            suggest(&mut opts, "platform_max");
            issues.push(Issue {
                id: "bitrate_platform".into(),
                priority: Priority::Medium,
                area: "OBS".into(),
                title: format!("Your bitrate is {} kbps, above {}'s usual limit of {} kbps.", b, c.st.platform.name(), limits.max_kbps_1080p60),
                why: limits.note.into(),
                who: format!("Anyone streaming to {}.", c.st.platform.name()),
                learn: "Platforms set a maximum bitrate. Going over can cause buffering for viewers or a rejected stream.".into(),
                measured: false,
                options: opts,
            });
        } else {
            let need = (b as f32 + 160.0) / 1000.0;
            note = format!(
                "Your upload is {:.0} Mbps, dipping to {:.0} at worst. That's about {:.0} times what your {} kbps stream needs.",
                n.avg_mbps,
                n.low_mbps,
                n.low_mbps / need,
                b
            );
        }
    } else {
        note = format!(
            "Upload {:.1} Mbps (low {:.1}). Safe bitrate: about {} kbps.",
            n.avg_mbps, n.low_mbps, cap
        );
    }
    let note = if n.stopped_early {
        format!("{note} Fast connection: the test stopped early to save data.")
    } else {
        note
    };
    if unsteady && status != Status::Bad {
        issues.push(Issue {
            id: "net_unsteady".into(),
            priority: Priority::Low,
            area: "Network".into(),
            title: format!("Your upload speed swings a lot, dropping to {:.0}% of its average.", n.steadiness * 100.0),
            why: {
                let need = (cur_bitrate.unwrap_or(limits.max_kbps_1080p60) as f32 + 160.0) / 1000.0;
                format!("At its slowest it's {:.1} Mbps, only about {:.1} times what your stream needs, so busy moments could drop frames.", n.low_mbps, n.low_mbps / need)
            },
            who: "Most common on Wi-Fi.".into(),
            learn: "Unsteady upload is usually Wi-Fi interference, other devices or programs using the internet, or a busy network in the evening.".into(),
            measured: true,
            options: {
                let mut o = vec![
                    opt("wired", "Use a wired (Ethernet) connection", "Plug your PC into the router", "Much steadier upload", "Needs a cable"),
                    opt("pause", "Pause downloads and cloud sync while live", "Steam, Epic, OneDrive, Dropbox and similar", "Frees upload bandwidth", "Updates wait until later"),
                ];
                suggest(&mut o, "wired");
                o
            },
        });
    }
    // A saved result from an earlier scan: say how old it is.
    let age = crate::util::unix_now() - n.tested_at;
    let note = if n.tested_at > 0 && age >= 15 * 60 {
        let h = age / 3600;
        let when = if h >= 1 {
            format!("{h} hour{} ago", if h == 1 { "" } else { "s" })
        } else {
            format!("{} minutes ago", age / 60)
        };
        format!("{note} (Tested {when}; tests again after 6 hours.)")
    } else {
        note
    };
    a.checks.push(Check {
        name: "Network".into(),
        status,
        label,
        metric: format!("{:.1} Mbps up", n.avg_mbps),
        note,
        measured: true,
    });
}
