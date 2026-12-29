// SPDX-License-Identifier: GPL-3.0-or-later
//! The parsers and rules, checked against real settings files.

mod basic {
    use super::super::*;

    #[test]
    fn all_profiles_load() {
        assert_eq!(profiles().len(), PROFILE_FILES.len());
    }

    #[test]
    fn cyberpunk_style_json() {
        let j = r#"{"version":3,"data":[{"group_name":"/graphics/raytracing","options":[{"name":"RayTracing","type":"Bool","value":true},{"name":"RayTracedPathTracing","value":false}]},{"group_name":"/graphics/dlss","options":[{"name":"DLSS","value":"Off"}]}]}"#;
        let m = parse("json", j).unwrap();
        assert_eq!(
            m.get("graphics/raytracing/RayTracing").map(|s| s.as_str()),
            Some("true")
        );
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "cyberpunk2077")
            .unwrap();
        let (f, _) = evaluate(&p.findings, &m);
        assert!(f.iter().any(|x| x.rule_id == "raytracing"));
        assert!(!f.iter().any(|x| x.rule_id == "pathtracing"));
    }

    #[test]
    fn fortnite_ini() {
        let t = "[ScalabilityGroups]\nsg.ShadowQuality=3\n[/Script/FortniteGame.FortGameUserSettings]\nFrameRateLimit=0.000000\nbUseVSync=False\n";
        let m = parse("ini", t).unwrap();
        let p = profiles().into_iter().find(|p| p.id == "fortnite").unwrap();
        let (f, _) = evaluate(&p.findings, &m);
        let ids: Vec<_> = f.iter().map(|x| x.rule_id.as_str()).collect();
        assert!(ids.contains(&"shadows"));
        assert!(ids.contains(&"fps_uncapped"));
        assert!(!ids.contains(&"vsync"));
    }

    #[test]
    fn kv_and_lines() {
        let m = parse(
            "kv",
            "\"video.cfg\"\n{\n\t\"setting.mat_vsync\"\t\t\"1\"\n}\n",
        )
        .unwrap();
        assert_eq!(m.get("setting.mat_vsync").map(|s| s.as_str()), Some("1"));
        let m2 = parse(
            "lines",
            "Graphics Settings\n{\n  \"vSync\": true,\n  depthOfField = false\n}\n",
        )
        .unwrap();
        assert_eq!(
            m2.get("Graphics Settings/vSync").map(|s| s.as_str()),
            Some("true")
        );
    }

    #[test]
    fn halo_value_version_pairs() {
        let j = r#"{"spec_control_vsync":{"value":0,"version":1},"spec_control_target_framerate":{"value":0,"version":2}}"#;
        let m = parse("json", j).unwrap();
        assert_eq!(m.get("spec_control_vsync").map(|s| s.as_str()), Some("0"));
        assert!(!m.contains_key("spec_control_vsync/version"));
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "halo_infinite")
            .unwrap();
        let (f, _) = evaluate(&p.findings, &m);
        let ids: Vec<_> = f.iter().map(|x| x.rule_id.as_str()).collect();
        assert!(!ids.contains(&"vsync"));
        assert!(ids.contains(&"fps_uncapped"));
    }

    #[test]
    fn cyberpunk_real_keys_no_duplicates() {
        let j = r#"{"version":3,"data":[
          {"group_name":"/graphics/raytracing","options":[
            {"name":"RayTracing","value":true},{"name":"RayTracedPathTracing","value":true},
            {"name":"RayTracedPathTracingForPhotoMode","value":true}]},
          {"group_name":"/graphics/presets","options":[
            {"name":"DLSS","value":"Quality"},{"name":"DLSS_NewSharpness","value":0.5},
            {"name":"FSR2","value":"Off"},{"name":"FSR3","value":"Off"},{"name":"FSR4","value":"Off"},{"name":"XESS","value":"Off"}]}]}"#;
        let m = parse("json", j).unwrap();
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "cyberpunk2077")
            .unwrap();
        let (f, _) = evaluate(&p.findings, &m);
        let keys: Vec<_> = f.iter().map(|x| x.key.as_str()).collect();
        let mut dedup = keys.clone();
        dedup.dedup();
        assert_eq!(keys.len(), dedup.len());
        assert!(
            f.iter()
                .any(|x| x.rule_id == "pathtracing" && x.key.ends_with("RayTracedPathTracing"))
        );
        assert!(
            f.iter()
                .any(|x| x.rule_id == "raytracing" && x.key.ends_with("/RayTracing"))
        );
        assert!(!f.iter().any(|x| x.rule_id == "upscaler_off"));
        // Path tracing only in photo mode must not count.
        let m2 = parse("json", r#"{"data":[{"group_name":"/graphics/raytracing","options":[{"name":"RayTracedPathTracing","value":false},{"name":"RayTracedPathTracingForPhotoMode","value":true}]}]}"#).unwrap();
        let (f2, _) = evaluate(&p.findings, &m2);
        assert!(!f2.iter().any(|x| x.rule_id == "pathtracing"));
    }

    #[test]
    fn linux_truncated_process_names() {
        assert!(process_matches("Cyberpunk2077.e", "cyberpunk2077.exe"));
        assert!(!process_matches("cyber", "cyberpunk2077.exe"));
    }
}

mod current_tests {
    use super::super::*;

    #[test]
    fn cyberpunk_fps_limit_and_values() {
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "cyberpunk2077")
            .unwrap();
        let mut s = BTreeMap::new();
        s.insert(
            "video/display/MaximumFPS_OnOff".to_string(),
            "true".to_string(),
        );
        s.insert(
            "video/display/MaximumFPS_Value".to_string(),
            "240".to_string(),
        );
        s.insert("video/display/VSync".to_string(), "false".to_string());
        s.insert(
            "graphics/raytracing/RayTracedPathTracing".to_string(),
            "true".to_string(),
        );
        s.insert("graphics/presets/DLSS".to_string(), "Quality".to_string());
        let (f, unmatched) = evaluate(&p.findings, &s);
        assert!(
            !unmatched.contains(&"fps_uncapped".to_string()),
            "FPS limit key must match now"
        );
        assert!(
            !f.iter().any(|x| x.rule_id == "fps_uncapped"),
            "capped at 240 is not uncapped"
        );
        let cur = current_settings(&p.findings, &s, &f);
        let fps = cur.iter().find(|c| c.rule_id == "fps_uncapped").unwrap();
        assert_eq!(fps.setting, "FPS limit");
        assert_eq!(fps.value, "240");
        let pt = cur.iter().find(|c| c.rule_id == "pathtracing").unwrap();
        assert_eq!(pt.value, "On");
        assert!(pt.flagged);
        let up = cur.iter().find(|c| c.rule_id == "upscaler_off").unwrap();
        assert!(up.value.contains("Quality"), "{}", up.value);
        // Uncapped
        s.insert(
            "video/display/MaximumFPS_OnOff".to_string(),
            "false".to_string(),
        );
        let (f, _) = evaluate(&p.findings, &s);
        assert!(f.iter().any(|x| x.rule_id == "fps_uncapped"));
        let cur = current_settings(&p.findings, &s, &f);
        assert_eq!(
            cur.iter()
                .find(|c| c.rule_id == "fps_uncapped")
                .unwrap()
                .value,
            "Off"
        );
    }
}

mod real_file_tests {
    use super::super::*;

    /// A real Cyberpunk 2077 settings file from a test PC (Nov 2026).
    #[test]
    fn cyberpunk_real_user_file() {
        let text = include_str!("../testdata/cyberpunk_usersettings.json");
        let m = parse("json", text).unwrap();
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "cyberpunk2077")
            .unwrap();
        let (f, unmatched) = evaluate(&p.findings, &m);
        assert!(
            unmatched.is_empty(),
            "every rule should find its setting: {unmatched:?}"
        );
        assert!(unreadable_of(&p, &m, &unmatched).is_empty());
        // Ray tracing is off; DLSS is on; capped at 240.
        assert!(!f.iter().any(|x| x.effect == "rt_on"));
        assert!(!f.iter().any(|x| x.rule_id == "upscaler_off"));
        assert!(!f.iter().any(|x| x.rule_id == "fps_uncapped"));
        assert_eq!(fps_cap_of(&p.findings, &m), Some(240));
        let cur = current_settings(&p.findings, &m, &f);
        assert_eq!(
            cur.iter().find(|c| c.rule_id == "vsync").unwrap().value,
            "Off"
        );
        let ps = preset_state(&p, &m).unwrap();
        assert!(ps.custom);
        assert_eq!(ps.value, "Custom");
        let t = tunable_states(&p, &m);
        let get = |id: &str| t.iter().find(|x| x.id == id).unwrap();
        assert_eq!(get("ssr").now, "Ultra");
        assert_eq!(get("ssr").change_to.as_deref(), Some("High"));
        assert_eq!(get("fog").change_to.as_deref(), Some("High"));
        assert_eq!(get("clouds").change_to.as_deref(), Some("High"));
        assert_eq!(get("cascaded").change_to.as_deref(), Some("Medium"));
        assert_eq!(pretty_value("BorderlessWindowed"), "Borderless windowed");
        assert_eq!(pretty_value("DLSS"), "DLSS");
        assert_eq!(pretty_value("UI-Settings-Video-QualitySetting-Off"), "Off");
    }

    /// Real Counter-Strike 2 files from a test PC (Nov 2026).
    #[test]
    fn cs2_real_files() {
        let mut m = parse("kv", include_str!("../testdata/cs2_video.txt")).unwrap();
        m.extend(parse("kv", include_str!("../testdata/cs2_user_convars.vcfg")).unwrap());
        m.extend(parse("kv", include_str!("../testdata/cs2_machine_convars.vcfg")).unwrap());
        let p = profiles().into_iter().find(|p| p.id == "cs2").unwrap();
        let (f, unmatched) = evaluate(&p.findings, &m);
        assert!(
            unreadable_of(&p, &m, &unmatched).is_empty(),
            "{:?}",
            unreadable_of(&p, &m, &unmatched)
        );
        assert_eq!(fps_cap_of(&p.findings, &m), Some(400));
        assert!(
            !f.iter().any(|x| x.effect == "uncapped_fps"
                || x.effect == "vsync_on"
                || x.effect == "heavy")
        );
        let cur = current_settings(&p.findings, &m, &f);
        assert!(cur.iter().any(|c| c.rule_id == "cmaa"), "CMAA2 shown");
        let rx = cur.iter().find(|c| c.rule_id == "reflex").unwrap();
        assert_eq!((rx.value.as_str(), rx.flagged), ("On", false));
        let t = tunable_states(&p, &m);
        let get = |id: &str| t.iter().find(|x| x.id == id).unwrap();
        assert_eq!(get("shadows").now, "Low");
        assert_eq!(get("ao").now, "Disabled");
        assert_eq!(get("particles").now, "Low");
        assert_eq!(get("shader").now, "Low");
        assert_eq!(get("textures").now, "Low");
        assert!(
            t.iter().all(|x| x.change_to.is_none()),
            "everything is already low"
        );
        assert_eq!(display_of(&p, &m).0.as_deref(), Some("2560x1440"));
        // Very High particles and High AO would be lowered.
        m.insert("setting.videocfg_particle_detail".into(), "3".into());
        m.insert("setting.videocfg_ao_detail".into(), "2".into());
        let t = tunable_states(&p, &m);
        assert_eq!(
            t.iter()
                .find(|x| x.id == "particles")
                .unwrap()
                .change_to
                .as_deref(),
            Some("Medium")
        );
        assert_eq!(
            t.iter()
                .find(|x| x.id == "ao")
                .unwrap()
                .change_to
                .as_deref(),
            Some("Disabled")
        );
    }

    #[test]
    fn preset_steps_down_and_main_switch() {
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "cyberpunk2077")
            .unwrap();
        let mut m = BTreeMap::new();
        m.insert(
            "graphics/presets/QuickPresets".to_string(),
            "Ultra".to_string(),
        );
        let ps = preset_state(&p, &m).unwrap();
        assert!(!ps.custom);
        assert_eq!(ps.lower.as_deref(), Some("High"));
        // A rule that needs a main switch is ignored while the switch is off.
        let rule = FindingRule {
            id: "x".into(),
            keys: vec!["sub$".into()],
            when: "truthy".into(),
            effect: "heavy".into(),
            label: "Sub is on".into(),
            menu: String::new(),
            change_to: None,
            gain: None,
            cost: None,
            setting: None,
            value_keys: vec![],
            requires: Some("main$".into()),
        };
        let mut s = BTreeMap::new();
        s.insert("a/main".to_string(), "false".to_string());
        s.insert("a/sub".to_string(), "true".to_string());
        assert!(evaluate(std::slice::from_ref(&rule), &s).0.is_empty());
        s.insert("a/main".to_string(), "true".to_string());
        assert_eq!(evaluate(std::slice::from_ref(&rule), &s).0.len(), 1);
    }
}

mod new_profile_tests {
    use super::super::*;

    #[test]
    fn xml_and_wildcards() {
        let m = parse_xml(
            "<?xml version=\"1.0\"?>\n<Settings><graphics><Grass_Quality value=\"3\" /><VSync value=\"0\"/></graphics><config><RayTracingQuality>2</RayTracingQuality></config></Settings>",
        );
        assert_eq!(
            m.get("Settings/graphics/Grass_Quality").map(|s| s.as_str()),
            Some("3")
        );
        assert_eq!(
            m.get("Settings/config/RayTracingQuality")
                .map(|s| s.as_str()),
            Some("2")
        );
        assert!(wild_match("options.4.cod24.cst", "options*.cst"));
        assert!(!wild_match("config.ini", "options*.cst"));
        let gta = profiles().into_iter().find(|p| p.id == "gta5").unwrap();
        let t = tunable_states(&gta, &m);
        let grass = t.iter().find(|x| x.id == "grass").unwrap();
        assert_eq!(
            (grass.now.as_str(), grass.change_to.as_deref()),
            ("Ultra", Some("Very High"))
        );
        let er = profiles()
            .into_iter()
            .find(|p| p.id == "elden_ring")
            .unwrap();
        assert!(
            evaluate(&er.findings, &m)
                .0
                .iter()
                .any(|f| f.rule_id == "raytracing")
        );
    }

    #[test]
    fn minecraft_options() {
        let m = parse(
            "lines",
            "version:3953\nmaxFps:260\nenableVsync:false\nrenderDistance:32\ngraphicsMode:2\n",
        )
        .unwrap();
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "minecraft")
            .unwrap();
        let (f, unmatched) = evaluate(&p.findings, &m);
        assert!(unmatched.is_empty());
        let ids: Vec<_> = f.iter().map(|x| x.rule_id.as_str()).collect();
        assert!(
            ids.contains(&"fps_uncapped")
                && ids.contains(&"render_distance")
                && ids.contains(&"fabulous")
                && !ids.contains(&"vsync")
        );
    }

    #[test]
    fn new_profiles_are_marked_unverified() {
        for id in [
            "valorant",
            "apex",
            "warzone",
            "league",
            "minecraft",
            "marvel_rivals",
            "elden_ring",
            "gta5",
        ] {
            let p = profiles()
                .into_iter()
                .find(|p| p.id == id)
                .unwrap_or_else(|| panic!("{id} missing"));
            assert!(p.verified.starts_with("Unverified"), "{id}");
        }
    }
}

mod cities_tests {
    use super::super::*;

    /// The real Cities: Skylines II file from a test PC (Nov 2026).
    #[test]
    fn cities_real_settings_coc() {
        let m = parse("coc", include_str!("../testdata/cities2_settings.coc")).unwrap();
        assert_eq!(
            m.get("Graphics Settings/DepthOfFieldQualitySettings/enabled")
                .map(|s| s.as_str()),
            Some("true")
        );
        assert_eq!(
            m.get("Graphics Settings/ShadowsQualitySettings/directionalShadowResolution")
                .map(|s| s.as_str()),
            Some("4096")
        );
        assert_eq!(
            m.get("General Settings/autoSave").map(|s| s.as_str()),
            Some("true")
        );
        let p = profiles()
            .into_iter()
            .find(|p| p.id == "cities_skylines_2")
            .unwrap();
        assert!(!p.fps_limit);
        let (f, unmatched) = evaluate(&p.findings, &m);
        assert!(
            unreadable_of(&p, &m, &unmatched).is_empty(),
            "missing = default in this file"
        );
        assert!(
            !f.iter().any(|x| x.rule_id == "gi"),
            "global illumination is already off"
        );
        let t = tunable_states(&p, &m);
        let get = |id: &str| t.iter().find(|x| x.id == id).unwrap();
        assert_eq!(
            (get("dof").now.as_str(), get("dof").change_to.as_deref()),
            ("On", Some("Off"))
        );
        assert_eq!(get("motionblur").change_to.as_deref(), Some("Off"));
        assert_eq!(get("clouds").change_to.as_deref(), Some("Off"));
        assert_eq!(
            (
                get("shadows").now.as_str(),
                get("shadows").change_to.as_deref()
            ),
            ("4096", Some("2048"))
        );
        assert_eq!(
            (
                get("outlines").now.as_str(),
                get("outlines").change_to.as_deref()
            ),
            ("8x", Some("4x"))
        );
        assert_eq!(display_of(&p, &m), (None, Some(60.0)));
    }
}
