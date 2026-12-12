// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the settings of games Preflight has no hand-made profile for.
//!
//! It works out where the game is installed (Steam, Heroic, Lutris, Bottles,
//! Epic, Game Pass or just the running program's folder), which engine it
//! uses (Unity, Unreal, Source, Godot), and then reads that engine's usual
//! settings places, plus any settings-looking files in folders named after
//! the game. Everything is read-only. Save games, logs and anything with
//! account details are skipped, and nothing in the game's memory is touched.

use crate::games::{CurrentSetting, FileResult, Finding, GameResult, PresetState, TunableState};
use crate::hardware::GameProc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

mod advice;
mod engine;
mod locate;
mod places;
mod understand;
mod unity;

pub use self::advice::scan;
#[cfg(test)]
use self::advice::*;
use self::engine::*;
pub use self::locate::norm;
use self::locate::*;
use self::places::*;
pub use self::understand::bitrate_effects;
use self::understand::*;
use self::unity::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unity_wine_registry() {
        let reg = "WINE REGISTRY Version 2\n\n[Software\\\\Moon Studio\\\\Moon Sweepers] 1731600000\n#time=1db\n\"Screenmanager Resolution Width_h182942802\"=dword:00000a00\n\"Screenmanager Resolution Height_h2627697771\"=dword:000005a0\n\"Screenmanager Fullscreen mode_h3630240806\"=dword:00000001\n\"UnityGraphicsQuality_h1669003810\"=dword:00000004\n\"PlayerName_h123\"=hex:4d,61,74,74,00\n\"VSync_h99\"=dword:00000000\n\"MaxFPS_h5\"=hex(4):00,00,00,00,00,00,6e,40\n\n[Software\\\\Other] 1\n\"x\"=dword:1\n";
        let v = read_wine_reg(reg, "Software\\Moon Studio\\Moon Sweepers").unwrap();
        assert!(v.contains(&(
            "Screenmanager Resolution Width".into(),
            PrefValue::Int(2560)
        )));
        assert!(v.contains(&("UnityGraphicsQuality".into(), PrefValue::Int(4))));
        assert!(
            v.iter()
                .any(|(k, val)| k == "MaxFPS" && *val == PrefValue::Float(240.0))
        );
        assert!(
            !v.iter().any(|(k, _)| k == "x"),
            "other sections are not read"
        );
        // A player name never makes it into the settings or the report text.
        let name = v.iter().find(|(k, _)| k == "PlayerName").unwrap();
        assert_eq!(safe_pref(&name.0, &name.1), "(text removed by Preflight)");
    }

    #[test]
    fn unity_reading_gives_advice() {
        let loc = Located {
            name: "Moon Sweepers".into(),
            exe: "moonsweepers.exe".into(),
            launcher: "Steam".into(),
            ..Default::default()
        };
        let mut map = BTreeMap::new();
        map.insert(
            "Screenmanager Resolution Width".to_string(),
            "2560".to_string(),
        );
        map.insert(
            "Screenmanager Resolution Height".to_string(),
            "1440".to_string(),
        );
        map.insert("UnityGraphicsQuality".to_string(), "4".to_string());
        map.insert("VSync".to_string(), "0".to_string());
        map.insert("MaxFPS".to_string(), "0".to_string());
        map.insert("ShadowQuality".to_string(), "Ultra".to_string());
        map.insert("MotionBlur".to_string(), "1".to_string());
        let hits = recognise(&map);
        let rd = Reading {
            settings: map,
            hits,
            engine: "Unity".into(),
            ..Default::default()
        };
        let g = to_game_result(&loc, rd, true);
        assert_eq!(g.display_res.as_deref(), Some("2560x1440"));
        assert!(g.findings.iter().any(|f| f.effect == "uncapped_fps"));
        assert_eq!(g.preset.as_ref().map(|p| p.value.as_str()), Some("Level 4"));
        let sh = g.tunables.iter().find(|t| t.setting == "Shadows").unwrap();
        assert_eq!(sh.change_to.as_deref(), Some("High"));
        assert!(
            g.current
                .iter()
                .any(|c| c.setting == "Motion blur" && c.effect == "bitrate" && c.flagged)
        );
        assert_eq!(g.settings_used, 7);
        assert!(g.verified.contains("automatically"));
    }

    #[test]
    fn unreal_file_from_halo_mcc() {
        let text = include_str!("../testdata/mcc_gameusersettings.ini");
        let m = crate::games::parse("ini", text).unwrap();
        let hits = recognise(&m);
        let kinds: Vec<Kind> = hits.iter().map(|h| h.kind).collect();
        for k in [
            Kind::Shadows,
            Kind::VSync,
            Kind::ResWidth,
            Kind::ResHeight,
            Kind::DisplayMode,
            Kind::AntiAliasing,
            Kind::PostProcess,
            Kind::Foliage,
        ] {
            assert!(kinds.contains(&k), "{k:?} not recognised; got {kinds:?}");
        }
        // The long throttle lists are ignored, not misread.
        assert!(
            !hits
                .iter()
                .any(|h| h.key.contains("GraphicsQualityThrottles"))
        );
        let loc = Located {
            name: "Halo MCC".into(),
            exe: "mcc-win64-shipping.exe".into(),
            ..Default::default()
        };
        let rd = Reading {
            hits: merge_hits(vec![hits]),
            settings: m,
            engine: "Unreal".into(),
            ..Default::default()
        };
        let g = to_game_result(&loc, rd, true);
        assert_eq!(g.display_res.as_deref(), Some("1280x720"));
        assert_eq!(
            g.preset.as_ref().map(|p| p.value.as_str()),
            Some("Medium"),
            "all groups at 1 = Medium"
        );
        assert!(g.findings.iter().any(|f| f.effect == "vsync_on"));
    }

    #[test]
    fn source_files_recognised() {
        let m = crate::games::parse("kv", include_str!("../testdata/cs2_video.txt")).unwrap();
        let kinds: Vec<Kind> = recognise(&m).iter().map(|h| h.kind).collect();
        for k in [
            Kind::Shadows,
            Kind::ResWidth,
            Kind::ResHeight,
            Kind::VSync,
            Kind::AntiAliasing,
            Kind::AmbientOcclusion,
            Kind::Effects,
            Kind::Upscaler,
            Kind::Reflex,
        ] {
            assert!(kinds.contains(&k), "{k:?} missing from {kinds:?}");
        }
        let m2 = crate::games::parse("kv", include_str!("../testdata/cs2_machine_convars.vcfg"))
            .unwrap();
        let fps = recognise(&m2)
            .into_iter()
            .find(|h| h.kind == Kind::FpsLimit)
            .unwrap();
        assert_eq!(fps.key, "fps_max", "menu and tools limits are ignored");
        assert_eq!(fps.raw, "400");
    }

    #[test]
    fn frostbite_and_spaced_files() {
        let m = parse_spaced(
            "GstRender.ShadowQuality 3\nGstRender.FrameRateLimit 200.000000\nGstRender.VSyncMode 0\nGstRender.MotionBlurEnable 1\nbind w forward\n",
        );
        let hits = recognise(&m);
        assert!(
            hits.iter()
                .any(|h| h.kind == Kind::FpsLimit && h.raw.starts_with("200"))
        );
        assert!(hits.iter().any(|h| h.kind == Kind::MotionBlur));
        assert!(!m.keys().any(|k| k == "bind"));
    }

    #[test]
    fn native_unity_prefs() {
        let xml = "<unity_prefs version_major=\"1\" version_minor=\"1\">\n\t<pref name=\"Screenmanager Resolution Width\" type=\"int\">1920</pref>\n\t<pref name=\"Quality\" type=\"string\">SGlnaA==</pref>\n</unity_prefs>";
        let v = read_unity_prefs_xml(xml);
        assert!(v.contains(&(
            "Screenmanager Resolution Width".into(),
            PrefValue::Int(1920)
        )));
        assert!(v.contains(&("Quality".into(), PrefValue::Text("High".into()))));
    }

    #[test]
    fn names_and_engines() {
        assert_eq!(exe_stem("MCC-Win64-Shipping.exe"), "mcc");
        assert_eq!(norm("Moon Sweepers"), "moonsweepers");
        assert!(name_matches("Moon Sweepers", &["moonsweepers".into()]));
        assert!(!name_matches("Temp", &["moonsweepers".into()]));
        let dir = std::env::temp_dir().join(format!("pf-engine-{}", fastrand::u32(..)));
        std::fs::create_dir_all(dir.join("Moonsweepers_Data")).unwrap();
        std::fs::write(
            dir.join("Moonsweepers_Data/app.info"),
            "Moon Studio\nMoon Sweepers",
        )
        .unwrap();
        assert_eq!(
            detect_engine(&dir, "moonsweepers.exe"),
            Engine::Unity {
                company: "Moon Studio".into(),
                product: "Moon Sweepers".into()
            }
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn skips_saves_logs_and_accounts() {
        assert!(!settings_like(Path::new("/x/SaveGame01.json")));
        assert!(!settings_like(Path::new("/x/Player.log")));
        assert!(!settings_like(Path::new("/x/account.json")));
        assert!(settings_like(Path::new("/x/PROFSAVE_profile")));
        assert!(settings_like(Path::new("/x/GameUserSettings.ini")));
        assert!(settings_like(Path::new("/x/settings.json")));
    }

    #[test]
    fn unity_packed_settings_and_ids() {
        let json = r#"{"Graphics":{"Quality":"Ultra","VSync":false,"TargetFPS":-1,"Shadows":"High"},"PlayerName":"PlayerOne"}"#;
        let hex: Vec<String> = json
            .bytes()
            .chain(std::iter::once(0))
            .map(|b| format!("{b:02x}"))
            .collect();
        let reg = format!(
            "[Software\\\\DragDropGames\\\\MoonSweepers] 1\n\"MoonCleaners.UserSettings.v1_h1\"=hex:{}\n\"MoonCleaners.Achievements.76561190000000001_h2\"=hex:61,62,00\n",
            hex.join(",")
        );
        let v = read_wine_reg(&reg, "Software\\DragDropGames\\MoonSweepers").unwrap();
        assert_eq!(v.len(), 2);
        let dir = std::env::temp_dir().join(format!("pf-unity-{}", fastrand::u32(..)));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("user.reg"), &reg).unwrap();
        let loc = Located {
            name: "Moon Sweepers".into(),
            exe: "moonsweepers.exe".into(),
            prefix: Some(dir.clone()),
            ..Default::default()
        };
        let (_, map, text) = unity_prefs("DragDropGames", "MoonSweepers", &loc).unwrap();
        assert_eq!(
            map.get("MoonCleaners.UserSettings.v1/Graphics/Shadows")
                .map(|s| s.as_str()),
            Some("High")
        );
        assert_eq!(
            map.get("MoonCleaners.UserSettings.v1/Graphics/TargetFPS")
                .map(|s| s.as_str()),
            Some("-1")
        );
        assert!(!text.contains("PlayerOne"), "player name removed");
        assert!(
            !text.contains("76561190000000001"),
            "Steam ID removed: {text}"
        );
        let hits = recognise(&map);
        assert!(
            hits.iter().any(|h| h.kind == Kind::FpsLimit)
                && hits.iter().any(|h| h.kind == Kind::Shadows)
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            crate::util::scrub_steam_ids("Steam/userdata/123456789/730 and 76561190000000001"),
            "Steam/userdata/<steamid>/730 and <steamid>"
        );
        let r = crate::report::redact_private_lines(
            &(0..12)
                .map(|i| format!("  \"name\": \"Opt{i}\","))
                .collect::<Vec<_>>()
                .join("\n"),
        );
        assert!(
            !r.contains("removed"),
            "setting names kept in structured files"
        );
        assert!(
            crate::report::redact_private_lines("\"name\"\t\t\"PlayerOne\"").contains("removed")
        );
    }
}
