// SPDX-License-Identifier: GPL-3.0-or-later
//! Two-PC setups, from what OBS reports about its capture sources.

use super::*;

/// Two-PC checks, from what OBS reports about its capture sources.
pub(super) fn two_pc(c: &Ctx, issues: &mut Vec<Issue>) {
    use crate::twopc::Role;
    let role = Role::from_str(&c.st.pc_role);
    if role == Role::One {
        return;
    }
    let Some(o) = c.obs.filter(|o| o.connected) else {
        return;
    };
    let out_fps = o.fps.unwrap_or(60.0);
    let out_h = o.output_res.map(|r| r.1).unwrap_or(1080);
    let obs_range = o.color_range.to_lowercase();
    let source_menu = "OBS › right-click your capture source › Properties";
    for cap in o.captures.iter().filter(|c| c.in_scene) {
        if cap.via == "network" {
            issues.push(Issue {
                id: "ndi_cost".into(),
                priority: Priority::Low,
                area: "Two PCs".into(),
                title: "Your game picture comes over the network (NDI).".into(),
                why: "NDI compresses the picture on your gaming PC, which costs some of its CPU or GPU, and it needs a steady connection between the two PCs.".into(),
                who: "Two-PC setups without a capture card.".into(),
                learn: "Use a wired gigabit connection for both PCs; Wi-Fi drops frames. If the gaming PC struggles, a capture card moves that work off it completely.".into(),
                measured: false,
                options: vec![opt("wired", "Connect both PCs by cable", "Your router or switch", "Steady picture, fewer dropped frames", "A network cable").with(change("Network", "Both PCs", None, "Wired (gigabit)"))],
            });
            continue;
        }
        if let Some(f) = cap.fps
            && f + 1.0 < out_fps
        {
            let mut o1 = opt(
                "cap_fps",
                format!("Capture at {out_fps:.0} fps"),
                source_menu,
                "Smooth motion on stream",
                "None if the card supports it at this resolution",
            )
            .with(change(
                "FPS",
                source_menu,
                Some(format!("{f:.0}")),
                format!("{out_fps:.0}"),
            ));
            o1.suggested = true;
            issues.push(Issue {
                    id: "capture_fps".into(),
                    priority: Priority::High,
                    area: "Capture card".into(),
                    title: format!("Your capture card captures {f:.0} fps, but OBS streams {out_fps:.0} fps."),
                    why: "OBS repeats frames to fill the gap, so motion on stream looks choppy even when your game is smooth.".into(),
                    who: "Two-PC setups with a capture card.".into(),
                    learn: "Many cards only do 60 fps at 1080p and less at higher resolutions. Pick a resolution where the card can capture at your stream's frame rate.".into(),
                    measured: false,
                    options: vec![o1],
                });
        }
        if let Some((w, h)) = cap.res
            && h < out_h
        {
            let mut o1 = opt(
                "cap_res",
                format!("Capture at {}p or more", out_h),
                source_menu,
                "A sharper stream",
                "Some cards can't do the higher resolution at 60 fps",
            )
            .with(change(
                "Resolution",
                source_menu,
                Some(format!("{w}x{h}")),
                format!("{}p or higher", out_h),
            ));
            o1.suggested = true;
            issues.push(Issue {
                    id: "capture_res".into(),
                    priority: Priority::Medium,
                    area: "Capture card".into(),
                    title: format!("The capture is {w}x{h}, smaller than your {out_h}p stream."),
                    why: "OBS has to stretch the picture up, which makes the stream softer than it needs to be.".into(),
                    who: "Two-PC setups with a capture card.".into(),
                    learn: "Capturing at the stream's resolution (or higher, letting OBS scale down) gives the sharpest result.".into(),
                    measured: false,
                    options: vec![o1],
                });
        }
        if !cap.range.is_empty() && !obs_range.is_empty() && cap.range != obs_range {
            let to = if obs_range.contains("full") {
                "Full"
            } else {
                "Partial (limited)"
            };
            let mut o1 = opt(
                "cap_range",
                format!("Set the capture colour range to {to}"),
                format!("{source_menu} › Color Range"),
                "Correct blacks and colours",
                "None",
            )
            .with(change(
                "Color Range",
                format!("{source_menu} › Color Range"),
                Some(cap.range.clone()),
                to,
            ));
            o1.suggested = true;
            issues.push(Issue {
                id: "capture_range".into(),
                priority: Priority::High,
                area: "Capture card".into(),
                title: "Your capture card and OBS use different colour ranges.".into(),
                why: "One says full range, the other limited. Viewers see washed-out greys or crushed, too-dark blacks.".into(),
                who: "Two-PC setups with a capture card.".into(),
                learn: "Your gaming PC's graphics driver, the capture card and OBS (Settings › Advanced › Color Range) should all agree. Limited (partial) is the safe choice for streaming.".into(),
                measured: false,
                options: vec![o1],
            });
        }
        if cap.format.eq_ignore_ascii_case("MJPEG") && cap.res.map(|r| r.1 >= 1080).unwrap_or(false)
        {
            issues.push(Issue {
                id: "capture_mjpeg".into(),
                priority: Priority::Low,
                area: "Capture card".into(),
                title: "Your capture card sends MJPEG (compressed) video.".into(),
                why: "MJPEG loses a little detail and your streaming PC's CPU has to unpack every frame.".into(),
                who: "USB capture cards.".into(),
                learn: "If the card offers NV12 or YUY2 at the same resolution and frame rate, pick it. If it doesn't, MJPEG is fine.".into(),
                measured: false,
                options: vec![opt("cap_fmt", "Pick NV12 or YUY2", format!("{source_menu} › Video Format"), "Cleaner picture, less CPU", "Only if the card offers it at this resolution").with(change("Video Format", format!("{source_menu} › Video Format"), Some("MJPEG".into()), "NV12 or YUY2"))],
            });
        }
        let monitor = if role == Role::Gaming {
            c.st.monitor_hz
        } else {
            c.st.other_monitor_hz
        };
        if let Some(f) = cap.fps {
            let f = f.round() as u32;
            if monitor > 0 && f > 0 && monitor % f != 0 && monitor > f {
                issues.push(Issue {
                    id: "capture_judder".into(),
                    priority: Priority::Low,
                    area: "Two PCs".into(),
                    title: format!("Your gaming monitor runs at {monitor} Hz, but the card captures {f} fps."),
                    why: format!("{monitor} isn't a multiple of {f}, so some frames are held longer than others and motion judders on stream."),
                    who: "Two-PC setups with high refresh monitors.".into(),
                    learn: format!("Use a refresh rate that's a multiple of {f} (for example {} or {} Hz), or a card with high refresh passthrough that captures at {f}.", f * 2, f * 4),
                    measured: false,
                    options: vec![opt("hz", format!("Set the monitor to {} Hz", (monitor / f).max(1) * f), "Your gaming PC's display settings", "Even motion on stream", "A slightly lower refresh rate").with(change("Refresh rate", "Gaming PC › Display settings", Some(format!("{monitor} Hz")), format!("{} Hz", (monitor / f).max(1) * f)))],
                });
            }
        }
    }
    let h264 = o.encoder_kind.to_lowercase().contains("h.264")
        || o.encoder_raw.to_lowercase().contains("h264")
        || o.encoder_raw.to_lowercase().contains("x264");
    if o.color_space.contains("2100") && h264 {
        issues.push(Issue {
            id: "capture_hdr".into(),
            priority: Priority::Medium,
            area: "OBS".into(),
            title: "OBS uses an HDR colour space, but your stream is H.264.".into(),
            why: "H.264 streams are SDR, so the picture comes out grey and washed out for viewers.".into(),
            who: "HDR gaming PCs and capture cards.".into(),
            learn: "Stream in SDR (Rec. 709), or turn HDR off on the gaming PC while streaming. HDR streaming needs HEVC or AV1 and a platform that supports it.".into(),
            measured: false,
            options: vec![opt("sdr", "Use Rec. 709", "OBS › Settings › Advanced › Color Space", "Correct colours for viewers", "None").with(change("Color Space", "OBS › Settings › Advanced", Some(o.color_space.clone()), "Rec. 709"))],
        });
    }
}
