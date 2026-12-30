// SPDX-License-Identifier: GPL-3.0-or-later
//! The Deck's preflight checklist: one line each for your game, encoder,
//! upload and mic, then anything in OBS to look at, then your own ticks.
//! A line is only "ok" when something was measured or read.

use super::*;
use serde_json::{Value, json};

/// How a line looks. Each has its own shape, so colour is never needed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mark {
    Ok,
    Warn,
    /// Not measured, or not something Preflight can judge.
    Unknown,
}

impl Mark {
    fn name(self) -> &'static str {
        match self {
            Mark::Ok => "ok",
            Mark::Warn => "warn",
            Mark::Unknown => "unknown",
        }
    }
}

/// The line a fix belongs to. Every fix has one, so nothing important is
/// left off the list.
pub(super) fn line_of(id: &str) -> &'static str {
    match id {
        "bitrate_network" | "bitrate_platform" | "bitrate_past" | "net_unsteady" => "upload",
        "encoder" | "encoder_lag" | "enc_load" | "preset" | "cpu_encodes" | "encode_budget"
        | "rec_encoder" | "multitrack" | "replay_buffer" => "encoder",
        "mic_quiet" | "audio_balance" => "mic",
        _ => match analysis::place_of(id) {
            analysis::Place::Game => "game",
            analysis::Place::Pc => "pc",
            analysis::Place::Obs => "obs",
        },
    }
}

/// What's wrong, in two to four words.
fn short_problem(id: &str) -> &'static str {
    match id {
        "gpu_maxed" | "gpu_maybe" | "gpu_near" => "leaves OBS no GPU room",
        "cpu_high" => "fills your CPU",
        "net_unsteady" => "unsteady",
        "encoder" | "cpu_encodes" => "runs on your CPU",
        "encoder_lag" => "skipping frames",
        "enc_load" | "encode_budget" => "nearly full",
        "mic_quiet" => "too quiet",
        "audio_balance" => "quieter than the game",
        "heat" => "running hot",
        "hogs" => "other programs are busy",
        "disk_space" => "low on disk space",
        "slow_disk" => "slow disk for recording",
        _ => "needs a change",
    }
}

/// The lines about what's measured: what a test, a stream or OBS said.
#[derive(Default)]
pub(super) struct Facts {
    pub connected: bool,
    /// The saved test doesn't show, but nothing has changed since it passed.
    pub same_as_last_time: bool,
    pub tested: bool,
    pub game: bool,
    pub fps: Option<f32>,
    pub gpu_full: bool,
    /// Frames OBS skipped in the test, in percent (tests with OBS only).
    pub skipped: Option<f32>,
    pub kbps: Option<u32>,
    pub kbps_fits_up_to: Option<u32>,
    /// The upload was tested, or a stream at this bitrate went well.
    pub upload_known: bool,
    pub mic_heard: bool,
}

type Said = (Mark, String);

fn game_says(f: &Facts) -> Said {
    match (f.tested && f.game, f.fps) {
        (true, Some(v)) if f.gpu_full => (Mark::Ok, format!("{v:.0} fps, GPU nearly full")),
        (true, Some(v)) => (Mark::Ok, format!("{v:.0} fps")),
        (true, None) => (Mark::Ok, "tested, no fps reading".into()),
        _ if f.same_as_last_time => (Mark::Ok, "same as last time".into()),
        _ if f.tested => (Mark::Unknown, "no game in the last test".into()),
        _ => (Mark::Unknown, "not tested yet".into()),
    }
}

fn encoder_says(f: &Facts) -> Said {
    match f.skipped {
        Some(s) if s < 0.5 => (Mark::Ok, "keeping up".into()),
        Some(s) => (Mark::Unknown, format!("skipped {s:.1}% of frames")),
        None if f.same_as_last_time => (Mark::Ok, "same as last time".into()),
        None if f.tested => (Mark::Unknown, "tested without OBS".into()),
        None => (Mark::Unknown, "not tested yet".into()),
    }
}

fn upload_says(f: &Facts) -> Said {
    match (f.kbps, f.kbps_fits_up_to) {
        (None, _) => (Mark::Unknown, "bitrate not known".into()),
        // "Don't suggest again", or changed but not seen in OBS yet.
        (Some(b), Some(up_to)) if up_to < b => {
            (Mark::Unknown, format!("{b}; up to {up_to} would fit"))
        }
        (Some(b), _) if f.upload_known => (Mark::Ok, format!("{b} fits")),
        (Some(b), _) => (Mark::Unknown, format!("{b}, upload not tested")),
    }
}

fn mic_says(f: &Facts) -> Said {
    if !f.connected {
        (Mark::Unknown, "OBS isn't connected".into())
    } else if f.mic_heard {
        (Mark::Ok, "clear".into())
    } else {
        (Mark::Unknown, "on, not heard in a test".into())
    }
}

fn row(key: &str, name: &str, said: Said) -> Value {
    json!({"key": key, "mark": said.0.name(), "name": name, "answer": said.1, "detail": "", "ack": false})
}

impl App {
    pub(super) fn facts(&self) -> Facts {
        let t = self.test.as_ref();
        let o = self.obs.as_ref().filter(|o| o.connected);
        let kbps = o.and_then(|o| o.bitrate_kbps);
        // A stream of 5 minutes or more at this bitrate that lost almost nothing.
        let stream_ok = match (self.streams.first(), self.stream_sums.first(), kbps) {
            (Some(l), Some(p), Some(b)) => {
                p.duration >= 300.0 && p.net_frac < 0.005 && l.target_kbps.is_some_and(|k| k >= b)
            }
            _ => false,
        };
        Facts {
            connected: o.is_some(),
            same_as_last_time: self.returning,
            tested: t.is_some(),
            game: t.is_some_and(|t| t.game_running.is_some() || t.game_guess.is_some()),
            fps: t.and_then(|t| t.game_fps),
            gpu_full: t.is_some_and(|t| t.gpu_avg.unwrap_or(0.0) >= 92.0),
            skipped: t
                .filter(|t| t.with_obs && t.output_total > 0)
                .map(|t| t.output_skipped as f32 * 100.0 / t.output_total as f32),
            kbps,
            kbps_fits_up_to: self.bitrate_goal(),
            upload_known: self.net.as_ref().is_some_and(|n| n.ok) || stream_ok,
            mic_heard: t.is_some_and(|t| t.mic_db.is_some()),
        }
    }

    pub(super) fn snap_checklist(&self) -> Value {
        let f = self.facts();
        let issues = &self.analysis.issues;
        let important = |i: &&Issue| !analysis::is_optional(i);
        let open: Vec<&Issue> = issues
            .iter()
            .filter(important)
            .filter(|i| !self.st.kept_issues.contains(&i.id) && !self.fixed.contains(&i.id))
            .collect();
        // Marked as changed, but nothing has shown it yet.
        let changed: Vec<&Issue> = issues
            .iter()
            .filter(important)
            .filter(|i| self.fixed.contains(&i.id))
            .collect();
        let problem = |key: &str| -> Option<Said> {
            let mine: Vec<&&Issue> = open.iter().filter(|i| line_of(&i.id) == key).collect();
            match mine.as_slice() {
                [] => changed
                    .iter()
                    .any(|i| line_of(&i.id) == key)
                    .then(|| (Mark::Unknown, "changed, not tested yet".into())),
                [one] if one.id.starts_with("bitrate_") => Some((
                    Mark::Warn,
                    match f.kbps {
                        Some(b) => format!("{b} is too much"),
                        None => "bitrate too high".into(),
                    },
                )),
                [one] => Some((Mark::Warn, short_problem(&one.id).into())),
                many => Some((Mark::Warn, format!("{} things to change", many.len()))),
            }
        };
        let mut rows = vec![
            row(
                "game",
                "Game",
                problem("game").unwrap_or_else(|| game_says(&f)),
            ),
            row(
                "encoder",
                "Encoder",
                problem("encoder").unwrap_or_else(|| encoder_says(&f)),
            ),
            row(
                "upload",
                "Upload",
                problem("upload").unwrap_or_else(|| upload_says(&f)),
            ),
        ];
        // OBS's own state comes before how the mic sounded.
        let (checks, ticks) = self.go_checks();
        let mic_check = checks.iter().find(|c| c.0 == "mic");
        rows.push(match mic_check {
            Some((k, _, title, detail)) => {
                json!({"key": k, "mark": "warn", "name": "Mic", "answer": if title.contains("muted") { "muted in OBS" } else { "none in OBS" }, "detail": detail, "ack": true})
            }
            None if self.st.go_kept.iter().any(|k| k == "mic") => {
                row("mic", "Mic", (Mark::Unknown, "not checked".into()))
            }
            None => row(
                "mic",
                "Mic",
                problem("mic").unwrap_or_else(|| mic_says(&f)),
            ),
        });
        for (key, name) in [("pc", "Your PC"), ("obs", "OBS settings")] {
            if let Some(p) = problem(key) {
                rows.push(row(key, name, p));
            }
        }
        for (key, status, title, detail) in checks.iter().filter(|c| c.0 != "mic") {
            rows.push(json!({
                "key": key,
                "mark": if *status == Status::Unknown { "unknown" } else { "warn" },
                "name": title,
                "answer": match (*key, *status) {
                    ("obs", _) => "open OBS",
                    (_, Status::Unknown) => "you check",
                    _ => "take a look",
                },
                "detail": detail,
                "ack": *key != "obs",
            }));
        }
        for (key, title, done) in ticks {
            rows.push(json!({
                "key": key, "mark": "tick", "done": done, "name": title,
                "answer": if done { "checked" } else { "you check" }, "detail": "", "ack": false,
            }));
        }
        json!(rows)
    }

    /// The same list while something is being measured: what's known so far.
    pub(super) fn snap_checklist_measuring(&self) -> Value {
        let f = self.facts();
        let (skipped, streaming) = self
            .test_handle
            .as_ref()
            .and_then(|h| {
                h.state
                    .lock()
                    .ok()
                    .map(|s| (s.skipped_pct, s.stream_active))
            })
            .unwrap_or((None, false));
        let game = self.games.iter().find(|g| g.running);
        let streaming = streaming || self.live.is_some();
        json!([
            row(
                "game",
                "Game",
                match game {
                    Some(g) => (Mark::Ok, format!("{} is running", g.name)),
                    None => (Mark::Unknown, "none spotted yet".into()),
                }
            ),
            row(
                "encoder",
                "Encoder",
                match skipped {
                    Some(s) if s < 0.5 => (Mark::Ok, "keeping up".into()),
                    Some(s) => (Mark::Warn, format!("skipping {s:.1}% of frames")),
                    None => (Mark::Unknown, "not known yet".into()),
                }
            ),
            row(
                "upload",
                "Upload",
                if streaming {
                    (Mark::Unknown, "measured when you stop".into())
                } else {
                    (Mark::Unknown, "only while streaming".into())
                }
            ),
            row(
                "mic",
                "Mic",
                match self.go_checks().0.iter().find(|c| c.0 == "mic") {
                    Some(c) if c.2.contains("muted") => (Mark::Warn, "muted in OBS".into()),
                    Some(_) => (Mark::Warn, "none in OBS".into()),
                    None if f.connected => (Mark::Unknown, "on; its level comes at the end".into()),
                    None => (Mark::Unknown, "OBS isn't connected".into()),
                }
            ),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_is_never_shown_as_good() {
        let f = Facts::default();
        for said in [
            game_says(&f),
            encoder_says(&f),
            upload_says(&f),
            mic_says(&f),
        ] {
            assert_eq!(said.0, Mark::Unknown, "{}", said.1);
        }
        // Tested, but on the desktop and without OBS.
        let f = Facts {
            tested: true,
            connected: true,
            kbps: Some(6000),
            ..Facts::default()
        };
        for said in [
            game_says(&f),
            encoder_says(&f),
            upload_says(&f),
            mic_says(&f),
        ] {
            assert_eq!(said.0, Mark::Unknown, "{}", said.1);
        }
    }

    #[test]
    fn measured_lines_say_what_was_measured() {
        let f = Facts {
            tested: true,
            connected: true,
            game: true,
            fps: Some(141.2),
            skipped: Some(0.0),
            kbps: Some(4500),
            upload_known: true,
            mic_heard: true,
            ..Facts::default()
        };
        assert_eq!(game_says(&f), (Mark::Ok, "141 fps".into()));
        assert_eq!(encoder_says(&f), (Mark::Ok, "keeping up".into()));
        assert_eq!(upload_says(&f), (Mark::Ok, "4500 fits".into()));
        assert_eq!(mic_says(&f), (Mark::Ok, "clear".into()));
        // A bitrate kept against advice isn't called good.
        let kept = Facts {
            kbps: Some(9000),
            kbps_fits_up_to: Some(4500),
            ..f
        };
        assert_eq!(upload_says(&kept).0, Mark::Unknown);
    }

    #[test]
    fn every_fix_has_a_line() {
        for (id, line) in [
            ("bitrate_past", "upload"),
            ("bitrate_effects", "game"),
            ("gpu_maxed", "game"),
            ("encoder_lag", "encoder"),
            ("mic_quiet", "mic"),
            ("heat", "pc"),
            ("keyframes", "obs"),
            ("something_new", "obs"),
        ] {
            assert_eq!(line_of(id), line, "{id}");
        }
    }
}
