// SPDX-License-Identifier: GPL-3.0-or-later
//! Turns everything we measured into a readiness score, a status for each
//! check, and a list of issues. Each issue offers options with trade-offs;
//! the user's priorities decide which one is marked "Suggested".

use crate::config::{Settings, Style};
use crate::games::GameResult;
use crate::hardware::HardwareInfo;
use crate::livetest::TestResult;
use crate::network::NetResult;
use crate::obs::ObsSnapshot;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, PartialOrd, Ord)]
pub enum Status {
    Bad,
    Warn,
    Unknown,
    Ok,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, PartialOrd, Ord)]
pub enum Priority {
    High,
    Medium,
    Low,
}

#[derive(Clone, Debug, Serialize)]
pub struct Check {
    pub name: String,
    pub status: Status,
    pub label: String,
    pub metric: String,
    pub note: String,
    pub measured: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Opt {
    pub id: String,
    pub name: String,
    pub menu: String,
    pub gain: String,
    pub cost: String,
    pub suggested: bool,
    /// The exact settings to change: "Quick preset: Ultra → High".
    pub changes: Vec<Change>,
}

/// One setting to change, with what it is now when Preflight could read it.
#[derive(Clone, Debug, Serialize)]
pub struct Change {
    pub setting: String,
    pub menu: String,
    pub now: Option<String>,
    pub to: String,
}

fn change(
    setting: impl Into<String>,
    menu: impl Into<String>,
    now: Option<String>,
    to: impl Into<String>,
) -> Change {
    Change {
        setting: setting.into(),
        menu: menu.into(),
        now,
        to: to.into(),
    }
}

impl Opt {
    fn with(mut self, c: Change) -> Self {
        self.changes.push(c);
        self
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Issue {
    pub id: String,
    pub priority: Priority,
    pub area: String,
    pub title: String,
    pub why: String,
    pub who: String,
    pub learn: String,
    pub measured: bool,
    pub options: Vec<Opt>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Analysis {
    pub score: u8,
    pub headline: String,
    pub summary: String,
    pub bottleneck: String,
    pub checks: Vec<Check>,
    pub issues: Vec<Issue>,
    pub current_output: String,
    pub recommended_output: String,
    /// "Your recommended OBS settings": one row per setting.
    pub recommended: Vec<RecRow>,
    /// Details: OBS and game, now vs suggested, in plain words.
    pub setup: SetupView,
    /// Short verdict for the readiness score, e.g. "Good to stream".
    pub verdict: String,
    /// How smooth the stream was in the test (measured). None before a test.
    pub smoothness: Option<u8>,
    /// How well the settings are set up (from settings, not measured).
    pub setup_score: u8,
    /// False until OBS's settings have been read (live or from its files):
    /// before that there's nothing to score.
    pub setup_known: bool,
}

impl Analysis {
    /// The Setup score, or None before OBS has been read.
    pub fn setup_shown(&self) -> Option<u8> {
        self.setup_known.then_some(self.setup_score)
    }

    /// "85", or "not checked yet".
    pub fn setup_words(&self) -> String {
        self.setup_shown()
            .map(|v| v.to_string())
            .unwrap_or_else(|| "not checked yet".into())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum Tag {
    #[default]
    Keep,
    Change,
    Optional,
    /// The user chose to keep it as it is.
    Kept,
    /// Can't be checked right now (for example, OBS isn't connected).
    Unknown,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SetupRow {
    pub setting: String,
    pub now: String,
    pub suggested: String,
    pub why: String,
    pub tag: Tag,
    pub menu: String,
    pub issue_id: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct SetupView {
    pub summary: String,
    pub obs: Vec<SetupRow>,
    pub game_name: Option<String>,
    pub game: Vec<SetupRow>,
    pub game_note: Option<String>,
    /// "Read 86 settings from Settings.coc · saved by the game at 10:52".
    pub game_file: Option<String>,
    /// The game's file isn't fully understood: a bug report would help.
    pub report_helps: bool,
    /// "The advice uses N of the M settings read."
    pub game_coverage: Option<String>,
    /// Things fixed on the PC itself (temperatures, background programs, disk...).
    pub pc: Vec<SetupRow>,
}

/// What fixing an issue does for the user, in a few words.
pub fn impact_of(id: &str) -> &'static str {
    match id {
        "gpu_maxed" | "gpu_maybe" | "gpu_near" => "Stops stutter in busy scenes",
        "encoder" => "Frees your CPU for the game",
        "encoder_lag" | "enc_load" => "Stops skipped frames",
        "rate_control" => "Steadier stream for viewers",
        "keyframes" => "Faster start for new viewers",
        "preset" => "Cleaner picture",
        "downscale" => "Sharper text and HUD",
        "bitrate_network" | "net_unsteady" => "Stops buffering for viewers",
        "bitrate_platform" => "The platform accepts your stream",
        "bitrate_past" => "Stops dropped frames",
        "no_game_audio" => "Viewers hear the game",
        "double_desktop_audio" => "Game sound heard once, without echo",
        "audio_balance" | "mic_quiet" => "Viewers hear you clearly",
        "display_capture" => "Keeps notifications and Discord private",
        "rec_format" => "Recordings survive crashes",
        "rec_encoder" | "replay_buffer" | "multitrack" => "Lighter load on the encoder",
        "recording_mismatch" => "The test matches your real stream",
        "disk_space" => "Recording won't stop mid-stream",
        "slow_disk" => "No dropped recording frames",
        "cpu_high" => "Smoother game and stream",
        "heat" => "No slowdowns from heat",
        "hogs" => "More bandwidth and CPU for the stream",
        _ => "Better stream",
    }
}

/// The change to make, in words that stand on their own: Fixes' headline, and
/// the same line on the Deck. An option's own name leans on the text around it
/// ("Set it to 2 seconds").
pub fn change_title(issue: &str, o: &Opt) -> String {
    let n = o.name.trim_end_matches('.');
    match (issue, o.id.as_str()) {
        ("bitrate_platform" | "bitrate_past", _) => {
            n.replacen("Lower to", "Lower your bitrate to", 1)
        }
        ("bitrate_network", _) => format!("Lower your bitrate to {n}"),
        ("downscale", _) => format!("Set the downscale filter to {n}"),
        ("rate_control", _) => "Set the rate control to CBR".into(),
        ("keyframes", _) => n.replacen("Set it", "Set the keyframe interval", 1),
        ("audio_bitrate", _) => n.replacen("Set it", "Set your audio bitrate", 1),
        ("sample_rate", _) => n.replacen("Use", "Set the sample rate to", 1),
        ("preset", "veryfast") => n.replacen("veryfast", "the veryfast preset", 1),
        ("preset", "balanced") => "Use the Balanced or Quality preset".into(),
        ("rec_format", _) => format!("Record in {n}"),
        ("rec_encoder", "faster") => n.replacen("Keep it", "Keep the recording", 1),
        ("multitrack", "keep") => "Keep Enhanced Broadcasting on".into(),
        ("multitrack", "off") => "Turn off Enhanced Broadcasting".into(),
        ("cpu_encodes", _) => "Move the CPU encodes to your GPU encoder".into(),
        ("double_desktop_audio", "mute") => "Mute or remove one Desktop Audio".into(),
        ("double_desktop_audio", "keep") => "Keep both Desktop Audio sources".into(),
        ("display_capture", "dnd") => "Keep the screen capture, turn on Do Not Disturb".into(),
        ("hogs", _) => "Pause or close other programs while you stream".into(),
        (_, id) if id.starts_with("h_") && !n.starts_with("Set ") => format!("Set {n}"),
        _ => n.to_string(),
    }
}

/// What a fix gets you, as the fix's heading, in plain words. The OBS or
/// game setting comes second, under it.
pub fn goal_of(id: &str) -> Option<&'static str> {
    Some(match id {
        "gpu_maxed" | "gpu_maybe" | "gpu_near" => "Leave your GPU room for the stream",
        "fps_uncapped" => "Cap your frame rate so the stream stays smooth",
        "encoder" | "cpu_encodes" => "Encode on your GPU, not the CPU",
        "encoder_lag" => "Stop the stutter viewers can see",
        "enc_load" | "encode_budget" => "Take some load off the encoder",
        "enc_quality" | "preset" => "Get a cleaner picture from the same bitrate",
        "rate_control" => "Give viewers a steadier stream",
        "keyframes" => "Help new viewers start watching faster",
        "downscale" => "Make text and the HUD sharper",
        "resolution_bitrate" => "Match the picture size to your bitrate",
        "bitrate_network" | "net_unsteady" => "Stop buffering for viewers",
        "bitrate_platform" => "Use a bitrate the platform accepts",
        "bitrate_past" => "Stop your internet dropping frames",
        "bitrate_effects" => "Keep busy scenes from turning blocky",
        "multistream" => "Lighten the load of streaming to several places",
        "no_game_audio" => "Let viewers hear the game",
        "double_desktop_audio" => "Stop the game sound playing twice",
        "audio_balance" => "Make your voice easy to hear over the game",
        "mic_quiet" => "Make your mic louder",
        "audio_bitrate" => "Make your sound clearer",
        "sample_rate" => "Match your audio sample rate",
        "display_capture" => "Keep notifications and Discord off stream",
        "capture_fps" => "Capture at the frame rate you stream",
        "capture_res" => "Capture at the size you stream",
        "capture_hdr" => "Fix washed-out colours from HDR",
        "capture_range" => "Fix grey or crushed blacks",
        "capture_judder" | "capture_mjpeg" => "Get a smoother picture from your capture card",
        "rec_format" => "Make recordings survive a crash",
        "rec_encoder" | "replay_buffer" | "multitrack" | "rec_native" => {
            "Lighten the load of recording"
        }
        "recording_mismatch" => "Test the way you really stream",
        "disk_space" => "Make room so recording doesn't stop",
        "slow_disk" => "Stop recording frames being dropped",
        "cpu_high" => "Give the game and stream more CPU",
        "heat" => "Stop slowdowns from heat",
        "hogs" => "Close what's competing with your stream",
        "ndi_cost" => "Cut what NDI costs your PC",
        "obs_old" => "Update OBS",
        "dof" | "fog" | "ssr" | "cyberpunk2077" | "cities_skylines_2" => {
            "Free up your GPU with one game setting"
        }
        _ => return None,
    })
}

/// Readiness points an issue costs.
pub fn points_of(p: Priority) -> i32 {
    match p {
        Priority::High => 18,
        Priority::Medium => 10,
        Priority::Low => 4,
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct RecRow {
    pub setting: String,
    pub yours: String,
    pub suggested: String,
    pub menu: String,
    pub ok: bool,
}

/// Where the user makes the change, so fixes can be done in one sitting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum Place {
    Obs,
    Game,
    Pc,
}

pub fn place_of(id: &str) -> Place {
    match id {
        "gpu_maxed" | "gpu_maybe" | "gpu_near" | "bitrate_effects" | "cpu_high" => Place::Game,
        "heat" | "hogs" | "net_unsteady" | "disk_space" | "slow_disk" => Place::Pc,
        "capture_judder" | "ndi_cost" => Place::Game,
        _ => Place::Obs,
    }
}

/// Low-priority issues are optional extras, shown after the important ones.
pub fn is_optional(i: &Issue) -> bool {
    i.priority == Priority::Low
}

/// Preset speed as a number: 1 fastest .. 7 slowest. None if unknown.
pub fn preset_rank(p: &str) -> Option<u8> {
    let p = p.to_lowercase();
    match p.as_str() {
        "p1" | "ultrafast" | "speed" | "tu7" => Some(1),
        "p2" | "superfast" | "hp" | "llhp" | "ll" | "tu6" => Some(2),
        "p3" | "veryfast" | "tu5" => Some(3),
        "p4" | "faster" | "balanced" | "tu4" | "default" | "llhq" => Some(4),
        "p5" | "fast" | "quality" | "tu3" | "hq" => Some(5),
        "p6" | "medium" | "tu2" => Some(6),
        "p7" | "slow" | "slower" | "veryslow" | "placebo" | "tu1" => Some(7),
        _ => None,
    }
}

/// The recommended NVENC preset, worded the same everywhere (Setup table, fleet line):
/// "P6 or P7", "P6 or P7 (P5 for <busy game>)", or "P5" when every game keeps the GPU busy.
pub fn nvenc_preset_words(busy_game: Option<&str>, all_busy: bool) -> String {
    match busy_game {
        _ if all_busy => "P5".into(),
        Some(g) => format!("P6 or P7 (P5 for {g})"),
        None => "P6 or P7".into(),
    }
}

pub struct Ctx<'a> {
    pub st: &'a Settings,
    pub hw: Option<&'a HardwareInfo>,
    pub games: &'a [GameResult],
    pub obs: Option<&'a ObsSnapshot>,
    pub net: Option<&'a NetResult>,
    pub test: Option<&'a TestResult>,
    /// The user changed the game's heavy settings since the test.
    pub gpu_changed: bool,
    /// The last stream, if it lost frames to the internet.
    pub past: Option<PastUpload>,
}

impl Ctx<'_> {
    /// The game's FPS: measured in the test, or what the user told us.
    fn game_fps(&self, game: &str) -> Option<f32> {
        self.test
            .and_then(|t| t.game_fps)
            .or_else(|| self.st.game_fps_said.get(game).map(|v| *v as f32))
    }
}

fn opt(
    id: &str,
    name: impl Into<String>,
    menu: impl Into<String>,
    gain: impl Into<String>,
    cost: impl Into<String>,
) -> Opt {
    Opt {
        id: id.into(),
        name: name.into(),
        menu: menu.into(),
        gain: gain.into(),
        cost: cost.into(),
        suggested: false,
        changes: Vec::new(),
    }
}

/// An FPS limit outside the game, for games without one in their menus.
/// Nothing is changed by Preflight: these are steps for the player.
fn outside_cap(g: &GameResult, cap: u32, cost: String) -> Opt {
    let dxvk = matches!(g.api.as_deref(), Some("dx9" | "dx10" | "dx11"));
    // A game read automatically may still have its own limit: say "if".
    let no_limit = if g.auto.is_some() {
        format!("If {} has no FPS limit of its own", g.name)
    } else {
        format!("{} has no FPS limit of its own", g.name)
    };
    // Where launch options or environment variables go, per launcher.
    let (menu, env_style) = match g.launcher.as_str() {
        "Heroic" => (
            format!(
                "Heroic › {} › Settings › Advanced › Environment Variables",
                g.name
            ),
            true,
        ),
        "Lutris" => (
            format!(
                "Lutris › right-click {} › Configure › System options › Environment variables",
                g.name
            ),
            true,
        ),
        "Bottles" => (
            "Bottles › your bottle › Settings › Environment Variables".to_string(),
            true,
        ),
        _ => (
            format!(
                "Steam › Library › right-click {} › Properties › General › Launch Options",
                g.name
            ),
            false,
        ),
    };
    if g.proton && dxvk {
        let line = if env_style {
            format!("DXVK_FRAME_RATE = {cap}")
        } else {
            format!("DXVK_FRAME_RATE={cap} %command%")
        };
        return opt(
            "cap",
            format!(
                "Cap FPS at {cap} with {}",
                if env_style {
                    "an environment variable"
                } else {
                    "a Steam launch option"
                }
            ),
            menu.clone(),
            format!(
                "{no_limit}. This one is built into Proton/DXVK, so nothing is added to the game"
            ),
            cost,
        )
        .with(change(
            if env_style {
                "Environment variable"
            } else {
                "Launch Options"
            },
            menu,
            Some("—".into()),
            line,
        ));
    }
    let line = if env_style {
        format!("MANGOHUD = 1 and MANGOHUD_CONFIG = fps_limit={cap}")
    } else {
        format!("MANGOHUD_CONFIG=fps_limit={cap} mangohud %command%")
    };
    opt(
        "cap",
        format!("Cap FPS at {cap} with MangoHud"),
        menu.clone(),
        no_limit,
        format!("{cost}. Needs MangoHud installed; skip it in games with anti-cheat"),
    )
    .with(change(
        if env_style {
            "Environment variables"
        } else {
            "Launch Options"
        },
        menu,
        Some("—".into()),
        line,
    ))
}

/// The FPS cap to suggest: one the game will actually hit, so the GPU gets
/// headroom. About twice the stream's frame rate (120 for a 60 FPS stream),
/// never above the monitor, and below the game's real FPS when known.
pub fn cap_target(hz: u32, stream_fps: Option<f32>, style: Style, game_fps: Option<f32>) -> u32 {
    const NICE: [u32; 13] = [30, 45, 60, 72, 90, 100, 120, 144, 165, 180, 200, 240, 360];
    let sf = stream_fps.unwrap_or(60.0).clamp(24.0, 120.0);
    let mut want = match style {
        Style::Competitive => 240.0,
        _ => (sf * 2.0).max(60.0),
    };
    want = want.min(hz.max(30) as f32);
    if let Some(g) = game_fps.filter(|g| *g > 10.0) {
        want = want.min(g * 0.9);
    }
    NICE.iter()
        .rev()
        .copied()
        .find(|n| *n as f32 <= want + 0.5)
        .unwrap_or(30)
}

/// Which fix comes first for each style:
/// - Competitive keeps FPS high: lower graphics first (heavy settings, ray
///   tracing, preset), then DLSS/FSR, and an FPS cap only as a last resort.
/// - Balanced: DLSS/FSR first, then an FPS cap, then graphics.
/// - Cinematic keeps the graphics: an FPS cap first, then DLSS/FSR.
pub fn style_pick(st: &Settings, opts: &[Opt]) -> String {
    let has = |id: &str| opts.iter().any(|o| o.id == id);
    let rt = opts
        .iter()
        .find(|o| o.id.starts_with("rt_"))
        .map(|o| o.id.clone());
    let heavy = opts
        .iter()
        .find(|o| o.id.starts_with("h_"))
        .map(|o| o.id.clone());
    let graphics = if has("tune") {
        Some("tune".to_string())
    } else {
        rt.clone()
            .or(heavy.clone())
            .or_else(|| has("preset").then(|| "preset".to_string()))
    };
    let first = |ids: Vec<Option<String>>| {
        ids.into_iter()
            .flatten()
            .find(|i| has(i))
            .unwrap_or_else(|| opts.first().map(|o| o.id.clone()).unwrap_or_default())
    };
    let s = |x: &str| Some(x.to_string());
    let style = match st.style {
        Style::Custom => {
            if st.fps_vs_visuals <= 30 {
                Style::Competitive
            } else if st.fps_vs_visuals >= 70 {
                Style::Cinematic
            } else {
                Style::Balanced
            }
        }
        x => x,
    };
    match style {
        Style::Competitive => first(vec![graphics, s("upscale"), s("cap"), s("cap_out")]),
        Style::Cinematic => first(vec![s("cap"), s("cap_out"), s("upscale"), graphics]),
        _ => first(vec![s("upscale"), s("cap"), s("cap_out"), graphics]),
    }
}

/// Heads-ups that inform without counting against the scores.
pub fn unscored(id: &str) -> bool {
    matches!(id, "gpu_near" | "bitrate_effects")
}

fn suggest(opts: &mut [Opt], id: &str) {
    let any = opts.iter().any(|o| o.id == id);
    for o in opts.iter_mut() {
        o.suggested = if any { o.id == id } else { false };
    }
    if !any && let Some(o) = opts.first_mut() {
        o.suggested = true;
    }
}

/// "about 1 in 125" for a fraction of frames.
fn one_in(frac: f32) -> String {
    if frac <= 0.0 {
        return "none".into();
    }
    let n = (1.0 / frac).round() as u32;
    format!("about 1 in every {n}")
}

/// What a gap between mic and game volume means to viewers.
pub fn mic_gap_meaning(db: f32) -> &'static str {
    if db < 3.0 {
        "That's barely noticeable, so you're fine."
    } else if db < 6.0 {
        "That's noticeable, so viewers may lean in to hear you."
    } else if db < 10.0 {
        "That's clearly quieter, so viewers may have trouble hearing you over gameplay."
    } else {
        "That's much quieter, so your voice will get lost under the game."
    }
}

fn res_label(r: Option<(u32, u32)>) -> String {
    match r {
        Some((_, h)) => format!("{h}p"),
        None => "?".into(),
    }
}

pub fn analyze(
    st: &Settings,
    hw: Option<&HardwareInfo>,
    games: &[GameResult],
    obs: Option<&ObsSnapshot>,
    net: Option<&NetResult>,
    test: Option<&TestResult>,
    gpu_changed: bool,
) -> Analysis {
    let inputs = Ctx {
        st,
        hw,
        games,
        obs,
        net,
        test,
        gpu_changed,
        past: None,
    };
    analyze_all(&inputs)
}

/// The last stream lost frames to the internet: what it was set to, and the
/// bitrate that would have fitted. History and Fixes both use this number.
#[derive(Clone, Debug, PartialEq)]
pub struct PastUpload {
    pub set_kbps: u32,
    pub fits_kbps: u32,
    /// Share of frames dropped, 0 to 1.
    pub dropped: f32,
}

/// Everything the checks look at, with the last stream too.
pub fn analyze_all(c: &Ctx) -> Analysis {
    let (st, obs, test) = (c.st, c.obs, c.test);
    let mut a = Analysis::default();
    let mut issues: Vec<Issue> = Vec::new();

    encoder(c, &mut a, &mut issues);
    stream_quality(c, &mut a, &mut issues);
    recording(c, &mut a, &mut issues);
    network(c, &mut a, &mut issues);
    game_load(c, &mut a, &mut issues);
    picture_quality(c, &mut a, &mut issues);
    encode_budget(c, &mut a, &mut issues);
    multistream(c, &mut a, &mut issues);
    audio(c, &mut a, &mut issues);
    audio_settings(c, &mut issues);
    hardware_and_heat(c, &mut a, &mut issues);
    scene(c, &mut a, &mut issues);
    background(c, &mut issues);
    two_pc(c, &mut issues);
    // Two PCs: the encoder isn't on the gaming PC, so "leave room for the
    // encoder" advice doesn't apply; on the streaming PC the game isn't here.
    match crate::twopc::Role::from_str(&st.pc_role) {
        crate::twopc::Role::One => {}
        crate::twopc::Role::Gaming => issues.retain(|i| {
            !matches!(
                i.id.as_str(),
                "gpu_maxed" | "gpu_maybe" | "gpu_near" | "encode_budget" | "cpu_encodes"
            )
        }),
        crate::twopc::Role::Streaming => issues.retain(|i| {
            !matches!(
                i.id.as_str(),
                "gpu_maxed" | "gpu_maybe" | "gpu_near" | "bitrate_effects"
            )
        }),
    }

    // Options the user asked never to see again.
    for i in issues.iter_mut() {
        let had_suggested = i.options.iter().any(|o| o.suggested);
        i.options.retain(|o| !st.is_hidden(&i.id, &o.id));
        if had_suggested
            && !i.options.iter().any(|o| o.suggested)
            && let Some(o) = i.options.first_mut()
        {
            o.suggested = true;
        }
    }
    issues.sort_by_key(|i| i.priority);
    let mut score: i32 = 100;
    for i in issues
        .iter()
        .filter(|i| !st.kept_issues.contains(&i.id) && !unscored(&i.id))
    {
        score -= points_of(i.priority);
    }
    for ch in &a.checks {
        if ch.status == Status::Unknown {
            score -= 3;
        }
    }
    a.score = score.clamp(0, 100) as u8;
    let fixes = issues.len();
    let unknown = a
        .checks
        .iter()
        .filter(|c| c.status == Status::Unknown)
        .count();
    a.headline = match (a.score, fixes) {
        (90..=100, 0) => "Ready to go live".into(),
        (_, 0) if unknown > 0 => {
            format!("{} couldn't run yet", crate::util::count(unknown, "check"))
        }
        (_, 0) => "Almost ready".into(),
        (90..=100, _) => "Almost ready".into(),
        (s, n) if s >= 70 => format!(
            "Nearly there. {} to look at",
            crate::util::count(n, "issue")
        ),
        (_, n) => format!(
            "Not quite ready. {} to look at",
            crate::util::count(n, "issue")
        ),
    };
    a.summary = if test.is_none() {
        "Based on a quick scan. Run a full test while playing to measure real performance.".into()
    } else {
        "Based on your last full test and scan.".into()
    };
    a.recommended = recommended(c, &a);
    a.setup = setup_view(c, &a, &issues);
    let open: Vec<&Issue> = issues
        .iter()
        .filter(|i| !st.kept_issues.contains(&i.id))
        .collect();
    let important = open.iter().filter(|i| !is_optional(i)).count();
    let optional = open.len() - important;
    // Two scores: what the test measured, and how the settings are set up.
    let mut smooth: i32 = 100;
    let mut setup_pts: i32 = 100;
    for i in open.iter().filter(|i| !unscored(&i.id)) {
        if i.measured && test.is_some() {
            smooth -= points_of(i.priority);
        } else {
            setup_pts -= points_of(i.priority);
        }
    }
    for ch in &a.checks {
        if ch.status == Status::Unknown {
            setup_pts -= 3;
        }
    }
    a.smoothness = test.map(|_| smooth.clamp(0, 100) as u8);
    a.setup_score = setup_pts.clamp(0, 100) as u8;
    a.setup_known = obs.is_some();
    a.verdict = if a.setup_known {
        verdict_text(a.smoothness, important, optional)
    } else {
        "OBS hasn't been read yet".to_string()
    };
    a.issues = issues;
    a
}

/// Details as plain text to paste into Discord. Only settings and
/// numbers: no names, paths, scene names, keys or passwords.
pub fn setup_text(a: &Analysis) -> String {
    let mut t = String::new();
    t.push_str(&format!(
        "Stream Preflight · my setup ({})\n",
        crate::util::now_local()
    ));
    let sm = a
        .smoothness
        .map(|v| v.to_string())
        .unwrap_or_else(|| "not tested".into());
    t.push_str(&format!(
        "Smoothness {sm} · Setup {} · {}\n",
        a.setup_words(),
        a.verdict
    ));
    let section = |t: &mut String, title: &str, rows: &[SetupRow]| {
        if rows.is_empty() {
            return;
        }
        t.push_str(&format!("\n{title}\n"));
        for r in rows {
            let tag = match r.tag {
                Tag::Change => "CHANGE",
                Tag::Optional => "optional",
                Tag::Kept => "not suggested",
                Tag::Unknown => "unknown",
                Tag::Keep => "ok",
            };
            if matches!(r.tag, Tag::Keep | Tag::Kept | Tag::Unknown) {
                t.push_str(&format!("- {}: {} ({tag})\n", r.setting, r.now));
            } else {
                t.push_str(&format!(
                    "- {}: {} -> {} ({tag}) · {}\n",
                    r.setting, r.now, r.suggested, r.why
                ));
            }
        }
    };
    section(&mut t, "In OBS", &a.setup.obs);
    section(
        &mut t,
        &format!(
            "In {}",
            a.setup
                .game_name
                .clone()
                .unwrap_or_else(|| "your game".into())
        ),
        &a.setup.game,
    );
    section(&mut t, "On my PC", &a.setup.pc);
    t
}

/// How a test ran, in the same words on every page (Deck, Test, reports).
pub fn ran_text(smooth: Option<u8>) -> &'static str {
    match smooth {
        None => "Not tested yet",
        Some(90..) => "Your stream ran smoothly",
        Some(70..=89) => "Your stream mostly ran smoothly",
        Some(45..=69) => "Your stream stuttered at times",
        Some(_) => "Your stream stuttered a lot",
    }
}

/// One sentence: how the stream ran, then what's left to change.
pub fn verdict_text(smooth: Option<u8>, important: usize, optional: usize) -> String {
    let ran = ran_text(smooth);
    let left = match (important, optional) {
        (0, 0) => "nothing to change".to_string(),
        (0, o) => crate::util::count(o, "optional improvement"),
        (i, _) => format!("{} will help", crate::util::count(i, "change")),
    };
    format!("{ran}. {}{}.", left[..1].to_uppercase(), &left[1..])
}

// The checks, by topic. Each adds issues and statuses to the Analysis.
mod encoder;
mod game;
mod network;
mod outputs;
mod pc;
mod picture;
mod recommended;
mod recording;
mod setup;
mod two_pc;

use self::encoder::*;
use self::game::*;
use self::network::*;
use self::outputs::*;
use self::pc::*;
use self::picture::*;
pub use self::picture::{best_height, encode_list, platform_target};
use self::recommended::*;
pub use self::recording::preset_name;
use self::recording::*;
use self::setup::*;
use self::two_pc::*;

#[cfg(test)]
mod cities_advice_tests;
#[cfg(test)]
mod quality_tests;
#[cfg(test)]
mod rule_tests;
