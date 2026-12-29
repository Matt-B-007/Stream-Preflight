// SPDX-License-Identifier: GPL-3.0-or-later
//! Connecting to OBS: the step-by-step guide (Get started › Connect OBS), the
//! one-line status that says what to do next, and the simple drawings of
//! OBS's own windows used here and by "Show me where" on a fix.

use super::*;
use serde_json::{Value, json};

/// What the line under the password box says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ConnState {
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

    pub(super) fn connect_now(&mut self, ctx: &Ctx) {
        self.connect_at = None;
        if self.conn_rx.is_none() {
            self.connect_obs(ctx);
        }
    }

    /// Checks the password a moment after it's typed or pasted: no Connect button.
    pub(super) fn connect_soon(&mut self, now: f64) {
        self.connect_at = (!self.password.is_empty()).then_some(now + 0.6);
    }

    pub(super) fn connect_tick(&mut self, ctx: &Ctx, now: f64) {
        if let Some(at) = self.connect_at {
            if now >= at {
                self.connect_now(ctx);
            } else {
                ctx.repaint_in(((at - now) * 1000.0) as u64 + 20);
            }
        }
    }

    /// The connection line under the password box.
    pub(super) fn snap_conn(&mut self) -> Value {
        let now = self.clock;
        let st = self.conn_state(now);
        let version = self
            .obs
            .as_ref()
            .map(|o| o.obs_version.clone())
            .unwrap_or_default();
        let (tone, head, line) = match st {
            ConnState::Idle => return Value::Null,
            ConnState::Checking => ("info", "Checking…".to_string(), format!("Looking for OBS at {}:{}.", self.st.obs_host, self.st.obs_port)),
            ConnState::Connected => ("good", format!("Connected to OBS {version}"), "Nothing else to do. Preflight connects by itself next time.".into()),
            ConnState::NotOpen => ("warn", "OBS isn't open".into(), "Start OBS. Preflight connects by itself as soon as it opens.".into()),
            ConnState::ServerOff => ("warn", "The WebSocket server is off".into(), "In OBS: Tools › WebSocket Server Settings, tick Enable WebSocket server, then Apply. It's built into OBS 28 and newer.".into()),
            ConnState::NeedsPassword => ("warn", "OBS needs its password".into(), "Copy it from Show Connect Info (step 3) and paste it above.".into()),
            ConnState::WrongPassword => ("bad", "That password didn't work".into(), "Copy it again from Show Connect Info. Clicking Generate in OBS makes a new one.".into()),
            ConnState::Other => ("bad", "Couldn't connect".into(), self.obs_error.clone().unwrap_or_default().trim_start_matches("OBS connection problem: ").to_string()),
        };
        json!({"tone": tone, "head": head, "line": line, "wrong": st == ConnState::WrongPassword})
    }

    pub(super) fn connect_obs(&mut self, ctx: &Ctx) {
        self.start_watch(ctx);
        let (tx, rx) = channel();
        let (h, p, pw) = (self.st.obs_host.clone(), self.st.obs_port, self.pw());
        let hub = self.watch.as_ref().map(|w| w.cmd.clone());
        let c = ctx.clone();
        std::thread::spawn(move || {
            let r = obs_now(hub.as_ref(), &h, p, pw.as_deref());
            let _ = tx.send(r);
            c.request_repaint();
        });
        self.conn_rx = Some(rx);
    }

    pub(super) fn pw(&self) -> Option<String> {
        if self.password.is_empty() {
            None
        } else {
            Some(self.password.clone())
        }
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
