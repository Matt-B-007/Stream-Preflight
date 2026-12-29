// SPDX-License-Identifier: GPL-3.0-or-later
//! What the window shows, as one JSON snapshot: the frame around every page,
//! and what several pages share. Each page builds its own part in its own file.

use super::*;
use serde_json::{Value, json};

pub(super) fn tone(t: Tone) -> Value {
    serde_json::to_value(t).unwrap_or(Value::Null)
}

pub(super) fn platforms_text(st: &Settings, sep: &str) -> String {
    if st.platforms.is_empty() {
        st.platform.name().to_string()
    } else {
        st.platforms.join(sep)
    }
}

impl App {
    /// The whole snapshot: the frame around every screen, then the open screen.
    pub fn snapshot(&mut self, ctx: &Ctx) -> Value {
        let now = ctx.time();
        let mut v = json!({
            "shell": self.snap_shell(now),
            "screen": screen_name(self.screen, self.step),
        });
        let page = match (self.screen, self.step) {
            (Screen::Deck, _) => self.snap_deck(),
            (Screen::TestAndFixes, STEP_FIXES) => self.snap_fixes(),
            // Fixes ends on the Deck: "Ready to go live" lives there now.
            (Screen::TestAndFixes, STEP_DONE) => self.snap_deck(),
            (Screen::TestAndFixes, _) => self.snap_test(),
            (Screen::Live, _) => self.snap_live(),
            (Screen::Details, _) => self.snap_details(),
            (Screen::History, _) => self.snap_history(),
            (Screen::Settings, _) => self.snap_settings(),
            (Screen::Help, _) => self.snap_help(),
            (Screen::GetStarted, _) => self.snap_get_started(),
        };
        v["page"] = page;
        // Details carries the last test's numbers (the test result keeps it short).
        if self.screen == Screen::Details {
            let d = self.snap_test_done();
            v["page"]["last_test"] = if d.is_null() {
                Value::Null
            } else {
                json!({"numbers": d["numbers"], "details": d["details"], "notes": d["notes"]})
            };
        }
        if v["shell"]["problem"].is_null() && v["page"]["still_waiting"] == true {
            let no_game = !self.games.iter().any(|g| g.running);
            v["shell"]["problem"] = json!({"tone": "warn",
                "text": if no_game { "The test is waiting: start your game, then press Record in OBS." } else { "The test is waiting for OBS to record: look for a red Record button and a running timer." },
                "button": ["Why?", "help_open", "2"]});
        }
        if self.screen == Screen::TestAndFixes {
            v["page"]["extras"] = self.snap_preflight_extras();
        }
        // The readings strip, above Details.
        if self.screen == Screen::Details {
            v["readings"] = match self.readings() {
                Some(tiles) => tiles.iter().map(|(label, value, series, tone)| json!({"label": label, "value": value, "series": series, "tone": tone})).collect(),
                None => Value::Null,
            };
        }
        v["dialogs"] = self.snap_dialogs(now);
        v
    }

    /// Above Test, Fixes and Ready: connect OBS first, "you're now playing
    /// another game", and "welcome back, nothing changed".
    fn snap_preflight_extras(&self) -> Value {
        let measuring = self
            .test_handle
            .as_ref()
            .map(|h| matches!(h.phase(), Phase::Measuring))
            .unwrap_or(false);
        let showing = self
            .test
            .as_ref()
            .and_then(|t| t.game_running.clone().or_else(|| t.game_guess.clone()));
        let running = self
            .games
            .iter()
            .find(|g| g.running)
            .map(|g| g.name.clone());
        let switch = match (&running, &showing) {
            (Some(r), Some(sh))
                if r != sh && !measuring && self.switch_dismissed.as_ref() != Some(r) =>
            {
                json!({
                    "head": format!("You're now playing {r}. Your results are for {sh}."),
                    "test": format!("Test {r}"),
                    "saved": if self.saved_games().contains(r) { Some(format!("Show {r}'s last results")) } else { None },
                    "keep": format!("Keep showing {sh}"),
                })
            }
            _ => Value::Null,
        };
        let welcome = self.returning.then(|| {
            let when = self.st.last_preflight.as_ref().map(|l| history::fmt_time(l.time)).unwrap_or_default();
            let (imp, opt) = self.open_counts();
            json!({
                "text": format!("Same game, settings and OBS scene as {when}, so there is no need to test again."),
                "open": if imp + opt > 0 { Some(format!("Still open from last time: {}. Fixes goes through them.", count_words(imp, opt))) } else { None },
            })
        });
        let obs_missing = (!self.obs_connected() && self.step <= STEP_FIXES).then_some(if self.step == STEP_TEST {
            "The test measures OBS while it records. You can still look around and read how it works."
        } else {
            "Fixes come from OBS's settings and a test. You can still read what's here."
        });
        json!({"switch": switch, "welcome": welcome, "obs_missing": obs_missing})
    }

    fn snap_shell(&mut self, now: f64) -> Value {
        let connected = self.obs_connected();
        let pw_needed = self
            .obs_error
            .as_deref()
            .map(|e| e.contains("password"))
            .unwrap_or(false);
        let game = self
            .current_game()
            .or_else(|| self.analysis.setup.game_name.clone());
        let running = game
            .as_ref()
            .map(|g| self.games.iter().any(|x| &x.name == g && x.running))
            .unwrap_or(false);
        let games: Vec<String> = self.switch_options();
        let (imp, _) = self.open_counts();
        let test_done = self.test.is_some() || self.returning;
        // Nothing to count while Get started is all there is.
        let fixes_badge = if imp > 0 && !self.first_run() {
            json!({"kind": "count", "n": imp})
        } else if test_done {
            json!({"kind": "tick"})
        } else {
            json!({"kind": "none"})
        };
        let on_pf = self.screen == Screen::TestAndFixes;
        let here = |s: &str| -> bool {
            match s {
                "deck" => {
                    matches!(
                        self.screen,
                        Screen::Deck | Screen::GetStarted | Screen::Details
                    ) || (on_pf && (self.step == STEP_DONE || self.step < STEP_TEST))
                }
                "test" => on_pf && self.step == STEP_TEST,
                "fixes" => on_pf && self.step == STEP_FIXES,
                "live" => self.screen == Screen::Live,
                "history" => self.screen == Screen::History,
                _ => false,
            }
        };
        let rail: Vec<Value> = [
            ("deck", "Deck", "Your overview", json!({"kind": "none"})),
            (
                "test",
                "Test",
                "Before you stream",
                if test_done {
                    json!({"kind": "tick"})
                } else {
                    json!({"kind": "none"})
                },
            ),
            ("fixes", "Fixes", "What to fix", fixes_badge),
            (
                "live",
                "Live",
                "While you stream",
                if self.live.is_some() {
                    json!({"kind": "dot"})
                } else {
                    json!({"kind": "none"})
                },
            ),
            (
                "history",
                "History",
                "After you stream",
                json!({"kind": "none"}),
            ),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, (id, name, what, badge))| {
            json!({"id": id, "name": name, "what": what, "badge": badge,
                   "here": here(id), "key": i + 1})
        })
        .collect();
        // One banner at a time, most important first.
        let banner = match self.banner_pick() {
            1 => json!({"kind": "flag_question", "tone": "warn",
                "title": "Is this a real stream?",
                "text": "You started streaming, but Preflight still thinks ?bandwidthtest=true is in your stream key and no test is running. If the flag is still there, Twitch hides your stream from viewers. OBS › Settings › Stream › Stream Key.",
                "buttons": [["It's real: I removed the flag", "flag_real"], ["It's a test stream", "flag_test"]]}),
            2 => json!({"kind": "flag", "tone": "warn",
                "title": "Remove ?bandwidthtest=true from your stream key before you go live.",
                "text": "While it's there, Twitch accepts your stream but shows it to no one. OBS › Settings › Stream › Stream Key.",
                "buttons": [["I removed it", "flag_removed"]]}),
            3 => {
                let msg = self.fail_banner.clone().unwrap_or_default();
                let mut b = vec![json!(["Report a problem", "fail_report"])];
                if let Some((l, _)) = err_action(&msg) {
                    b.insert(0, json!([l, "fail_fix"]));
                }
                b.push(json!(["Dismiss", "fail_dismiss"]));
                json!({"kind": "fail", "tone": "bad",
                    "title": format!("Something went wrong. {msg}"),
                    "text": "The details are attached if you save a report.",
                    "buttons": b})
            }
            4 => {
                let (text, col) = self.stream_notice.clone().unwrap_or_default_notice();
                json!({"kind": "stream", "tone": tone(col), "title": text,
                    "text": "Your stream summary is ready",
                    "buttons": [["See the summary", "stream_see"], ["Dismiss", "stream_dismiss"]]})
            }
            _ => Value::Null,
        };
        let crash = self.crash_notice.as_ref().map(|u| {
            json!({"title": "Stream Preflight closed unexpectedly last time",
                "text": if u.crash_file.is_some() {
                    "It saved what went wrong. A report helps get it fixed; you can read it before sharing it."
                } else {
                    "It may have been closed by the system or a power cut. If it keeps happening, a report helps."
                }})
        });
        let scan = self.scan.as_ref().map(|j| {
            let p = j.net_progress.lock().map(|p| *p).unwrap_or(0.0);
            json!({"step": j.step, "progress": p})
        });
        let toast = self.toast.as_ref().and_then(|t| {
            if now > t.until {
                return None;
            }
            Some(json!({
                "msg": match &t.note { Some(n) => format!("{} · {n}", t.msg), None => t.msg.clone() },
                "undo": t.undo.is_some(),
            }))
        });
        if self.toast.as_ref().is_some_and(|t| now > t.until) {
            self.finish_toast();
        }
        let update = match &self.update_result {
            Some(Ok(u)) if u.newer && u.latest != self.st.skipped_version => {
                Some(json!({"version": u.latest, "done": self.install_done()}))
            }
            _ => None,
        };
        json!({
            "version": crate::util::VERSION,
            "obs": {
                "connected": connected,
                "text": if connected { "OBS connected" } else if pw_needed { "OBS needs its password" } else { "OBS not connected" },
                "sub": if connected { "" } else { "· Connect" },
            },
            "game": {"name": game.clone().unwrap_or_else(|| "No game running".into()),
                     "running": running,
                     // How you stream for this game (the top bar's game menu changes it).
                     "style": game.as_ref().map(|_| format!("{:?}", self.st.style)),
                     "choices": games.iter().filter(|g| Some(*g) != game.as_ref()).collect::<Vec<_>>()},
            "live": self.live.as_ref().map(|l| crate::streamwatch::fmt_t(l.elapsed)),
            "rail": rail,
            "banner": banner,
            "crash": crash,
            "scan": scan,
            "toast": toast,
            "update": update,
            "problem": self.problem(connected, pw_needed),
            "theme": match self.st.theme {
                crate::config::ThemeChoice::Dark => "dark",
                crate::config::ThemeChoice::Light => "light",
                crate::config::ThemeChoice::System => "system",
            },
            "text_scale": self.st.text_scale,
            "reduce_motion": self.st.reduce_motion,
            "grid": self.st.backdrop_grid && !self.st.reduce_motion,
            "tray": self.tray.is_some(),
            "hidden": self.hidden,
        })
    }

    // -----------------------------------------------------------------------
    // Live

    /// The two scores, for page headers.
    pub(super) fn snap_scores(&self) -> Value {
        let a = &self.analysis;
        json!({
            "smooth": a.smoothness,
            "setup": a.setup_shown(),
            // Something important is left: "Your settings" isn't "Good" yet.
            "open": self.open_counts().0 > 0,
        })
    }
}

/// The QML page for a screen.
fn screen_name(s: Screen, step: u8) -> &'static str {
    match (s, step) {
        (Screen::Deck, _) => "deck",
        (Screen::TestAndFixes, STEP_FIXES) => "fixes",
        (Screen::TestAndFixes, STEP_DONE) => "deck",
        (Screen::TestAndFixes, _) => "test",
        (Screen::Live, _) => "live",
        (Screen::Details, _) => "details",
        (Screen::History, _) => "history",
        (Screen::Settings, _) => "settings",
        (Screen::Help, _) => "help",
        (Screen::GetStarted, _) => "get_started",
    }
}

/// A score's word: Great 90+, Good 75+, Needs work 50+, else Rough.
pub(super) fn score_word(score: u8) -> &'static str {
    match score {
        90.. => "Great",
        75.. => "Good",
        50.. => "Needs work",
        _ => "Rough",
    }
}

trait NoticeDefault {
    fn unwrap_or_default_notice(self) -> (String, Tone);
}

impl NoticeDefault for Option<(String, Tone)> {
    fn unwrap_or_default_notice(self) -> (String, Tone) {
        self.unwrap_or((String::new(), Tone::Good))
    }
}

pub(super) fn status_name(s: Status) -> &'static str {
    match s {
        Status::Ok => "good",
        Status::Warn => "warn",
        Status::Bad => "bad",
        Status::Unknown => "muted",
    }
}
