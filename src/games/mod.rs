// SPDX-License-Identifier: GPL-3.0-or-later
//! Game profiles: data files that say where each game keeps its settings,
//! how to read them, and which settings cost the most performance.
//! Settings files are only ever READ, never written.

mod parse;
mod paths;
mod rules;
mod scan;
#[cfg(test)]
mod tests;

pub use self::parse::*;
pub use self::paths::*;
pub use self::rules::*;
pub use self::scan::*;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// How many built-in profiles there are (the quick self-test checks they all load).
pub fn profile_file_count() -> usize {
    PROFILE_FILES.len()
}

const PROFILE_FILES: &[&str] = &[
    include_str!("../profiles/fortnite.json"),
    include_str!("../profiles/cs2.json"),
    include_str!("../profiles/cyberpunk2077.json"),
    include_str!("../profiles/halo_infinite.json"),
    include_str!("../profiles/halo_mcc.json"),
    include_str!("../profiles/cities_skylines.json"),
    include_str!("../profiles/cities_skylines_2.json"),
    include_str!("../profiles/valorant.json"),
    include_str!("../profiles/apex.json"),
    include_str!("../profiles/warzone.json"),
    include_str!("../profiles/league.json"),
    include_str!("../profiles/minecraft.json"),
    include_str!("../profiles/marvel_rivals.json"),
    include_str!("../profiles/elden_ring.json"),
    include_str!("../profiles/gta5.json"),
];

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SettingsFile {
    pub windows: Option<String>,
    pub linux: Option<String>,
    /// Path inside a Proton prefix, relative to drive_c/users/steamuser/
    pub proton: Option<String>,
    pub format: String,
    /// An older place the game no longer uses: "not found" there is normal.
    #[serde(default)]
    pub legacy: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct FindingRule {
    pub id: String,
    pub keys: Vec<String>,
    pub when: String,
    pub effect: String,
    pub label: String,
    pub menu: String,
    #[serde(default)]
    pub change_to: Option<String>,
    #[serde(default)]
    pub gain: Option<String>,
    #[serde(default)]
    pub cost: Option<String>,
    /// Plain name of the setting, e.g. "FPS limit". Defaults to the label
    /// without "is on/off".
    #[serde(default)]
    pub setting: Option<String>,
    /// Extra keys whose value is shown next to the setting (e.g. the FPS limit number).
    #[serde(default)]
    pub value_keys: Vec<String>,
    /// Only counts when this "main switch" key is on (e.g. ray tracing).
    #[serde(default)]
    pub requires: Option<String>,
}

/// The game's quality preset ("Quick preset: Ultra").
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PresetRule {
    pub key: String,
    pub setting: String,
    pub menu: String,
    /// Raw values from lowest to highest.
    pub levels: Vec<String>,
    /// Raw values meaning "the player changed individual settings".
    #[serde(default)]
    pub custom: Vec<String>,
}

/// One heavy individual setting with known levels, lowest to highest.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Tunable {
    pub id: String,
    pub key: String,
    pub setting: String,
    pub menu: String,
    pub levels: Vec<String>,
    /// The level Preflight suggests when the GPU is maxed.
    pub target: String,
    pub gain: String,
    pub cost: String,
    #[serde(default)]
    pub requires: Option<String>,
    /// What the menu calls each level (same order as `levels`), when the
    /// file stores numbers.
    #[serde(default)]
    pub level_labels: Vec<String>,
}

impl Tunable {
    fn label(&self, raw: &str, labels: &BTreeMap<String, String>) -> String {
        match self
            .levels
            .iter()
            .position(|l| l.eq_ignore_ascii_case(raw))
            .and_then(|i| self.level_labels.get(i))
        {
            Some(l) => l.clone(),
            None => label_of(labels, raw),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub load: String,
    /// How much the picture moves: "high" (shooters, racing), "medium",
    /// "low" (city builders). Fast motion needs more stream bitrate.
    #[serde(default = "medium")]
    pub motion: String,
    pub profile_version: u32,
    pub verified: String,
    pub steam_appid: Option<u32>,
    pub linux_supported: bool,
    pub processes: Vec<String>,
    #[serde(default)]
    pub detect_windows: Vec<String>,
    pub settings_files: Vec<SettingsFile>,
    pub findings: Vec<FindingRule>,
    #[serde(default)]
    pub preset: Option<PresetRule>,
    /// Heavy settings listed in the order to lower them (most gain, least loss first).
    #[serde(default)]
    pub tunables: Vec<Tunable>,
    /// Raw value -> what the menu says, for values the generic cleaner can't handle.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    /// The game has an FPS limit in its own menus (Cities: Skylines II doesn't).
    #[serde(default = "yes")]
    pub fps_limit: bool,
    /// Graphics API on Windows/Proton ("dx11", "dx12", "vulkan"): decides
    /// which outside-the-game FPS limiter fits.
    #[serde(default)]
    pub api: Option<String>,
    /// The settings file only stores settings the player changed: a missing
    /// setting is at its default, not unreadable.
    #[serde(default)]
    pub sparse_file: bool,
    /// Where the game stores its display mode.
    #[serde(default)]
    pub display: Option<DisplayRule>,
}

fn medium() -> String {
    "medium".into()
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DisplayRule {
    /// "2560x1440"-style resolution key.
    #[serde(default)]
    pub resolution: Option<String>,
    #[serde(default)]
    pub refresh: Option<String>,
    /// Width and height stored separately (CS2).
    #[serde(default)]
    pub width: Option<String>,
    #[serde(default)]
    pub height: Option<String>,
    /// Divide the stored refresh by this (Cities stores 60000 for 60 Hz).
    #[serde(default = "one")]
    pub refresh_scale: f64,
}

fn one() -> f64 {
    1.0
}

pub fn profiles() -> Vec<Profile> {
    // Parsed once; every scan and poll reuses them.
    static CACHE: std::sync::OnceLock<Vec<Profile>> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            PROFILE_FILES
                .iter()
                .filter_map(|s| match serde_json::from_str::<Profile>(s) {
                    Ok(p) => Some(p),
                    Err(e) => {
                        log::error!("Built-in game profile failed to load: {e}");
                        None
                    }
                })
                .collect()
        })
        .clone()
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct FileResult {
    /// Path with the user's home folder replaced, safe to show in reports.
    pub shown_path: String,
    pub found: bool,
    pub format: String,
    pub read_ok: bool,
    pub settings_count: usize,
    pub error: Option<String>,
    /// Every place that was checked, in order (paths scrubbed).
    pub searched: Vec<String>,
    pub note: Option<String>,
    /// When the game last saved this file (unix time).
    pub modified: Option<i64>,
    #[serde(skip)]
    pub real_path: Option<PathBuf>,
    /// Settings that don't live in a file (Unity's registry values), already
    /// made safe for reports.
    #[serde(skip)]
    pub inline_text: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub rule_id: String,
    pub effect: String,
    pub label: String,
    pub menu: String,
    pub key: String,
    pub value: String,
    pub change_to: Option<String>,
    pub gain: Option<String>,
    pub cost: Option<String>,
}

/// A setting Preflight knows about and its current value, flagged or not.
#[derive(Clone, Debug, Serialize)]
pub struct CurrentSetting {
    pub rule_id: String,
    pub setting: String,
    pub effect: String,
    pub menu: String,
    /// Shown value, e.g. "On", "Off", "Quality", "240".
    pub value: String,
    pub flagged: bool,
    pub change_to: Option<String>,
    pub gain: Option<String>,
    pub cost: Option<String>,
}

/// The game's preset and what to step down to.
#[derive(Clone, Debug, Serialize)]
pub struct PresetState {
    pub setting: String,
    pub menu: String,
    pub value: String,
    pub custom: bool,
    /// One level lower, if there is one.
    pub lower: Option<String>,
}

/// A heavy setting's current level and Preflight's suggestion.
#[derive(Clone, Debug, Serialize)]
pub struct TunableState {
    pub id: String,
    pub setting: String,
    pub menu: String,
    pub now: String,
    /// Set when the current level is above the suggested one.
    pub change_to: Option<String>,
    pub gain: String,
    pub cost: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct GameResult {
    pub id: String,
    pub name: String,
    pub load: String,
    pub profile_version: u32,
    pub verified: String,
    pub installed: bool,
    pub install_hint: String,
    pub running: bool,
    pub platform_note: Option<String>,
    pub files: Vec<FileResult>,
    pub findings: Vec<Finding>,
    /// Rule keys that matched nothing in the file: helps fix profiles.
    pub unmatched_rules: Vec<String>,
    /// Setting names found (no values), only kept when a rule matched
    /// nothing, to help fix the profile.
    pub key_names: Vec<String>,
    /// Every known setting with its current value (for "Your setup").
    pub current: Vec<CurrentSetting>,
    pub preset: Option<PresetState>,
    pub tunables: Vec<TunableState>,
    /// The in-game FPS limit, when one is set.
    pub fps_cap: Option<u32>,
    /// Plain names of settings Preflight expected but couldn't find
    /// (usually a game update renamed them).
    pub unreadable: Vec<String>,
    /// The game has its own FPS limit setting.
    pub has_fps_limit: bool,
    pub api: Option<String>,
    /// Runs through Proton (its settings live in a compatdata prefix).
    pub proton: bool,
    /// The game's own display mode, e.g. "2560x1440" and 60 Hz.
    pub display_res: Option<String>,
    pub display_hz: Option<f32>,
    /// Set when there's no hand-made profile and the settings were read
    /// automatically: the engine ("Unity", "Unreal"...) or "automatic".
    pub auto: Option<String>,
    /// Program names of the game (lower case).
    pub processes: Vec<String>,
    /// How many settings were read, and how many the advice uses.
    pub settings_read: usize,
    pub settings_used: usize,
    /// What couldn't be read, in plain words.
    pub read_gap: Option<String>,
    /// "Steam", "Heroic", "Lutris"... (where to add launch options).
    pub launcher: String,
    /// "high", "medium" or "low" motion.
    pub motion: String,
}

impl GameResult {
    pub fn relevant(&self) -> bool {
        self.installed || self.running || self.files.iter().any(|f| f.found)
    }
}
