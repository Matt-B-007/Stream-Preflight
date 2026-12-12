// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

pub(super) fn snap() -> ObsSnapshot {
    ObsSnapshot {
        connected: true,
        output_mode: "Advanced".into(),
        encoder_raw: "obs_nvenc_h264_tex".into(),
        encoder_kind: "NVIDIA NVENC".into(),
        rate_control: "CBR".into(),
        preset: "p5".into(),
        keyint_sec: Some(2),
        scale_type: "bicubic".into(),
        base_res: Some((2560, 1440)),
        output_res: Some((1920, 1080)),
        fps: Some(60.0),
        bitrate_kbps: Some(6000),
        ..Default::default()
    }
}

pub(super) fn ids(o: &ObsSnapshot) -> Vec<String> {
    let st = Settings::default();
    analyze(&st, None, &[], Some(o), None, None, false)
        .issues
        .into_iter()
        .map(|i| i.id)
        .collect()
}

#[test]
fn good_settings_raise_nothing() {
    let i = ids(&snap());
    for id in ["rate_control", "keyframes", "preset", "downscale"] {
        assert!(
            !i.contains(&id.to_string()),
            "{id} flagged on good settings"
        );
    }
}

#[test]
fn bad_settings_are_flagged() {
    let mut o = snap();
    o.rate_control = "CQP".into();
    o.keyint_sec = Some(0);
    o.ignore_recommended = Some(true);
    o.preset = "p1".into();
    o.scale_type = "bilinear".into();
    let i = ids(&o);
    for id in ["rate_control", "keyframes", "preset", "downscale"] {
        assert!(i.contains(&id.to_string()), "{id} not flagged");
    }
}

#[test]
fn simple_mode_is_not_flagged_for_rate_or_keyframes() {
    let mut o = snap();
    o.output_mode = "Simple".into();
    o.rate_control = "CBR".into();
    o.keyint_sec = Some(2);
    let i = ids(&o);
    assert!(!i.contains(&"rate_control".to_string()) && !i.contains(&"keyframes".to_string()));
}

#[test]
fn recording_checks() {
    let mut o = snap();
    o.rec_encoder_raw = "obs_nvenc_h264_tex".into();
    o.rec_encoder_kind = "NVIDIA NVENC".into();
    o.rec_preset = "p7".into();
    o.rec_format = "mp4".into();
    o.obs_version = "31.0.2".into();
    o.multitrack = Some(true);
    o.disk_free_mb = Some(2000.0);
    let i = ids(&o);
    for id in ["rec_encoder", "rec_format", "multitrack", "disk_space"] {
        assert!(i.contains(&id.to_string()), "{id} not flagged: {i:?}");
    }
    // Enhanced Broadcasting sets bitrate/preset itself, so those checks step aside.
    o.rate_control = "VBR".into();
    assert!(!ids(&o).contains(&"rate_control".to_string()));
}

#[test]
fn shared_recording_is_fine() {
    let mut o = snap();
    o.rec_format = "hybrid_mp4".into();
    o.disk_free_mb = Some(500_000.0);
    let i = ids(&o);
    for id in ["rec_encoder", "rec_format", "disk_space", "multitrack"] {
        assert!(!i.contains(&id.to_string()), "{id} flagged on a good setup");
    }
}

#[test]
fn places_and_presets() {
    assert_eq!(place_of("gpu_maxed"), Place::Game);
    assert_eq!(place_of("disk_space"), Place::Pc);
    assert_eq!(place_of("keyframes"), Place::Obs);
    assert!(preset_rank("p7") > preset_rank("p4"));
    assert_eq!(preset_rank("veryfast"), Some(3));
    assert_eq!(
        crate::hardware::nvenc_chips("NVIDIA GeForce RTX 4090"),
        Some(2)
    );
    assert_eq!(
        crate::hardware::nvenc_chips("NVIDIA GeForce RTX 4070"),
        Some(1)
    );
    assert_eq!(crate::hardware::nvenc_chips("AMD Radeon RX 7800 XT"), None);
}

/// Recreates the build 5 report: RTX 5090 at 98%, OBS kept up, game not
/// recognised, only a mic in OBS, separate HEVC recording, Hybrid MOV.
#[test]
fn build5_report_case() {
    let mut o = snap();
    o.connected = true;
    o.keyint_sec = Some(0);
    o.rec_encoder_raw = "obs_nvenc_hevc_tex".into();
    o.rec_encoder_kind = "NVIDIA NVENC".into();
    o.rec_preset = "p5".into();
    o.rec_format = "hybrid_mov".into();
    o.recording_uses_stream_settings = Some(false);
    o.audio = vec![crate::obs::AudioInput {
        name: String::new(),
        kind: "pulse_input_capture".into(),
        role: "mic".into(),
        muted: Some(false),
        volume_db: Some(0.0),
        device: String::new(),
    }];
    let t = TestResult {
        gpu_avg: Some(97.6),
        output_total: 8158,
        output_skipped: 2,
        render_total: 8158,
        render_skipped: 2,
        mic_db: Some(-47.0),
        cpu_avg: 18.0,
        seconds: 137.0,
        ..Default::default()
    };
    let st = Settings {
        monitor_hz: 480,
        ..Settings::default()
    };
    let a = analyze(&st, None, &[], Some(&o), None, Some(&t), true);
    let get = |id: &str| a.issues.iter().find(|i| i.id == id);
    let g = get("gpu_maxed").expect("GPU at 98% must be shown even after a settings change");
    assert_eq!(g.priority, Priority::Medium, "OBS kept up, so not High");
    assert!(
        g.options.iter().any(|o| o.name.contains("120")),
        "60 FPS stream: cap at 120, not half of 480 Hz"
    );
    assert!(get("no_game_audio").is_some());
    assert!(get("mic_quiet").is_some());
    assert!(
        get("recording_mismatch").is_none(),
        "separate GPU recording is fine; the Test step offers stream + record"
    );
    assert!(get("rec_format").is_none(), "Hybrid MOV is crash-safe");
    let kf = a
        .recommended
        .iter()
        .find(|r| r.setting == "Keyframe interval")
        .unwrap();
    assert!(!kf.ok, "auto keyframes: row and issue must agree");
}

#[test]
fn cap_targets() {
    assert_eq!(cap_target(480, Some(60.0), Style::Balanced, None), 120);
    assert_eq!(cap_target(480, Some(30.0), Style::Balanced, None), 60);
    assert_eq!(cap_target(144, Some(60.0), Style::Competitive, None), 144);
    assert_eq!(
        cap_target(480, Some(60.0), Style::Competitive, Some(150.0)),
        120
    );
    assert_eq!(cap_target(480, Some(60.0), Style::Balanced, Some(95.0)), 72);
}

/// The user's real Cyberpunk settings (Nov 14): capped at 240 on a 480 Hz
/// monitor, Custom preset, GPU maxed. The cap never kicks in, so the fix
/// is a lower cap with exact values, then the heavy settings.
#[test]
fn cyberpunk_custom_cap_too_high() {
    use crate::games::*;
    let g = GameResult {
        id: "cyberpunk2077".into(),
        name: "Cyberpunk 2077".into(),
        load: "gpu".into(),
        profile_version: 4,
        verified: String::new(),
        installed: true,
        install_hint: String::new(),
        running: true,
        platform_note: None,
        files: vec![],
        findings: vec![],
        unmatched_rules: vec![],
        key_names: vec![],
        current: vec![CurrentSetting {
            rule_id: "fps_uncapped".into(),
            setting: "FPS limit".into(),
            effect: "uncapped_fps".into(),
            menu: "Cyberpunk 2077 › Settings › Video › Maximum FPS".into(),
            value: "240".into(),
            flagged: false,
            change_to: None,
            gain: None,
            cost: None,
        }],
        preset: Some(PresetState {
            setting: "Quick preset".into(),
            menu: "m".into(),
            value: "Custom".into(),
            custom: true,
            lower: None,
        }),
        tunables: vec![
            TunableState {
                id: "ssr".into(),
                setting: "Screen Space Reflections Quality".into(),
                menu: "m".into(),
                now: "Ultra".into(),
                change_to: Some("High".into()),
                gain: "g".into(),
                cost: "c".into(),
            },
            TunableState {
                id: "fog".into(),
                setting: "Volumetric Fog Resolution".into(),
                menu: "m".into(),
                now: "Ultra".into(),
                change_to: Some("High".into()),
                gain: "g".into(),
                cost: "c".into(),
            },
        ],
        fps_cap: Some(240),
        unreadable: vec![],
        has_fps_limit: true,
        api: Some("dx12".into()),
        proton: true,
        display_res: None,
        display_hz: None,
        ..Default::default()
    };
    let mut o = snap();
    o.connected = true;
    o.fps = Some(60.0);
    let t = TestResult {
        gpu_avg: Some(97.0),
        output_total: 8000,
        output_skipped: 2,
        render_total: 8000,
        seconds: 130.0,
        game_running: Some("Cyberpunk 2077".into()),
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
    let cap = i
        .options
        .iter()
        .find(|o| o.id == "cap")
        .expect("lower the cap");
    assert!(cap.suggested);
    assert_eq!(cap.changes[0].now.as_deref(), Some("240"));
    assert_eq!(cap.changes[0].to, "120");
    let tune = i
        .options
        .iter()
        .find(|o| o.id == "tune")
        .expect("heavy settings for Custom");
    assert_eq!(tune.changes.len(), 2);
    assert!(!i.options.iter().any(|o| o.name.contains("one step")));
    // Your setup shows the same change, from the same list.
    let row = a
        .setup
        .game
        .iter()
        .find(|r| r.setting == "FPS limit")
        .unwrap();
    assert_eq!(
        (row.now.as_str(), row.suggested.as_str(), row.tag),
        ("240", "120", Tag::Change)
    );
    assert!(a.smoothness.is_some());
}

/// Build 7 report: GPU ~70% for a minute then 97% for 40 s (avg 84%).
#[test]
fn gpu_maxed_by_time_not_average() {
    let o = snap();
    let mut samples = Vec::new();
    for i in 0..136 {
        samples.push(crate::hardware::Sample {
            t: i as f32,
            cpu: 30.0,
            gpu: Some(if i < 90 { 72.0 } else { 97.0 }),
            ..Default::default()
        });
    }
    let t = TestResult {
        samples,
        gpu_avg: Some(84.0),
        output_total: 8068,
        output_skipped: 2,
        render_total: 8068,
        render_skipped: 2,
        seconds: 136.0,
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
    let g = a
        .issues
        .iter()
        .find(|i| i.id == "gpu_maxed")
        .expect("maxed for a third of the test must be flagged");
    assert!(g.title.contains("% of the test"), "{}", g.title);
}

#[test]
fn game_audio_unknown_without_obs() {
    let mut o = snap();
    o.connected = false;
    o.audio.clear();
    let a = analyze(&Settings::default(), None, &[], Some(&o), None, None, false);
    let r = a
        .setup
        .obs
        .iter()
        .find(|r| r.setting == "Game audio")
        .unwrap();
    assert_eq!(r.tag, Tag::Unknown);
    assert_eq!(r.now, "Unknown");
    o.connected = true;
    let a = analyze(&Settings::default(), None, &[], Some(&o), None, None, false);
    let r = a
        .setup
        .obs
        .iter()
        .find(|r| r.setting == "Game audio")
        .unwrap();
    assert_eq!(r.now, "None");
    assert_ne!(r.tag, Tag::Unknown);
}

#[test]
fn encoder_lag_advice_fits_the_encoder() {
    let t = TestResult {
        output_total: 1000,
        output_skipped: 20,
        render_total: 1000,
        seconds: 120.0,
        ..Default::default()
    };
    let first = |raw: &str| {
        let mut o = snap();
        o.encoder_raw = raw.into();
        o.encoder_kind = crate::obs::encoder_kind(raw).into();
        let a = analyze(
            &Settings::default(),
            None,
            &[],
            Some(&o),
            None,
            Some(&t),
            false,
        );
        let i = a.issues.iter().find(|i| i.id == "encoder_lag").unwrap();
        i.options[0].name.clone()
    };
    assert_eq!(first("obs_nvenc_h264_tex"), "Use a faster encoder preset");
    assert_eq!(
        first("obs_x264"),
        "Use your GPU encoder, or a faster preset"
    );
}

#[test]
fn preset_words_match_everywhere() {
    assert_eq!(nvenc_preset_words(None, false), "P6 or P7");
    assert_eq!(
        nvenc_preset_words(Some("SHRED A BILLION"), false),
        "P6 or P7 (P5 for SHRED A BILLION)"
    );
    assert_eq!(nvenc_preset_words(Some("X"), true), "P5");
}

#[test]
fn setup_view_covers_every_issue() {
    let mut o = snap();
    o.rate_control = "VBR".into();
    o.audio = vec![crate::obs::AudioInput {
        name: String::new(),
        kind: "pulse_input_capture".into(),
        role: "mic".into(),
        muted: Some(false),
        volume_db: None,
        device: String::new(),
    }];
    let t = TestResult {
        gpu_avg: Some(97.0),
        output_total: 1000,
        output_skipped: 20,
        render_total: 1000,
        seconds: 120.0,
        hogs: vec![crate::hardware::Hog {
            label: "Dropbox".into(),
            cpu: 30.0,
        }],
        ..Default::default()
    };
    let mut st = Settings::default();
    st.kept_issues.push("rate_control".into());
    let a = analyze(&st, None, &[], Some(&o), None, Some(&t), false);
    let rows: Vec<&SetupRow> = a
        .setup
        .obs
        .iter()
        .chain(a.setup.game.iter())
        .chain(a.setup.pc.iter())
        .collect();
    for i in &a.issues {
        assert!(
            rows.iter()
                .any(|r| r.issue_id.as_deref() == Some(i.id.as_str())),
            "issue {} has no row",
            i.id
        );
    }
    let rc = a
        .setup
        .obs
        .iter()
        .find(|r| r.setting == "Rate control")
        .unwrap();
    assert_eq!(rc.tag, Tag::Kept);
    assert!(a.setup.summary.contains("change"), "{}", a.setup.summary);
    assert!(!a.verdict.is_empty());
}

#[test]
fn no_downscale_issue_when_not_shrinking() {
    let mut o = snap();
    o.base_res = Some((1920, 1080));
    o.scale_type = "bilinear".into();
    assert!(!ids(&o).contains(&"downscale".to_string()));
}
