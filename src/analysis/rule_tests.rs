// SPDX-License-Identifier: GPL-3.0-or-later
//! One test per rule: it fires when it should and stays quiet when it
//! shouldn't. Rules tested elsewhere aren't repeated here.

use super::quality_tests::snap;
use super::*;
use crate::livetest::TestResult;

fn run(
    st: &Settings,
    hw: Option<&HardwareInfo>,
    o: Option<&ObsSnapshot>,
    net: Option<&NetResult>,
    t: Option<&TestResult>,
) -> Vec<String> {
    analyze(st, hw, &[], o, net, t, false)
        .issues
        .into_iter()
        .map(|i| i.id)
        .collect()
}

/// A setup with a mic and Desktop Audio, as most streamers have.
fn snap_audio() -> ObsSnapshot {
    let mut o = snap();
    o.audio = vec![
        crate::obs::AudioInput {
            name: "Mic".into(),
            kind: "pulse_input_capture".into(),
            role: "mic".into(),
            muted: Some(false),
            volume_db: Some(0.0),
            device: "default".into(),
        },
        desktop("default"),
    ];
    o
}

fn with_test(t: &TestResult) -> Vec<String> {
    run(
        &Settings::default(),
        None,
        Some(&snap_audio()),
        None,
        Some(t),
    )
}

fn test() -> TestResult {
    TestResult {
        seconds: 130.0,
        cpu_avg: 40.0,
        gpu_avg: Some(60.0),
        output_total: 7800,
        render_total: 7800,
        ..Default::default()
    }
}

fn has(v: &[String], id: &str) -> bool {
    v.iter().any(|x| x == id)
}

/// Every rule Preflight can raise has a plain heading for its fix.
#[test]
fn every_rule_has_a_plain_heading() {
    // Every file of the analysis (not the tests), where the rules are raised.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/analysis");
    let mut src = String::new();
    for e in std::fs::read_dir(&dir).expect("src/analysis") {
        let p = e.expect("a file in src/analysis").path();
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.ends_with(".rs") && !name.ends_with("_tests.rs") {
            src += &std::fs::read_to_string(&p).expect("readable");
        }
    }
    let mut ids: Vec<&str> = src
        .split("id: \"")
        .skip(1)
        .filter_map(|r| r.split_once("\".into()").map(|x| x.0))
        .filter(|id| {
            id.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    assert!(ids.len() >= 40, "found only {} rules", ids.len());
    // Game-specific ones are worded by their game profile.
    let game = ["cyberpunk2077", "cities_skylines_2", "dof", "fog", "ssr"];
    for id in ids.iter().filter(|i| !game.contains(i)) {
        assert!(
            goal_of(id).is_some(),
            "{id} has no plain heading in goal_of"
        );
    }
}

#[test]
fn audio_balance_only_when_the_mic_is_under_the_game() {
    let mut t = test();
    t.mic_db = Some(-30.0);
    t.desktop_db = Some(-12.0);
    assert!(has(&with_test(&t), "audio_balance"));
    t.mic_db = Some(-14.0);
    t.desktop_db = Some(-16.0);
    assert!(!has(&with_test(&t), "audio_balance"));
}

#[test]
fn heat_only_when_hot() {
    let mut t = test();
    t.gpu_temp_max = Some(91.0);
    assert!(has(&with_test(&t), "heat"));
    t.gpu_temp_max = Some(70.0);
    assert!(!has(&with_test(&t), "heat"));
}

#[test]
fn background_programs_from_the_test() {
    let mut t = test();
    t.hogs = vec![crate::hardware::Hog {
        label: "Steam (downloads and updates use bandwidth)".into(),
        cpu: 40.0,
    }];
    assert!(has(&with_test(&t), "hogs"));
    assert!(!has(&with_test(&test()), "hogs"));
}

#[test]
fn old_obs_versions() {
    let mut o = snap();
    o.obs_version = "29.1.3".into();
    assert!(has(&quality_tests::ids(&o), "obs_old"));
    o.obs_version = "31.0.2".into();
    assert!(!has(&quality_tests::ids(&o), "obs_old"));
}

fn desktop(device: &str) -> crate::obs::AudioInput {
    crate::obs::AudioInput {
        name: "Desktop Audio".into(),
        kind: "pulse_output_capture".into(),
        role: "desktop".into(),
        muted: Some(false),
        volume_db: Some(0.0),
        device: device.into(),
    }
}

#[test]
fn game_sound_captured_twice() {
    let mut o = snap_audio();
    o.audio.push(desktop("default"));
    assert!(has(&quality_tests::ids(&o), "double_desktop_audio"));
    // A second one on another device is fine.
    let mut o = snap_audio();
    o.audio.push(desktop("hdmi"));
    assert!(!has(&quality_tests::ids(&o), "double_desktop_audio"));
    // Muted doesn't count.
    let mut o = snap_audio();
    let mut m = desktop("default");
    m.muted = Some(true);
    o.audio.push(m);
    assert!(!has(&quality_tests::ids(&o), "double_desktop_audio"));
}

fn source(label: &str) -> crate::obs::SourceInfo {
    crate::obs::SourceInfo {
        name: label.into(),
        kind: String::new(),
        kind_label: label.into(),
        enabled: true,
    }
}

#[test]
fn display_capture_only_without_game_capture() {
    let mut o = snap();
    o.sources = vec![source("Display capture")];
    assert!(has(&quality_tests::ids(&o), "display_capture"));
    o.sources.push(source("Game capture"));
    assert!(!has(&quality_tests::ids(&o), "display_capture"));
}

#[test]
fn platform_bitrate_limits() {
    // Checked with the upload test, against a fast connection.
    let fast = net(80.0, 75.0, 0.95);
    let mut st = Settings::default();
    let mut o = snap();
    st.platform = crate::config::Platform::Twitch;
    o.bitrate_kbps = Some(9000);
    assert!(has(
        &run(&st, None, Some(&o), Some(&fast), None),
        "bitrate_platform"
    ));
    // Without an upload test too (turned off, or the server can't be reached).
    assert!(has(
        &run(&st, None, Some(&o), None, None),
        "bitrate_platform"
    ));
    o.bitrate_kbps = Some(6000);
    assert!(!has(
        &run(&st, None, Some(&o), Some(&fast), None),
        "bitrate_platform"
    ));
    // YouTube's 1080p60 recommendation is 17000 kbps for H.264 (checked December 2026).
    st.platform = crate::config::Platform::YouTube;
    o.bitrate_kbps = Some(15000);
    assert!(!has(
        &run(&st, None, Some(&o), Some(&fast), None),
        "bitrate_platform"
    ));
    assert_eq!(crate::network::limits(st.platform).max_kbps_1080p60, 17000);
    assert_eq!(platform_target("YouTube", 1080, 60, &[]).1, 17000);
    assert_eq!(
        platform_target("YouTube", 1080, 60, &["AV1".into()]).1,
        12000
    );
    assert_eq!(platform_target("Twitch", 1080, 60, &[]).1, 6000);
    assert_eq!(platform_target("Kick", 1080, 60, &[]).1, 8000);
}

fn net(avg: f32, low: f32, steady: f32) -> NetResult {
    NetResult {
        ok: true,
        avg_mbps: avg,
        low_mbps: low,
        high_mbps: avg * 1.1,
        steadiness: steady,
        samples_mbps: vec![avg; 8],
        seconds: 8.0,
        ..Default::default()
    }
}

#[test]
fn upload_too_slow_or_unsteady() {
    let st = Settings::default();
    let o = snap();
    // 6000 kbps needs more than a 5 Mbps upload.
    let slow = net(5.0, 4.5, 0.9);
    assert!(has(
        &run(&st, None, Some(&o), Some(&slow), None),
        "bitrate_network"
    ));
    let fast = net(50.0, 45.0, 0.9);
    let v = run(&st, None, Some(&o), Some(&fast), None);
    assert!(
        !has(&v, "bitrate_network") && !has(&v, "net_unsteady"),
        "{v:?}"
    );
    // Enough on average, but it swings: a separate, lighter warning.
    let shaky = net(30.0, 12.0, 0.4);
    assert!(has(
        &run(&st, None, Some(&o), Some(&shaky), None),
        "net_unsteady"
    ));
}

#[test]
fn cpu_encoding_when_a_gpu_encoder_exists() {
    let st = Settings::default();
    let mut o = snap();
    o.encoder_raw = "obs_x264".into();
    o.encoder_kind = "CPU (x264)".into();
    o.preset = "veryfast".into();
    let pc = |encoders: Vec<String>| HardwareInfo {
        os: String::new(),
        os_family: "Linux",
        kernel: String::new(),
        session: String::new(),
        cpu: String::new(),
        cpu_physical_cores: None,
        cpu_threads: 8,
        ram_gb: 16.0,
        gpus: vec![],
        encoders,
        notes: vec![],
    };
    let hw = pc(vec!["NVIDIA NVENC".into()]);
    assert!(has(&run(&st, Some(&hw), Some(&o), None, None), "encoder"));
    let none = pc(vec![]);
    assert!(!has(
        &run(&st, Some(&none), Some(&o), None, None),
        "encoder"
    ));
}

#[test]
fn replay_buffer_with_its_own_encoder() {
    let mut o = snap();
    o.replay_active = true;
    o.rec_encoder_raw = "obs_nvenc_h264_tex".into();
    o.rec_encoder_kind = "NVIDIA NVENC".into();
    assert!(has(&quality_tests::ids(&o), "replay_buffer"));
    // Sharing the stream's encoder costs nothing extra.
    o.rec_encoder_raw.clear();
    o.rec_encoder_kind.clear();
    assert!(!has(&quality_tests::ids(&o), "replay_buffer"));
}

#[test]
fn busy_encoder_in_the_test() {
    let mut t = test();
    t.enc_avg = Some(92.0);
    assert!(has(&with_test(&t), "enc_load"));
    t.enc_avg = Some(40.0);
    assert!(!has(&with_test(&t), "enc_load"));
}

/// Every rule's fix names where to change it, and the suggested option
/// is one of its options.
#[test]
fn fixes_say_where_and_suggest_one_of_their_options() {
    let mut o = snap_audio();
    o.rate_control = "CQP".into();
    o.keyint_sec = Some(0);
    o.preset = "p1".into();
    o.scale_type = "bilinear".into();
    o.replay_active = true;
    o.rec_encoder_raw = "obs_nvenc_h264_tex".into();
    o.rec_encoder_kind = "NVIDIA NVENC".into();
    o.rec_format = "mp4".into();
    o.obs_version = "29.0.0".into();
    o.sources = vec![source("Display capture")];
    o.audio.push(desktop("default"));
    let mut t = test();
    t.gpu_temp_max = Some(92.0);
    t.enc_avg = Some(95.0);
    t.mic_db = Some(-35.0);
    t.desktop_db = Some(-10.0);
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
        a.issues.len() >= 10,
        "{:?}",
        a.issues.iter().map(|i| &i.id).collect::<Vec<_>>()
    );
    for i in &a.issues {
        assert!(
            !i.title.is_empty() && !i.why.is_empty(),
            "{} has no words",
            i.id
        );
        assert!(!i.options.is_empty(), "{} has no options", i.id);
        assert!(
            i.options.iter().filter(|x| x.suggested).count() <= 1,
            "{} suggests more than one option",
            i.id
        );
        for x in &i.options {
            assert!(
                !x.name.is_empty() && !x.menu.is_empty(),
                "{}: option {} says nothing",
                i.id,
                x.id
            );
        }
    }
}

#[test]
fn a_stream_that_dropped_frames_lowers_the_bitrate() {
    let st = Settings::default();
    let mut o = snap();
    let past = PastUpload {
        set_kbps: 6000,
        fits_kbps: 4500,
        dropped: 0.01,
    };
    let look = |o: &ObsSnapshot, past: Option<PastUpload>| {
        let a = analyze_all(&Ctx {
            st: &st,
            hw: None,
            games: &[],
            obs: Some(o),
            net: None,
            test: None,
            gpu_changed: false,
            past,
        });
        let fix = a
            .issues
            .iter()
            .find(|i| i.id.starts_with("bitrate_p"))
            // It must not lower how smooth the last test ran.
            .filter(|i| !i.measured)
            .map(|i| (i.id.clone(), i.options[0].name.clone()));
        let row = a.recommended.iter().find(|r| r.setting == "Bitrate");
        (fix, row.map(|r| r.suggested.clone()).unwrap_or_default())
    };
    let is = |id: &str, name: &str| Some((id.to_string(), name.to_string()));
    // Fixes and Details give the same number.
    o.bitrate_kbps = Some(6000);
    assert_eq!(
        look(&o, Some(past.clone())),
        (
            is("bitrate_past", "Lower to 4500 kbps"),
            "up to 4500 kbps".into()
        )
    );
    // Above the platform's limit as well: the lowest one wins.
    o.bitrate_kbps = Some(9000);
    let high = PastUpload {
        fits_kbps: 7000,
        ..past.clone()
    };
    assert_eq!(
        look(&o, Some(high)).0,
        is("bitrate_past", "Lower to 6000 kbps")
    );
    // Already lowered, or a clean stream since: nothing to say.
    o.bitrate_kbps = Some(4500);
    assert_eq!(look(&o, Some(past)).0, None);
    o.bitrate_kbps = Some(6000);
    assert_eq!(look(&o, None).0, None);
}

#[test]
fn a_fix_headline_stands_on_its_own() {
    let t = |issue: &str, id: &str, name: &str| change_title(issue, &opt(id, name, "m", "g", "c"));
    for (issue, id, name, want) in [
        (
            "bitrate_past",
            "past_fits",
            "Lower to 4500 kbps",
            "Lower your bitrate to 4500 kbps",
        ),
        (
            "bitrate_network",
            "720",
            "4500 kbps at 720p",
            "Lower your bitrate to 4500 kbps at 720p",
        ),
        (
            "keyframes",
            "two",
            "Set it to 2 seconds",
            "Set the keyframe interval to 2 seconds",
        ),
        (
            "audio_bitrate",
            "a160",
            "Set it to 160 kbps",
            "Set your audio bitrate to 160 kbps",
        ),
        (
            "preset",
            "veryfast",
            "Use veryfast or faster",
            "Use the veryfast preset or faster",
        ),
        (
            "preset",
            "p5",
            "Use P5: Slow (Good Quality)",
            "Use P5: Slow (Good Quality)",
        ),
        (
            "downscale",
            "area",
            "Area",
            "Set the downscale filter to Area",
        ),
        ("rec_format", "mkv", "MKV", "Record in MKV"),
        ("gpu_maxed", "h_fog", "Fog to Medium", "Set Fog to Medium"),
        ("obs_old", "update", "Update OBS", "Update OBS"),
    ] {
        assert_eq!(t(issue, id, name), want);
    }
}
