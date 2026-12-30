// SPDX-License-Identifier: GPL-3.0-or-later
//! Fixes: one at a time, where you are in the round, and noticing when a
//! change was made.

use super::*;
use serde_json::{Value, json};

/// Where you are in this round of fixes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Round {
    /// Which fix is on screen, from 1.
    pub pos: usize,
    pub total: usize,
    /// Not changed, kept or skipped yet.
    pub left: usize,
    pub optional_left: usize,
}

/// Counted from the round's own list, not from what's found right now: when
/// OBS closes or a change brings up something new, the numbers stay put.
pub(super) fn place_in_round(
    queue: &[Issue],
    idx: usize,
    fixed: &[String],
    skipped: &[String],
    kept: &[String],
) -> Round {
    let open: Vec<&Issue> = queue
        .iter()
        .filter(|i| !fixed.contains(&i.id) && !skipped.contains(&i.id) && !kept.contains(&i.id))
        .collect();
    Round {
        pos: (idx + 1).min(queue.len()),
        total: queue.len(),
        left: open.len(),
        optional_left: open.iter().filter(|i| analysis::is_optional(i)).count(),
    }
}

/// Nothing left in this round, and no important fix was skipped.
pub(super) fn round_finished(
    queue: &[Issue],
    idx: usize,
    fixed: &[String],
    skipped: &[String],
) -> bool {
    !queue.is_empty()
        && idx >= queue.len()
        && !queue
            .iter()
            .any(|i| skipped.contains(&i.id) && !analysis::is_optional(i) && !fixed.contains(&i.id))
}

/// The next fix to show after `idx`. Jumping ahead in the list never leaves an
/// earlier one behind: important ones come before the optional ones, and
/// whatever was passed over comes before the end.
pub(super) fn next_in_round(
    queue: &[Issue],
    idx: usize,
    fixed: &[String],
    skipped: &[String],
    kept: &[String],
) -> usize {
    let open = |n: &usize| {
        let id = &queue[*n].id;
        !fixed.contains(id) && !skipped.contains(id) && !kept.contains(id)
    };
    let important = |n: &usize| !analysis::is_optional(&queue[*n]);
    let after = || (idx + 1..queue.len()).filter(open);
    let before = || (0..idx.min(queue.len())).filter(open);
    after()
        .find(important)
        .or_else(|| before().find(important))
        .or_else(|| after().next())
        .or_else(|| before().next())
        .unwrap_or(queue.len())
}

impl App {
    pub(super) fn next_open(&self) -> usize {
        next_in_round(
            &self.fix_queue,
            self.fix_idx,
            &self.fixed,
            &self.skipped,
            &self.st.kept_issues,
        )
    }

    pub(super) fn round(&self) -> Round {
        place_in_round(
            &self.fix_queue,
            self.fix_idx,
            &self.fixed,
            &self.skipped,
            &self.st.kept_issues,
        )
    }

    pub(super) fn snap_fixes(&mut self) -> Value {
        let total = self.fix_queue.len();
        let cur = self.current_issue().cloned();
        let detected = self.detected.clone();
        let pausing = cur
            .as_ref()
            .map(|i| analysis::is_optional(i) && !self.optional_ok && detected.is_none())
            .unwrap_or(false);
        let round = self.round();
        let kick = if cur.is_some() && !pausing {
            format!("Fix {} of {}", round.pos, round.total)
        } else {
            "Fixes".to_string()
        };
        let mut v = json!({
            "kick": kick,
            "confirm": self.confirm.as_ref().map(|cw| match &cw.result {
                Some((true, m)) => json!({"tone": "good", "text": m, "ok": true}),
                Some((false, m)) => json!({"tone": "warn", "text": m, "ok": true}),
                None => json!({"tone": "info", "text": format!("Waiting for {} to save your change… Press Apply in the game.", cw.game), "ok": false}),
            }),
            "round": self.snap_round(pausing),
            "peer": self.peer_fixes_card(),
        });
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
                    "{} fixed{}. Your settings now score {}.",
                    self.fixed.len(),
                    if self.skipped.is_empty() {
                        String::new()
                    } else {
                        format!(", {} left for later", self.skipped.len())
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
                        else { format!("You've been through the important ones. {skipped_imp} left for later, so your settings stay at {}.", self.analysis.setup_score) },
                "back": match skipped_imp { 0 => None, 1 => Some("Go back to it"), _ => Some("Go back to those") },
                "left": format!("{} left. They're small wins; leaving them is fine.", crate::util::count(left, "optional improvement")),
            });
            return v;
        }
        let main = self.picked_option(&issue).cloned();
        let picked = main.as_ref().map(|o| o.id.clone());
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
            "in {place_name}{}",
            if analysis::is_optional(&issue) {
                " · optional"
            } else {
                ""
            }
        );
        if let Some(w) = crate::twopc::pc_of(analysis::place_of(&issue.id), self.role()) {
            where_line = format!("{w} · {where_line}");
        }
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
            "heading": self.change_title(&issue),
            "goal": analysis::goal_of(&issue.id),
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

    /// The option shown for a fix: the one you picked, else the suggested one.
    fn picked_option<'a>(&self, i: &'a Issue) -> Option<&'a analysis::Opt> {
        self.picks
            .get(&i.id)
            .and_then(|id| i.options.iter().find(|o| &o.id == id))
            .or_else(|| i.options.iter().find(|o| o.suggested))
            .or_else(|| i.options.first())
    }

    /// A fix by the change it asks for: "Lower your bitrate to 4500 kbps".
    pub(super) fn change_title(&self, i: &Issue) -> String {
        match self.picked_option(i) {
            Some(o) => analysis::change_title(&i.id, o),
            None => i.title.trim_end_matches('.').to_string(),
        }
    }

    /// "This round": every fix in it, in order. Click one to open it.
    fn snap_round(&self, pausing: bool) -> Value {
        self.fix_queue
            .iter()
            .enumerate()
            .map(|(n, q)| {
                let i = self
                    .analysis
                    .issues
                    .iter()
                    .find(|i| i.id == q.id)
                    .unwrap_or(q);
                let state = if self.fixed.contains(&q.id) {
                    "done"
                } else if n == self.fix_idx && !pausing {
                    "now"
                } else if self.st.kept_issues.contains(&q.id) {
                    "off"
                } else if self.skipped.contains(&q.id) {
                    "later"
                } else {
                    "open"
                };
                json!({"idx": n, "title": self.change_title(i), "state": state, "optional": analysis::is_optional(q)})
            })
            .collect()
    }

    pub(super) fn open_counts(&self) -> (usize, usize) {
        let open: Vec<&Issue> = self
            .analysis
            .issues
            .iter()
            .filter(|i| !self.st.kept_issues.contains(&i.id) && !self.fixed.contains(&i.id))
            .collect();
        let imp = open.iter().filter(|i| !analysis::is_optional(i)).count();
        (imp, open.len() - imp)
    }

    /// The fix being shown: always the latest version of that issue (a new
    /// style or a rescan changes its suggestion), found by its id.
    pub(super) fn current_issue(&self) -> Option<&Issue> {
        if self.returning {
            return None;
        }
        let q = self.fix_queue.get(self.fix_idx)?;
        self.analysis
            .issues
            .iter()
            .find(|i| i.id == q.id)
            .or(Some(q))
    }

    /// Did the user's change make the current issue go away?
    /// The value a game shows now for a setting (by its menu name).
    pub(super) fn game_value(g: &GameResult, setting: &str) -> Option<String> {
        let s = setting.to_lowercase();
        if s == "fps limit" {
            if g.findings.iter().any(|f| f.effect == "uncapped_fps") {
                return Some("Off".into());
            }
            return g.fps_cap.map(|c| c.to_string());
        }
        g.tunables
            .iter()
            .find(|t| t.setting.to_lowercase() == s)
            .map(|t| t.now.clone())
            .or_else(|| {
                g.preset
                    .as_ref()
                    .filter(|p| p.setting.to_lowercase() == s)
                    .map(|p| p.value.clone())
            })
            .or_else(|| {
                g.current
                    .iter()
                    .find(|c| c.setting.to_lowercase() == s)
                    .map(|c| c.value.clone())
            })
            .or_else(|| {
                g.findings
                    .iter()
                    .find(|f| f.label.to_lowercase().starts_with(&s))
                    .map(|f| crate::games::pretty_value(&f.value))
            })
    }

    /// Did the game save the change the user said they made?
    pub(super) fn check_confirm(&mut self, ctx: &Ctx) {
        let Some(cw) = self.confirm.clone() else {
            return;
        };
        let now_t = ctx.time();
        let saved = self.game_file_saved(&cw.game).unwrap_or(0);
        if saved <= cw.since {
            // Not saved yet. After 90 seconds, say so (and keep watching).
            if now_t - cw.started > 90.0 && cw.result.is_none() {
                let msg = format!(
                    "{} hasn't saved its settings since you clicked. Most games save when you press Apply or leave the settings menu.",
                    cw.game
                );
                self.confirm.as_mut().unwrap().result = Some((false, msg));
            }
            if now_t - cw.started > 600.0 {
                self.confirm = None;
            }
            return;
        }
        let Some(g) = self.games.iter().find(|g| g.name == cw.game) else {
            return;
        };
        let same = |a: &str, b: &str| {
            let (x, y) = (crate::autoread::norm(a), crate::autoread::norm(b));
            x == y || (!x.is_empty() && y.contains(&x)) || (!y.is_empty() && x.contains(&y))
        };
        let mut done: Vec<String> = Vec::new();
        let mut stuck: Vec<String> = Vec::new();
        let mut moved: Vec<String> = Vec::new();
        for c in &cw.changes {
            let Some(v) = Self::game_value(g, &c.setting) else {
                continue;
            };
            if same(&v, &c.to) {
                done.push(format!("{} is now {v}", c.setting));
            } else if c.now.as_deref().map(|n| same(n, &v)).unwrap_or(false) {
                stuck.push(format!("{} is still {v}", c.setting));
            } else {
                moved.push(format!("{} is now {v} (suggested: {})", c.setting, c.to));
            }
        }
        let when = crate::util::fmt_local(saved);
        let result = if !stuck.is_empty() {
            (
                false,
                format!(
                    "{} saved its settings at {when}, but {}. Did you press Apply in the game?",
                    cw.game,
                    stuck.join(", ")
                ),
            )
        } else if done.is_empty() && moved.is_empty() {
            (true, format!("{} saved its settings at {when}.", cw.game))
        } else {
            let mut parts = done;
            parts.extend(moved);
            (
                true,
                format!(
                    "Preflight sees it: {}. Saved by {} at {when}.",
                    parts.join(", "),
                    cw.game
                ),
            )
        };
        log::info!("Change check: {}", result.1);
        if result.0 {
            self.toast(ctx, result.1.clone());
        }
        self.confirm = Some(ConfirmWatch {
            since: saved,
            result: Some(result),
            ..cw
        });
    }

    pub(super) fn check_fix_detected(&mut self) {
        // Losing OBS makes OBS problems vanish from the list; that isn't a fix,
        // and Fixes would otherwise move on by itself.
        if self.step != STEP_FIXES || self.detected.is_some() || !self.obs_connected() {
            return;
        }
        let Some(cur) = self.current_issue().cloned() else {
            return;
        };
        // Measured problems (from the test) can't be re-measured without a new
        // test, so for those a change to the relevant setting counts.
        // Any OBS encoder or video setting counts: preset, multipass, tuning,
        // rate control, keyframes, filter... not just encoder and bitrate.
        let obs_diff: Vec<String> = match (
            self.baseline_obs.as_ref().filter(|o| o.connected),
            self.obs.as_ref().filter(|o| o.connected),
        ) {
            (Some(b), Some(n)) => b.enc_settings().changes_to(&n.enc_settings()),
            _ => Vec::new(),
        };
        let obs_changed = !obs_diff.is_empty();
        let game_changed =
            !self.baseline_findings.is_empty() && self.heavy_findings() != self.baseline_findings;
        let setting_changed = match cur.id.as_str() {
            "encoder_lag" => obs_changed,
            "gpu_maxed" | "gpu_maybe" | "gpu_near" => game_changed,
            "cpu_high" => obs_changed || game_changed,
            "heat" => game_changed,
            _ => false,
        };
        if !setting_changed && self.analysis.issues.iter().any(|i| i.id == cur.id) {
            return;
        }
        // Long lists name the first change; the rest go under "Show all".
        let mut more: Vec<String> = Vec::new();
        let mut short = |items: &[String]| -> String {
            match items {
                [] => String::new(),
                [one] => one.clone(),
                [first, rest @ ..] => {
                    more = items.to_vec();
                    format!(
                        "{first} and {} other setting{}",
                        rest.len(),
                        if rest.len() == 1 { "" } else { "s" }
                    )
                }
            }
        };
        let text = match cur.id.as_str() {
            "gpu_maxed" | "gpu_maybe" | "gpu_near" => {
                let now = self.heavy_findings();
                let gone: Vec<String> = self
                    .baseline_findings
                    .difference(&now)
                    .map(|s| s.split('=').next().unwrap_or("").to_string())
                    .collect();
                if gone.is_empty() {
                    "your game settings changed.".to_string()
                } else {
                    let gone: Vec<String> = gone.iter().map(|g| g.to_lowercase()).collect();
                    format!("you changed {}.", short(&gone))
                }
            }
            "audio_balance" => {
                let d = match (
                    self.baseline_mic_db,
                    self.obs.as_ref().and_then(|o| o.mic_volume_db()),
                ) {
                    (Some(b), Some(n)) => n - b,
                    _ => 0.0,
                };
                if d > 0.5 {
                    format!("your mic went up {d:.0} dB in OBS.")
                } else {
                    "your mic and game levels are balanced now.".into()
                }
            }
            "encoder" => format!(
                "OBS is now using {}.",
                self.obs
                    .as_ref()
                    .map(|o| o.encoder_kind.clone())
                    .unwrap_or_default()
            ),
            "encoder_lag" | "cpu_high" if obs_changed => {
                format!("you changed {} in OBS.", short(&obs_diff))
            }
            "cpu_high" | "heat" => "your game settings changed.".into(),
            "recording_mismatch" => "your recording now uses the stream's settings.".into(),
            "rate_control" => format!(
                "rate control is now {}.",
                self.obs
                    .as_ref()
                    .map(|o| o.rate_control.to_uppercase())
                    .unwrap_or_default()
            ),
            "keyframes" => format!(
                "keyframes are now every {}.",
                crate::util::count(
                    self.obs.as_ref().and_then(|o| o.keyint_sec).unwrap_or(0),
                    "second"
                )
            ),
            "preset" => format!(
                "the encoder preset is now {}.",
                self.obs
                    .as_ref()
                    .map(|o| o.preset.clone())
                    .unwrap_or_default()
            ),
            "downscale" => format!(
                "the downscale filter is now {}.",
                self.obs
                    .as_ref()
                    .map(|o| o.scale_type.clone())
                    .unwrap_or_default()
            ),
            "display_capture" => "your scene no longer uses full-screen capture.".into(),
            "bitrate_network" | "bitrate_platform" | "bitrate_past" => format!(
                "your bitrate is now {} kbps.",
                self.obs.as_ref().and_then(|o| o.bitrate_kbps).unwrap_or(0)
            ),
            _ => "this looks fixed now.".into(),
        };
        log::info!("Fix detected for {}: {text}", cur.id);
        let what = match (
            cur.id.starts_with("bitrate_"),
            self.baseline_obs.as_ref().and_then(|o| o.bitrate_kbps),
            self.obs.as_ref().and_then(|o| o.bitrate_kbps),
        ) {
            (true, Some(was), Some(now)) if was != now => {
                format!("You changed your bitrate from {was} to {now} kbps.")
            }
            _ => upper_first(&text),
        };
        self.note_change(
            &cur.id,
            what,
            format!(
                "{}: {}",
                analysis::impact_of(&cur.id),
                text.trim_end_matches('.')
            ),
        );
        self.fixed.push(cur.id.clone());
        self.detected = Some(text);
        self.detected_at = self.clock;
        self.detected_more = more;
    }

    /// `what` is the change as a sentence for the Deck; `text` goes to History.
    pub(super) fn note_change(&mut self, issue: &str, what: String, text: String) {
        self.st.change_log.push(crate::config::ChangeNote {
            time: crate::util::unix_now(),
            text,
            issue: issue.to_string(),
            what,
        });
        let n = self.st.change_log.len();
        if n > 200 {
            self.st.change_log.drain(..n - 200);
        }
        self.st.save();
    }

    pub(super) fn heavy_findings(&self) -> BTreeSet<String> {
        self.target_game()
            .map(|g| {
                g.findings
                    .iter()
                    .filter(|f| {
                        matches!(
                            f.effect.as_str(),
                            "heavy" | "rt_on" | "uncapped_fps" | "upscaler_off"
                        )
                    })
                    .map(|f| format!("{}={}", f.label, f.value))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) fn on_style_changed(&mut self, ctx: &Ctx) {
        let before: Option<String> = self
            .analysis
            .issues
            .iter()
            .find(|i| i.id.starts_with("gpu_"))
            .and_then(|i| i.options.iter().find(|o| o.suggested))
            .map(|o| o.name.clone());
        if let Some(g) = self.current_game() {
            self.st.style_by_game.insert(g, self.st.style);
        }
        self.st.save();
        self.picks.clear();
        self.recompute();
        let cur_id = self.fix_queue.get(self.fix_idx).map(|i| i.id.clone());
        self.fix_queue = fix_order(&self.analysis.issues, &self.st.kept_issues);
        self.fix_idx = cur_id
            .and_then(|id| self.fix_queue.iter().position(|i| i.id == id))
            .unwrap_or(0);
        let after: Option<String> = self
            .analysis
            .issues
            .iter()
            .find(|i| i.id.starts_with("gpu_"))
            .and_then(|i| i.options.iter().find(|o| o.suggested))
            .map(|o| o.name.clone());
        let name = match self.st.style {
            Style::Competitive => "Competitive",
            Style::Balanced => "Balanced",
            Style::Cinematic => "Cinematic",
            Style::Custom => "Custom",
        };
        let msg = match (&before, &after) {
            (_, None) => format!(
                "Style: {name}. Your GPU has room, so there's no game change to suggest right now."
            ),
            (Some(b), Some(a)) if b == a => format!(
                "Style: {name}. The first fix stays the same: {}.",
                lower_first(a.trim_end_matches('.'))
            ),
            (_, Some(a)) => format!(
                "Style: {name}. First fix is now: {}.",
                lower_first(a.trim_end_matches('.'))
            ),
        };
        log::info!("{msg}");
        // Choosing it for the first time: there's no fix to talk about yet.
        if !self.first_run() {
            self.toast(ctx, msg);
        }
    }

    /// One button on Fixes. After the last fix, with nothing important
    /// skipped, it goes back to the Deck.
    pub(super) fn fix_step(&mut self, ctx: &Ctx, arg: &str) {
        self.fix_act(ctx, arg);
        if self.screen == Screen::TestAndFixes
            && self.step == STEP_FIXES
            && arg != "report"
            && self.fixes_finished()
        {
            crate::logger::step("[Fixes] all done: back to the Deck");
            self.set_step(STEP_DONE);
        }
    }

    pub(super) fn fix_act(&mut self, ctx: &Ctx, a: &str) {
        let cur = self.current_issue().cloned();
        let advance = |app: &mut Self| {
            app.detected = None;
            app.fix_idx = app.next_open();
        };
        match a {
            "report" => {
                if let Some(i) = &cur {
                    self.open_report(format!("{}: \"{}\"", i.area, i.title));
                }
            }
            "next" => self.do_act(ctx, NextAct::NextIssue),
            "confirm_ok" => self.confirm = None,
            "check" => self.check_changes(ctx),
            "optional_ok" => self.optional_ok = true,
            "fps_ask" => self.fps_ask_open = true,
            "back_skipped" => {
                if let Some(idx) = self
                    .fix_queue
                    .iter()
                    .position(|q| self.skipped.contains(&q.id) && !self.fixed.contains(&q.id))
                {
                    let id = self.fix_queue[idx].id.clone();
                    self.skipped.retain(|k| k != &id);
                    self.fix_idx = idx;
                    self.detected = None;
                }
            }
            "skip_optional" => {
                for i in &self.fix_queue[self.fix_idx.min(self.fix_queue.len())..] {
                    self.skipped.push(i.id.clone());
                }
                self.fix_idx = self.fix_queue.len();
                self.set_step(STEP_DONE);
            }
            "skip" => {
                if let Some(i) = &cur {
                    self.skipped.push(i.id.clone());
                }
                advance(self);
            }
            "keep" => {
                if let Some(i) = &cur {
                    if !self.st.kept_issues.contains(&i.id) {
                        self.st.kept_issues.push(i.id.clone());
                        self.st.save();
                    }
                    log::info!("User kept {} as it is", i.id);
                    self.recompute();
                }
                advance(self);
            }
            "manual" => {
                if let Some(i) = &cur {
                    self.fixed.push(i.id.clone());
                    log::info!("User marked {} as changed", i.id);
                    let picked =
                        self.picks.get(&i.id).cloned().or_else(|| {
                            i.options.iter().find(|o| o.suggested).map(|o| o.id.clone())
                        });
                    // Game changes: watch the settings file to confirm they saved.
                    if analysis::place_of(&i.id) == analysis::Place::Game {
                        let changes: Vec<analysis::Change> = i
                            .options
                            .iter()
                            .find(|o| Some(&o.id) == picked.as_ref())
                            .map(|o| o.changes.clone())
                            .unwrap_or_default();
                        let in_game: Vec<analysis::Change> = changes
                            .into_iter()
                            .filter(|c| {
                                !c.menu.starts_with("Steam ›")
                                    && !c.menu.starts_with("Heroic")
                                    && !c.menu.starts_with("Lutris")
                                    && !c.menu.starts_with("Bottles")
                                    && !c.menu.contains("NVIDIA app")
                                    && !c.menu.contains("AMD Software")
                                    && !c.menu.contains("Intel Graphics")
                            })
                            .collect();
                        if let Some(g) = self.target_game().map(|g| g.name.clone())
                            && !in_game.is_empty()
                        {
                            let since = self.game_file_saved(&g).unwrap_or(0);
                            self.confirm = Some(ConfirmWatch {
                                game: g,
                                changes: in_game,
                                since,
                                started: self.clock,
                                result: None,
                            });
                            self.poll_next = 0.0;
                        }
                    }
                    let title = i
                        .options
                        .iter()
                        .find(|o| Some(&o.id) == picked.as_ref())
                        .map(|o| analysis::change_title(&i.id, o))
                        .unwrap_or_else(|| "a setting".into());
                    self.note_change(
                        &i.id,
                        format!("You marked this as changed: {}.", lower_first(&title)),
                        format!(
                            "You changed: {} ({})",
                            lower_first(&title),
                            analysis::impact_of(&i.id).to_lowercase()
                        ),
                    );
                }
                advance(self);
            }
            x if x.starts_with("fps:") => {
                let v: u32 = x[4..].parse().unwrap_or(0);
                if let Some(g) = self
                    .test
                    .as_ref()
                    .and_then(|t| t.game_running.clone().or_else(|| t.game_guess.clone()))
                {
                    if v > 0 {
                        self.st.game_fps_said.insert(g, v);
                    } else {
                        self.st.game_fps_said.remove(&g);
                    }
                    self.st.save();
                }
                self.fps_ask_open = false;
                self.recompute();
            }
            j if j.starts_with("jump:") => {
                if let Ok(n) = j[5..].parse::<usize>()
                    && let Some(i) = self.fix_queue.get(n)
                {
                    // Picked from the list: no "optional ones next" pause first.
                    self.optional_ok |= analysis::is_optional(i);
                    self.skipped.retain(|k| k != &self.fix_queue[n].id);
                    self.fix_idx = n;
                    self.detected = None;
                }
            }
            j if j.starts_with("pick:") => {
                if let Some(i) = &cur {
                    self.picks.insert(i.id.clone(), j[5..].to_string());
                }
            }
            j if j.starts_with("unkeep:") => {
                let id = j[7..].to_string();
                self.st.kept_issues.retain(|k| k != &id);
                self.st.save();
                self.recompute();
                self.fix_queue = fix_order(&self.analysis.issues, &self.st.kept_issues);
                self.fix_idx = self.fix_queue.iter().position(|i| i.id == id).unwrap_or(0);
            }
            h if h.starts_with("hide:") => {
                if let Some(i) = &cur {
                    let oid = &h[5..];
                    let label = i
                        .options
                        .iter()
                        .find(|o| o.id == oid)
                        .map(|o| o.name.clone())
                        .unwrap_or_default();
                    self.st.hidden_options.push(HiddenOption {
                        key: format!("{}:{}", i.id, oid),
                        label,
                    });
                    self.st.save();
                    self.recompute();
                    if let Some(q) = self.fix_queue.get_mut(self.fix_idx) {
                        let st = &self.st;
                        let had = q.options.iter().any(|o| o.suggested);
                        q.options.retain(|o| !st.is_hidden(&q.id, &o.id));
                        if had
                            && !q.options.iter().any(|o| o.suggested)
                            && let Some(o) = q.options.first_mut()
                        {
                            o.suggested = true;
                        }
                    }
                }
            }
            "manual_or_next" => {
                if self.detected.is_some() {
                    self.do_act(ctx, NextAct::NextIssue);
                } else {
                    self.fix_act(ctx, "manual");
                }
            }
            _ => {}
        }
    }
}

/// Important issues first, grouped by where you fix them (OBS, game, PC),
/// then the optional ones in the same grouping.
pub(super) fn fix_order(issues: &[Issue], kept: &[String]) -> Vec<Issue> {
    let mut v: Vec<Issue> = issues
        .iter()
        .filter(|i| !kept.contains(&i.id))
        .cloned()
        .collect();
    v.sort_by_key(|i| {
        (
            analysis::is_optional(i),
            analysis::place_of(&i.id),
            i.priority,
        )
    });
    v
}

pub(super) fn cur_measured(id: &str) -> bool {
    matches!(
        id,
        "gpu_maxed" | "gpu_maybe" | "encoder_lag" | "cpu_high" | "heat" | "audio_balance"
    )
}

pub(super) fn change_json(c: &analysis::Change) -> Value {
    json!({
        "setting": c.setting, "menu": c.menu, "now": c.now, "to": c.to,
        "explain": super::connect::explain(&c.setting).map(|(t, m)| format!("{t}: {m}")),
        "where": if c.menu.starts_with("OBS") { Some(json!({"menu": c.menu, "setting": c.setting})) } else { None },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issue(id: &str) -> Issue {
        Issue {
            id: id.into(),
            priority: analysis::Priority::High,
            area: String::new(),
            title: String::new(),
            why: String::new(),
            who: String::new(),
            learn: String::new(),
            measured: false,
            options: Vec::new(),
        }
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_counter_follows_the_list() {
        let q = [issue("a"), issue("b"), issue("c")];
        let r = |idx, fixed: &[&str], skipped: &[&str]| {
            let r = place_in_round(&q, idx, &ids(fixed), &ids(skipped), &[]);
            (r.pos, r.total, r.left)
        };
        assert_eq!(r(0, &[], &[]), (1, 3, 3));
        assert_eq!(r(1, &["a"], &[]), (2, 3, 2));
        assert_eq!(r(2, &["a"], &["b"]), (3, 3, 1));
        // Past the end: never "4 of 3".
        assert_eq!(r(3, &["a", "c"], &["b"]), (3, 3, 0));
        // Opened straight at the third fix.
        assert_eq!(r(2, &[], &[]), (3, 3, 3));
        assert_eq!(place_in_round(&[], 0, &[], &[], &[]).pos, 0);
    }

    #[test]
    fn jumping_ahead_leaves_nothing_behind() {
        let mut q = [issue("a"), issue("b"), issue("c"), issue("d")];
        q[3].priority = analysis::Priority::Low;
        let next = |idx, fixed: &[&str], skipped: &[&str], kept: &[&str]| {
            next_in_round(&q, idx, &ids(fixed), &ids(skipped), &ids(kept))
        };
        assert_eq!(next(0, &["a"], &[], &[]), 1);
        // Jumped to c and fixed it: back to a, then b, and only then the optional one.
        assert_eq!(next(2, &["c"], &[], &[]), 0);
        assert_eq!(next(0, &["c", "a"], &[], &[]), 1);
        assert_eq!(next(1, &["c", "a"], &["b"], &[]), 3);
        assert_eq!(next(1, &["a", "b"], &[], &["c"]), 3);
        assert_eq!(next(3, &["a", "b", "c", "d"], &[], &[]), 4);
    }

    #[test]
    fn a_round_ends_on_the_deck_unless_something_important_was_skipped() {
        let q = [issue("a"), issue("b")];
        assert!(!round_finished(&q, 1, &ids(&["a"]), &[]));
        assert!(round_finished(&q, 2, &ids(&["a", "b"]), &[]));
        assert!(!round_finished(&q, 2, &ids(&["a"]), &ids(&["b"])));
        // Skipped first, changed later.
        assert!(round_finished(&q, 2, &ids(&["a", "b"]), &ids(&["b"])));
        assert!(!round_finished(&[], 0, &[], &[]));
    }
}
