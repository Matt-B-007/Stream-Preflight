// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's view of the app: one JSON snapshot the QML reads. Everything
//! the screens show is worked out here, in Rust, so the QML only lays it out.

use super::*;
use serde_json::{Value, json};

fn tone(t: Tone) -> Value {
    serde_json::to_value(t).unwrap_or(Value::Null)
}

fn platforms_text(st: &Settings, sep: &str) -> String {
    if st.platforms.is_empty() {
        st.platform.name().to_string()
    } else {
        st.platforms.join(sep)
    }
}

fn mmss(secs: f32) -> String {
    let s = secs.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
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
            (Screen::Home, _) => self.snap_deck(),
            (Screen::Preflight, 3) => self.snap_fixes(),
            // Fixes ends on the Deck: "Ready to go live" lives there now.
            (Screen::Preflight, 4) => self.snap_deck(),
            (Screen::Preflight, _) => self.snap_test(),
            (Screen::InFlight, _) => self.snap_live(),
            (Screen::Results, _) => self.snap_setup_page(),
            (Screen::PostFlight, _) => self.snap_history(),
            (Screen::Settings, _) => self.snap_settings(),
            (Screen::Help, _) => self.snap_help(),
            (Screen::Setup, _) => self.snap_get_started(now),
        };
        v["page"] = page;
        // Details carries the last test's numbers (the test result keeps it short).
        if self.screen == Screen::Results {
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
        if self.screen == Screen::Preflight {
            v["page"]["extras"] = self.snap_preflight_extras();
        }
        // The readings strip, above Fixes and Details.
        let test_screen = self.screen == Screen::Preflight && self.step == 2;
        if matches!(self.screen, Screen::Preflight | Screen::Results) && !test_screen {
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
        let obs_missing = (!self.obs_connected() && self.step <= 3).then_some(if self.step == 2 {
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
        let (imp, opt) = self.open_counts();
        let test_done = self.test.is_some() || self.returning;
        let fixes_badge = if imp > 0 {
            json!({"kind": "count", "n": imp})
        } else if test_done {
            json!({"kind": "tick"})
        } else {
            json!({"kind": "none"})
        };
        let on_pf = self.screen == Screen::Preflight;
        let here = |s: &str| -> bool {
            match s {
                "deck" => {
                    matches!(self.screen, Screen::Home | Screen::Setup | Screen::Results)
                        || (on_pf && (self.step == 4 || self.step < 2))
                }
                "test" => on_pf && self.step == 2,
                "fixes" => on_pf && self.step == 3,
                "live" => self.screen == Screen::InFlight,
                "history" => self.screen == Screen::PostFlight,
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
                let mut b = vec![json!(["Save report", "fail_report"])];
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
                Some(json!({"version": u.latest}))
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
            "counts": {"important": imp, "optional": opt},
        })
    }

    // -----------------------------------------------------------------------
    // Deck

    /// One problem at a time, in the same place on every page: one sentence
    /// and one button. (Test waiting is added by `snapshot`, from the Test page.)
    fn problem(&self, connected: bool, pw_needed: bool) -> Value {
        let seen = self.st.hints_seen.iter().any(|h| h == "obs_seen");
        if connected || !seen || self.screen == Screen::Setup {
            return Value::Null;
        }
        if pw_needed {
            json!({"tone": "warn", "text": "OBS needs its password before Preflight can read it.", "button": ["Enter it", "connect_obs"]})
        } else {
            json!({"tone": "warn", "text": "Preflight can't reach OBS. Is OBS open?", "button": ["Connect", "connect_obs"]})
        }
    }

    fn snap_deck(&mut self) -> Value {
        // Two steps: connect OBS and say how you stream. Games are found by
        // themselves, and the Deck's own button runs the first test.
        let mut steps: Vec<_> = self
            .start_steps()
            .into_iter()
            .filter(|s| matches!(s.act, HomeAct::ConnectObs | HomeAct::PickStyle))
            .collect();
        steps.sort_by_key(|s| !matches!(s.act, HomeAct::ConnectObs));
        let all_done = steps.iter().all(|s| s.done);
        let hidden = self.st.hints_seen.iter().any(|h| h == "getstarted_hidden");
        let first_open = steps.iter().position(|s| !s.done);
        let get_started = (!all_done && !hidden).then(|| {
            json!({
                "done": steps.iter().filter(|s| s.done).count(),
                "steps": steps.iter().enumerate().map(|(i, s)| json!({
                    "n": i + 1, "done": s.done, "title": s.title, "sub": s.sub,
                    "button": s.button, "primary": Some(i) == first_open,
                    "act": match s.act { HomeAct::PickStyle => "pick_style", HomeAct::ConnectObs => "connect_obs",
                                         HomeAct::Games => "games", HomeAct::FirstTest => "first_test" },
                })).collect::<Vec<_>>(),
                "games_open": self.home_games_open,
                "games": crate::games::profiles().iter().map(|p| p.name.clone()).collect::<Vec<_>>().join(", "),
            })
        });
        let (imp, opt) = self.open_counts();
        let has_test = self.test.is_some();
        let has_answer = has_test
            || (self.obs_connected() && (imp + opt > 0 || all_done))
            || !self.st.game_memory.is_empty();
        let mut v = json!({
            "get_started": get_started,
            "welcome": !has_test && self.streams.is_empty(),
            "has_answer": has_answer,
            "active": all_done || hidden,
        });
        if !has_answer {
            v["last_stream"] = self.snap_last_stream();
            return v;
        }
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
        let head = if setup.is_none() {
            "Connect OBS to check your setup".to_string()
        } else if imp > 0 {
            format!(
                "{imp} thing{} to fix before you go live",
                if imp == 1 { "" } else { "s" }
            )
        } else {
            "Ready to go live".to_string()
        };
        let optional = if opt > 0 {
            format!(
                " {opt} small change{} would make it better.",
                if opt == 1 { "" } else { "s" }
            )
        } else {
            String::new()
        };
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
                    "From OBS's settings.{optional} A 2-minute test while you play {g} shows how it really looks."
                ),
                None => format!(
                    "From OBS's settings.{optional} A 2-minute test while you play shows how it really looks."
                ),
            },
        };
        // Once nothing important is left, the last look before going live
        // (what used to be the Ready page) sits on the Deck.
        let tested = self.test.is_some() || self.returning;
        let golive = (imp == 0 && tested && setup.is_some()).then(|| self.snap_ready());
        let ready = golive.as_ref().is_some_and(|g| g["ready"] == true);
        let head = if golive.is_some() && !ready {
            "A last look before you go live".to_string()
        } else {
            head
        };
        let score = self.deck_score();
        let word = match score {
            Some(v) if imp == 0 && v >= 75 => "Ready",
            Some(v) => score_word(v),
            None => "No score yet",
        };
        let fixes_word = match if imp > 0 { imp } else { opt } {
            0 => None,
            1 => Some("See the fix".to_string()),
            n => Some(format!("See the {n} fixes")),
        };
        let test_word = if has_test {
            "Test again"
        } else {
            "Run a 2-minute test"
        };
        let (primary, secondary) = if imp > 0 {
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
        let (primary, secondary) = if imp == 0 && tested {
            // Nothing to fix: no big button, going live happens in OBS.
            (json!(["Check with a short test", "arm_test"]), Value::Null)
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
            "score": score, "word": word, "head": head, "when": when,
            "calm": imp == 0 && tested, "ready": ready,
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

    fn snap_tiles(&self) -> Value {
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
        let (pv, ps) = match t.as_ref() {
            Some(t) => {
                let room = if t.gpu_avg.unwrap_or(0.0) >= 92.0 || t.cpu_avg >= 85.0 {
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
            {"label": "PC", "pill": pill(self.tile_needs_check("pc"), t.is_some()), "value": pv, "sub": ps},
            {"label": "Network", "pill": pill(self.tile_needs_check("network"), n.is_some()), "value": nv, "sub": ns},
        ])
    }

    fn snap_fix_next(&self) -> Value {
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
                    "title": analysis::goal_of(&i.id).unwrap_or(&i.title),
                    "menu": menu,
                    "impact": analysis::impact_of(&i.id),
                    "optional": analysis::is_optional(i),
                })
            })
            .collect();
        json!({"rows": rows, "more": fixes.len().saturating_sub(3)})
    }

    fn snap_last_stream(&self) -> Value {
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
            "moments": p.moments.len(),
            "recording": p.recording,
        })
    }

    // -----------------------------------------------------------------------
    // Test

    fn snap_test(&mut self) -> Value {
        let phase = self.test_handle.as_ref().map(|h| h.phase());
        let measuring = matches!(phase, Some(Phase::Measuring));
        let show_done = self.test.is_some() && !self.want_new_test && !measuring;
        if measuring {
            self.snap_test_running()
        } else if show_done {
            self.snap_test_done()
        } else {
            self.snap_test_start(phase)
        }
    }

    fn snap_test_running(&self) -> Value {
        let s = self.test_handle.as_ref().and_then(|h| {
            h.state.lock().ok().map(|s| {
                (
                    s.elapsed,
                    s.last.clone(),
                    s.shots,
                    s.target,
                    s.rec_active,
                    s.skipped,
                    s.audio_db,
                    s.audio_heard,
                )
            })
        });
        let (elapsed, last, shots, target, rec_on, skipped, audio_db, audio_heard) = s.unwrap_or((
            0.0,
            None,
            0,
            livetest::TARGET_SECONDS,
            false,
            0,
            None,
            false,
        ));
        let left = (target - elapsed).max(0.0);
        let game = self
            .games
            .iter()
            .find(|g| g.running)
            .map(|g| g.name.clone());
        let (head, sub) = if left > 0.0 {
            (
                "Keep playing normally".to_string(),
                "Fast motion helps: a fight or a drive is ideal.".to_string(),
            )
        } else if shots < livetest::PREVIEW_SHOTS {
            (
                "Keep playing a few seconds more".to_string(),
                format!(
                    "Grabbing frames for the viewer preview ({shots} of {}).",
                    livetest::PREVIEW_SHOTS
                ),
            )
        } else {
            (
                "All done: stop recording in OBS".to_string(),
                "Your results appear as soon as the recording stops.".to_string(),
            )
        };
        let gpu = last.as_ref().and_then(|s| s.gpu);
        let enc = last.as_ref().and_then(|s| s.enc);
        let cpu = last.as_ref().map(|s| s.cpu).unwrap_or(0.0);
        let mut tiles: Vec<Value> = Vec::new();
        let cpu_tile = json!({"label": "CPU", "value": format!("{cpu:.0}%"), "frac": cpu / 100.0,
            "word": if cpu >= 85.0 { "Nearly full" } else { "Plenty spare" }, "good": cpu < 85.0});
        match gpu {
            Some(g) => tiles.push(
                json!({"label": "GPU", "value": format!("{g:.0}%"), "frac": g / 100.0,
                "word": if g >= 92.0 { "Maxed out" } else { "Room to spare" }, "good": g < 92.0}),
            ),
            None => tiles.push(cpu_tile.clone()),
        }
        if let Some(e) = enc {
            tiles.push(
                json!({"label": "Encoder", "value": format!("{e:.0}%"), "frac": e / 100.0,
                "word": if e >= 90.0 { "Very busy" } else { "Keeping up" }, "good": e < 90.0}),
            );
        }
        tiles.push(json!({"label": "Skipped frames", "value": skipped.to_string(), "frac": null,
            "word": if skipped == 0 { "None so far" } else { "OBS is falling behind" }, "good": skipped == 0}));
        match audio_db {
            Some(db) => tiles.push(json!({"label": "Game audio", "value": format!("{db:.0} dB"),
                "frac": ((db + 60.0) / 60.0).clamp(0.0, 1.0),
                "word": if db > -3.0 { "Very loud" } else if db > -40.0 { "Good level" } else { "Very quiet" },
                "good": db <= -3.0 && db > -40.0})),
            None if gpu.is_some() => tiles.push(cpu_tile),
            None => {}
        }
        let busy: Vec<String> = self
            .encoders
            .iter()
            .filter(|e| e.in_use())
            .map(|e| {
                format!(
                    "{}: {}",
                    e.kind,
                    e.use_text().trim_start_matches("In use: ")
                )
            })
            .collect();
        json!({
            "view": "running",
            "head": head, "sub": sub,
            "left": mmss(left), "of": mmss(target),
            "frac": (elapsed / target.max(1.0)).clamp(0.0, 1.0),
            "tiles": tiles,
            "encoders": busy.join(" · "),
            "tray": self.tray.is_some(),
            "checklist": [
                {"done": rec_on, "text": "OBS is recording"},
                {"done": game.is_some(), "text": game.as_ref().map(|g| format!("{g} is running")).unwrap_or_else(|| "Game is running".into())},
                {"done": audio_heard, "text": "Game audio heard"},
                {"done": left <= 0.0, "text": if target < 100.0 { "One minute of play" } else { "Two minutes of play" }},
            ],
        })
    }

    fn snap_test_done(&mut self) -> Value {
        let Some(t) = self.test.clone() else {
            return Value::Null;
        };
        let bullets = self.test_summary(&t);
        let mut other_enc: Vec<String> = Vec::new();
        for e in &t.encodes_seen {
            if !e.app.to_lowercase().contains("obs") && !other_enc.contains(&e.app) {
                other_enc.push(e.app.clone());
            }
        }
        let causes = crate::alsorunning::causes(&crate::alsorunning::CauseInput {
            moments: &t.moments,
            seen: &t.also,
            streamed: t.streamed,
            desktop_heard: t.desktop_db.is_some(),
            other_encoders: other_enc.clone(),
        });
        let checks = causes
            .iter()
            .filter(|c| c.level == crate::alsorunning::Level::Check)
            .count();
        let bad = bullets.iter().find(|b| b.2 == Tone::Bad).cloned();
        let warn = bullets.iter().find(|b| b.2 == Tone::Warn).cloned();
        let (head, sub): (String, Value) = if let Some(b) = &bad {
            (
                "Viewers would notice problems.".into(),
                json!({"text": format!("Main one: {}", lower_first(&b.0)), "tone": "bad"}),
            )
        } else if let Some(w) = &warn {
            (
                "Mostly smooth. One thing to watch.".into(),
                json!({"text": lower_first(&w.0), "tone": "warn"}),
            )
        } else if checks > 0 {
            let n = [
                "",
                "One thing",
                "Two things",
                "Three things",
                "Four things",
                "Five things",
            ]
            .get(checks)
            .copied()
            .unwrap_or("Some things");
            (
                format!(
                    "Your PC is ready. {n} around it {}.",
                    if checks == 1 { "isn't" } else { "aren't" }
                ),
                Value::Null,
            )
        } else {
            (
                "Your stream and recording would be smooth.".into(),
                Value::Null,
            )
        };
        let paused = causes
            .iter()
            .find(|c| c.title.contains("download") && c.level == crate::alsorunning::Level::Check)
            .and_then(|_| {
                t.also
                    .iter()
                    .find(|s| {
                        s.kind == crate::alsorunning::Kind::Downloader
                            && s.level == crate::alsorunning::Level::Check
                    })
                    .map(|s| s.name.clone())
            });
        let mode = if t.quick {
            "Quick check"
        } else if t.streamed {
            "Stream and record"
        } else {
            "Record only"
        };
        let open = crate::alsorunning::open_names(&t.also);
        let (imp, opt) = self.open_counts();
        let mut chips = vec![mode.to_string(), crate::streamwatch::fmt_t(t.seconds)];
        if let Some(g) = t.game_running.clone().or_else(|| t.game_guess.clone()) {
            chips.push(g);
        }
        if !open.is_empty() {
            chips.push(format!("Tested with {open} open"));
        }
        let again = match &paused {
            Some(n) => format!("Test again with {n} paused"),
            None => "Test again".to_string(),
        };
        let check_changes = !self.fixed.is_empty() && self.compare.is_none();
        let (primary, secondary) = if check_changes {
            (
                json!(["Check my changes", "check_changes"]),
                json!([again, "test_again"]),
            )
        } else {
            (
                json!([again, "test_again"]),
                if imp + opt > 0 {
                    json!(["See all fixes", "fixes"])
                } else {
                    json!(["Back to the Deck", "ready"])
                },
            )
        };
        let causes_v: Vec<Value> = causes
            .iter()
            .map(|c| json!({"check": c.level == crate::alsorunning::Level::Check, "title": c.title.trim_end_matches('.'), "body": c.body, "fix": c.fix}))
            .collect();
        // Before and after, when this test checked your changes.
        let compare = self.compare.as_ref().map(|c| {
            let sk = |r: &TestResult| if r.output_total > 0 { r.output_skipped as f32 * 100.0 / r.output_total as f32 } else { 0.0 };
            let (sb, sa) = (sk(&c.before), sk(&c.after));
            let better = c.after_score > c.before_score || sa + 0.3 < sb || maxed_pct(&c.after) + 10.0 < maxed_pct(&c.before);
            let worse = c.after_score < c.before_score || sa > sb + 0.3 || maxed_pct(&c.after) > maxed_pct(&c.before) + 10.0;
            let gpu_gap = (c.before.gpu_avg.unwrap_or(0.0) - c.after.gpu_avg.unwrap_or(0.0)).abs();
            let obs_diff: Vec<String> = match (&c.before.obs_settings, &c.after.obs_settings) {
                (Some(b), Some(a)) => b.changes_to(a),
                _ => Vec::new(),
            };
            let game_saved = c.before.settings_saved.is_some() && c.before.settings_saved != c.after.settings_saved;
            let same_settings = c.before.settings_saved.is_some() && !game_saved && obs_diff.is_empty()
                && !self.fixed.iter().any(|f| analysis::place_of(f) != analysis::Place::Game);
            let not_comparable = same_settings && (gpu_gap > 15.0 || (maxed_pct(&c.before) - maxed_pct(&c.after)).abs() > 25.0);
            let (line, tone) = match (better, worse) {
                _ if not_comparable => ("The two tests look too different to compare. The game didn't save a settings change, so this was probably a lighter or busier part of the game. Play the same spot and check again.", "soft"),
                (true, false) => ("Your changes helped.", "good"),
                (false, true) => ("It got worse after your changes. Check what you changed, or undo it.", "bad"),
                (true, true) => ("Some things got better and some worse.", "soft"),
                _ => ("About the same as before. The change didn't make a measurable difference.", "soft"),
            };
            let mut rows = vec![
                json!(["Smoothness", c.before_score.to_string(), c.after_score.to_string()]),
                json!(["GPU maxed out", format!("{:.0}% of the test", maxed_pct(&c.before)), format!("{:.0}% of the test", maxed_pct(&c.after))]),
            ];
            if c.before.gpu_avg.is_some() || c.after.gpu_avg.is_some() {
                rows.push(json!(["GPU average", c.before.gpu_avg.map(|g| format!("{g:.0}%")).unwrap_or_else(|| "–".into()), c.after.gpu_avg.map(|g| format!("{g:.0}%")).unwrap_or_else(|| "–".into())]));
            }
            rows.push(json!(["Skipped frames (encoding lag)", format!("{sb:.2}%"), format!("{sa:.2}%")]));
            let mut changed: Vec<String> = obs_diff.iter().map(|d| format!("OBS: {d}")).collect();
            if game_saved {
                changed.push(format!("{}: settings saved again", c.after.game_running.clone().unwrap_or_else(|| "Game".into())));
            }
            json!({"line": format!("Your changes, before and after: {}", lower_first(line)), "tone": tone, "rows": rows,
                   "changed": if !changed.is_empty() { format!("Changed between the tests: {}", changed.join(" · ")) }
                              else if c.before.obs_settings.is_some() { "No OBS or game setting changed between the tests.".to_string() } else { String::new() }})
        });
        let preview = match (&self.preview, self.preview_rx.is_some()) {
            (_, true) => json!({"making": true}),
            (Some(p), _) => match p.worst().and_then(|w| w.match_db) {
                Some(db) => {
                    let (h, m) = crate::preview::meaning(db);
                    let worst = p
                        .worst()
                        .and_then(|w| p.pairs.iter().position(|x| x.t_sec == w.t_sec))
                        .unwrap_or(0);
                    let url = |f: &std::path::Path| format!("file://{}", f.to_string_lossy());
                    json!({"head": format!("Viewer preview: {h}."), "meaning": m, "worst": worst,
                           "can_open": t.recording_path.as_ref().is_some_and(|r| std::path::Path::new(r).exists()),
                           "simulated": p.simulated,
                           "pairs": p.pairs.iter().map(|x| json!({
                               "when": crate::streamwatch::fmt_t(x.t_sec),
                               "original": url(&x.original),
                               "viewer": x.viewer.as_deref().map(url),
                               "match": x.match_db.map(|d| crate::preview::meaning(d).0),
                               "aligned": x.aligned,
                           })).collect::<Vec<_>>()})
                }
                None if p.ffmpeg_missing => json!({"missing": true}),
                None if p.error.is_some() => json!({"error": p.error}),
                None => Value::Null,
            },
            _ => Value::Null,
        };
        let recording = t
            .recording_path
            .as_ref()
            .and_then(|p| self.st.pending_recordings.iter().find(|r| &r.path == p))
            .map(|r| self.snap_recording(r));
        // The right-hand card.
        let users = if other_enc.is_empty() {
            "1 (OBS)".to_string()
        } else {
            format!("{} (OBS, {})", other_enc.len() + 1, other_enc.join(", "))
        };
        let skipped_pct = if t.output_total > 0 {
            t.output_skipped as f32 * 100.0 / t.output_total as f32
        } else {
            0.0
        };
        let numbers = if t.streamed {
            let series: Vec<f32> = t
                .moments
                .iter()
                .map(|m| m.obs_tx_kbps as f32)
                .filter(|v| *v > 0.0)
                .collect();
            let avg = if series.is_empty() {
                None
            } else {
                Some(series.iter().sum::<f32>() / series.len() as f32)
            };
            let (d, tot) = t
                .outputs
                .iter()
                .filter(|o| o.label == "Stream")
                .fold((0u64, 0u64), |a, o| (a.0 + o.dropped, a.1 + o.total));
            let dpct = if tot > 0 {
                d as f32 * 100.0 / tot as f32
            } else {
                0.0
            };
            json!({"title": "Upload during the test", "series": series, "stats": [
                ["OBS upload", avg.map(|a| format!("{:.1} Mbps", a / 1000.0)).unwrap_or_else(|| "–".into()), false],
                ["Dropped", format!("{d} · {dpct:.1}%"), dpct >= 0.1],
                ["Skipped", t.output_skipped.to_string(), skipped_pct >= 0.1],
                ["Encoder users", users, !other_enc.is_empty()],
            ], "record_only": false})
        } else {
            json!({"title": "This test", "series": [], "stats": [
                [if t.gpu_avg.is_some() { "GPU average" } else { "CPU average" }, t.gpu_avg.map(|g| format!("{g:.0}%")).unwrap_or_else(|| format!("{:.0}%", t.cpu_avg)), t.gpu_avg.unwrap_or(0.0) >= 92.0],
                ["Skipped", format!("{skipped_pct:.1}%"), skipped_pct >= 0.1],
                ["Game FPS", t.game_fps.map(|f| format!("{f:.0}")).unwrap_or_else(|| "–".into()), false],
                ["Encoder users", users, !other_enc.is_empty()],
            ], "record_only": true})
        };
        json!({
            "view": "done",
            "head": head, "sub": sub, "chips": chips,
            "primary": primary, "secondary": secondary,
            "causes": causes_v,
            "old_test": t.also.is_empty() && t.moments.is_empty(),
            "settings_line": if imp + opt > 0 { Some(format!("Your settings: {}. Fixes goes through them one at a time.", count_words(imp, opt))) } else { None },
            "compare": compare,
            "preview": preview,
            "details": bullets.iter().map(|b| json!({"head": b.0, "meaning": b.1, "tone": tone(b.2)})).collect::<Vec<_>>(),
            "notes": t.notes,
            "recording": recording,
            "numbers": numbers,
        })
    }

    pub(super) fn snap_recording(&self, r: &crate::config::PendingRecording) -> Value {
        let name = std::path::Path::new(&r.path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        json!({"path": r.path, "name": name, "size": format!("{:.0} MB", r.size as f64 / 1_048_576.0)})
    }

    fn snap_test_start(&self, phase: Option<Phase>) -> Value {
        let elapsed = self
            .test_handle
            .as_ref()
            .and_then(|h| h.state.lock().ok().map(|s| s.elapsed))
            .unwrap_or(0.0);
        let platforms: Vec<String> = if self.st.platforms.is_empty() {
            vec![self.st.platform.name().to_string()]
        } else {
            self.st.platforms.clone()
        };
        let connected = self.obs_connected();
        let (rec_on, stream_on) = self
            .test_handle
            .as_ref()
            .and_then(|h| h.state.lock().ok().map(|s| (s.rec_active, s.stream_active)))
            .unwrap_or((false, false));
        let waiting = matches!(phase, Some(Phase::WaitingForRecord));
        let game_running = self
            .games
            .iter()
            .find(|g| g.running)
            .map(|g| g.name.clone());
        // The checklist that ticks itself.
        let mut rows: Vec<Value> = Vec::new();
        let tick = |done: bool, watch: bool| {
            if done {
                "done"
            } else if watch {
                "watch"
            } else {
                "wait"
            }
        };
        if connected {
            rows.push(json!({"state": "done", "text": "OBS is connected",
                "sub": format!("OBS {}", self.obs.as_ref().map(|o| o.obs_version.clone()).unwrap_or_default()), "buttons": []}));
        } else {
            let e = self.obs_error.clone().unwrap_or_else(|| {
                "Open OBS with its WebSocket server on. Preflight connects by itself.".into()
            });
            let (l, _) = err_action(&e).unwrap_or(("Show me how", NextAct::ObsHelp));
            rows.push(json!({"state": "watch", "text": "OBS is connected", "sub": e, "buttons": [[l, "err_action"]]}));
        }
        rows.push(match &game_running {
            Some(g) => json!({"state": "done", "text": "Start your game", "sub": format!("{g} · get into real gameplay"), "buttons": []}),
            None => json!({"state": "watch", "text": "Start your game", "sub": "Any game works", "buttons": []}),
        });
        let o = self.obs.clone();
        if !self.show_bw_help
            && let Some(false) = o.as_ref().and_then(|o| o.recording_uses_stream_settings)
        {
            let own_gpu = o
                .as_ref()
                .map(|o| !o.rec_encoder_kind.is_empty() && !o.rec_encoder_kind.contains("CPU"))
                .unwrap_or(false);
            if own_gpu {
                rows.push(json!({"state": "info", "text": "You record with its own encoder",
                    "sub": "Record only measures only the recording. Stream and record measures your real load.",
                    "buttons": [["Use stream and record", "mode_stream"]]}));
            } else {
                let adv = o
                    .as_ref()
                    .map(|o| o.output_mode.eq_ignore_ascii_case("advanced"))
                    .unwrap_or(false);
                rows.push(json!({"state": "warn", "text": "Fix first: recording doesn't use your stream settings",
                    "sub": if adv { "OBS › Settings › Output › Recording › Video Encoder › (Use stream encoder)." } else { "OBS › Settings › Output › Recording Quality › Same as stream." },
                    "buttons": []}));
            }
        }
        if self.show_bw_help {
            for p in &platforms {
                let ok = self.private_ok.contains(p)
                    || (p == "Twitch" && self.st.bandwidth_test_pending);
                let st = if ok { "done" } else { "wait" };
                rows.push(match p.as_str() {
                    "Twitch" => json!({"state": st, "text": "Twitch test mode: add ?bandwidthtest=true to the end of your stream key",
                        "sub": "In OBS › Settings › Stream. Viewers won't see the test stream.",
                        "buttons": if ok { json!([["Copy", "bw_copy"]]) } else { json!([["Copy", "bw_copy"], ["I added it", "bw_added"]]) }}),
                    "YouTube" => json!({"state": st, "text": "YouTube test mode: set the stream to Unlisted",
                        "sub": "YouTube Studio › Create › Go live, then use that stream's key.",
                        "buttons": if ok { json!([]) } else { json!([["It's Unlisted", "yt_unlisted"]]) }}),
                    other => json!({"state": st, "text": format!("{other} has no hidden test mode"),
                        "sub": "This test would go out to your viewers.",
                        "buttons": if ok { json!([]) } else { json!([["Measure my next real stream", "measure_next_stream"], ["Test live anyway", format!("private_ok:{other}")]]) }}),
                });
            }
            rows.push(json!({"state": tick(stream_on, connected && waiting), "text": "Start streaming in OBS", "sub": "", "buttons": []}));
        }
        rows.push(json!({"state": tick(rec_on, connected && waiting), "text": "Press Record in OBS",
            "sub": if self.show_bw_help { "Measuring starts when both are running" } else { "Your usual settings are fine" }, "buttons": []}));
        let still_waiting = waiting && elapsed > 20.0 && !rec_on;
        // Last time in this game.
        let last_time = self.games.iter().find(|g| g.running).and_then(|g| {
            self.st.game_memory.get(&g.name).map(|m| json!({
                "head": format!("Last time in {} ({})", g.name, crate::util::fmt_local(m.time)),
                "text": format!("Smoothness {} · Setup {}. {}", m.smoothness, m.setup, m.verdict),
                "open": if m.open.is_empty() { String::new() } else { format!("Still open then: {}", m.open.iter().take(3).cloned().collect::<Vec<_>>().join("; ")) },
            }))
        });
        let last_rec = self
            .st
            .pending_recordings
            .iter()
            .max_by_key(|r| r.created)
            .map(|r| self.snap_recording(r));
        // A fair before and after.
        let mut quick_notes: Vec<Value> = Vec::new();
        if self.quick_next
            && let Some(prev) = self.prev_test.as_ref().map(|p| p.0.clone())
            && let Some(g) = prev.game_running.clone()
        {
            let now_saved = self.game_file_saved(&g);
            let game_fix = self
                .fixed
                .iter()
                .any(|f| analysis::place_of(f) == analysis::Place::Game);
            if game_fix && prev.settings_saved.is_some() && now_saved == prev.settings_saved {
                quick_notes.push(json!({"tone": "warn", "text": format!("{g} hasn't saved any change since your last test. If you changed something in the game, press Apply (or leave its settings menu) so it saves, then test.")}));
            }
            quick_notes.push(json!({"tone": "soft", "text": format!("For a fair before/after, play the same part of {g} as last time.")}));
        }
        let first_time = self.test.is_none() && self.st.game_memory.is_empty();
        json!({
            "view": "start",
            "quick": self.quick_next,
            "stream": self.show_bw_help,
            "twitch": self.show_bw_help && platforms.iter().any(|p| p == "Twitch"),
            "remember": self.st.remember_test,
            "notify": self.st.notify_test_done,
            "sound": self.st.notify_sound,
            "rows": rows,
            "still_waiting": still_waiting,
            "last_time": last_time,
            "last_recording": last_rec,
            "quick_notes": quick_notes,
            "first_hint": first_time && !self.st.hints_seen.iter().any(|h| h == "first_test"),
            "obs_missing": !connected,
            "also": self.also_now.iter().map(|s| json!({
                "name": s.name, "status": s.status,
                "check": s.level == crate::alsorunning::Level::Check,
                "why": crate::alsorunning::explain(s),
            })).collect::<Vec<_>>(),
            "also_checks": self.also_now.iter().filter(|s| s.level == crate::alsorunning::Level::Check).count(),
        })
    }

    // -----------------------------------------------------------------------
    // Live

    fn snap_live(&self) -> Value {
        let Some(l) = self.live.clone() else {
            return json!({
                "live": false,
                "last": match (self.streams.first(), self.stream_sums.first()) {
                    (Some(s), Some(p)) => Some(format!("Last stream: {} · {} · {}", history::fmt_time(s.started_at), crate::streamwatch::fmt_duration(p.duration), p.grade)),
                    _ => None,
                },
                "auto": self.st.inflight_auto,
            });
        };
        let h: Vec<ReadingPoint> = self.reading_hist.iter().cloned().collect();
        let kbps: Vec<f32> = h.iter().filter_map(|p| p.kbps).collect();
        let target = self
            .obs
            .as_ref()
            .and_then(|o| o.bitrate_kbps)
            .map(|b| b as f32);
        let dropped = l.dropped_pct;
        let skipped_now = l.enc_skipped_pct;
        let gpu = h.last().and_then(|p| p.gpu);
        let enc = h.last().and_then(|p| p.enc);
        let low_bitrate = match (target, kbps.last()) {
            (Some(t), Some(k)) => *k < t * 0.75,
            _ => false,
        };
        let (verdict, vtone, vline) = if dropped >= 2.0 || skipped_now.unwrap_or(0.0) >= 2.0 {
            ("Rough", "bad", "Viewers are seeing stutter.")
        } else if dropped >= 0.5 || skipped_now.unwrap_or(0.0) >= 0.5 || low_bitrate {
            (
                "Watch it",
                "warn",
                "A few problems; most viewers won't notice yet.",
            )
        } else {
            ("All smooth", "good", "Viewers are getting a clean stream")
        };
        let outs: Vec<crate::obs::OutputInfo> = l
            .outputs
            .iter()
            .filter(|o| o.total.unwrap_or(0) > 0)
            .cloned()
            .collect();
        let worst = outs
            .iter()
            .filter(|o| o.label != "Recording" && o.label != "Replay buffer")
            .filter_map(|o| match (o.skipped, o.total) {
                (Some(s), Some(t)) if t > 0 && s > 0 => Some((o.platform_hint.clone(), s)),
                _ => None,
            })
            .max_by_key(|x| x.1);
        let dip = target.and_then(|t| kbps.iter().rposition(|k| *k < t * 0.75));
        let message: Value = if dropped >= 0.5 {
            let who = worst
                .map(|(p, s)| {
                    format!(
                        "{} has dropped {s} frames ({dropped:.1}%).",
                        p.unwrap_or_else(|| "Your stream".into())
                    )
                })
                .unwrap_or_else(|| format!("Your stream is dropping frames ({dropped:.1}%)."));
            json!({"bold": who, "rest": "That's your upload, not your PC. If it keeps happening, lower the bitrate next time or use a cable instead of Wi-Fi."})
        } else if skipped_now.unwrap_or(0.0) >= 0.5 {
            json!({"bold": format!("OBS is skipping frames ({:.1}%).", skipped_now.unwrap_or(0.0)),
                   "rest": "That's your PC: the encoder is falling behind because the game uses the whole GPU. Capping the game's frame rate helps."})
        } else if let Some(i) = dip {
            let ago = (kbps.len() - i) as f32;
            let steady = kbps
                .iter()
                .rev()
                .take(10)
                .all(|k| target.map(|t| *k >= t * 0.85).unwrap_or(true));
            json!({"bold": format!("Your bitrate dipped about {} ago.", crate::streamwatch::fmt_t(ago)),
                   "rest": if steady { "It's steady again; nothing to do." } else { "If it keeps dipping, your upload is struggling: lower the bitrate a little next time." }})
        } else {
            Value::Null
        };
        let recent: Vec<f32> = kbps.iter().rev().take(30).cloned().collect();
        let steady = match target {
            _ if recent.len() < 5 => Value::Null,
            Some(t) if recent.iter().all(|k| *k >= t * 0.85) => {
                json!({"word": "Steady", "tone": "good"})
            }
            Some(_) => json!({"word": "Unsteady", "tone": "warn"}),
            None => Value::Null,
        };
        let rec = l.rec.clone();
        let outputs: Vec<Value> = outs
            .iter()
            .map(|o| {
                let (d, t) = (o.skipped.unwrap_or(0), o.total.unwrap_or(0));
                let pct = if t > 0 { d as f32 * 100.0 / t as f32 } else { 0.0 };
                let is_rec = o.label == "Recording";
                let sub = match (&rec, is_rec) {
                    (Some(r), true) => format!(
                        "{}{}",
                        crate::streamwatch::fmt_t(r.seconds),
                        r.kbps.map(|k| format!(" · about {:.0} Mbps", k / 1000.0)).unwrap_or_default()
                    ),
                    _ => format!("{d} {} · {pct:.2}%", if is_rec { "skipped" } else { "dropped" }),
                };
                json!({"name": o.platform_hint.clone().unwrap_or_else(|| o.label.clone()), "sub": sub, "good": pct < 0.5})
            })
            .collect();
        let mut tiles = vec![
            json!({"label": "Dropped (your internet)", "value": format!("{dropped:.2}%"), "warn": dropped >= 0.5}),
            json!({"label": "Skipped (your PC)", "value": skipped_now.map(|v| format!("{v:.2}%")).unwrap_or_else(|| "–".into()), "warn": skipped_now.unwrap_or(0.0) >= 0.5}),
        ];
        if let Some(g) = gpu {
            tiles.push(json!({"label": "GPU", "value": format!("{g:.0}%"), "warn": g >= 95.0}));
        }
        if let Some(e) = enc {
            tiles.push(
                json!({"label": "Encoder chip", "value": format!("{e:.0}%"), "warn": e >= 90.0}),
            );
        }
        json!({
            "live": true,
            "clock": crate::streamwatch::fmt_t(l.elapsed),
            "where": match self.current_game() { Some(g) => format!("{g} · {}", platforms_text(&self.st, " + ")), None => platforms_text(&self.st, " + ") },
            "verdict": verdict, "vtone": vtone, "vline": vline,
            "message": message,
            "kbps": kbps.last().map(|k| format!("{k:.0}")).unwrap_or_else(|| "–".into()),
            "series": kbps,
            "target": target,
            "steady": steady,
            "outputs": outputs,
            "paused": rec.as_ref().filter(|r| r.active && r.paused).map(|r| format!("Recording paused at {}", crate::streamwatch::fmt_t(r.seconds))),
            "tiles": tiles,
        })
    }
}

/// The QML page for a screen.
fn screen_name(s: Screen, step: u8) -> &'static str {
    match (s, step) {
        (Screen::Home, _) => "deck",
        (Screen::Preflight, 3) => "fixes",
        (Screen::Preflight, 4) => "deck",
        (Screen::Preflight, _) => "test",
        (Screen::InFlight, _) => "live",
        (Screen::Results, _) => "details",
        (Screen::PostFlight, _) => "history",
        (Screen::Settings, _) => "settings",
        (Screen::Help, _) => "help",
        (Screen::Setup, _) => "get_started",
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
