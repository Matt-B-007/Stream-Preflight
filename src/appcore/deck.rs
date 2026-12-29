// SPDX-License-Identifier: GPL-3.0-or-later
//! The Deck: Get started on its own, then one plain answer, the last look before you go
//! live, the tiles, what to fix next and the last stream.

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
    /// This many "Before you go live" checks are open.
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

    /// Whether an open, important fix belongs to a Deck tile.
    pub(super) fn tile_needs_check(&self, tile: &str) -> bool {
        self.analysis
            .issues
            .iter()
            .filter(|i| !self.st.kept_issues.contains(&i.id) && !self.fixed.contains(&i.id))
            .filter(|i| !analysis::is_optional(i))
            .any(|i| {
                let net = i.area == "Network" || i.id.starts_with("net");
                match tile {
                    "network" => net,
                    "game" => analysis::place_of(&i.id) == analysis::Place::Game,
                    "pc" => !net && analysis::place_of(&i.id) == analysis::Place::Pc,
                    _ => !net && analysis::place_of(&i.id) == analysis::Place::Obs,
                }
            })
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
        let (imp, opt) = self.open_counts();
        let has_test = self.test.is_some();
        let state = self.go_state();
        let mut v = json!({});
        // The payoff after a retest.
        if let Some(c) = &self.compare {
            let (b, a) = (c.before_score, c.after_score);
            let made = self.fixed.len();
            v["payoff"] = json!({
                "tone": if a > b { "good" } else if a < b { "warn" } else { "soft" },
                "head": if a > b { "Your changes worked" } else if a < b { "It ran less smoothly this time" } else { "About the same as before" },
                "sub": if a < b { "Test shows what changed between the two tests.".to_string() }
                       else if made > 0 { format!("{made} fix{} made since the last test.", if made == 1 { "" } else { "es" }) }
                       else { "Compared with your last test.".to_string() },
                "before": b, "after": a,
            });
        }
        // The hero.
        let a = &self.analysis;
        let (smooth, setup) = (a.smoothness, a.setup_shown());
        let head = match state {
            GoState::NoObs => "Connect OBS to check your setup".to_string(),
            GoState::Fix(n) => format!(
                "{} to fix before you go live",
                crate::util::count(n, "thing")
            ),
            GoState::Untested => "Your settings look good. Now test them.".to_string(),
            GoState::LastLook(_) => "A last look before you go live".to_string(),
            GoState::Ready => "Ready to go live".to_string(),
        };
        let optional = if opt > 0 {
            format!(
                " {} would make it better.",
                crate::util::count(opt, "small change")
            )
        } else {
            String::new()
        };
        let len = format!("A {}", self.test_length());
        let when = match self.test.as_ref() {
            Some(t) => {
                let game = t.game_running.clone().or_else(|| t.game_guess.clone());
                let verdict = a
                    .verdict
                    .split(". ")
                    .next()
                    .unwrap_or("")
                    .trim_end_matches('.');
                format!(
                    "Tested {}{}. {verdict}.{optional}",
                    history::fmt_time(t.started_at),
                    game.map(|g| format!(" with {g}"))
                        .unwrap_or_else(|| " (no game running)".into())
                )
            }
            None => match self.current_game().or_else(|| a.setup.game_name.clone()) {
                _ if setup.is_none() => "Preflight hasn't read your OBS settings yet.".to_string(),
                Some(g) => format!(
                    "From OBS's settings.{optional} {len} test while you play {g} shows how it really looks."
                ),
                None => format!(
                    "From OBS's settings.{optional} {len} test while you play shows how it really looks."
                ),
            },
        };
        // Once nothing important is left, the last look before going live
        // (what was once its own page) sits on the Deck.
        let calm = matches!(state, GoState::LastLook(_) | GoState::Ready);
        let ready = state == GoState::Ready;
        let golive = calm.then(|| self.snap_ready());
        let score = self.deck_score();
        let word = match score {
            Some(v) if ready && v >= 75 => "Ready",
            // A test or the last checks are left: how good it is, not "Ready".
            Some(v) if imp == 0 => score_word(v),
            // Never "Good" or "Great" with something important left to fix.
            Some(75..) => "Almost",
            Some(v) => score_word(v),
            None => "No score yet",
        };
        let fixes_word = match if imp > 0 { imp } else { opt } {
            0 => None,
            n => Some(see_fixes(n)),
        };
        let test_word = if has_test {
            "Test again".to_string()
        } else {
            format!("Run a {} test", self.test_length())
        };
        let (primary, secondary) = if state == GoState::NoObs {
            (json!(["Connect OBS", "connect_obs"]), Value::Null)
        } else if imp > 0 {
            (
                json!([
                    fixes_word.clone().unwrap_or_else(|| "See the fixes".into()),
                    "fixes"
                ]),
                json!([test_word, "arm_test"]),
            )
        } else {
            (
                json!([test_word, "arm_test"]),
                match fixes_word {
                    Some(f) => json!([f, "fixes"]),
                    None => json!(["See your setup", "setup"]),
                },
            )
        };
        let (primary, secondary) = if calm {
            // Nothing to fix: no big button, going live happens in OBS.
            (
                json!(["Check with a 1-minute test", "quick_test"]),
                Value::Null,
            )
        } else {
            (primary, secondary)
        };
        v["golive"] = golive.unwrap_or(Value::Null);
        // What you changed in the last day, newest first (from the change log).
        let day_ago = crate::util::unix_now() - 24 * 3600;
        v["changed"] = self
            .st
            .change_log
            .iter()
            .rev()
            .filter(|c| c.time >= day_ago)
            .take(4)
            .map(|c| json!(c.text))
            .collect();
        v["hero"] = json!({
            "score": score, "word": word, "warn": imp > 0, "head": head, "when": when,
            "calm": calm, "ready": ready,
            "hover": match (smooth, setup) {
                (Some(x), Some(y)) => format!("The weaker of two scores: how smoothly your last test ran ({x}) and your settings ({y})."),
                (None, Some(y)) => format!("Your settings: {y} of 100. A test adds how smoothly it runs."),
                _ => "Connect OBS for a score.".to_string(),
            },
            "primary": primary, "secondary": secondary,
        });
        v["tiles"] = self.snap_tiles();
        v["fix_next"] = self.snap_fix_next();
        v["last_stream"] = self.snap_last_stream();
        v
    }

    pub(super) fn snap_tiles(&self) -> Value {
        let t = self.test.clone();
        let pill = |check: bool, known: bool| -> Value {
            if !known {
                Value::Null
            } else if check {
                json!({"text": "Check", "good": false})
            } else {
                json!({"text": "Good", "good": true})
            }
        };
        let game = self
            .current_game()
            .or_else(|| t.as_ref().and_then(|t| t.game_running.clone()));
        let (gv, gs) = match (t.as_ref().and_then(|t| t.game_fps), &game) {
            (Some(f), Some(g)) => (format!("{f:.0} fps"), format!("{g} · last test")),
            (Some(f), None) => (format!("{f:.0} fps"), "Last test".to_string()),
            (None, Some(g)) => (g.clone(), "No FPS reading yet".to_string()),
            (None, None) => (
                "No game".to_string(),
                "Start one and Preflight spots it".to_string(),
            ),
        };
        let o = self.obs.clone().filter(|o| o.connected);
        let (ov, os) = match &o {
            Some(o) => (
                o.bitrate_kbps
                    .map(|b| format!("{b} kbps"))
                    .unwrap_or_else(|| "Connected".into()),
                [o.encoder_kind.as_str(), o.preset.as_str()]
                    .iter()
                    .filter(|x| !x.is_empty())
                    .map(|x| {
                        if x.starts_with('p') && x.len() == 2 {
                            format!("preset {}", x.to_uppercase())
                        } else {
                            x.to_string()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" · "),
            ),
            None => (
                "Not connected".into(),
                "Connect to read your settings".into(),
            ),
        };
        // A tile never says "Good" over "little headroom".
        let pc_full = t
            .as_ref()
            .is_some_and(|t| t.gpu_avg.unwrap_or(0.0) >= 92.0 || t.cpu_avg >= 85.0);
        let (pv, ps) = match t.as_ref() {
            Some(t) => {
                let room = if pc_full {
                    "little headroom"
                } else {
                    "plenty of headroom"
                };
                (
                    t.gpu_avg
                        .map(|g| format!("GPU {g:.0}%"))
                        .unwrap_or_else(|| format!("CPU {:.0}%", t.cpu_avg)),
                    if t.gpu_avg.is_some() {
                        format!("CPU {:.0}% · {room}", t.cpu_avg)
                    } else {
                        format!("Test average · {room}")
                    },
                )
            }
            None => (
                self.hw
                    .as_ref()
                    .and_then(|h| h.main_gpu().map(|g| g.name.clone()))
                    .filter(|g| !g.is_empty())
                    .unwrap_or_else(|| "Not tested".into()),
                "A test measures how busy it gets".to_string(),
            ),
        };
        let n = self.net.clone().filter(|n| n.ok);
        let (nv, ns) = match &n {
            Some(n) => (
                format!("{:.0} Mbps up", n.avg_mbps),
                format!("Tested {}", history::fmt_time(n.tested_at)),
            ),
            None => (
                "Not tested".into(),
                "Upload is checked with your scan".into(),
            ),
        };
        json!([
            {"label": "Game", "pill": pill(self.tile_needs_check("game"), t.is_some() && game.is_some()), "value": gv, "sub": gs},
            {"label": "OBS", "pill": pill(self.tile_needs_check("obs"), o.is_some()), "value": ov, "sub": os},
            {"label": "PC", "pill": pill(pc_full || self.tile_needs_check("pc"), t.is_some()), "value": pv, "sub": ps},
            {"label": "Network", "pill": pill(self.tile_needs_check("network"), n.is_some()), "value": nv, "sub": ns},
        ])
    }

    pub(super) fn snap_fix_next(&self) -> Value {
        let fixes: Vec<Issue> = fix_order(&self.analysis.issues, &self.st.kept_issues)
            .into_iter()
            .filter(|i| !self.fixed.contains(&i.id))
            .collect();
        let rows: Vec<Value> = fixes
            .iter()
            .take(3)
            .map(|i| {
                let menu = i
                    .options
                    .iter()
                    .find(|o| o.suggested)
                    .or(i.options.first())
                    .map(|o| o.menu.clone())
                    .unwrap_or_default();
                json!({
                    "title": self.change_title(i),
                    "menu": menu,
                    "impact": analysis::impact_of(&i.id),
                    "optional": analysis::is_optional(i),
                })
            })
            .collect();
        json!({"rows": rows, "more": fixes.len().saturating_sub(3)})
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
    fn go_checks(&self) -> (Vec<GoCheck>, Vec<GoTick>) {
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
            (
                "dnd",
                "Do Not Disturb is on (system tray › Notifications)".into(),
                self.tick_dnd,
            ),
            (
                "title",
                "Stream title and category are set".into(),
                self.tick_title,
            ),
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

    /// "Before you go live". Also remembers a finished round, so the next one
    /// can be skipped.
    pub(super) fn snap_ready(&mut self) -> Value {
        let (open, manual) = self.go_checks();
        let left = open.len() + manual.iter().filter(|m| !m.2).count();
        let ready = left == 0;
        self.go_ready = ready;
        let skipped_important = self
            .analysis
            .issues
            .iter()
            .filter(|i| {
                !analysis::is_optional(i)
                    && !self.st.kept_issues.contains(&i.id)
                    && !self.fixed.contains(&i.id)
            })
            .count();
        // Remember a finished pre-flight.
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
        golive_json(ready, &open, &manual, skipped_important)
    }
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
type GoCheck = (&'static str, Status, String, String);
/// One tick: key, title, done.
type GoTick = (&'static str, String, bool);

/// The "Before you go live" card. `ready` is what lets the Deck say
/// "Ready to go live" and hides the card.
fn golive_json(ready: bool, open: &[GoCheck], manual: &[GoTick], skipped: usize) -> Value {
    json!({
        "ready": ready,
        "problems": open.iter().map(|(k, s, t, d)| json!({
            "key": k, "tone": status_name(*s), "title": t, "detail": d,
            "label": match s { Status::Bad => "Change", Status::Unknown => "Unknown", _ => "Check" },
        })).collect::<Vec<_>>(),
        "manual": manual.iter().map(|(k, t, d)| json!({"key": k, "title": t, "done": d})).collect::<Vec<_>>(),
        "skipped": (skipped > 0).then(|| format!("{} from Fixes not made yet", crate::util::count(skipped, "change"))),
    })
}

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

    #[test]
    fn the_deck_can_say_ready() {
        // Beta.17 to 19 left "ready" out, so the Deck never got there.
        let v = golive_json(true, &[], &[("dnd", "Do Not Disturb".into(), true)], 0);
        assert_eq!(v["ready"], true);
        assert!(v["skipped"].is_null());
        let mic = (
            "mic",
            Status::Bad,
            "Muted".to_string(),
            "Unmute".to_string(),
        );
        let v = golive_json(false, &[mic], &[], 1);
        assert_eq!(v["ready"], false);
        assert_eq!(v["problems"][0]["label"], "Change");
        assert_eq!(v["skipped"], "1 change from Fixes not made yet");
    }
}
