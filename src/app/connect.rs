// SPDX-License-Identifier: GPL-3.0-or-later
//! Connecting to OBS: the step-by-step guide (Get started › Connect OBS), the
//! one-line status that says what to do next, and the simple drawings of
//! OBS's own windows used here and by "Show me where" on a fix.

use super::*;

/// One row of a drawing of an OBS window.
pub(super) struct SketchRow<'a> {
    pub left: &'a str,
    pub right: &'a str,
    /// Drawn with a lime outline: the thing to click or change.
    pub mark: bool,
    /// Drawn as a ticked checkbox.
    pub check: bool,
}

impl<'a> SketchRow<'a> {
    pub fn new(left: &'a str, right: &'a str) -> Self {
        Self {
            left,
            right,
            mark: false,
            check: false,
        }
    }
    pub fn mark(mut self) -> Self {
        self.mark = true;
        self
    }
    pub fn check(mut self) -> Self {
        self.check = true;
        self
    }
}

/// A simple drawing of an OBS window (our own, not a screenshot), always in
/// OBS's dark grey so it looks like OBS in either theme.
pub(super) fn obs_sketch(ui: &mut Ui, title: &str, rows: &[SketchRow]) {
    let bg = Color32::from_rgb(0x1e, 0x1f, 0x24);
    let line = Color32::from_rgb(0x33, 0x35, 0x3d);
    let dim = Color32::from_rgb(0x9b, 0x9d, 0xa5);
    let text = Color32::from_rgb(0xd6, 0xd7, 0xdb);
    let lime = Color32::from_rgb(0xc6, 0xf3, 0x6b);
    egui::Frame::NONE
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, line))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Compact rows, like a real menu.
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.spacing_mut().interact_size.y = 18.0;
            ui.label(RichText::new(title).size(11.5).color(dim));
            for r in rows {
                let frame = if r.mark {
                    egui::Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(198, 243, 107, 30))
                        .stroke(egui::Stroke::new(1.5, lime))
                        .corner_radius(egui::CornerRadius::same(4))
                        .inner_margin(egui::Margin::symmetric(6, 3))
                } else {
                    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 3))
                };
                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if r.check {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(13.0), egui::Sense::hover());
                            let p = ui.painter();
                            p.rect_filled(
                                rect,
                                egui::CornerRadius::same(3),
                                Color32::from_rgb(0x4c, 0x8b, 0xf5),
                            );
                            let s = egui::Stroke::new(2.0, Color32::WHITE);
                            let a = rect.left_center() + Vec2::new(3.0, 0.0);
                            let b = rect.center_bottom() + Vec2::new(-1.0, -3.0);
                            let c = rect.right_top() + Vec2::new(-3.0, 3.0);
                            p.line_segment([a, b], s);
                            p.line_segment([b, c], s);
                        }
                        let col = if r.mark { Color32::WHITE } else { text };
                        ui.label(RichText::new(r.left).size(12.5).color(col));
                        if !r.right.is_empty() {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(RichText::new(r.right).size(12.5).color(col));
                                },
                            );
                        }
                    });
                });
            }
        });
}

/// What the line under the password box says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum ConnState {
    Idle,
    Checking,
    Connected,
    NotOpen,
    ServerOff,
    NeedsPassword,
    WrongPassword,
    Other,
}

/// Is a program called "obs" running? (Tells "OBS isn't open" apart from
/// "its WebSocket server is off", which look the same from outside.)
fn obs_process_running() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::fs::read_dir("/proc")
            .map(|rd| {
                rd.flatten().any(|e| {
                    std::fs::read_to_string(e.path().join("comm"))
                        .map(|c| c.trim() == "obs")
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Sorts the last connection result into one of the states above.
pub(super) fn classify(
    busy: bool,
    connected: bool,
    error: Option<&str>,
    obs_running: impl FnOnce() -> bool,
) -> ConnState {
    if busy {
        return ConnState::Checking;
    }
    if connected {
        return ConnState::Connected;
    }
    match error {
        None => ConnState::Idle,
        Some(e) if e.starts_with("OBS rejected the password") => ConnState::WrongPassword,
        Some(e) if e.starts_with("OBS asked for a password") => ConnState::NeedsPassword,
        Some(e) if e.starts_with("Couldn't reach OBS") => {
            if obs_running() {
                ConnState::ServerOff
            } else {
                ConnState::NotOpen
            }
        }
        Some(_) => ConnState::Other,
    }
}

impl App {
    pub(super) fn conn_state(&mut self, now: f64) -> ConnState {
        let busy = self.conn_rx.is_some();
        let connected = self.obs.as_ref().map(|o| o.connected).unwrap_or(false);
        let err = self.obs_error.clone();
        // Looking through the process list is cheap, but not every frame.
        let mut cache = self.obs_proc;
        let st = classify(busy, connected, err.as_deref(), || {
            if cache.is_none_or(|(at, _)| now - at > 3.0) {
                cache = Some((now, obs_process_running()));
            }
            cache.map(|(_, r)| r).unwrap_or(false)
        });
        self.obs_proc = cache;
        st
    }

    /// Puts the clipboard into the password box and checks it straight away.
    fn paste_password(&mut self, ctx: &egui::Context) {
        #[cfg(unix)]
        let got = arboard::Clipboard::new()
            .and_then(|mut c| c.get_text())
            .ok();
        #[cfg(not(unix))]
        let got: Option<String> = None;
        match got.map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) {
            Some(t) => {
                self.password = t;
                self.connect_now(ctx);
            }
            None => self.toast(
                ctx,
                "Couldn't read the clipboard. Click the box and press Ctrl+V.",
            ),
        }
    }

    pub(super) fn connect_now(&mut self, ctx: &egui::Context) {
        self.connect_at = None;
        if self.conn_rx.is_none() {
            self.connect_obs(ctx);
        }
    }

    /// Checks the password a moment after it's typed or pasted: no Connect button.
    pub(super) fn connect_soon(&mut self, now: f64) {
        self.connect_at = (!self.password.is_empty()).then_some(now + 0.6);
    }

    pub(super) fn connect_tick(&mut self, ctx: &egui::Context, now: f64) {
        if let Some(at) = self.connect_at {
            if now >= at {
                self.connect_now(ctx);
            } else {
                theme::repaint_in(ctx, ((at - now) * 1000.0) as u64 + 20);
            }
        }
    }

    /// The password box with Paste, and the line under it.
    pub(super) fn ui_password_box(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let now = ui.input(|i| i.time);
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 110.0).max(200.0);
            let r = ui.add(
                egui::TextEdit::singleline(&mut self.password)
                    .password(true)
                    .desired_width(w)
                    .hint_text("Paste the OBS WebSocket password"),
            );
            if r.changed() {
                self.connect_soon(now);
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.connect_now(ctx);
            }
            if theme::secondary(ui, "Paste").clicked() {
                self.paste_password(ctx);
            }
        });
        self.ui_conn_status(ui, ctx, now);
    }

    /// One line on where the connection stands and what to do about it.
    pub(super) fn ui_conn_status(&mut self, ui: &mut Ui, ctx: &egui::Context, now: f64) {
        let st = self.conn_state(now);
        let version = self
            .obs
            .as_ref()
            .map(|o| o.obs_version.clone())
            .unwrap_or_default();
        let (col, head, line): (Color32, String, String) = match st {
            ConnState::Idle => return,
            ConnState::Checking => (
                pal().text_soft,
                "Checking…".into(),
                format!("Looking for OBS at {}:{}.", self.st.obs_host, self.st.obs_port),
            ),
            ConnState::Connected => (
                theme::pal().success,
                format!("Connected to OBS {version}"),
                "Nothing else to do. Preflight connects by itself next time.".into(),
            ),
            ConnState::NotOpen => (
                theme::pal().amber,
                "OBS isn't open".into(),
                "Start OBS. Preflight connects by itself as soon as it opens.".into(),
            ),
            ConnState::ServerOff => (
                theme::pal().amber,
                "The WebSocket server is off".into(),
                "In OBS: Tools › WebSocket Server Settings, tick Enable WebSocket server, then Apply. It's built into OBS 28 and newer.".into(),
            ),
            ConnState::NeedsPassword => (
                theme::pal().amber,
                "OBS needs its password".into(),
                "Copy it from Show Connect Info (step 3) and paste it above.".into(),
            ),
            ConnState::WrongPassword => (
                pal().bad,
                "That password didn't work".into(),
                "Copy it again from Show Connect Info. Clicking Generate in OBS makes a new one.".into(),
            ),
            ConnState::Other => (
                pal().bad,
                "Couldn't connect".into(),
                self.obs_error
                    .clone()
                    .unwrap_or_default()
                    .trim_start_matches("OBS connection problem: ")
                    .to_string(),
            ),
        };
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(head).strong().color(col));
            ui.label(RichText::new(line).color(pal().text_soft));
        });
        if st == ConnState::WrongPassword && small_btn(ui, "Paste again").clicked() {
            self.paste_password(ctx);
        }
        // "Isn't open" and "server off" clear by themselves: try again every
        // 3 seconds while this is on screen, so it connects as soon as OBS is ready.
        if matches!(st, ConnState::NotOpen | ConnState::ServerOff) && self.connect_at.is_none() {
            self.connect_at = Some(now + 3.0);
        }
    }

    /// Get started › Connect OBS.
    pub(super) fn ui_connect_guide(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        ui.label(
            RichText::new("Let Preflight read OBS")
                .size(22.0)
                .family(theme::title_family())
                .strong(),
        );
        ui.label(
            RichText::new("About a minute. Preflight only reads OBS: it never changes a setting.")
                .color(pal().text_soft),
        );
        ui.add_space(6.0);
        let step = |ui: &mut Ui, n: &str, title: &str, how: &str| {
            ui.horizontal(|ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(24.0), egui::Sense::hover());
                ui.painter()
                    .circle_filled(rect.center(), 12.0, pal().accent);
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    n,
                    egui::FontId::proportional(13.0),
                    pal().on_fill,
                );
                ui.label(RichText::new(title).strong().size(15.0));
            });
            ui.add(egui::Label::new(RichText::new(how).color(pal().text_soft)).wrap());
        };
        ui.columns(3, |c| {
            theme::inset(&mut c[0], |ui| {
                step(
                    ui,
                    "1",
                    "Open the WebSocket settings",
                    "In OBS: Tools › WebSocket Server Settings",
                );
                obs_sketch(
                    ui,
                    "OBS › Tools",
                    &[
                        SketchRow::new("Auto-Configuration Wizard", ""),
                        SketchRow::new("Output Timer", ""),
                        SketchRow::new("Scripts", ""),
                        SketchRow::new("WebSocket Server Settings", "").mark(),
                    ],
                );
            });
            theme::inset(&mut c[1], |ui| {
                step(
                    ui,
                    "2",
                    "Turn the server on",
                    "Tick Enable WebSocket server, then click Apply.",
                );
                obs_sketch(
                    ui,
                    "WebSocket Server Settings",
                    &[
                        SketchRow::new("Enable WebSocket server", "").mark().check(),
                        SketchRow::new("Server Port", "4455"),
                        SketchRow::new("Apply", "").mark(),
                    ],
                );
            });
            theme::inset(&mut c[2], |ui| {
                step(
                    ui,
                    "3",
                    "Copy the password",
                    "Click Show Connect Info, then Copy next to the password.",
                );
                obs_sketch(
                    ui,
                    "WebSocket Connect Info",
                    &[
                        SketchRow::new("Server Port", "4455"),
                        SketchRow::new("Server Password", "••••••••  Copy").mark(),
                    ],
                );
            });
        });
        ui.add_space(8.0);
        ui.label(theme::caps("4 · Paste it here", 12.0, pal().accent));
        self.ui_password_box(ui, ctx);
        ui.checkbox(
            &mut self.st.obs_remember_password,
            "Remember the password on this PC (stored encrypted)",
        );
    }
}

/// Words explained: shown beside a setting, and listed in Help. The first
/// entry whose words appear in the setting's name wins, so the more specific
/// ones come first.
/// (term, meaning, words that point to it)
pub(super) const GLOSSARY: &[(&str, &str, &[&str])] = &[
    (
        "Bitrate",
        "How much data per second your stream sends. Higher looks better but needs a faster, steadier connection.",
        &["bitrate"],
    ),
    (
        "Encoder preset",
        "How much work the encoder puts into each frame. A faster preset uses less GPU or CPU time; the picture gets a little softer.",
        &["preset"],
    ),
    (
        "Encoder",
        "The part that squeezes video small enough to send. A GPU encoder (NVENC, AMF, Quick Sync, VA-API) does it without slowing your game much.",
        &["encoder", "nvenc", "amf", "quick sync", "va-api", "x264"],
    ),
    (
        "Keyframe interval",
        "How often the stream sends a full picture. Platforms want one every 2 seconds, so new viewers can start watching quickly.",
        &["keyframe"],
    ),
    (
        "Rate control",
        "How the bitrate moves. CBR keeps it steady, which is what streaming platforms expect.",
        &["rate control", "cbr", "vbr"],
    ),
    (
        "Dropped frames",
        "Frames your internet connection couldn't send in time. Viewers see stutter or buffering.",
        &["dropped"],
    ),
    (
        "Skipped frames",
        "Frames the encoder couldn't finish in time, usually because the GPU was busy with the game.",
        &["skipped"],
    ),
    (
        "Missed frames",
        "Frames OBS couldn't draw in time, because the GPU had no room left.",
        &["missed", "render"],
    ),
    (
        "Output resolution",
        "The size of the picture viewers get. OBS shrinks your screen to it; a lower size needs less bitrate.",
        &["output (scaled)", "resolution"],
    ),
    (
        "Downscale filter",
        "How OBS shrinks the picture. Lanczos is the sharpest; Bilinear is the softest.",
        &["downscale"],
    ),
    (
        "Recording format",
        "The kind of file OBS records. MKV and Hybrid MP4 survive a crash; plain MP4 can be lost.",
        &["recording format", "mkv", "mp4"],
    ),
    (
        "Replay buffer",
        "OBS keeps the last few minutes in memory so you can save a clip. It uses the encoder all the time.",
        &["replay"],
    ),
    (
        "Sample rate",
        "How finely sound is recorded. OBS and your devices should match, usually 48 kHz.",
        &["sample rate"],
    ),
    (
        "Color range",
        "Limited or Full. A mismatch makes blacks grey or crushes dark detail.",
        &["color range", "colour range"],
    ),
    (
        "Enhanced Broadcasting",
        "Twitch's option where OBS sends several qualities at once. It uses more encoder and upload.",
        &["enhanced broadcasting"],
    ),
    (
        "FPS limit",
        "A cap on your game's frame rate. It leaves the GPU room for the stream, so busy scenes stay smooth.",
        &["fps", "frame rate"],
    ),
];

/// The explanation for a setting's name, if it has one.
pub(super) fn explain(setting: &str) -> Option<(&'static str, &'static str)> {
    let s = setting.to_lowercase();
    GLOSSARY
        .iter()
        .find(|(_, _, keys)| keys.iter().any(|k| s.contains(k)))
        .map(|(t, m, _)| (*t, *m))
}

/// "Show me where": a drawing of OBS's Settings window with the section and
/// the setting outlined, from the fix's menu path ("OBS › Settings › Output ›
/// Preset"). Other OBS places get the path drawn as steps. Nothing for game
/// or PC settings, which Preflight can't draw.
pub(super) fn show_me_where(ui: &mut Ui, menu: &str, setting: &str, now: Option<&str>) {
    let parts: Vec<&str> = menu.split('›').map(|p| p.trim()).collect();
    if parts.first() != Some(&"OBS") || parts.len() < 2 {
        return;
    }
    let now = now.unwrap_or("");
    if parts.get(1) == Some(&"Settings") {
        let section = parts.get(2).copied().unwrap_or("General");
        ui.columns(2, |c| {
            let rows: Vec<SketchRow> = [
                "General",
                "Stream",
                "Output",
                "Audio",
                "Video",
                "Hotkeys",
                "Accessibility",
                "Advanced",
            ]
            .into_iter()
            .map(|s| {
                let r = SketchRow::new(s, "");
                if s == section { r.mark() } else { r }
            })
            .collect();
            obs_sketch(&mut c[0], "OBS › Settings", &rows);
            let sub = parts.get(3).copied().filter(|p| *p != setting);
            let mut right: Vec<SketchRow> = Vec::new();
            if let Some(s) = sub {
                right.push(SketchRow::new(s, ""));
            }
            right.push(SketchRow::new(setting, now).mark());
            right.push(SketchRow::new("Apply", "").mark());
            obs_sketch(&mut c[1], section, &right);
        });
    } else {
        let rows: Vec<SketchRow> = parts[1..]
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let r = SketchRow::new(p, "");
                if i + 2 == parts.len() { r.mark() } else { r }
            })
            .collect();
        obs_sketch(ui, "OBS", &rows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_states_say_what_to_do() {
        let e = |x: crate::obs::ObsError| x.to_string();
        use crate::obs::ObsError::*;
        assert_eq!(classify(true, false, None, || false), ConnState::Checking);
        assert_eq!(classify(false, true, None, || false), ConnState::Connected);
        assert_eq!(classify(false, false, None, || false), ConnState::Idle);
        assert_eq!(
            classify(false, false, Some(&e(AuthFailed)), || true),
            ConnState::WrongPassword
        );
        assert_eq!(
            classify(false, false, Some(&e(AuthNeeded)), || true),
            ConnState::NeedsPassword
        );
        assert_eq!(
            classify(false, false, Some(&e(NotRunning)), || false),
            ConnState::NotOpen
        );
        assert_eq!(
            classify(false, false, Some(&e(NotRunning)), || true),
            ConnState::ServerOff
        );
        assert_eq!(
            classify(false, false, Some(&e(Other("x".into()))), || true),
            ConnState::Other
        );
    }

    #[test]
    fn settings_have_plain_explanations() {
        let term = |s: &str| explain(s).map(|e| e.0);
        assert_eq!(term("Keyframe Interval"), Some("Keyframe interval"));
        assert_eq!(term("Encoder Preset"), Some("Encoder preset"));
        assert_eq!(term("Video Encoder"), Some("Encoder"));
        assert_eq!(term("Something unknown"), None);
    }
}
