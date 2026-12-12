// SPDX-License-Identifier: GPL-3.0-or-later
//! The rest of the snapshot: Fixes, Ready to go live, Setup, History,
//! Settings, Help, Get started and the dialogs.

use super::connect::ConnState;
use super::*;
use serde_json::{Value, json};

fn tag_name(t: analysis::Tag) -> &'static str {
    match t {
        analysis::Tag::Keep => "keep",
        analysis::Tag::Change => "change",
        analysis::Tag::Optional => "optional",
        analysis::Tag::Kept => "kept",
        analysis::Tag::Unknown => "unknown",
    }
}

fn status_name(s: Status) -> &'static str {
    match s {
        Status::Ok => "good",
        Status::Warn => "warn",
        Status::Bad => "bad",
        Status::Unknown => "muted",
    }
}

fn change_json(c: &analysis::Change) -> Value {
    json!({
        "setting": c.setting, "menu": c.menu, "now": c.now, "to": c.to,
        "explain": super::connect::explain(&c.setting).map(|(t, m)| format!("{t}: {m}")),
        "where": if c.menu.starts_with("OBS") { Some(json!({"menu": c.menu, "setting": c.setting})) } else { None },
    })
}

/// "What to do if…" in Help: question, steps.
const HELP_TOPICS: [(&str, &[&str]); 6] = [
    (
        "OBS won't connect or asks for a password",
        &[
            "In OBS, open Tools › WebSocket Server Settings.",
            "Tick \"Enable WebSocket server\". Click \"Show Connect Info\" and copy the password.",
            "Paste it in Preflight's Settings › OBS & PCs. Preflight checks it straight away.",
            "Still nothing? Make sure OBS is open and the port matches (4455 unless you changed it).",
        ],
    ),
    (
        "My game isn't found, or says \"not launched yet\"",
        &[
            "Preflight reads a game's settings file, which only exists after you've launched the game once and changed a setting.",
            "Launch the game, open its graphics settings, change anything and change it back, then quit. Rescan in Preflight.",
            "Details › Your games shows exactly where Preflight looked.",
            "Games without a profile still get tested: Preflight finds them by their GPU use while you play.",
        ],
    ),
    (
        "The test won't start",
        &[
            "The test starts by itself when OBS starts recording. Check that the OBS line on the Test page says connected.",
            "If OBS is connected, press Record in OBS (and Start Streaming for a stream-and-record test).",
            "Play for at least 2 minutes so Preflight sees real game load.",
        ],
    ),
    (
        "The viewer preview is missing",
        &[
            "The preview needs ffmpeg, a free video tool. Install it with your package manager (sudo pacman -S ffmpeg), then restart Preflight.",
            "It also needs your test recording, so leave it where OBS saved it until the preview is made.",
            "\"Couldn't line up\" means the stream and recording frames didn't match. Run the test again with the same scene showing.",
        ],
    ),
    (
        "The upload test failed",
        &[
            "Preflight sends a few short bursts of data to measure your upload. A firewall, VPN or busy connection can stop it.",
            "Pause big downloads or uploads and try again: Details › Read again runs it once more.",
            "For a real Twitch measurement, run a stream-and-record test with ?bandwidthtest=true. Remove it afterwards: Preflight reminds you.",
        ],
    ),
    (
        "Something looks wrong",
        &[
            "Click \"This looks wrong\" next to it, or Report a problem above.",
            "The report has no passwords, stream keys, names or scene names. You can read it before you send it.",
            "If it only happens sometimes, turn on \"Record more detail\" in Settings › About, make it happen, then report.",
        ],
    ),
];

impl App {
    // -----------------------------------------------------------------------
    // Fixes

    pub(super) fn snap_fixes(&mut self) -> Value {
        let total = self.fix_queue.len();
        let cur = self.current_issue().cloned();
        let detected = self.detected.clone();
        let pausing = cur
            .as_ref()
            .map(|i| analysis::is_optional(i) && !self.optional_ok && detected.is_none())
            .unwrap_or(false);
        let (left, total_round) = self.fix_progress();
        let opt = self.open_counts().1;
        let kick = if left > 0 {
            let pos = (total_round - left + 1).min(total_round);
            if opt > 0 {
                format!("Fixes · {pos} of {total_round} ({opt} optional)")
            } else {
                format!("Fixes · {pos} of {total_round}")
            }
        } else {
            "Fixes".to_string()
        };
        let mut v = json!({
            "kick": kick,
            "title": if left > 0 { "Fix what matters" } else { "All fixes done" },
            "scores": self.snap_scores(),
            "confirm": self.confirm.as_ref().map(|cw| match &cw.result {
                Some((true, m)) => json!({"tone": "good", "text": m, "ok": true}),
                Some((false, m)) => json!({"tone": "warn", "text": m, "ok": true}),
                None => json!({"tone": "info", "text": format!("Waiting for {} to save your change… Press Apply in the game.", cw.game), "ok": false}),
            }),
            "list_open": self.show_all_fixes,
            "count": total,
        });
        // The list of fixes in the same place as this one.
        if let Some(i) = cur.as_ref().filter(|_| !pausing) {
            let place = analysis::place_of(&i.id);
            let items: Vec<(usize, &Issue)> = self
                .fix_queue
                .iter()
                .enumerate()
                .filter(|(_, q)| analysis::place_of(&q.id) == place)
                .collect();
            let done = items
                .iter()
                .filter(|(_, q)| self.fixed.contains(&q.id))
                .count();
            let rows: Vec<Value> = items
                .iter()
                .filter(|(idx, q)| *idx == self.fix_idx || (!self.fixed.contains(&q.id) && !self.skipped.contains(&q.id)))
                .take(6)
                .map(|(idx, q)| {
                    let label = if self.fixed.contains(&q.id) {
                        "Done"
                    } else if *idx == self.fix_idx {
                        "Now"
                    } else if self.skipped.contains(&q.id) {
                        "Skipped"
                    } else if analysis::is_optional(q) {
                        "Optional"
                    } else {
                        "To do"
                    };
                    json!({"idx": idx, "label": label, "title": q.title.trim_end_matches('.'), "now": *idx == self.fix_idx})
                })
                .collect();
            v["list"] = json!({"head": format!("All fixes {} · {done} of {} done", place.label().to_lowercase(), items.len()), "rows": rows});
        }
        let Some(issue) = cur else {
            let msg = if self.returning {
                "Nothing to fix.".to_string()
            } else if total == 0 {
                if self.test.is_some() {
                    "Nothing to fix. Nice.".to_string()
                } else {
                    "Run the test first, so Preflight can find what to fix.".to_string()
                }
            } else {
                format!(
                    "{} fixed{}. Setup is now {}.",
                    self.fixed.len(),
                    if self.skipped.is_empty() {
                        String::new()
                    } else {
                        format!(", {} skipped", self.skipped.len())
                    },
                    self.analysis.setup_score
                )
            };
            let kept: Vec<Value> = self
                .analysis
                .issues
                .iter()
                .filter(|i| self.st.kept_issues.contains(&i.id))
                .map(|k| json!({"id": k.id, "title": k.title.trim_end_matches('.')}))
                .collect();
            v["done"] = json!({
                "msg": msg,
                "check": !self.fixed.is_empty(),
                "skipped": !self.skipped.is_empty(),
                "kept": kept,
                "ready": self.test.is_some() || self.returning,
            });
            return v;
        };
        if pausing {
            let left = self.fix_queue[self.fix_idx..].len();
            let skipped_imp = self.fix_queue[..self.fix_idx]
                .iter()
                .filter(|q| self.skipped.contains(&q.id) && !self.fixed.contains(&q.id))
                .count();
            v["pause"] = json!({
                "head": if skipped_imp == 0 { "The important issues are done.".to_string() }
                        else { format!("You've been through the important ones. {skipped_imp} skipped, so Setup stays at {}.", self.analysis.setup_score) },
                "back": skipped_imp > 0,
                "left": format!("{left} optional improvement{} left. They're small wins; skipping them is fine.", if left == 1 { "" } else { "s" }),
            });
            return v;
        }
        let picked = self
            .picks
            .get(&issue.id)
            .cloned()
            .or_else(|| {
                issue
                    .options
                    .iter()
                    .find(|o| o.suggested)
                    .map(|o| o.id.clone())
            })
            .or_else(|| issue.options.first().map(|o| o.id.clone()));
        let main = issue
            .options
            .iter()
            .find(|o| Some(&o.id) == picked.as_ref())
            .cloned();
        let place_name = match analysis::place_of(&issue.id) {
            analysis::Place::Game => self
                .test
                .as_ref()
                .and_then(|t| t.game_running.clone().or_else(|| t.game_guess.clone()))
                .unwrap_or_else(|| "your game".into()),
            analysis::Place::Obs => "OBS".into(),
            analysis::Place::Pc => "your PC".into(),
        };
        let mut where_line = format!(
            "In {place_name}{}",
            if analysis::is_optional(&issue) {
                " · optional"
            } else {
                ""
            }
        );
        if let Some(w) = crate::twopc::pc_of(analysis::place_of(&issue.id), self.role()) {
            where_line = format!("{w} · {where_line}");
        }
        let heading = match &main {
            _ if analysis::goal_of(&issue.id).is_some() => {
                analysis::goal_of(&issue.id).unwrap_or_default().to_string()
            }
            Some(o) if o.name.split_whitespace().count() <= 3 && o.changes.len() == 1 => {
                format!("Set {} to {}", o.changes[0].setting, o.changes[0].to)
            }
            Some(o) if o.name.split_whitespace().count() <= 3 => format!("Use {}", o.name),
            Some(o) => o.name.clone(),
            None => issue.title.clone(),
        };
        let watch = match issue.id.as_str() {
            "gpu_maxed" | "gpu_maybe" | "gpu_near" | "bitrate_effects" | "cpu_high" | "heat" => {
                "Change it in the game and Preflight notices by itself (it reads the settings file)."
            }
            "audio_balance" | "mic_quiet" | "no_game_audio" | "double_desktop_audio" => {
                "Change it in OBS and Preflight notices by itself."
            }
            "display_capture" => {
                "Picking a different window inside PipeWire can't be seen, so click \"I changed it\"."
            }
            "net_unsteady" | "hogs" | "disk_space" | "slow_disk" => {
                "Preflight can't see this change. Click \"I changed it\" when you've done it."
            }
            _ => "Change it, click Apply or OK in OBS, and Preflight notices by itself.",
        };
        // Ask for the game's FPS when it couldn't be measured.
        let game_for_fps = self
            .test
            .as_ref()
            .and_then(|t| t.game_running.clone().or_else(|| t.game_guess.clone()));
        let fps_known = self.test.as_ref().and_then(|t| t.game_fps).is_some()
            || game_for_fps
                .as_ref()
                .map(|g| self.st.game_fps_said.contains_key(g))
                .unwrap_or(false);
        let fps = if matches!(issue.id.as_str(), "gpu_maxed" | "gpu_maybe" | "gpu_near")
            && main.as_ref().map(|o| o.id == "cap").unwrap_or(false)
            && let Some(g) = &game_for_fps
        {
            if !fps_known || self.fps_ask_open {
                json!({"ask": format!("About what FPS do you get in {g}?")})
            } else if let Some(v) = self.st.game_fps_said.get(g) {
                json!({"said": format!("Based on your answer: about {v} FPS in {g}.")})
            } else if let Some(t) = &self.test
                && let Some(f) = t.game_fps
            {
                json!({"measured": format!("Measured {f:.0} FPS in {g} during the test ({}).", t.game_fps_source)})
            } else {
                Value::Null
            }
        } else {
            Value::Null
        };
        let opt_json = |o: &analysis::Opt| {
            let last = o.menu.rsplit('›').next().unwrap_or("").trim().to_string();
            json!({
                "id": o.id, "name": o.name, "menu": o.menu, "gain": o.gain, "cost": o.cost,
                "changes": o.changes.iter().map(change_json).collect::<Vec<_>>(),
                "explain": if o.changes.is_empty() { super::connect::explain(&last).or_else(|| super::connect::explain(&o.name)).map(|(t, m)| format!("{t}: {m}")) } else { None },
            })
        };
        let others: Vec<Value> = issue
            .options
            .iter()
            .filter(|o| Some(&o.id) != picked.as_ref())
            .map(opt_json)
            .collect();
        let which = if issue.measured && self.test.is_some() {
            "How smooth it ran"
        } else {
            "Your settings"
        };
        // OBS settings Preflight can see change by itself; game and PC ones it can't.
        let watching =
            analysis::place_of(&issue.id) == analysis::Place::Obs && self.obs_connected();
        v["issue"] = json!({
            "id": issue.id,
            "where": where_line,
            "watching": watching,
            "heading": heading,
            "sub": if analysis::goal_of(&issue.id).is_some() { main.as_ref().map(|o| o.name.clone()) } else { None },
            "detected": detected.map(|t| json!({
                "text": format!("Spotted it: {t}"),
                "more": self.detected_more,
                "note": if cur_measured(&issue.id) { "Moving on. A short test at the end measures the difference." } else { "Moving on to the next one." },
            })),
            "no_options": issue.options.is_empty(),
            "main": main.as_ref().map(opt_json),
            "fps": fps,
            "title": issue.title,
            "watch": watch,
            "why": issue.why,
            "impact": analysis::impact_of(&issue.id),
            "points": format!("· +{} {which}", analysis::points_of(issue.priority)),
            "measured": issue.measured,
            "learn": issue.learn,
            "terms": glossary_terms(&format!("{} {} {}", issue.title, issue.why,
                issue.options.iter().map(|o| format!("{} {} {}", o.name, o.gain, o.cost)).collect::<Vec<_>>().join(" ")))
                .iter().map(|(t, m)| json!([t, m])).collect::<Vec<_>>(),
            "who": issue.who,
            "others": others,
            "advanced": self.st.advanced_view,
        });
        v
    }

    /// The two scores, for page headers.
    pub(super) fn snap_scores(&self) -> Value {
        let a = &self.analysis;
        json!({
            "smooth": a.smoothness,
            "setup": a.setup_shown(),
            "smooth_word": a.smoothness.map(super::snap::score_word),
            "setup_word": a.setup_shown().map(super::snap::score_word),
        })
    }

    // -----------------------------------------------------------------------
    // Ready to go live

    pub(super) fn snap_ready(&mut self) -> Value {
        let mut problems: Vec<(&'static str, Status, String, String)> = Vec::new();
        let mut passed: Vec<String> = Vec::new();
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
                } else {
                    passed.push("Mic on".into());
                }
                if o.desktop_audio().is_empty() {
                    problems.push((
                        "audio",
                        Status::Warn,
                        "There's no game audio source".into(),
                        "Viewers may not hear the game".into(),
                    ));
                } else {
                    passed.push("Game audio".into());
                }
                if o.uses_display_capture() && !o.uses_game_capture() {
                    problems.push((
                        "capture",
                        Status::Warn,
                        "Your capture shows your whole screen".into(),
                        "Viewers may see Discord and notifications".into(),
                    ));
                } else if o.uses_game_capture() {
                    passed.push("Game capture".into());
                } else if o.uses_portal_capture() {
                    problems.push((
                        "capture",
                        Status::Unknown,
                        "Check your PipeWire capture shows only the game".into(),
                        "It can be a window or a whole screen; OBS doesn't say which".into(),
                    ));
                }
                match o.webcam() {
                    Some(w) if w.enabled => passed.push("Webcam visible".into()),
                    Some(_) => problems.push((
                        "cam",
                        Status::Warn,
                        "Your webcam is hidden in the scene".into(),
                        "Fine if you're streaming without a camera".into(),
                    )),
                    None => {}
                }
                if o.streaming_active || self.live.is_some() {
                    passed.push("Streaming".into());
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
        let mut manual: Vec<(&'static str, String, bool)> = vec![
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
        let scene = o
            .as_ref()
            .map(|o| o.current_scene.clone())
            .unwrap_or_default();
        let short = |k: &str| match k {
            "obs" => "OBS check",
            "mic" => "Mic",
            "audio" => "Game audio",
            "capture" => "Screen capture",
            "cam" => "Webcam",
            _ => "Other recorders",
        };
        let acked: Vec<String> = problems
            .iter()
            .filter(|p| self.st.go_kept.iter().any(|k| k == p.0))
            .map(|p| format!("{}: kept as is", short(p.0)))
            .collect();
        let live = self.live.clone();
        let status = if let Some(l) = &live {
            json!({"tone": "good", "head": format!("You're live · {}", crate::streamwatch::fmt_t(l.elapsed)),
                   "text": format!("{:.2}% of frames dropped so far. Preflight watches quietly from the tray and writes your stream summary when you end the stream.", l.dropped_pct)})
        } else if ready {
            let start = if scene.is_empty() {
                String::new()
            } else {
                format!(" You'll start on \"{scene}\".")
            };
            json!({"tone": "good", "head": "Ready. Start streaming in OBS.",
                   "text": format!("{}{start} Preflight watches from the tray while you stream and writes a stream summary when you end it.", self.analysis.verdict)})
        } else {
            json!({"tone": "soft", "head": format!("{left} thing{} left before you go live", if left == 1 { "" } else { "s" }),
                   "text": "Fix them in OBS (Preflight re-checks by itself) or choose Keep as is, then tick the rest."})
        };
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
        json!({
            "kick": if live.is_some() { "You're live" } else if ready { "You're ready" } else { "Do this next" },
            "head": if live.is_some() { "Enjoy the stream" } else if ready { "Everything's checked" } else { "A last look before you stream" },
            "pill": if live.is_some() { Value::Null } else if ready { json!({"text": "Ready", "good": true}) } else { json!({"text": format!("{left} left"), "good": false}) },
            "status": status,
            "live": live.is_some(),
            "problems": open.iter().map(|(k, s, t, d)| json!({"key": k, "tone": status_name(*s),
                "label": match s { Status::Bad => "Change", Status::Unknown => "Unknown", _ => "Check" }, "title": t, "detail": d})).collect::<Vec<_>>(),
            "manual": manual.iter().map(|(k, t, d)| json!({"key": k, "title": t, "done": d})).collect::<Vec<_>>(),
            "skipped": if skipped_important > 0 { Some(format!("{skipped_important} change{} from Fixes not made yet", if skipped_important == 1 { "" } else { "s" })) } else { None },
            "passed": passed,
            "scene": scene,
            "acked": acked,
            "scores": self.snap_scores(),
        })
    }

    // -----------------------------------------------------------------------
    // Setup (Your setup)

    /// "You chose to keep": kept fixes, kept go-live checks, options not to suggest.
    fn kept_list(&self) -> Vec<Value> {
        self.st.kept_issues.iter().map(|id| {
            let title = self.analysis.issues.iter().find(|i| &i.id == id).map(|i| i.title.trim_end_matches('.').to_string()).unwrap_or_else(|| id.clone());
            json!({"title": title, "act": format!("unkeep:{id}"), "button": "Fix it after all"})
        }).chain(self.st.go_kept.iter().map(|k| json!({
            "title": match k.as_str() { "mic" => "Before you go live: microphone check", "audio" => "Before you go live: game audio check", "capture" => "Before you go live: whole-screen capture",
                "cam" => "Before you go live: hidden webcam", "rec" => "Before you go live: other recorders running", _ => "Before you go live: OBS check" },
            "act": format!("unkeep_go:{k}"), "button": "Check it again"}))).chain(self.st.hidden_options.iter().enumerate().map(|(i, h)| json!({
            "title": format!("Not suggested: {}", h.label), "act": format!("unhide:{i}"), "button": "Suggest again"}))).collect()
    }

    /// Your games, and what Preflight read for each.
    fn games_list(&self) -> Vec<Value> {
        self.games.iter().filter(|g| g.relevant() || g.installed).map(|g| {
            let (tone, label, detail) = if g.settings_read > 0 {
                ("good", "Read", format!("Settings read ({} settings)", g.current.len()))
            } else if g.installed {
                ("warn", "Waiting", "Not launched on this PC yet. Launch it once and change any setting, and Preflight will read it.".to_string())
            } else {
                ("muted", "Not found", "Not installed on this PC.".to_string())
            };
            json!({"name": g.name, "tone": tone, "label": label, "detail": detail,
                "looked": g.files.iter().map(|f| format!("{} {}", if f.found { "Found:" } else { "Not found:" }, f.shown_path)).collect::<Vec<_>>()})
        }).collect()
    }

    pub(super) fn snap_setup_page(&self) -> Value {
        let a = &self.analysis;
        let rows = |rs: &[analysis::SetupRow]| -> Value {
            let mut sorted: Vec<&analysis::SetupRow> = rs.iter().collect();
            sorted.sort_by_key(|r| match r.tag {
                analysis::Tag::Change => 0,
                analysis::Tag::Optional => 1,
                analysis::Tag::Kept => 2,
                analysis::Tag::Unknown => 3,
                analysis::Tag::Keep => 4,
            });
            let changes = rs.iter().filter(|r| r.tag == analysis::Tag::Change).count();
            let optional = rs
                .iter()
                .filter(|r| r.tag == analysis::Tag::Optional)
                .count();
            json!({
                "sub": if changes > 0 { format!("{changes} to change") } else if optional > 0 { format!("All good · {optional} optional") } else if rs.is_empty() { String::new() } else { "All good".into() },
                "warn": changes > 0,
                "rows": sorted.iter().map(|r| {
                    let fixed = r.issue_id.as_ref().is_some_and(|id| self.fixed.contains(id));
                    let (txt, tone) = match r.tag {
                        analysis::Tag::Keep => ("Good".to_string(), "good"),
                        analysis::Tag::Change => (r.suggested.clone(), "warn"),
                        analysis::Tag::Optional => (format!("Optional: {}", r.suggested), "info"),
                        analysis::Tag::Kept => ("Kept as is".to_string(), "muted"),
                        analysis::Tag::Unknown => (r.suggested.clone(), "muted"),
                    };
                    json!({
                        "setting": r.setting, "now": r.now, "status": txt, "tone": tone, "why": r.why,
                        "tag": tag_name(r.tag),
                        "detail": if matches!(r.tag, analysis::Tag::Change | analysis::Tag::Optional) { Some(if r.menu.is_empty() { r.why.clone() } else { format!("{} · {}", r.why, r.menu) }) } else { None },
                        "id": r.issue_id, "fixed": fixed,
                    })
                }).collect::<Vec<_>>(),
            })
        };
        let changes = a
            .setup
            .obs
            .iter()
            .chain(&a.setup.game)
            .chain(&a.setup.pc)
            .filter(|r| matches!(r.tag, analysis::Tag::Change))
            .count();
        let good = a
            .setup
            .obs
            .iter()
            .chain(&a.setup.game)
            .chain(&a.setup.pc)
            .filter(|r| matches!(r.tag, analysis::Tag::Keep))
            .count();
        let mut game_note: Vec<String> = Vec::new();
        if let Some(f) = &a.setup.game_file {
            game_note.push(f.clone());
        }
        if let Some(c) = &a.setup.game_coverage {
            game_note.push(c.clone());
        }
        if let Some(n) = &a.setup.game_note {
            game_note.push(n.clone());
        }
        let f = &self.fleet;
        let fleet = (!f.tested.is_empty()).then(|| json!({
            "sub": format!("{} game{} tested", f.tested.len(), if f.tested.len() == 1 { "" } else { "s" }),
            "setup": f.setup, "heaviest": f.heaviest, "warning": f.warning,
            "games": f.tested.iter().map(|l| json!({"game": l.game, "verdict": l.verdict, "needs_room": l.needs_room,
                "line": format!("GPU maxed {:.0}% · skipped {:.2}%", l.maxed_pct, l.skipped_pct)})).collect::<Vec<_>>(),
            "untested": f.untested,
        }));
        let encoders: Vec<Value> = self.encoders.iter().map(|e| json!({"kind": e.kind, "gpu": e.gpu,
            "chips": e.chips, "codecs": e.codecs.join(", "), "use": e.use_text(), "busy": e.in_use()})).collect();
        json!({
            "scanning": self.scan.is_some(),
            "last_scan": self.last_scan.map(|t| format!("Read {}", history::fmt_time(t))),
            "summary": format!("{changes} to change · {good} look good"),
            "check": !self.fixed.is_empty() && self.test.is_some(),
            "obs": rows(&a.setup.obs),
            "game_name": a.setup.game_name,
            "game": rows(&a.setup.game),
            "game_note": game_note.join(" · "),
            "report_helps": a.setup.report_helps,
            "pc": rows(&a.setup.pc),
            "fleet": fleet,
            "kept": self.kept_list(),
            "games": self.games_list(),
            "originals": self.history.originals.iter().map(|(g, m)| json!({"game": g, "rows": m.iter().map(|(k, o)| json!([k, format!("was {}", o.first_value), format!("now {}", o.last_value), o.first_value != o.last_value])).collect::<Vec<_>>()})).collect::<Vec<_>>(),
            "setups": self.history.setups.iter().rev().map(|s| json!([s.name, history::fmt_time(s.time), s.score, format!("{} · {}", s.output, s.encoder)])).collect::<Vec<_>>(),
            "encoders": encoders,
            "viewers": {"now": a.current_output, "recommended": if a.recommended_output != a.current_output && a.recommended_output != "—" { Some(a.recommended_output.clone()) } else { None }},
            "checks": a.checks.iter().map(|c| json!({"name": c.name, "tone": status_name(c.status), "label": c.label, "metric": c.metric, "note": c.note, "measured": c.measured})).collect::<Vec<_>>(),
            "scan_items": self.scan_items().iter().map(|(s, l, n, d)| json!({"tone": status_name(*s), "label": l, "name": n, "detail": d})).collect::<Vec<_>>(),
            "scores": self.snap_scores(),
            "two_pc_ask": self.two_pc_ask(),
        })
    }

    /// The one-time "Do you stream from a second PC?" question, when OBS looks
    /// like it's fed from another PC.
    fn two_pc_ask(&self) -> Value {
        if self.role() != crate::twopc::Role::One || self.st.two_pc_asked {
            return Value::Null;
        }
        let caps: Vec<crate::twopc::CaptureInfo> = self
            .obs
            .as_ref()
            .map(|o| o.captures.clone())
            .unwrap_or_default();
        let game_cap = self
            .obs
            .as_ref()
            .map(|o| o.uses_game_capture())
            .unwrap_or(false);
        if !crate::twopc::looks_two_pc(&caps, game_cap, self.obs_remote()) {
            return Value::Null;
        }
        json!({"why": if self.obs_remote() { "OBS is on another computer." } else { "OBS shows a capture card or network source, and no game capture." }})
    }

    // -----------------------------------------------------------------------
    // History

    pub(super) fn snap_history(&mut self) -> Value {
        if self.stream_sel == 0 {
            self.stream_notice = None;
        }
        let live = self.live.as_ref().map(|l| json!({
            "head": format!("Live now · {}", crate::streamwatch::fmt_t(l.elapsed)),
            "text": format!("{:.2}% of frames dropped so far{}.", l.dropped_pct, l.kbps.map(|k| format!(", sending {k:.0} kbps right now")).unwrap_or_default()),
        }));
        let stream = (!self.streams.is_empty()).then(|| {
            let sel = self.stream_sel.min(self.streams.len() - 1);
            let l = &self.streams[sel];
            let p = self.stream_sums.get(sel).cloned().unwrap_or_default();
            let watch: Vec<&str> = [("your internet", p.net_frac), ("the encoder", p.enc_frac), ("drawing frames", p.render_frac)]
                .iter().filter(|(_, f)| *f >= 0.001).map(|(n, _)| *n).collect();
            let card = |name: &str, (head, meaning): (String, String), f: f32| {
                let (tone, lab) = if f < 0.001 { ("good", "Good") } else if f < 0.01 { ("warn", "Check") } else { ("bad", "Fix") };
                json!({"name": name, "head": head, "meaning": meaning, "tone": tone, "label": lab})
            };
            json!({
                "grade": p.grade, "tone": serde_json::to_value(grade_color(p.grade_level)).unwrap_or_default(),
                "line": format!("{} · {}{}{}", history::fmt_time(l.started_at), crate::streamwatch::fmt_duration(p.duration),
                    l.game.as_ref().map(|g| format!(" · {g}")).unwrap_or_default(),
                    if l.output.is_empty() { String::new() } else { format!(" · {} with {}", l.output, l.encoder) }),
                "partial": l.partial, "test": l.bandwidth_test,
                "advice": p.advice.iter().map(|a| json!({"title": a.title, "why": a.why, "menu": a.menu})).collect::<Vec<_>>(),
                "no_advice": if watch.is_empty() { "Nothing. Keep the same settings next time.".to_string() } else {
                    format!("No setting to change yet. Keep an eye on {}: the numbers below show a few lost frames. If it happens again, Preflight will suggest a fix.", watch.join(" and ")) },
                "cards": [card("Internet", p.net_sentence(), p.net_frac), card("Encoder", p.enc_sentence(), p.enc_frac), card("Drawing frames", p.render_sentence(), p.render_frac)],
                "recording": p.recording, "outputs": p.outputs.join(" · "),
                "reconnects": p.reconnects,
                "bitrate": format!("Your stream averaged {:.0} kbps{}.", p.avg_kbps, l.target_kbps.map(|b| format!(" of the {b} you set")).unwrap_or_default()),
                "low": p.low_kbps.filter(|(low, _)| *low < p.avg_kbps * 0.9).map(|(low, t)| format!("The lowest 30 seconds averaged {low:.0} kbps, around {}.", crate::streamwatch::fmt_t(t))),
                "series": p.kbps_series,
                "max": l.target_kbps.map(|b| b as f32 * 1.3).unwrap_or_else(|| p.kbps_series.iter().cloned().fold(1.0, f32::max)),
                "pc": format!("CPU averaged {:.0}%{}{}{}.{}", p.cpu_avg, p.gpu_avg.map(|g| format!(", GPU {g:.0}%")).unwrap_or_default(),
                    p.enc_avg.map(|e| format!(", encoder chip {e:.0}%")).unwrap_or_default(),
                    p.gpu_temp_max.map(|t| format!(", GPU peaked at {t:.0}°C")).unwrap_or_default(),
                    match (p.own_cpu_avg, p.own_mb_max) { (Some(c), Some(m)) => format!(" Preflight itself used {} and {m:.0} MB of memory.", crate::util::one_core(c)), _ => String::new() }),
                "moments": p.moments.iter().map(|m| json!({"when": if m.secs > 0.0 { format!("{}–{}", crate::streamwatch::fmt_t(m.t), crate::streamwatch::fmt_t(m.t + m.secs)) } else { crate::streamwatch::fmt_t(m.t) }, "text": m.text})).collect::<Vec<_>>(),
                "past": if self.streams.len() > 1 { self.streams.iter().zip(&self.stream_sums).enumerate().take(OPEN_STREAMS).map(|(i, (s, sp))| json!({"i": i, "sel": i == sel,
                    "label": format!("{} · {} · {}{}", history::fmt_time(s.started_at), crate::streamwatch::fmt_duration(sp.duration), sp.grade, if s.bandwidth_test { " · test" } else { "" })})).collect::<Vec<_>>() } else { Vec::new() },
            })
        });
        // The timeline: tests, changes and streams, newest first.
        let tests: Vec<&history::Entry> = self
            .history
            .entries
            .iter()
            .filter(|e| e.kind == "test")
            .collect();
        let mut evs: Vec<(i64, Value)> = Vec::new();
        for (i, t) in tests.iter().enumerate() {
            let prev = if i > 0 {
                Some(tests[i - 1].score)
            } else {
                None
            };
            let delta = prev
                .map(|p| {
                    let d = t.score as i32 - p as i32;
                    if d == 0 {
                        String::new()
                    } else {
                        format!(" ({d:+})")
                    }
                })
                .unwrap_or_default();
            let scores = match (t.smooth, t.setup) {
                (Some(sm), Some(se)) => format!("How smooth it ran {sm} · Your settings {se}"),
                _ => format!("score {}{delta}", t.score),
            };
            let mut bits = Vec::new();
            if let Some(m) = t.maxed_pct {
                bits.push(format!("GPU maxed {m:.0}% of the time"));
            } else if let Some(g) = t.gpu_avg {
                bits.push(format!("GPU {g:.0}%"));
            }
            if let Some(sk) = t.skipped_pct {
                bits.push(format!("skipped frames {sk:.2}%"));
            }
            evs.push((t.time, json!({"when": history::fmt_time(t.time), "kind": "Test", "tone": "info",
                "text": format!("{}{scores}", t.game.as_ref().map(|g| format!("{g}: ")).unwrap_or_default()), "sub": bits.join(" · ")})));
        }
        for c in &self.st.change_log {
            evs.push((c.time, json!({"when": history::fmt_time(c.time), "kind": "Change", "tone": "warn", "text": c.text, "sub": ""})));
        }
        for (i, (st, p)) in self.streams.iter().zip(&self.stream_sums).enumerate() {
            // "i" opens that stream on the right; only the newest ones can be opened.
            let open = (i < OPEN_STREAMS).then_some(i);
            evs.push((st.started_at, json!({"when": history::fmt_time(st.started_at), "kind": "Stream", "tone": "good", "i": open, "sel": open == Some(self.stream_sel.min(self.streams.len().saturating_sub(1))),
                "text": format!("{} · {}{}", crate::streamwatch::fmt_duration(p.duration), p.grade, if st.bandwidth_test { " (test stream)" } else { "" }), "sub": ""})));
        }
        evs.sort_by_key(|e| -e.0);
        json!({
            "live": live,
            "stream": stream,
            "timeline": evs.into_iter().take(40).map(|e| e.1).collect::<Vec<_>>(),
            "hours": self.history.upload_by_hour().iter().map(|(h, v, n)| json!([format!("{h:02}:00"), format!("{v:.1} Mbps"), n.to_string()])).collect::<Vec<_>>(),
            "originals": self.history.originals.iter().map(|(g, m)| json!({"game": g, "rows": m.iter().map(|(k, o)| json!([k, format!("was {}", o.first_value), format!("now {}", o.last_value), o.first_value != o.last_value])).collect::<Vec<_>>()})).collect::<Vec<_>>(),
            "setups": self.history.setups.iter().rev().map(|s| json!([s.name, history::fmt_time(s.time), s.score, format!("{} · {}", s.output, s.encoder)])).collect::<Vec<_>>(),
        })
    }

    // -----------------------------------------------------------------------
    // Settings

    pub(super) fn snap_settings(&mut self) -> Value {
        let conn_state = self.snap_conn();
        // Storage used by Preflight: folder sizes change rarely, so every 5 seconds.
        let d = crate::util::dirs();
        let storage_rows = [
            ("Bug reports", d.reports.clone(), "Deleted after 14 days"),
            (
                "Logs",
                d.logs.clone(),
                "1 MB per file, the last 3 kept for the app and for the tray",
            ),
            (
                "Viewer preview frames",
                d.previews.clone(),
                "Latest test only",
            ),
            (
                "Saved results per game",
                d.tests.clone(),
                "One small file per game",
            ),
            (
                "Past streams",
                d.streams.clone(),
                "Stream summaries, the last 200 kept",
            ),
        ];
        if self.settings_tab == settings::TAB_PRIVACY
            && self
                .storage_sizes
                .as_ref()
                .is_none_or(|(at, _)| self.clock - at > 5.0)
        {
            let sizes = storage_rows
                .iter()
                .map(|(name, dir, _)| settings::folder_size(dir, *name == "Logs"))
                .collect();
            self.storage_sizes = Some((self.clock, sizes));
        }
        let storage: Vec<Value> = match &self.storage_sizes {
            Some((_, sizes)) => storage_rows.iter().zip(sizes).map(|((name, _, note), (n, b))| json!({
                "name": name, "note": note,
                "size": if *n == 0 { "Empty".to_string() } else { format!("{n} file{} · {}", if *n == 1 { "" } else { "s" }, crate::util::fmt_bytes(*b)) },
            })).collect(),
            None => Vec::new(),
        };
        let monitors: Vec<Value> = self.monitors.iter().map(|m| json!({
            "name": m.name,
            "title": format!("{}{}", m.name, if m.primary { " (main display)" } else { "" }),
            "desc": format!("{} × {} · running at {} Hz · supports up to {} Hz", m.width, m.height, m.current_hz, m.max_hz),
            "slow": if m.underclocked() { Some(format!("Set to {} Hz but can do {} Hz. Change it in your system's display settings.", m.current_hz, m.max_hz)) } else { None },
            "on": self.st.monitor_name == m.name,
        })).collect();
        let st = &self.st;
        let has_tray = self.tray.is_some();
        let platforms: Vec<String> = if st.platforms.is_empty() {
            vec![st.platform.name().to_string()]
        } else {
            st.platforms.clone()
        };
        let now = crate::util::unix_now();
        let recs = &st.pending_recordings;
        let rec_size: u64 = recs.iter().map(|r| r.size).sum();
        let conn = self
            .obs
            .as_ref()
            .filter(|o| o.connected)
            .map(|o| format!("Connected · OBS {}", o.obs_version));
        json!({
            "tab": self.settings_tab,
            "tabs": [["General", settings::TAB_GENERAL], ["Look", settings::TAB_APPEARANCE], ["OBS & PCs", settings::TAB_OBS], ["Notifications & tray", settings::TAB_TRAY], ["Privacy & data", settings::TAB_PRIVACY], ["About", settings::TAB_UPDATES]],
            "values": {
                "default_style": format!("{:?}", st.default_style),
                "theme": format!("{:?}", st.theme),
                "backdrop_grid": st.backdrop_grid, "reduce_motion": st.reduce_motion,
                "advanced_view": st.advanced_view, "text_scale": st.text_scale,
                "minimize_to_tray": st.minimize_to_tray, "close_to_tray": st.close_to_tray && has_tray,
                "live_opens_window": st.live_opens_window || !has_tray,
                "tray_notifications": st.tray_notifications, "notify_test_done": st.notify_test_done,
                "live_alerts": st.live_alerts, "notify_sound": st.notify_sound,
                "remind_delete_recording": st.remind_delete_recording,
                "start_at_login": st.start_at_login, "start_in_tray": st.start_in_tray,
                "network_test_on_scan": st.network_test_on_scan,
                "auto_delete_recordings": st.auto_delete_recordings,
                "obs_remember_password": st.obs_remember_password,
                "obs_host": st.obs_host, "obs_port": st.obs_port,
                "updates_auto": st.updates_auto, "dns_fallback": st.dns_fallback,
                "updates_beta": st.updates_beta, "detailed_log": crate::logger::DETAILED.load(std::sync::atomic::Ordering::Relaxed),
                "multistream_how": st.multistream_how,
                "inflight_auto": st.inflight_auto,
            },
            "platforms": (["Twitch", "YouTube", "Kick"].iter().map(|p| json!({"name": p, "on": platforms.iter().any(|x| x == p)})).collect::<Vec<_>>()),
            "several": platforms.len() > 1,
            "limits_note": crate::network::limits(st.platform).note,
            "has_tray": has_tray,
            "conn": conn,
            "conn_state": conn_state,
            "password_set": !self.password.is_empty(),
            "pcs": self.snap_pcs(),
            "recordings": if recs.is_empty() { "Test recordings: none saved".to_string() } else { format!("Test recordings: {} file{}, {}", recs.len(), if recs.len() == 1 { "" } else { "s" }, crate::util::fmt_bytes(rec_size)) },
            "has_recordings": !recs.is_empty(),
            "confirm_clear": self.confirm_clear,
            "update": match &self.update_result {
                Some(Ok(u)) if u.newer => format!("Version {} is out. Update with your AUR helper (for example: paru -Syu).", u.latest),
                Some(Ok(_)) => "You have the newest version.".to_string(),
                Some(Err(e)) => format!("Couldn't check: {e}"),
                None if self.update_rx.is_some() => "Checking…".to_string(),
                None => String::new(),
            },
            "last_checked": settings::last_checked(self.st.last_update_check, now),
            "managed": crate::update::managed_install(),
            "version": crate::util::VERSION,
            "folders": crate::uninstall::own_folders().iter().map(|(w, p)| format!("{w}: {}", crate::util::scrub(&p.to_string_lossy()))).collect::<Vec<_>>(),
            "style_lines": STYLE_LINES.iter().map(|(s, l)| json!({"id": format!("{s:?}"), "name": style_label(*s), "line": l})).collect::<Vec<_>>(),
            "q": [self.st.q_game_stream(), self.st.q_fps_visuals()],
            "monitors": monitors,
            "monitor_hz": self.st.monitor_hz,
            "monitors_looking": self.monitors.is_empty() && self.scan.is_some(),
            "storage": storage,
            "selftests": self.selftests.iter().map(|t| json!({"name": t.name, "detail": t.detail,
                "tone": match t.status { report::TestStatus::Pass => "good", report::TestStatus::Warn => "warn", report::TestStatus::Fail => "bad" },
                "label": match t.status { report::TestStatus::Pass => "Pass", report::TestStatus::Warn => "Warning", report::TestStatus::Fail => "Fail" }})).collect::<Vec<_>>(),
            "net_test_label": format!("Test my upload speed during scans (up to about {}, at most every 6 hours)", crate::util::fmt_bytes(crate::network::MAX_TEST_BYTES)),
        })
    }

    /// Paired PCs, for Settings › OBS & PCs.
    fn snap_pcs(&self) -> Value {
        json!({
            "role": format!("{:?}", self.role()),
            "paired": self.st.paired,
            "code": self.pair_code(),
            "status": self.pair_status,
            "peer": self.peer_line(),
            "peer_fixes": self.peer_fixes(),
            "kind": self.pairing_kind,
        })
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

    // -----------------------------------------------------------------------
    // Help

    pub(super) fn snap_help(&mut self) -> Value {
        if self.clock >= self.own_next {
            self.own_next = self.clock + 15.0;
            self.measure_own_usage();
        }
        json!({
            "topics": HELP_TOPICS.iter().enumerate().map(|(i, (q, steps))| json!({"q": q, "steps": steps, "open": self.help_open == Some(i)})).collect::<Vec<_>>(),
            "glossary": super::connect::GLOSSARY.iter().map(|(t, m, _)| json!([t, m])).collect::<Vec<_>>(),
            "ffmpeg": crate::preview::ffmpeg_path().is_some(),
            "own": self.own_usage.map(|(c, m)| format!("Preflight itself is using {} and {m:.0} MB of memory right now.", crate::util::one_core(c))),
            "folders": crate::uninstall::own_folders().iter().map(|(w, p)| format!("{w}: {}", crate::util::scrub(&p.to_string_lossy()))).collect::<Vec<_>>(),
        })
    }

    // -----------------------------------------------------------------------
    // Get started (Connect OBS, How you stream)

    pub(super) fn snap_get_started(&mut self, _now: f64) -> Value {
        let connect = self.setup_page == SetupPage::ConnectObs;
        json!({
            "page": if connect { "connect" } else { "style" },
            "conn": self.snap_conn(),
            "host": self.st.obs_host,
            "port": self.st.obs_port,
            "remember": self.st.obs_remember_password,
            "style": format!("{:?}", self.st.style),
            "style_lines": STYLE_LINES.iter().map(|(s, l)| json!({"id": format!("{s:?}"), "name": if *s == Style::Balanced { format!("{} · most people", style_label(*s)) } else { style_label(*s).to_string() }, "line": l})).collect::<Vec<_>>(),
            "platforms": (["Twitch", "YouTube", "Kick"].iter().map(|p| json!({"name": p, "on": self.st.platforms.iter().any(|x| x == p) || (self.st.platforms.is_empty() && self.st.platform.name() == *p)})).collect::<Vec<_>>()),
        })
    }

    // -----------------------------------------------------------------------
    // Dialogs

    pub(super) fn snap_dialogs(&mut self, _now: f64) -> Value {
        // The test-recording reminder: never over a stream, a test or another dialog.
        let mut recording = Value::Null;
        if self.show_recording_popup
            && self.live.is_none()
            && self.test_handle.is_none()
            && self.report.is_none()
        {
            let now = crate::util::unix_now();
            if self.recording_popup.is_none() {
                match self
                    .st
                    .pending_recordings
                    .iter()
                    .find(|p| p.remind_after <= now)
                    .cloned()
                {
                    Some(r) => {
                        for p in self.st.pending_recordings.iter_mut() {
                            if p.path == r.path {
                                p.remind_after = now + 24 * 3600;
                            }
                        }
                        self.st.save();
                        self.recording_popup = Some(r);
                    }
                    None => self.show_recording_popup = false,
                }
            }
            if let Some(r) = &self.recording_popup {
                recording = self.snap_recording(r);
            }
        }
        if let Some(mut rb) = self.report.take() {
            if rb.dirty {
                rb.dirty = false;
                let sections = self.report_sections(&rb);
                rb.text = report::render(&sections, &rb.id);
            }
            self.report = Some(rb);
        }
        let report = self.report.as_ref().map(|rb| {
            json!({"context": rb.context, "summary": rb.summary, "note": rb.note, "id": rb.id, "text": rb.text,
                "saved": rb.saved.as_ref().map(|p| crate::util::scrub(&p.to_string_lossy())), "error": rb.error,
                "copied": rb.copied, "github_confirm": rb.github_confirm})
        });
        let tour = self.tour.map(|i| {
            let (t, b) = flow::TOUR[i.min(flow::TOUR.len() - 1)];
            json!({"i": i, "n": flow::TOUR.len(), "title": t, "body": b})
        });
        json!({
            "recording": recording,
            "report": report,
            "whats_new": if self.whats_new_open { Some(json!({"version": crate::util::VERSION, "summary": flow::WHATS_NEW_SUMMARY, "items": flow::WHATS_NEW})) } else { None },
            "shortcuts": if self.shortcuts_open { Some(flow::SHORTCUTS.iter().map(|(k, w)| json!([k, w])).collect::<Vec<_>>()) } else { None },
            "tour": tour,
            "commands": flow::matches(&self.command_query).iter()
                .filter_map(|(n, _)| flow::COMMANDS.iter().position(|(m, _)| m == n).map(|i| json!([n, i])))
                .collect::<Vec<_>>(),
        })
    }
}
