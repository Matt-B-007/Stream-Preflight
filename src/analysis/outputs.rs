// SPDX-License-Identifier: GPL-3.0-or-later
//! Streaming to several platforms at once, and OBS's audio settings.

use super::*;

/// Streaming to several platforms at once: one shared encode or one each,
/// the total upload, and what each platform should get.
pub(super) fn multistream(c: &Ctx, a: &mut Analysis, issues: &mut Vec<Issue>) {
    let st = c.st;
    if st.platforms.len() < 2 {
        return;
    }
    let Some(o) = c.obs.filter(|o| o.connected || !o.encoder_raw.is_empty()) else {
        return;
    };
    let plugin_seen = o
        .outputs
        .iter()
        .any(|x| x.plugin && x.label.starts_with("Extra stream"));
    let how = if plugin_seen {
        "plugin"
    } else {
        st.multistream_how.as_str()
    };
    let fps = o.fps.map(|f| f.round() as u32).unwrap_or(60);
    let base_h = o.base_res.map(|b| b.1).unwrap_or(1080);
    let gpu = c.hw.and_then(|h| h.main_gpu()).cloned();
    let codecs = gpu
        .as_ref()
        .map(|g| crate::encoders::codecs_for(g.vendor, &g.name))
        .unwrap_or_else(|| vec!["H.264".into()]);
    let chips = if o.encoder_kind.contains("NVENC") {
        gpu.as_ref()
            .and_then(|g| crate::hardware::nvenc_chips(&g.name))
            .unwrap_or(1) as usize
    } else {
        1
    };
    let audio = o.audio_kbps.unwrap_or(160);
    let main_b = o.bitrate_kbps.unwrap_or(6000);
    let others: Vec<&String> = st
        .platforms
        .iter()
        .filter(|p| p.as_str() != st.platform.name())
        .collect();
    // Encodes besides the extra streams.
    let base_encodes = encode_list(o, 0).len();
    let separate_fits = base_encodes + others.len() <= chips;
    let separate_upload: u32 = main_b
        + audio
        + others
            .iter()
            .map(|p| platform_target(p, base_h, fps, &codecs).1 + audio)
            .sum::<u32>();
    let shared_upload: u32 = (main_b + audio) * (1 + others.len() as u32);
    let safe = c.net.filter(|n| n.ok).map(|n| n.safe_video_kbps());
    let up_ok = |k: u32| safe.map(|s| s >= k).unwrap_or(true);
    let names = st.platforms.join(", ");

    let mut opts = Vec::new();
    let mut sep = opt(
        "separate",
        "Give each platform its own encode",
        "Your multi-stream plugin › each platform's encoder settings",
        "Each platform gets its best quality",
        format!(
            "{} encodes on your {chips} encoder chip{} and about {} Mbps of upload",
            base_encodes + others.len(),
            if chips == 1 { "" } else { "s" },
            (separate_upload as f32 / 1000.0).round()
        ),
    )
    .with(change(
        format!("{} (main stream)", st.platform.name()),
        "OBS › Settings › Output",
        None,
        platform_target(st.platform.name(), base_h, fps, &codecs).0,
    ));
    for p in &others {
        sep = sep.with(change(
            p.to_string(),
            "Your multi-stream plugin › this platform",
            None,
            platform_target(p, base_h, fps, &codecs).0,
        ));
    }
    opts.push(sep);
    opts.push(opt(
        "shared",
        "Share one encode for every platform",
        "Your multi-stream plugin › \"use the stream encoder\"",
        "One encode, so it fits any card",
        format!(
            "Every platform gets {}'s limits ({} kbps)",
            st.platform.name(),
            main_b
        ),
    ));
    opts.push(opt(
        "service",
        "Use a restream service",
        "Restream or similar: OBS streams once to the service",
        "Only one upload, whatever your connection",
        "Every platform gets the same stream; the service may need an account",
    ));
    let pick = if how == "service" {
        "service"
    } else if separate_fits && up_ok(separate_upload) {
        "separate"
    } else if up_ok(shared_upload) {
        "shared"
    } else {
        "service"
    };
    suggest(&mut opts, pick);

    let upload_bad = how == "plugin"
        && !up_ok(if pick == "separate" {
            separate_upload
        } else {
            shared_upload
        });
    a.checks.push(Check {
        name: "Several platforms".into(),
        status: if upload_bad { Status::Warn } else { Status::Ok },
        label: match pick {
            "separate" => "One encode each".into(),
            "shared" => "One shared encode".into(),
            _ => "Through a restream service".into(),
        },
        metric: names.clone(),
        note: match (how, safe) {
            ("service", _) => "A restream service uploads once, so your connection only carries one stream.".into(),
            (_, Some(s)) => format!("Upload needed: about {:.0} Mbps for separate encodes, {:.0} Mbps shared. Yours is safe up to about {:.0} Mbps.", separate_upload as f32 / 1000.0, shared_upload as f32 / 1000.0, s as f32 / 1000.0),
            _ => "Run the network test to check your upload for several streams.".into(),
        },
        measured: safe.is_some(),
    });
    issues.push(Issue {
        id: "multistream".into(),
        priority: if upload_bad || (pick == "separate" && how == "plugin" && !separate_fits) { Priority::Medium } else { Priority::Low },
        area: "OBS".into(),
        title: match pick {
            "separate" => format!("You stream to {names}: your PC can give each its own encode."),
            "shared" => format!("You stream to {names}: share one encode between them."),
            _ => format!("You stream to {names}: a restream service suits your setup best."),
        },
        why: match pick {
            "separate" => format!("With one shared encode every platform gets {}'s limits. Your {chips} encoder chip{} and your upload can carry one encode per platform, so YouTube can get a sharper stream.", st.platform.name(), if chips == 1 { "" } else { "s" }),
            "shared" => "Separate encodes would need more encoder chips or upload than you have. One shared encode keeps every stream smooth.".into(),
            _ => "Your upload can't carry a stream per platform. A restream service takes one stream and sends it to each platform for you.".into(),
        },
        who: "Anyone streaming to more than one platform at once.".into(),
        learn: "A multi-stream plugin sends each platform its own upload (and can give each its own encode). A restream service takes one upload and copies it. Test each platform in its private mode with the stream + record test.".into(),
        measured: false,
        options: opts,
    });
}

/// Stream audio: bitrate and sample rate (settings only; audio is never captured).
pub(super) fn audio_settings(c: &Ctx, issues: &mut Vec<Issue>) {
    let Some(o) = c.obs else { return };
    let plat = c.st.platform;
    let pname = plat.name();
    if let Some(k) = o.audio_kbps {
        let advanced = o.output_mode.eq_ignore_ascii_case("advanced");
        let menu = if advanced {
            "OBS › Settings › Output › Audio › Track 1 › Audio Bitrate"
        } else {
            "OBS › Settings › Output › Audio Bitrate"
        };
        let too_low = k < 128;
        let too_high = plat == crate::config::Platform::Twitch && k > 160;
        if too_low || too_high {
            let mut opts = vec![
                opt(
                    "a160",
                    "Set it to 160 kbps",
                    menu,
                    if too_low {
                        "Clear voice and game sound"
                    } else {
                        "Matches what Twitch expects"
                    },
                    "Nothing noticeable",
                )
                .with(change(
                    "Audio Bitrate",
                    menu,
                    Some(format!("{k} kbps")),
                    "160 kbps",
                )),
            ];
            suggest(&mut opts, "a160");
            issues.push(Issue {
                id: "audio_bitrate".into(),
                priority: Priority::Low,
                area: "OBS".into(),
                title: if too_low { format!("Your stream audio is only {k} kbps.") } else { format!("Your stream audio is {k} kbps; {pname} expects up to 160.") },
                why: if too_low { "Below 128 kbps, voices and music start to sound swirly or muffled, especially with game sound underneath.".into() } else { "Higher audio bitrates don't sound better on Twitch and can cause the stream to be re-encoded.".into() },
                who: "Everyone streaming.".into(),
                learn: "160 kbps AAC is the standard for streaming: clear voice and game audio at a small cost in bitrate.".into(),
                measured: false,
                options: opts,
            });
        }
    }
    // 48 kHz is the video standard; 44.1 kHz is fine too (YouTube's own
    // recommendation), so only other rates are flagged.
    if let Some(sr) = o.sample_rate.filter(|r| *r != 48000 && *r != 44100) {
        let mut opts = vec![
            opt(
                "48k",
                "Use 48 kHz",
                "OBS › Settings › Audio › Sample Rate",
                "Matches most mics, headsets and game audio, so nothing is resampled",
                "Restart OBS once",
            )
            .with(change(
                "Sample Rate",
                "OBS › Settings › Audio",
                Some(format!("{:.1} kHz", sr as f32 / 1000.0)),
                "48 kHz",
            )),
        ];
        suggest(&mut opts, "48k");
        issues.push(Issue {
            id: "sample_rate".into(),
            priority: Priority::Low,
            area: "OBS".into(),
            title: format!("OBS runs audio at {:.1} kHz instead of 48 kHz.", sr as f32 / 1000.0),
            why: "Most mics, headsets and games work at 48 kHz. A different rate means OBS converts everything, which can add crackles or drift on some setups.".into(),
            who: "Everyone streaming.".into(),
            learn: "Sample rate is how many times per second sound is measured. 48 kHz is the standard for video.".into(),
            measured: false,
            options: opts,
        });
    }
}
