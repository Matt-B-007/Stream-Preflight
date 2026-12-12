// SPDX-License-Identifier: GPL-3.0-or-later

use super::quality_tests::snap;
use super::*;
use crate::games::*;

/// Cities: Skylines II with the GPU maxed: no in-game FPS cap is ever
/// suggested; the heavy settings are, with exact values.
#[test]
fn cities_no_ingame_cap() {
    let m = crate::games::parse("coc", include_str!("../testdata/cities2_settings.coc")).unwrap();
    let _ = m;
    let g = GameResult {
        id: "cities_skylines_2".into(),
        name: "Cities: Skylines II".into(),
        load: "cpu_gpu".into(),
        profile_version: 2,
        verified: String::new(),
        installed: true,
        install_hint: String::new(),
        running: true,
        platform_note: None,
        files: vec![],
        findings: vec![],
        unmatched_rules: vec![],
        key_names: vec![],
        current: vec![],
        preset: None,
        tunables: vec![TunableState {
            id: "dof".into(),
            setting: "Depth of field".into(),
            menu: "m".into(),
            now: "On".into(),
            change_to: Some("Off".into()),
            gain: "g".into(),
            cost: "c".into(),
        }],
        fps_cap: None,
        unreadable: vec![],
        has_fps_limit: false,
        api: Some("dx11".into()),
        proton: true,
        display_res: None,
        display_hz: Some(60.0),
        ..Default::default()
    };
    let mut o = snap();
    o.connected = true;
    o.fps = Some(60.0);
    let t = TestResult {
        gpu_avg: Some(97.0),
        output_total: 8000,
        render_total: 8000,
        seconds: 130.0,
        game_running: Some("Cities: Skylines II".into()),
        ..Default::default()
    };
    let st = Settings {
        monitor_hz: 480,
        ..Settings::default()
    };
    let a = analyze(&st, None, &[g], Some(&o), None, Some(&t), false);
    let i = a
        .issues
        .iter()
        .find(|i| i.id == "gpu_maxed")
        .expect("GPU maxed");
    assert!(
        !i.options.iter().any(|o| o.menu.contains("Video (Max FPS")),
        "no in-game cap for Cities"
    );
    let cap = i
        .options
        .iter()
        .find(|o| o.id == "cap")
        .expect("outside cap");
    if cfg!(not(windows)) {
        assert!(cap.changes[0].to.contains("DXVK_FRAME_RATE=120"));
    }
    assert!(i.options.iter().any(|o| o.id == "tune"));
    assert!(
        a.setup
            .game
            .iter()
            .any(|r| r.setting == "Game display mode" && r.why.contains("480"))
    );
}

#[test]
fn style_order() {
    let o = |id: &str| opt(id, id, "m", "g", "c");
    let opts = vec![o("cap"), o("upscale"), o("tune")];
    let mut st = Settings::default();
    st.apply_style(Style::Competitive);
    assert_eq!(
        style_pick(&st, &opts),
        "tune",
        "Competitive lowers graphics first"
    );
    st.apply_style(Style::Balanced);
    assert_eq!(style_pick(&st, &opts), "upscale");
    st.apply_style(Style::Cinematic);
    assert_eq!(style_pick(&st, &opts), "cap", "Cinematic caps first");
    // Nothing to lower: Competitive falls back to DLSS/FSR, then the cap.
    st.apply_style(Style::Competitive);
    assert_eq!(style_pick(&st, &[o("cap"), o("upscale")]), "upscale");
    assert_eq!(style_pick(&st, &[o("cap")]), "cap");
    assert!(unscored("gpu_near"));
}

#[test]
fn picture_for_bitrate() {
    assert_eq!(needed_kbps(1920, 1080, 60.0, "high", "H.264"), 6000);
    assert_eq!(
        best_height((2560, 1440), 6000, 60.0, "high", "H.264", 2160),
        (1920, 1080)
    );
    assert_eq!(
        best_height((2560, 1440), 6000, 60.0, "high", "H.264", 2160).1,
        1080
    );
    assert_eq!(
        best_height((2560, 1440), 12000, 60.0, "high", "H.264", 2160).1,
        1440,
        "1440p60 is fine at 12 Mbps"
    );
    assert_eq!(
        best_height((1920, 1080), 3500, 60.0, "high", "H.264", 2160).1,
        720
    );
    // Twitch, 1440p60 at 6000 kbps: suggest 1080p with Lanczos, never 30 FPS.
    let mut o = snap();
    o.output_res = Some((2560, 1440));
    let st = Settings::default();
    let a = analyze(&st, None, &[], Some(&o), None, None, false);
    let i = a
        .issues
        .iter()
        .find(|i| i.id == "resolution_bitrate")
        .expect("1440p at 6000 flagged");
    let d = i.options.iter().find(|o| o.suggested).unwrap();
    assert_eq!(d.id, "res_down");
    assert_eq!(d.changes[0].to, "1920x1080");
    assert!(d.changes.iter().any(|c| c.to.starts_with("Lanczos")));
    assert!(!i.options.iter().any(|o| o.name.contains("30")));
    assert!(
        i.options.iter().any(|o| o.id == "eb"),
        "Twitch: Enhanced Broadcasting offered"
    );
    assert_eq!(a.recommended_output, "1080p60 · 6000 kbps");
    let row = a
        .setup
        .obs
        .iter()
        .find(|r| r.setting.starts_with("Output"))
        .unwrap();
    assert_ne!(
        row.tag,
        Tag::Keep,
        "the output row isn't 'Keep' while it's too big"
    );
    // 1080p60 at 6000 is fine.
    assert!(!quality_tests::ids(&snap()).contains(&"resolution_bitrate".to_string()));
    // NVENC options: with GPU headroom in the test, the slowest preset and full two-pass.
    let mut o = snap();
    o.enc_multipass = "qres".into();
    o.enc_tune = "ll".into();
    let t = TestResult {
        gpu_avg: Some(49.0),
        output_total: 8000,
        seconds: 130.0,
        ..Default::default()
    };
    let a = analyze(&st, None, &[], Some(&o), None, Some(&t), false);
    let q = a
        .issues
        .iter()
        .find(|i| i.id == "enc_quality")
        .expect("quality options");
    let ch = &q.options[0].changes;
    assert!(
        ch.iter()
            .any(|c| c.setting == "Preset" && c.to.starts_with("P7"))
    );
    assert!(
        ch.iter()
            .any(|c| c.setting == "Multipass Mode" && c.to.contains("Full"))
    );
    assert!(
        ch.iter()
            .any(|c| c.setting == "Tuning" && c.to == "High Quality")
    );
    // A busy GPU gets the lighter options.
    let t = TestResult {
        gpu_avg: Some(97.0),
        output_total: 8000,
        seconds: 130.0,
        ..Default::default()
    };
    let a = analyze(&st, None, &[], Some(&o), None, Some(&t), false);
    let q = a.issues.iter().find(|i| i.id == "enc_quality").unwrap();
    assert!(!q.options[0].changes.iter().any(|c| c.to.starts_with("P7")));
    // Audio
    let mut o = snap();
    o.audio_kbps = Some(96);
    o.sample_rate = Some(32000);
    let v = quality_tests::ids(&o);
    assert!(v.contains(&"audio_bitrate".to_string()) && v.contains(&"sample_rate".to_string()));
    // 44.1 kHz is YouTube's own recommendation, so it is not flagged.
    o.sample_rate = Some(44100);
    assert!(!quality_tests::ids(&o).contains(&"sample_rate".to_string()));
}

#[test]
fn p6_is_fine_and_changes_are_named() {
    let mut o = snap();
    o.preset = "p6".into();
    o.enc_multipass = "fullres".into();
    let t = TestResult {
        gpu_avg: Some(43.0),
        output_total: 8000,
        seconds: 130.0,
        ..Default::default()
    };
    let a = analyze(
        &Settings::default(),
        None,
        &[],
        Some(&o),
        None,
        Some(&t),
        false,
    );
    assert!(
        !a.issues.iter().any(|i| i.id == "enc_quality"),
        "P6 with full two-pass needs nothing"
    );
    let row = a.setup.obs.iter().find(|r| r.setting == "Preset").unwrap();
    assert_eq!(row.tag, Tag::Keep);
    let mut n = o.clone();
    n.preset = "p7".into();
    n.bitrate_kbps = Some(8000);
    let d = o.enc_settings().changes_to(&n.enc_settings());
    assert!(d.contains(&"Preset P6 → P7".to_string()), "{d:?}");
    assert!(
        d.iter()
            .any(|x| x.starts_with("Bitrate (kbps) 6000 → 8000"))
    );
}

#[test]
fn plugin_outputs_and_encode_budget() {
    use crate::obs::{OutputInfo, SourceRecordInfo, classify_output};
    assert_eq!(classify_output("rtmp_output", "adv_stream").0, "Stream");
    assert_eq!(
        classify_output("rtmp_output", "multi-rtmp YouTube 1"),
        (
            "Extra stream (YouTube)".to_string(),
            true,
            Some("YouTube".to_string())
        )
    );
    assert_eq!(
        classify_output("rtmp_output", "vertical_canvas_stream").0,
        "Vertical canvas stream"
    );
    assert_eq!(
        classify_output("ffmpeg_muxer", "Source Record 3").0,
        "Source Record"
    );
    // A 1-chip card running stream + separate recording + vertical stream + a Source Record.
    let mut o = snap();
    o.recording_uses_stream_settings = Some(false);
    o.rec_encoder_kind = "NVIDIA NVENC".into();
    o.outputs = vec![OutputInfo {
        kind: "rtmp_output".into(),
        label: "Vertical canvas stream".into(),
        plugin: true,
        ..Default::default()
    }];
    o.source_records = vec![SourceRecordInfo {
        mode: "Always".into(),
        encoder: "CPU (x264)".into(),
        enabled: true,
        bitrate_kbps: None,
    }];
    let list = encode_list(&o, 0);
    assert_eq!(list.len(), 4, "{list:?}");
    let hw = crate::hardware::HardwareInfo {
        os: String::new(),
        os_family: "Linux",
        kernel: String::new(),
        session: String::new(),
        cpu: String::new(),
        cpu_physical_cores: None,
        cpu_threads: 16,
        ram_gb: 32.0,
        gpus: vec![crate::hardware::Gpu {
            name: "NVIDIA GeForce RTX 3060".into(),
            vendor: crate::hardware::Vendor::Nvidia,
            vram_mb: None,
            driver: None,
        }],
        encoders: vec!["NVIDIA NVENC".into()],
        notes: vec![],
    };
    let a = analyze(
        &Settings::default(),
        Some(&hw),
        &[],
        Some(&o),
        None,
        None,
        false,
    );
    let i = a
        .issues
        .iter()
        .find(|i| i.id == "encode_budget")
        .expect("3 GPU encodes on 1 chip");
    assert!(i.title.contains("3 GPU encodes"));
    assert!(
        a.issues.iter().any(|i| i.id == "cpu_encodes"),
        "Source Record on x264 flagged"
    );
}

#[test]
fn several_platforms() {
    let hw = |gpu: &str| crate::hardware::HardwareInfo {
        os: String::new(),
        os_family: "Linux",
        kernel: String::new(),
        session: String::new(),
        cpu: String::new(),
        cpu_physical_cores: None,
        cpu_threads: 16,
        ram_gb: 32.0,
        gpus: vec![crate::hardware::Gpu {
            name: gpu.into(),
            vendor: crate::hardware::Vendor::Nvidia,
            vram_mb: None,
            driver: None,
        }],
        encoders: vec!["NVIDIA NVENC".into()],
        notes: vec![],
    };
    let st = Settings {
        platforms: vec!["Twitch".into(), "YouTube".into()],
        multistream_how: "plugin".into(),
        ..Default::default()
    };
    let mut o = snap();
    o.base_res = Some((2560, 1440));
    o.output_res = Some((1920, 1080));
    o.recording_uses_stream_settings = Some(false);
    o.rec_encoder_kind = "NVIDIA NVENC".into();
    // RTX 5090: 3 chips for stream + recording + YouTube.
    let big = hw("NVIDIA GeForce RTX 5090");
    let a = analyze(&st, Some(&big), &[], Some(&o), None, None, false);
    let i = a.issues.iter().find(|i| i.id == "multistream").unwrap();
    let s = i.options.iter().find(|o| o.suggested).unwrap();
    assert_eq!(s.id, "separate");
    assert!(
        s.changes
            .iter()
            .any(|c| c.setting == "YouTube" && c.to.starts_with("1440p60") && c.to.contains("AV1")),
        "{:?}",
        s.changes
    );
    // RTX 3060: one chip already busy with stream + recording: share.
    let a = analyze(
        &st,
        Some(&hw("NVIDIA GeForce RTX 3060")),
        &[],
        Some(&o),
        None,
        None,
        false,
    );
    assert_eq!(
        a.issues
            .iter()
            .find(|i| i.id == "multistream")
            .unwrap()
            .options
            .iter()
            .find(|o| o.suggested)
            .unwrap()
            .id,
        "shared"
    );
    // A slow connection: a restream service.
    let net = crate::network::NetResult {
        ok: true,
        avg_mbps: 9.0,
        low_mbps: 8.0,
        high_mbps: 10.0,
        steadiness: 0.9,
        ..Default::default()
    };
    let a = analyze(&st, Some(&big), &[], Some(&o), Some(&net), None, false);
    assert_eq!(
        a.issues
            .iter()
            .find(|i| i.id == "multistream")
            .unwrap()
            .options
            .iter()
            .find(|o| o.suggested)
            .unwrap()
            .id,
        "service"
    );
}
