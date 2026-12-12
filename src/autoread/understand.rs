// SPDX-License-Identifier: GPL-3.0-or-later
//! Understanding settings without a profile: what each key is, and reading the files.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    FrameGen,
    Upscaler,
    RayTracing,
    Reflex,
    RefreshRate,
    FpsLimit,
    VSync,
    Resolution,
    ResWidth,
    ResHeight,
    RenderScale,
    DisplayMode,
    Preset,
    Shadows,
    Volumetrics,
    GlobalIllum,
    Reflections,
    AmbientOcclusion,
    PostProcess,
    Effects,
    Foliage,
    ViewDistance,
    Shading,
    AntiAliasing,
    Textures,
    MotionBlur,
    DepthOfField,
    FilmGrain,
    ChromaticAb,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::FrameGen => "Frame generation",
            Kind::Upscaler => "Upscaler (DLSS/FSR/XeSS)",
            Kind::RayTracing => "Ray tracing",
            Kind::Reflex => "Low latency (Reflex/Anti-Lag)",
            Kind::RefreshRate => "Refresh rate",
            Kind::FpsLimit => "FPS limit",
            Kind::VSync => "V-Sync",
            Kind::Resolution | Kind::ResWidth | Kind::ResHeight => "Resolution",
            Kind::RenderScale => "Render scale",
            Kind::DisplayMode => "Display mode",
            Kind::Preset => "Graphics preset",
            Kind::Shadows => "Shadows",
            Kind::Volumetrics => "Volumetric effects (fog, clouds)",
            Kind::GlobalIllum => "Global illumination",
            Kind::Reflections => "Reflections",
            Kind::AmbientOcclusion => "Ambient occlusion",
            Kind::PostProcess => "Post-processing",
            Kind::Effects => "Effects and particles",
            Kind::Foliage => "Foliage",
            Kind::ViewDistance => "View distance",
            Kind::Shading => "Shading",
            Kind::AntiAliasing => "Anti-aliasing",
            Kind::Textures => "Textures",
            Kind::MotionBlur => "Motion blur",
            Kind::DepthOfField => "Depth of field",
            Kind::FilmGrain => "Film grain",
            Kind::ChromaticAb => "Chromatic aberration",
        }
    }
    pub(super) fn heavy(self) -> bool {
        matches!(
            self,
            Kind::Shadows
                | Kind::Volumetrics
                | Kind::GlobalIllum
                | Kind::Reflections
                | Kind::AmbientOcclusion
                | Kind::PostProcess
                | Kind::Effects
                | Kind::Foliage
                | Kind::ViewDistance
                | Kind::Shading
                | Kind::AntiAliasing
        )
    }
    /// Effects that add fine noise or smear: they cost stream bitrate.
    pub fn costs_bitrate(self) -> bool {
        matches!(
            self,
            Kind::MotionBlur | Kind::FilmGrain | Kind::ChromaticAb | Kind::DepthOfField
        )
    }
}

/// (kind, name fragments). Checked in order; the first match wins.
pub(super) const PATTERNS: &[(Kind, &[&str])] = &[
    (
        Kind::FrameGen,
        &["framegeneration", "framegen", "dlssg", "fgenabled"],
    ),
    (
        Kind::Upscaler,
        &[
            "dlss",
            "fsr",
            "xess",
            "upscal",
            "superresolution",
            "temporalsuper",
        ],
    ),
    (
        Kind::RayTracing,
        &[
            "raytrac",
            "pathtrac",
            "rtgi",
            "rtreflection",
            "rtshadow",
            "rtxon",
            "rayreconstruction",
        ],
    ),
    (Kind::Reflex, &["reflex", "lowlatency", "antilag"]),
    (
        Kind::RefreshRate,
        &["refreshrate", "refreshratenumerator", "monitorhz"],
    ),
    (
        Kind::FpsLimit,
        &[
            "fpsmax",
            "maxfps",
            "fpslimit",
            "frameratelimit",
            "framelimit",
            "maxframerate",
            "framecap",
            "fpscap",
            "targetframerate",
            "targetfps",
            "frameratecap",
            "limitfps",
            "fpstarget",
        ],
    ),
    (
        Kind::VSync,
        &[
            "vsync",
            "verticalsync",
            "waitforvertical",
            "vblank",
            "syncinterval",
        ],
    ),
    (
        Kind::ResHeight,
        &[
            "resolutionsizey",
            "resolutionheight",
            "screenheight",
            "defaultresheight",
            "resolutiony",
            "screenresy",
            "displayheight",
        ],
    ),
    (
        Kind::ResWidth,
        &[
            "resolutionsizex",
            "resolutionwidth",
            "screenwidth",
            "defaultres",
            "resolutionx",
            "screenresx",
            "displaywidth",
        ],
    ),
    (
        Kind::RenderScale,
        &[
            "resolutionquality",
            "resolutionscale",
            "renderscale",
            "renderresolution",
            "screenpercentage",
            "resolutionpercent",
        ],
    ),
    (Kind::Resolution, &["resolution"]),
    (
        Kind::DisplayMode,
        &[
            "fullscreenmode",
            "windowmode",
            "displaymode",
            "screenmode",
            "fullscreen",
            "windowed",
        ],
    ),
    (
        Kind::Preset,
        &[
            "qualitypreset",
            "graphicspreset",
            "overallquality",
            "unitygraphicsquality",
            "graphicsquality",
            "qualitylevel",
            "quickpreset",
            "presetquality",
            "globalquality",
            "videopreset",
            "preset",
        ],
    ),
    (Kind::Shadows, &["shadow"]),
    (
        Kind::Volumetrics,
        &["volumetric", "fog", "cloud", "godray", "lightshaft"],
    ),
    (
        Kind::GlobalIllum,
        &["globalillumination", "ssgi", "giquality"],
    ),
    (Kind::Reflections, &["reflection", "ssr"]),
    (
        Kind::AmbientOcclusion,
        &[
            "ambientocclusion",
            "ssao",
            "hbao",
            "gtao",
            "aodetail",
            "aoquality",
        ],
    ),
    (Kind::MotionBlur, &["motionblur"]),
    (
        Kind::DepthOfField,
        &["depthoffield", "dofquality", "dofenabled", "enabledof"],
    ),
    (Kind::FilmGrain, &["filmgrain", "grain"]),
    (Kind::ChromaticAb, &["chromatic"]),
    (Kind::PostProcess, &["postprocess"]),
    (
        Kind::Effects,
        &[
            "effectsquality",
            "particle",
            "vfx",
            "effectquality",
            "sgeffects",
        ],
    ),
    (Kind::Foliage, &["foliage", "grass", "vegetation"]),
    (
        Kind::ViewDistance,
        &[
            "viewdistance",
            "drawdistance",
            "lodquality",
            "lodbias",
            "detaildistance",
        ],
    ),
    (
        Kind::Shading,
        &["shadingquality", "shaderquality", "sgshading"],
    ),
    (
        Kind::AntiAliasing,
        &[
            "antialias",
            "msaa",
            "fxaa",
            "smaa",
            "cmaa",
            "aamode",
            "aaquality",
            "taaquality",
        ],
    ),
    (
        Kind::Textures,
        &[
            "texturequality",
            "texturedetail",
            "textureresolution",
            "texturesize",
            "sgtexture",
        ],
    ),
];

/// Name parts that mean the key isn't a graphics setting (or isn't the
/// current value).
pub(super) const NOT_GRAPHICS: [&str; 34] = [
    "audio",
    "sound",
    "volume",
    "mouse",
    "sensitiv",
    "controller",
    "gamepad",
    "keybind",
    "binding",
    "input",
    "subtitle",
    "language",
    "voice",
    "chat",
    "hud",
    "crosshair",
    "colorblind",
    "tutorial",
    "benchmark",
    "recommend",
    "index",
    "detected",
    "supported",
    "lastuser",
    "lastconfirmed",
    "desired",
    "version",
    "tooltip",
    "hint",
    "prompt",
    "menu",
    "background",
    "unfocus",
    "inactive",
];

#[derive(Clone, Debug)]
pub struct Hit {
    pub kind: Kind,
    pub key: String,
    pub raw: String,
}

/// The last two parts of a setting's name, letters and digits only.
pub(super) fn short_key(key: &str) -> String {
    let parts: Vec<&str> = key.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    let tail = if parts.len() >= 2 {
        format!("{}{}", parts[parts.len() - 2], parts[parts.len() - 1])
    } else {
        parts.last().map(|s| s.to_string()).unwrap_or_default()
    };
    norm(&tail)
}

pub fn classify(key: &str, raw: &str) -> Option<Kind> {
    let v = raw.trim().trim_matches('"');
    if v.is_empty() || v.len() > 32 || v.contains('(') || v.contains('{') {
        return None;
    }
    let last = norm(key.rsplit(['/', '\\']).next().unwrap_or(key));
    let k = short_key(key);
    if NOT_GRAPHICS.iter().any(|w| last.contains(w))
        || (last.contains("default") && !last.contains("defaultres"))
    {
        return None;
    }
    // FPS limits for menus, tools or a minimised window don't count.
    if (last.contains("fps") || last.contains("framerate"))
        && (last.ends_with("ui")
            || last.contains("ui2")
            || last.contains("tools")
            || last.contains("loading")
            || last.contains("idle")
            || last.contains("battery"))
    {
        return None;
    }
    for (kind, pats) in PATTERNS {
        // Match on the setting's own name first, then with its group.
        if pats.iter().any(|p| last.contains(p))
            || (last.len() <= 8 && pats.iter().any(|p| k.contains(p)))
        {
            let kind = *kind;
            // A "resolution" that isn't WxH is a render scale or an index.
            if kind == Kind::Resolution
                && !(v.contains('x') && v.split('x').all(|n| n.trim().parse::<u32>().is_ok()))
            {
                return None;
            }
            if kind == Kind::Preset && last.contains("shadow") {
                return Some(Kind::Shadows);
            }
            return Some(kind);
        }
    }
    None
}

/// Every graphics setting recognised in a settings map.
pub fn recognise(settings: &BTreeMap<String, String>) -> Vec<Hit> {
    settings
        .iter()
        .filter_map(|(k, v)| {
            classify(k, v).map(|kind| Hit {
                kind,
                key: k.clone(),
                raw: v.trim().trim_matches('"').to_string(),
            })
        })
        .collect()
}

/// A level on a known scale.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Level {
    pub(super) rank: u8,
    pub(super) label: String,
    /// Label of the "High" level on the same scale.
    pub(super) high: String,
}

pub(super) const WORDS: [(&str, u8); 14] = [
    ("verylow", 1),
    ("low", 1),
    ("medium", 2),
    ("normal", 2),
    ("mid", 2),
    ("high", 3),
    ("veryhigh", 4),
    ("ultra", 4),
    ("epic", 4),
    ("cinematic", 5),
    ("extreme", 5),
    ("max", 5),
    ("insane", 5),
    ("psycho", 5),
];

pub(super) fn level_of(key: &str, raw: &str) -> Option<Level> {
    let v = norm(raw.rsplit(['-', '.']).next().unwrap_or(raw));
    if let Some((_, r)) = WORDS.iter().find(|(w, _)| *w == v) {
        return Some(Level {
            rank: *r,
            label: crate::games::pretty_value(raw.rsplit('-').next().unwrap_or(raw)),
            high: "High".into(),
        });
    }
    // Unreal scalability groups: 0 Low, 1 Medium, 2 High, 3 Epic, 4 Cinematic.
    let last = key.rsplit(['/', '\\']).next().unwrap_or(key).to_lowercase();
    if last.starts_with("sg.") {
        let n: i64 = raw.trim().parse::<f64>().ok()? as i64;
        let label = ["Low", "Medium", "High", "Epic", "Cinematic"]
            .get(n as usize)?
            .to_string();
        return Some(Level {
            rank: (n + 1).clamp(1, 5) as u8,
            label,
            high: "High".into(),
        });
    }
    None
}

/// Display mode numbers mean different things per engine.
pub(super) fn display_label(key: &str, raw: &str) -> String {
    let k = key.to_lowercase();
    let n = num(raw).map(|n| n as i64);
    if k.contains("screenmanager") {
        // Unity
        return match n {
            Some(0) => "Exclusive fullscreen".into(),
            Some(1) => "Fullscreen window (borderless)".into(),
            Some(2) => "Maximized window".into(),
            Some(3) => "Windowed".into(),
            _ => crate::games::pretty_value(raw),
        };
    }
    if k.contains("fullscreenmode") {
        // Unreal
        return match n {
            Some(0) => "Fullscreen".into(),
            Some(1) => "Windowed fullscreen (borderless)".into(),
            Some(2) => "Windowed".into(),
            _ => crate::games::pretty_value(raw),
        };
    }
    if k.contains("windowed") {
        return match on(raw) {
            Some(true) => "Windowed".into(),
            Some(false) => "Fullscreen".into(),
            None => crate::games::pretty_value(raw),
        };
    }
    match on(raw) {
        Some(true) => "Fullscreen".into(),
        Some(false) => "Windowed".into(),
        None => crate::games::pretty_value(raw),
    }
}

/// Is an on/off-style effect on? Level words ("High") count as on.
pub(super) fn effect_on(raw: &str) -> bool {
    let v = raw.trim().trim_matches('"').to_lowercase();
    match on(&v) {
        Some(b) => b,
        None => {
            !(v.ends_with("off")
                || v.ends_with("-off")
                || v == "none"
                || v == "disabled"
                || v.is_empty())
        }
    }
}

/// Bitrate-costly effects in a profile game's settings that its profile
/// doesn't already show.
pub fn bitrate_effects(
    settings: &BTreeMap<String, String>,
    game: &str,
    covered: &[String],
) -> Vec<CurrentSetting> {
    let mut out: Vec<CurrentSetting> = Vec::new();
    for h in merge_hits(vec![recognise(settings)])
        .into_iter()
        .filter(|h| h.kind.costs_bitrate())
    {
        let name = h.kind.name();
        let n = name.to_lowercase();
        if covered
            .iter()
            .any(|c| c.to_lowercase().contains(&n) || n.contains(&c.to_lowercase()))
            || out.iter().any(|c| c.setting == name)
        {
            continue;
        }
        let is_on = effect_on(&h.raw);
        out.push(CurrentSetting {
            rule_id: format!("auto_{}", norm(name)),
            setting: name.into(),
            effect: "bitrate".into(),
            menu: format!("{game} › Settings › Graphics"),
            value: if is_on {
                crate::games::pretty_value(&h.raw)
            } else {
                "Off".into()
            },
            flagged: is_on,
            change_to: is_on.then(|| "Off".to_string()),
            gain: Some("A cleaner stream picture at the same bitrate".into()),
            cost: Some("Only a look you may like".into()),
        });
    }
    out
}

pub(super) fn on(raw: &str) -> Option<bool> {
    match raw.trim().trim_matches('"').to_lowercase().as_str() {
        "true" | "on" | "yes" | "enabled" | "1" => Some(true),
        "false" | "off" | "no" | "disabled" | "0" | "none" => Some(false),
        _ => None,
    }
}

pub(super) fn num(raw: &str) -> Option<f64> {
    raw.trim().trim_matches('"').parse::<f64>().ok()
}

/// What the reader produced for one game, before it's turned into a GameResult.
#[derive(Clone, Debug, Default)]
pub struct Reading {
    pub files: Vec<FileResult>,
    /// Settings from every file, engine places first (they win on clashes).
    pub settings: BTreeMap<String, String>,
    pub hits: Vec<Hit>,
    pub engine: String,
    /// Plain words for what couldn't be read, if anything.
    pub gap: Option<String>,
}

/// One answer per setting: the first file that has a setting wins
/// (engine places come before files found by name).
pub(super) fn merge_hits(per_file: Vec<Vec<Hit>>) -> Vec<Hit> {
    // Within one file, prefer "ShadowQuality" over "DynamicShadows" and the
    // refresh rate's numerator over its denominator.
    let rank = |h: &Hit| {
        let k = h.key.to_lowercase();
        if k.contains("quality")
            || k.contains("level")
            || k.contains("numerator")
            || k.ends_with("mode")
            || k.contains("detail")
        {
            0
        } else if k.contains("dynamic") || k.contains("denominator") {
            2
        } else {
            1
        }
    };
    let mut out: Vec<Hit> = Vec::new();
    for mut hits in per_file {
        hits.sort_by_key(|h| (h.kind, rank(h)));
        for h in hits {
            if !out.iter().any(|o| o.kind == h.kind) {
                out.push(h);
            }
        }
    }
    out
}

pub(super) fn guess_format(p: &Path, text: &str) -> &'static str {
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let t = text.trim_start_matches('\u{feff}').trim_start();
    if t.starts_with('{') || t.starts_with('[') && ext == "json" {
        return "json";
    }
    if t.starts_with('<') || ext == "xml" {
        return "xml";
    }
    if ext == "coc" {
        return "coc";
    }
    if t.starts_with('"') || ext == "vcfg" {
        return "kv";
    }
    let lines: Vec<&str> = t
        .lines()
        .take(60)
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with(['#', ';', '/']))
        .collect();
    let eq = lines.iter().filter(|l| l.contains('=')).count();
    let colon = lines
        .iter()
        .filter(|l| l.contains(':') && !l.contains('='))
        .count();
    if eq > 0 && eq >= colon {
        return "ini";
    }
    if colon > 0 {
        return "lines";
    }
    "spaced"
}

/// "key value" lines (Frostbite's PROFSAVE_profile, Source's config.cfg).
pub(super) fn parse_spaced(text: &str) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("//") || t.starts_with('#') || t.starts_with("bind") {
            continue;
        }
        if let Some((k, v)) = t.split_once(char::is_whitespace) {
            m.insert(
                k.trim_matches('"').to_string(),
                v.trim().trim_matches('"').to_string(),
            );
        }
    }
    m
}

pub(super) fn read_settings_file(p: &Path) -> Result<BTreeMap<String, String>, String> {
    let bytes = std::fs::read(p).map_err(|e| format!("could not open: {e}"))?;
    if bytes.len() > 512 * 1024 {
        return Err(format!("too big to read ({} KB)", bytes.len() / 1024));
    }
    let head = &bytes[..bytes.len().min(4096)];
    let bad = head
        .iter()
        .filter(|b| **b == 0 || (**b < 9) || (**b > 13 && **b < 32))
        .count();
    if bad > head.len() / 20 {
        return Err("saved in a binary format Preflight can't read".into());
    }
    let text = String::from_utf8_lossy(&bytes);
    match guess_format(p, &text) {
        "spaced" => Ok(parse_spaced(&text)),
        f => crate::games::parse(f, &text).or_else(|_| Ok(parse_spaced(&text))),
    }
}

pub(super) fn file_result(
    p: &Path,
    format: &str,
    res: &Result<BTreeMap<String, String>, String>,
) -> FileResult {
    FileResult {
        shown_path: crate::util::scrub(&p.to_string_lossy()),
        found: true,
        format: format.into(),
        read_ok: res.is_ok(),
        settings_count: res.as_ref().map(|m| m.len()).unwrap_or(0),
        error: res.as_ref().err().cloned(),
        searched: vec![],
        note: None,
        modified: modified_of(p),
        real_path: Some(p.to_path_buf()),
        inline_text: None,
    }
}

/// Where one game's settings are: found once, then re-read cheaply.
#[derive(Clone, Debug, Default)]
pub(super) struct Discovery {
    pub(super) engine: String,
    pub(super) unity: Option<(String, String)>,
    pub(super) is_unity: bool,
    /// (file, found in an engine's own place)
    pub(super) files: Vec<(PathBuf, bool)>,
}

pub(super) static DISCOVERED: std::sync::Mutex<Vec<(String, std::time::Instant, Discovery)>> =
    std::sync::Mutex::new(Vec::new());

/// Looks for a game's settings files. Folder searches are the slow part,
/// so results are kept for 5 minutes; the files themselves are re-read on
/// every scan.
pub(super) fn discover(loc: &Located, steam_roots: &[PathBuf]) -> Discovery {
    let key = format!(
        "{}|{}",
        loc.exe,
        loc.install
            .as_ref()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    );
    if let Ok(cache) = DISCOVERED.lock()
        && let Some((_, t, d)) = cache.iter().find(|(k, _, _)| *k == key)
        && t.elapsed().as_secs() < 300
    {
        return d.clone();
    }
    let mut d = Discovery::default();
    let engine = loc
        .install
        .as_deref()
        .map(|i| detect_engine(i, &loc.exe))
        .unwrap_or(Engine::Unknown);
    d.engine = engine.label().to_string();
    let roots = user_roots(loc);
    match &engine {
        Engine::Unity { company, product } => {
            d.is_unity = true;
            if !product.is_empty() {
                d.unity = Some((company.clone(), product.clone()));
            }
        }
        Engine::Unreal { project } => d
            .files
            .extend(unreal_files(project, &roots).into_iter().map(|p| (p, true))),
        Engine::Source => {
            if let Some(i) = &loc.install {
                d.files.extend(
                    source_files(i, loc.appid, steam_roots)
                        .into_iter()
                        .map(|p| (p, true)),
                );
            }
        }
        _ => {}
    }
    let toks = tokens(loc, &engine);
    let mut search_roots = roots.clone();
    search_roots.extend(native_roots());
    #[cfg(windows)]
    for v in ["LOCALAPPDATA", "APPDATA"] {
        if let Ok(p) = std::env::var(v) {
            search_roots.push(PathBuf::from(&p));
        }
    }
    #[cfg(windows)]
    if let Ok(l) = std::env::var("LOCALAPPDATA") {
        if let Ok(rd) = std::fs::read_dir(PathBuf::from(l).join("Packages")) {
            for e in rd.flatten() {
                search_roots.push(e.path().join("LocalCache/Local"));
                search_roots.push(e.path().join("LocalCache/Roaming"));
            }
        }
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    for folder in matching_folders(&search_roots, &toks) {
        let mut count = 0;
        candidates.extend(walk(
            &folder,
            6,
            &mut count,
            1500,
            &mut |p, d| !d && settings_like(p),
            &enter_dir,
        ));
    }
    // Steam Cloud keeps some games' settings here.
    if let Some(id) = loc.appid {
        for r0 in steam_roots {
            if let Ok(rd) = std::fs::read_dir(r0.join("userdata")) {
                for u in rd.flatten() {
                    let mut count = 0;
                    candidates.extend(walk(
                        &u.path().join(id.to_string()),
                        4,
                        &mut count,
                        400,
                        &mut |p, d| !d && settings_like(p),
                        &enter_dir,
                    ));
                }
            }
        }
    }
    // A few games keep settings next to the program.
    if let Some(i) = &loc.install {
        let mut count = 0;
        candidates.extend(walk(
            i,
            3,
            &mut count,
            3000,
            &mut |p, d| {
                let n = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                !d && settings_like(p)
                    && [
                        "setting", "config", "option", "video", "graphic", "prefs", "user",
                    ]
                    .iter()
                    .any(|w| n.contains(w))
                    && !n.contains("boot")
                    && !n.contains("runtime")
            },
            &|p| {
                enter_dir(p)
                    && !p
                        .file_name()
                        .map(|n| n.to_string_lossy().ends_with("_Data"))
                        .unwrap_or(false)
            },
        ));
    }
    // Newest first: the file the game saved last is the one in use.
    candidates.sort_by_key(|p| std::cmp::Reverse(modified_of(p).unwrap_or(0)));
    let mut kept = 0;
    for p in candidates.into_iter().take(60) {
        if kept >= 8 || d.files.iter().any(|(f, _)| *f == p) {
            continue;
        }
        // Keep files that hold graphics settings, or settings-named files
        // that couldn't be read (so the gap can be explained).
        match read_settings_file(&p) {
            Ok(m) if recognise(&m).len() >= 2 => {
                d.files.push((p, false));
                kept += 1;
            }
            Err(_) => {
                let n = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                if ["setting", "config", "option", "profile", "graphic", "video"]
                    .iter()
                    .any(|w| n.contains(w))
                {
                    d.files.push((p, false));
                    kept += 1;
                }
            }
            _ => {}
        }
    }
    if let Ok(mut cache) = DISCOVERED.lock() {
        cache.retain(|(k, _, _)| *k != key);
        cache.push((key, std::time::Instant::now(), d.clone()));
    }
    d
}

/// Reads everything Preflight can find for one game.
pub fn read_game(loc: &Located, steam_roots: &[PathBuf]) -> Reading {
    let d = discover(loc, steam_roots);
    let mut r = Reading {
        engine: d.engine.clone(),
        ..Default::default()
    };
    let mut per_file: Vec<Vec<Hit>> = Vec::new();
    if let Some((company, product)) = &d.unity
        && let Some((fr, map, _)) = unity_prefs(company, product, loc)
    {
        per_file.push(recognise(&map));
        for (k, v) in map {
            r.settings.entry(k).or_insert(v);
        }
        r.files.push(fr);
    }
    let mut seen: Vec<PathBuf> = Vec::new();
    for (p, _engine_place) in &d.files {
        let canon = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
        if seen.contains(&canon) {
            continue;
        }
        seen.push(canon);
        let res = read_settings_file(p);
        let hits = res.as_ref().map(recognise).unwrap_or_default();
        let fmt = match &res {
            Ok(_) => std::fs::read(p)
                .ok()
                .map(|b| guess_format(p, &String::from_utf8_lossy(&b[..b.len().min(8192)])))
                .unwrap_or("text"),
            Err(_) => "unknown",
        };
        r.files.push(file_result(p, fmt, &res));
        if let Ok(m) = res {
            for (k, v) in m {
                r.settings.entry(k).or_insert(v);
            }
        }
        per_file.push(hits);
    }
    r.hits = merge_hits(per_file);
    r.gap = if r.files.is_empty() {
        Some(if d.is_unity {
            "It's a Unity game, but it hasn't saved any settings yet. Open its settings menu and change something, then rescan.".into()
        } else {
            "Preflight couldn't find where this game keeps its settings.".into()
        })
    } else if r.files.iter().all(|f| !f.read_ok) {
        Some(
            "This game keeps its settings in a format Preflight can't read (binary or encrypted)."
                .into(),
        )
    } else if r.hits.is_empty() {
        Some("Preflight found this game's settings files but didn't recognise any graphics settings in them.".into())
    } else {
        None
    };
    r
}
