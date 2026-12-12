// SPDX-License-Identifier: GPL-3.0-or-later
//! "Your recommended OBS settings".

use super::*;

pub(super) fn recommended(c: &Ctx, a: &Analysis) -> Vec<RecRow> {
    let Some(o) = c.obs else { return Vec::new() };
    let mut v = Vec::new();
    let advanced = o.output_mode.eq_ignore_ascii_case("advanced");
    let out = "OBS › Settings › Output";
    let hw = c.hw.and_then(|h| h.encoders.first().cloned());
    let mut row = |setting: &str, yours: String, suggested: String, menu: String, ok: bool| {
        v.push(RecRow {
            setting: setting.into(),
            yours,
            suggested,
            menu,
            ok,
        });
    };
    // Encoder
    let enc_ok = !o.encoder_kind.contains("CPU") || hw.is_none();
    row(
        "Encoder",
        o.encoder_kind.clone(),
        hw.clone().unwrap_or_else(|| o.encoder_kind.clone()),
        format!("{out} › Video Encoder"),
        enc_ok,
    );
    if o.multitrack == Some(true) {
        row(
            "Bitrate, preset, keyframes",
            "Set by Enhanced Broadcasting".into(),
            "Automatic".into(),
            "OBS › Settings › Stream".into(),
            true,
        );
    } else {
        // Bitrate
        let limits = crate::network::limits(c.st.platform);
        let cap = c
            .net
            .filter(|n| n.ok)
            .map(|n| n.safe_video_kbps().min(limits.max_kbps_1080p60))
            .unwrap_or(limits.max_kbps_1080p60);
        let cur = o.bitrate_kbps;
        row(
            "Bitrate",
            cur.map(|b| format!("{b} kbps"))
                .unwrap_or_else(|| "unknown".into()),
            format!("up to {cap} kbps"),
            format!("{out} › Video Bitrate"),
            cur.map(|b| b <= cap).unwrap_or(false),
        );
        let rc = o.rate_control.to_uppercase();
        row(
            "Rate control",
            if rc.is_empty() {
                "CBR".into()
            } else {
                rc.clone()
            },
            "CBR".into(),
            format!("{out} › Rate Control"),
            rc.is_empty() || rc == "CBR",
        );
        let k = o.keyint_sec.unwrap_or(2);
        row(
            "Keyframe interval",
            if k == 0 {
                "Auto".into()
            } else {
                format!("{k} s")
            },
            "2 s".into(),
            format!("{out} › Keyframe Interval"),
            k == 2 || k == 1,
        );
        let skipped = c
            .test
            .map(|t| t.output_total > 0 && t.output_skipped as f32 / t.output_total as f32 > 0.005)
            .unwrap_or(false);
        let headroom = c
            .test
            .map(|t| t.gpu_avg.map(|g| g < 85.0).unwrap_or(false) && !skipped)
            .unwrap_or(false);
        let (sug, okp) = if o.encoder_kind.contains("NVENC") {
            (
                if headroom {
                    nvenc_preset_words(None, false)
                } else {
                    let g = c
                        .test
                        .and_then(|t| t.game_running.clone().or_else(|| t.game_guess.clone()));
                    nvenc_preset_words(g.as_deref(), g.is_none())
                },
                preset_rank(&o.preset)
                    .map(|r| (if headroom { r >= 6 } else { r >= 4 }) && !(r >= 6 && skipped))
                    .unwrap_or(true),
            )
        } else if o.encoder_kind.contains("x264") {
            (
                "veryfast".to_string(),
                preset_rank(&o.preset)
                    .map(|r| (3..=5).contains(&r))
                    .unwrap_or(true),
            )
        } else {
            (
                "Quality".to_string(),
                preset_rank(&o.preset).map(|r| r >= 4).unwrap_or(true),
            )
        };
        row(
            "Preset",
            preset_name(&o.preset),
            sug,
            format!("{out} › Preset"),
            okp,
        );
    }
    row(
        "Output (resolution · FPS)",
        a.current_output
            .split(" · ")
            .next()
            .unwrap_or("")
            .to_string(),
        a.recommended_output
            .split(" · ")
            .next()
            .unwrap_or("")
            .to_string(),
        "OBS › Settings › Video".into(),
        a.recommended_output == a.current_output || a.recommended_output == "—",
    );
    if let (Some(b), Some(ot)) = (o.base_res, o.output_res)
        && b != ot
    {
        let f = o.scale_type.to_lowercase();
        row(
            "Downscale filter",
            super_cap(&f),
            "Lanczos (sharpest)".into(),
            "OBS › Settings › Video › Downscale Filter".into(),
            f != "bilinear",
        );
    }
    if let Some(k) = o.audio_kbps {
        let sr = o.sample_rate.unwrap_or(48000);
        let twitch_high = c.st.platform == crate::config::Platform::Twitch && k > 160;
        row(
            "Audio",
            format!("{k} kbps · {:.0} kHz", sr as f32 / 1000.0),
            "160 kbps · 48 kHz".into(),
            "OBS › Settings › Output › Audio  ·  Settings › Audio".into(),
            k >= 128 && !twitch_high && (sr == 48000 || sr == 44100),
        );
    }
    // Recording
    let separate = !o.rec_encoder_raw.is_empty();
    let chips = crate::hardware::nvenc_chips(
        &c.hw
            .and_then(|h| h.main_gpu())
            .map(|g| g.name.clone())
            .unwrap_or_default(),
    );
    let multi = chips.map(|n| n >= 2).unwrap_or(false);
    let rec_sug = if multi {
        "Separate is fine on your card"
    } else {
        "Same as stream, or separate at P4 or faster"
    };
    let rec_yours = if separate {
        format!(
            "Separate: {} {}",
            o.rec_encoder_kind,
            preset_name(&o.rec_preset)
        )
    } else {
        "Same as stream".into()
    };
    let rec_ok = !separate
        || (!o.rec_encoder_kind.contains("CPU")
            && preset_rank(&o.rec_preset)
                .map(|r| r <= 5 || chips.map(|n| n >= 2).unwrap_or(false))
                .unwrap_or(true));
    row(
        "Recording encoder",
        rec_yours,
        rec_sug.into(),
        if advanced {
            format!("{out} › Recording › Video Encoder")
        } else {
            format!("{out} › Recording Quality")
        },
        rec_ok,
    );
    let f = o.rec_format.to_lowercase();
    if !f.is_empty() {
        row(
            "Recording format",
            format_label(&f),
            "Hybrid MP4, Hybrid MOV or MKV".into(),
            format!("{out} › Recording Format"),
            f != "mp4" && f != "mov",
        );
    }
    if let Some(a) = o.auto_record {
        row(
            "Auto-record when streaming",
            if a { "On".into() } else { "Off".into() },
            "Your choice".into(),
            "OBS › Settings › Advanced › Recording".into(),
            true,
        );
    }
    if o.multitrack == Some(true) {
        let busy = c
            .test
            .and_then(|t| t.enc_avg)
            .map(|e| e >= 85.0)
            .unwrap_or(false);
        row(
            "Enhanced Broadcasting",
            "On".into(),
            if busy {
                "Off (your encoder is busy)".into()
            } else {
                "Your choice".into()
            },
            "OBS › Settings › Stream".into(),
            !busy,
        );
    }
    v
}

pub(super) fn format_label(f: &str) -> String {
    match f {
        "hybrid_mp4" => "Hybrid MP4".into(),
        "hybrid_mov" => "Hybrid MOV".into(),
        "fragmented_mp4" => "Fragmented MP4".into(),
        "fragmented_mov" => "Fragmented MOV".into(),
        other => other.to_uppercase(),
    }
}

pub(super) fn super_cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| format!("{}{}", f.to_uppercase(), c.as_str()))
        .unwrap_or_default()
}
