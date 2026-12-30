// SPDX-License-Identifier: GPL-3.0-or-later
//! The Deck: Get started on its own, then one plain answer (Go, or what's in
//! the way), what to do about it, the preflight checklist and the last stream.

use super::lastchange::{LastChange, StreamPoint, TestPoint, Verdict};
use super::*;
use serde_json::{Value, json};

// ---------------------------------------------------------------------------
// Home, the top status bar and the simple sidebar

/// Are you ready to go live? The Deck and Live both answer from this.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum GoState {
    /// OBS's settings haven't been read.
    NoObs,
    /// This many important fixes are open.
    Fix(usize),
    Untested,
    /// This many lines on the preflight checklist are open.
    LastLook(usize),
    Ready,
}

pub(super) fn go_state(settings_read: bool, fixes: usize, tested: bool, checks: usize) -> GoState {
    if !settings_read {
        GoState::NoObs
    } else if fixes > 0 {
        GoState::Fix(fixes)
    } else if !tested {
        GoState::Untested
    } else if checks > 0 {
        GoState::LastLook(checks)
    } else {
        GoState::Ready
    }
}

impl App {
    fn hint_seen(&self, id: &str) -> bool {
        self.st.hints_seen.iter().any(|h| h == id)
    }

    /// Get started has the Deck to itself until OBS has been connected once
    /// and you've said how you stream (or you hide it, or run a test).
    pub(super) fn first_run(&self) -> bool {
        let tested = self.test.is_some() || !self.st.game_memory.is_empty();
        let obs = self.obs_connected() || self.hint_seen("obs_seen");
        !tested && !self.hint_seen("getstarted_hidden") && !(obs && self.hint_seen("picked_style"))
    }

    /// The last checks still open, by name.
    pub(super) fn checks_left(&self) -> Vec<String> {
        let (open, manual) = self.go_checks();
        let ticks = manual.into_iter().filter(|m| !m.2).map(|m| m.1);
        open.into_iter().map(|c| c.2).chain(ticks).collect()
    }

    pub(super) fn go_state(&self) -> GoState {
        go_state(
            self.analysis.setup_shown().is_some(),
            self.open_counts().0,
            self.test.is_some() || self.returning,
            self.checks_left().len(),
        )
    }

    /// The one number on the Deck: the weaker of how smoothly the last test
    /// ran and how good the settings are, so it never hides a problem.
    pub(super) fn deck_score(&self) -> Option<u8> {
        let a = &self.analysis;
        match (a.smoothness, a.setup_shown()) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        }
    }

    /// How long the next test is, as the Test page will run it.
    pub(super) fn test_length(&self) -> &'static str {
        if self.quick_next {
            "1-minute"
        } else {
            "2-minute"
        }
    }

    /// One problem at a time, in the same place on every page: one sentence
    /// and one button. (Test waiting is added by `snapshot`, from the Test page.)
    pub(super) fn problem(&self, connected: bool, pw_needed: bool) -> Value {
        let seen = self.st.hints_seen.iter().any(|h| h == "obs_seen");
        // Still looking for the first time: nothing to say yet.
        let first_look = self.obs.is_none() && self.obs_error.is_none();
        if connected || !seen || first_look || self.screen == Screen::GetStarted {
            return Value::Null;
        }
        if pw_needed {
            json!({"tone": "warn", "text": "OBS needs its password before Preflight can read it.", "button": ["Enter it", "connect_obs"]})
        } else {
            json!({"tone": "warn", "text": "Preflight can't reach OBS. Is OBS open?", "button": ["Connect", "connect_obs"]})
        }
    }

    pub(super) fn snap_deck(&mut self) -> Value {
        if self.first_run() {
            return json!({
                "get_started": {
                    "obs": self.obs_connected() || self.hint_seen("obs_seen"),
                    "style": format!("{:?}", self.st.style),
                    "styles": STYLE_LINES.iter().map(|(s, l)| json!({"id": format!("{s:?}"), "name": style_label(*s),
                        "line": if *s == Style::Balanced { "Smooth game and a clean stream. A good place to start." } else { l }})).collect::<Vec<_>>(),
                    "platforms": (["Twitch", "YouTube", "Kick"].iter().map(|p| json!({"name": p,
                        "on": self.st.platforms.iter().any(|x| x == p) || (self.st.platforms.is_empty() && self.st.platform.name() == *p)})).collect::<Vec<_>>()),
                    "next": format!("Next: the {} test", self.test_length()),
                    "head": format!("Two quick steps, then a {} test", self.test_length()),
                },
            });
        }
        let state = self.go_state();
        self.note_ready(state == GoState::Ready);
        let (_, opt) = self.open_counts();
        let last = self.last_change();
        let calm = matches!(state, GoState::LastLook(_) | GoState::Ready);
        let measuring = self.snap_measuring();
        let mut v = json!({});
        // The result of a change sits beside the answer once nothing is left
        // to fix; until then it's one line above it.
        let done = match &last {
            Some(LastChange::Done(o)) => Some(o),
            _ => None,
        };
        let beside = calm && self.first_problem().is_none() && measuring.is_null();
        v["payoff"] = match (done, &self.compare) {
            // One thing at a time while something is measured.
            _ if !measuring.is_null() => Value::Null,
            (Some(o), _) if !beside => json!({
                "tone": verdict_tone(o.verdict), "head": verdict_head(o.verdict), "sub": o.head,
            }),
            (None, Some(c)) => {
                let (b, a) = (c.before_score, c.after_score);
                json!({
                    "tone": if a > b { "good" } else if a < b { "warn" } else { "soft" },
                    "head": if a > b { "It ran more smoothly this time" } else if a < b { "It ran less smoothly this time" } else { "About the same as before" },
                    "sub": format!("Compared with your last test: {b} before, {a} now, of 100."),
                })
            }
            _ => Value::Null,
        };
        v["hero"] = if measuring.is_null() {
            self.snap_hero(state, last.as_ref())
        } else {
            measuring
        };
        v["checklist"] = if v["hero"]["measuring"] == true {
            self.snap_checklist_measuring()
        } else {
            self.snap_checklist()
        };
        // Nothing important left: the optional ones, as one line.
        let now = v["hero"]["measuring"] == true;
        let wins = (calm && opt > 0 && !now)
            .then(|| {
                let first = fix_order(&self.analysis.issues, &self.st.kept_issues)
                    .into_iter()
                    .find(|i| !self.fixed.contains(&i.id))?;
                Some(json!({
                    "text": format!("{}.", self.change_title(&first)),
                    "button": format!("See {}", crate::util::count(opt, "small win")),
                }))
            })
            .flatten();
        v["last_stream"] = if wins.is_none() && !now {
            self.snap_last_stream()
        } else {
            Value::Null
        };
        v["wins"] = json!(wins);
        v["auto"] = json!(self.st.measure_recordings);
        v
    }

    /// The first thing in OBS to sort out before going live.
    fn first_problem(&self) -> Option<GoCheck> {
        self.go_checks().0.into_iter().next()
    }

    pub(super) fn last_change(&self) -> Option<LastChange> {
        let streams: Vec<StreamPoint> = self
            .streams
            .iter()
            .zip(&self.stream_sums)
            .filter(|(_, p)| p.duration >= 300.0)
            .map(|(l, p)| StreamPoint {
                time: l.started_at,
                internet: p.net_frac * 100.0,
                pc: p.enc_frac * 100.0,
            })
            .collect();
        let tests: Vec<TestPoint> = self
            .history
            .entries
            .iter()
            .filter(|e| e.kind == "test")
            .map(|e| TestPoint {
                time: e.time,
                game: e.game.clone(),
                skipped: e.skipped_pct,
                smooth: e.smooth,
            })
            .collect();
        super::lastchange::last_change(
            &self.st.change_log,
            &streams,
            &tests,
            crate::util::unix_now(),
        )
    }

    /// The big word, and beside it the one thing to do or what your last
    /// change did.
    fn snap_hero(&self, state: GoState, last: Option<&LastChange>) -> Value {
        let a = &self.analysis;
        let (smooth, setup) = (a.smoothness, a.setup_shown());
        let problem = self.first_problem();
        let (word, tone, line) = match state {
            GoState::NoObs => (
                "Not yet",
                "warn",
                "Preflight hasn't read your OBS settings.".to_string(),
            ),
            GoState::Fix(1) => (
                "Not yet",
                "warn",
                "One thing would hurt your stream.".to_string(),
            ),
            GoState::Fix(n) => (
                "Not yet",
                "warn",
                format!("{n} things would hurt your stream."),
            ),
            GoState::Untested => (
                "Not yet",
                "warn",
                "Your settings look good. Test them first.".to_string(),
            ),
            GoState::LastLook(n) => (
                "Almost",
                "warn",
                format!("{} left on the list below.", crate::util::count(n, "check")),
            ),
            GoState::Ready => (
                "Go",
                "go",
                "Start streaming in OBS when you like.".to_string(),
            ),
        };
        let tested = self.test.as_ref().map(|t| {
            let game = t.game_running.clone().or_else(|| t.game_guess.clone());
            format!(
                "Tested {}{}.",
                history::fmt_time(t.started_at),
                game.map(|g| format!(" with {g}"))
                    .unwrap_or_else(|| " (no game running)".into())
            )
        });
        let test_word = if self.test.is_some() {
            "Test again".to_string()
        } else {
            format!("Run a {} test", self.test_length())
        };
        let mut h = json!({
            "measuring": false,
            "word": word, "tone": tone, "line": line,
            "score": self.deck_score(),
            "hover": match (smooth, setup) {
                (Some(x), Some(y)) => format!("The weaker of two scores: how smoothly your last test ran ({x}) and your settings ({y})."),
                (None, Some(y)) => format!("Your settings: {y} of 100. A test adds how smoothly it runs."),
                (Some(x), None) => format!("How smoothly your last test ran: {x} of 100."),
                _ => String::new(),
            },
            "bars": Value::Null, "primary": Value::Null, "secondary": Value::Null, "quiet": Value::Null,
        });
        let mut say = |cap: &str, cap_tone: &str, head: String, text: String| {
            h["cap"] = json!(cap);
            h["cap_tone"] = json!(cap_tone);
            h["head"] = json!(head);
            h["text"] = json!(text);
        };
        match state {
            GoState::NoObs => {
                say(
                    "Do this first",
                    "warn",
                    "Connect OBS".into(),
                    "Preflight only reads it. It never changes your settings.".into(),
                );
                h["primary"] = json!(["Connect OBS", "connect_obs"]);
            }
            GoState::Fix(_) => {
                let first = self.first_fix();
                say(
                    "Fix this first",
                    "warn",
                    first
                        .as_ref()
                        .map(|i| self.change_title(i))
                        .unwrap_or_default(),
                    first
                        .as_ref()
                        .map(|i| format!("{}.", i.title.trim_end_matches('.')))
                        .unwrap_or_default(),
                );
                h["primary"] = json!(["Show me how", "show_fix"]);
                h["secondary"] = json!([test_word, "arm_test"]);
            }
            GoState::Untested => {
                let game = self
                    .current_game()
                    .or_else(|| a.setup.game_name.clone())
                    .map(|g| format!(" {g}"))
                    .unwrap_or_default();
                say(
                    "Do this first",
                    "warn",
                    test_word.clone(),
                    format!("Play{game} while OBS records. It shows how your stream really runs."),
                );
                h["primary"] = json!([test_word, "arm_test"]);
            }
            GoState::LastLook(_) if problem.is_some() => {
                let (title, detail) = problem.map(|p| (p.2, p.3)).unwrap_or_default();
                say(
                    "Look at this first",
                    "warn",
                    title,
                    format!("{}.", detail.trim_end_matches('.')),
                );
                h["quiet"] = json!(["Check with a 1-minute test", "quick_test"]);
            }
            _ => {
                match last {
                    Some(LastChange::Done(o)) => {
                        say(
                            verdict_head(o.verdict),
                            verdict_tone(o.verdict),
                            o.head.clone(),
                            match (o.verdict, o.by) {
                                (Verdict::Better, _) => o.what.clone(),
                                (_, "stream") => format!(
                                    "{} One stream can be unlucky, so the next one will tell more.",
                                    o.what
                                ),
                                _ => format!(
                                    "{} Play the same part of the game to compare fairly.",
                                    o.what
                                ),
                            },
                        );
                        h["bars"] = json!({
                            "tone": verdict_tone(o.verdict),
                            "rows": [["Before", o.before.0, o.before.1], ["After", o.after.0, o.after.1]],
                        });
                    }
                    Some(LastChange::Waiting { what, by }) => say(
                        "Your last change",
                        "soft",
                        what.trim_end_matches('.').to_string(),
                        format!("Your next {by} shows whether it helped."),
                    ),
                    None => say(
                        "Nothing important to fix",
                        "good",
                        if self.returning {
                            "Nothing changed since last time".into()
                        } else {
                            format!("{}.", analysis::ran_text(smooth))
                        },
                        tested.unwrap_or_default(),
                    ),
                }
                h["quiet"] = json!(["Check with a 1-minute test", "quick_test"]);
            }
        }
        h
    }

    /// The first important fix, in the order Fixes shows them.
    fn first_fix(&self) -> Option<Issue> {
        fix_order(&self.analysis.issues, &self.st.kept_issues)
            .into_iter()
            .find(|i| !analysis::is_optional(i) && !self.fixed.contains(&i.id))
    }

    /// "Show me how": Fixes, open at the fix the Deck named, even one left
    /// for later.
    pub(super) fn show_first_fix(&mut self, ctx: &Ctx) {
        let id = self.first_fix().map(|i| i.id);
        self.do_act(ctx, NextAct::Step(STEP_FIXES));
        if let Some(n) = id.and_then(|id| self.fix_queue.iter().position(|q| q.id == id)) {
            self.fix_act(ctx, &format!("jump:{n}"));
        }
    }

    /// While a test or one of your recordings is being measured.
    fn snap_measuring(&self) -> Value {
        let Some((elapsed, target)) = self
            .test_handle
            .as_ref()
            .filter(|h| h.phase() == Phase::Measuring)
            .and_then(|h| h.state.lock().ok().map(|s| (s.elapsed, s.target)))
        else {
            return Value::Null;
        };
        let enough = elapsed >= target;
        let clock = crate::streamwatch::fmt_t(elapsed);
        json!({
            "measuring": true, "tone": "measuring", "word": "Measuring",
            "line": if self.auto_test { "No test to start. This recording is the test." } else { "Your test is running." },
            "score": Value::Null, "hover": "", "bars": Value::Null,
            "cap": if self.auto_test { "You pressed record, so Preflight is measuring" } else { "Test in progress" },
            "cap_tone": "accent",
            "head": if enough { "That's enough to judge. Stop when you like." } else { "Just play. Your answer comes when you stop." },
            "text": match (self.auto_test, enough) {
                (true, false) => format!("{clock} of about {}. Longer is fine.", minutes(target)),
                (true, true) => format!("{clock} so far. Preflight measures the first 10 minutes."),
                _ => format!("{clock} of {}.", minutes(target)),
            },
            "progress": (elapsed / target.max(1.0)).clamp(0.0, 1.0),
            "primary": Value::Null, "secondary": Value::Null,
            "quiet": if self.auto_test { Value::Null } else { json!(["Open the test", "nav", "test"]) },
        })
    }

    pub(super) fn snap_last_stream(&self) -> Value {
        let (Some(s), Some(p)) = (self.streams.first(), self.stream_sums.first()) else {
            return Value::Null;
        };
        json!({
            "when": format!("{} · {}", history::fmt_time(s.started_at), crate::streamwatch::fmt_duration(p.duration)),
            "grade": p.grade,
            "tone": tone(grade_color(p.grade_level)),
            "series": p.kbps_series,
            "dropped": format!("{:.2}%", p.net_frac * 100.0),
            "kbps": format!("{:.0}", p.avg_kbps),
            "skipped": format!("{:.2}%", p.enc_frac * 100.0),
            "moments": p.moments.len(),
            "recording": p.recording,
        })
    }

    /// What to look at in OBS before you go live, and the ticks only you can make.
    pub(super) fn go_checks(&self) -> (Vec<GoCheck>, Vec<GoTick>) {
        let mut problems: Vec<GoCheck> = Vec::new();
        let o = self.obs.clone().filter(|o| o.connected);
        match &o {
            None => problems.push((
                "obs",
                Status::Unknown,
                "OBS isn't connected".into(),
                "Open OBS so Preflight can check your mic, audio and scene.".into(),
            )),
            Some(o) => {
                let mics = o.mics();
                if mics.is_empty() {
                    problems.push((
                        "mic",
                        Status::Bad,
                        "There's no microphone in OBS".into(),
                        "Sources › + › Audio Input Capture".into(),
                    ));
                } else if mics.iter().any(|m| m.muted == Some(true)) {
                    problems.push((
                        "mic",
                        Status::Bad,
                        "Your mic is muted in OBS".into(),
                        "Unmute it in the Audio Mixer".into(),
                    ));
                }
                if o.desktop_audio().is_empty() {
                    problems.push((
                        "audio",
                        Status::Warn,
                        "There's no game audio source".into(),
                        "Viewers may not hear the game".into(),
                    ));
                }
                if o.uses_display_capture() && !o.uses_game_capture() {
                    problems.push((
                        "capture",
                        Status::Warn,
                        "Your capture shows your whole screen".into(),
                        "Viewers may see Discord and notifications".into(),
                    ));
                } else if !o.uses_game_capture() && o.uses_portal_capture() {
                    problems.push((
                        "capture",
                        Status::Unknown,
                        "Check your PipeWire capture shows only the game".into(),
                        "It can be a window or a whole screen; OBS doesn't say which".into(),
                    ));
                }
                match o.webcam() {
                    Some(w) if !w.enabled => problems.push((
                        "cam",
                        Status::Warn,
                        "Your webcam is hidden in the scene".into(),
                        "Fine if you're streaming without a camera".into(),
                    )),
                    _ => {}
                }
            }
        }
        if !self.other_recorders.is_empty() {
            problems.push((
                "rec",
                Status::Warn,
                format!(
                    "Other recorders are running: {}",
                    self.other_recorders.join(", ")
                ),
                "They compete with OBS for the encoder".into(),
            ));
        }
        let open: Vec<_> = problems
            .iter()
            .filter(|p| !self.st.go_kept.iter().any(|k| k == p.0))
            .cloned()
            .collect();
        let mut manual: Vec<GoTick> = vec![
            ("dnd", "Do Not Disturb is on".into(), self.tick_dnd),
            ("title", "Stream title and category".into(), self.tick_title),
        ];
        if self.st.bandwidth_test_pending {
            manual.push((
                "bw",
                "I removed ?bandwidthtest=true from my stream key".into(),
                false,
            ));
        }
        (open, manual)
    }

    /// Remembers a finished round, so the next one can be skipped.
    fn note_ready(&mut self, ready: bool) {
        self.go_ready = ready;
        if ready && !self.preflight_done {
            self.preflight_done = true;
            self.st.last_preflight = Some(LastPreflight {
                time: crate::util::unix_now(),
                signature: self.signature(),
                score: self.analysis.score,
                game: self.target_game().map(|g| g.name.clone()),
            });
            self.st.save();
            log::info!(
                "Test and fixes done: Setup {} · {}",
                self.analysis.setup_score,
                self.analysis.verdict
            );
            if self.st.remind_delete_recording && !self.st.pending_recordings.is_empty() {
                self.show_recording_popup = true;
            }
        } else if !ready {
            self.preflight_done = false;
        }
    }
}

fn verdict_head(v: Verdict) -> &'static str {
    match v {
        Verdict::Better => "Your last change worked",
        Verdict::Same => "Your last change made no clear difference",
        Verdict::Worse => "Your last change didn't help",
    }
}

fn verdict_tone(v: Verdict) -> &'static str {
    match v {
        Verdict::Better => "good",
        Verdict::Same => "soft",
        Verdict::Worse => "warn",
    }
}

/// "2 minutes", "1 minute".
fn minutes(secs: f32) -> String {
    crate::util::count((secs / 60.0).round() as u64, "minute")
}

/// The button that opens Fixes.
pub(super) fn see_fixes(n: usize) -> String {
    if n == 1 {
        "See the fix".into()
    } else {
        format!("See the {n} fixes")
    }
}

/// One go-live check: key, how serious, title, what to do.
pub(super) type GoCheck = (&'static str, Status, String, String);
/// One tick: key, title, done.
pub(super) type GoTick = (&'static str, String, bool);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ready_needs_settings_fixes_a_test_and_the_checks() {
        assert_eq!(go_state(false, 2, true, 0), GoState::NoObs);
        assert_eq!(go_state(true, 2, true, 3), GoState::Fix(2));
        assert_eq!(go_state(true, 0, false, 0), GoState::Untested);
        assert_eq!(go_state(true, 0, true, 1), GoState::LastLook(1));
        assert_eq!(go_state(true, 0, true, 0), GoState::Ready);
    }
}
