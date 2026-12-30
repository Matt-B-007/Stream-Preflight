// SPDX-License-Identifier: GPL-3.0-or-later
//! Live: the page shown while you stream.

use super::deck::GoState;
use super::*;
use serde_json::{Value, json};

impl App {
    /// While live, a notification when the stream gets worse (a few lost
    /// frames, then rough), at most every 5 minutes, so you hear about it in
    /// the game. Never while a test stream is being measured.
    pub(super) fn live_alert(&mut self, ctx: &Ctx) {
        let Some(l) = &self.live else {
            self.live_alert_level = 0;
            return;
        };
        let level = crate::streamwatch::live_level(l);
        let now = ctx.time();
        let quiet = now - self.live_alert_at < 300.0;
        let testing = self
            .test_handle
            .as_ref()
            .is_some_and(|h| h.phase() == Phase::Measuring && !self.auto_test);
        if self.st.live_alerts && level > self.live_alert_level && !quiet && !testing {
            let (title, body) = if l.dropped_pct >= l.enc_skipped_pct.unwrap_or(0.0) {
                (
                    "Your upload is struggling, not your PC",
                    format!(
                        "{:.1}% so far. Viewers may see buffering. Pausing downloads helps.",
                        l.dropped_pct
                    ),
                )
            } else {
                (
                    "Your PC is struggling, not your upload",
                    format!(
                        "{:.1}% of frames skipped so far. Capping your game's frame rate helps.",
                        l.enc_skipped_pct.unwrap_or(0.0)
                    ),
                )
            };
            self.notify_away(ctx, title, &body);
            self.live_alert_at = now;
            log::info!("Live alert: {title}");
        }
        self.live_alert_level = self.live_alert_level.max(level);
    }

    /// Not streaming: are you ready, and how did the last one go?
    fn snap_not_live(&self) -> Value {
        let state = self.go_state();
        let (_, opt) = self.open_counts();
        let line =
            |ok: bool, text: String, sub: String| json!({"ok": ok, "text": text, "sub": sub});
        let optional = if opt > 0 {
            format!("{opt} optional left")
        } else {
            String::new()
        };
        let mut lines = Vec::new();
        match state {
            GoState::NoObs => {}
            GoState::Fix(n) => lines.push(line(
                false,
                format!("{} to fix", crate::util::count(n, "important thing")),
                optional,
            )),
            _ => lines.push(line(true, "Nothing important to fix".into(), optional)),
        }
        match &self.test {
            Some(t) => {
                let game = t.game_running.clone().or_else(|| t.game_guess.clone());
                let ran = self.analysis.verdict.split(". ").next().unwrap_or("");
                lines.push(line(
                    self.analysis.smoothness.is_some_and(|s| s >= 75),
                    format!(
                        "Tested {}{}",
                        history::fmt_time(t.started_at),
                        game.map(|g| format!(" with {g}")).unwrap_or_default()
                    ),
                    ran.trim_end_matches('.').to_string(),
                ));
            }
            None if self.returning => {}
            None => lines.push(line(
                false,
                "Not tested yet".into(),
                "Play for a minute or two and Preflight measures it".into(),
            )),
        }
        if let Some(b) = self
            .obs
            .as_ref()
            .filter(|o| o.connected)
            .and_then(|o| o.bitrate_kbps)
        {
            // Tested, or a stream at this bitrate went well: as on the Deck.
            let tested_upload = self.facts().upload_known;
            lines.push(bitrate_line(
                b,
                self.bitrate_goal(),
                self.bitrate_issue()
                    .is_some_and(|i| self.st.kept_issues.contains(&i.id)),
                tested_upload,
                self.st.platform.name(),
            ));
        }
        let (tone, head, button) = match state {
            GoState::NoObs => (
                "warn",
                "Connect OBS to see if you're ready".to_string(),
                json!(["Connect OBS", "connect_obs", ""]),
            ),
            GoState::Fix(n) => (
                "warn",
                format!("{} to fix first", crate::util::count(n, "thing")),
                json!([super::deck::see_fixes(n), "fixes", ""]),
            ),
            GoState::Untested => (
                "warn",
                "Test before you go live".to_string(),
                json!([format!("Run a {} test", self.test_length()), "arm_test", ""]),
            ),
            GoState::LastLook(n) => {
                lines.push(line(
                    false,
                    format!("{} left", crate::util::count(n, "last check")),
                    match self.checks_left().as_slice() {
                        [one] => one.clone(),
                        [first, ..] => format!("{first}, and more on the Deck"),
                        [] => String::new(),
                    },
                ));
                (
                    "warn",
                    "A last look before you go live".to_string(),
                    json!(["See what's left", "nav", "deck"]),
                )
            }
            GoState::Ready => (
                "good",
                "You're ready. Start streaming in OBS.".to_string(),
                Value::Null,
            ),
        };
        json!({
            "live": false,
            "tone": tone, "head": head, "button": button, "lines": lines,
            "last_stream": self.snap_last_stream(),
            "auto": self.st.inflight_auto,
            // The strip stays open when a stream ends, and says how it went.
            "strip": {
                "word": "Not live", "tone": "muted",
                "line": match self.stream_sums.first() {
                    Some(p) => format!("Your last stream: {}.", lower_first(&p.grade)),
                    None => "The numbers show here when you stream.".to_string(),
                },
            },
        })
    }

    pub(super) fn snap_live(&self) -> Value {
        let Some(l) = self.live.clone() else {
            return self.snap_not_live();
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
                        "{} has dropped {} ({dropped:.1}%).",
                        p.unwrap_or_else(|| "Your stream".into()),
                        crate::util::count(s, "frame")
                    )
                })
                .unwrap_or_else(|| format!("Your stream is dropping frames ({dropped:.1}%)."));
            json!({"bold": who, "rest": "That's your upload, not your PC. If it keeps happening, lower the bitrate next time or use a cable instead of Wi-Fi."})
        } else if skipped_now.unwrap_or(0.0) >= 0.5 {
            json!({"bold": format!("OBS is skipping frames ({:.1}%).", skipped_now.unwrap_or(0.0)),
                   "rest": "That's your PC: the encoder is falling behind because the game uses the whole GPU. Capping the game's frame rate helps."})
        } else if low_bitrate {
            json!({"bold": "Your bitrate is low right now.",
                   "rest": "That's your upload, not your PC. Leave OBS running. If it keeps happening, use a lower bitrate next time."})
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
        let (word, line, stone) = if self.flag_question {
            (
                "Real stream?",
                "The test flag may still be on. Open the full window.",
                "warn",
            )
        } else {
            strip_words(dropped, skipped_now, low_bitrate, !kbps.is_empty())
        };
        let strip = json!({
            "word": word, "line": line, "tone": stone, "low": low_bitrate,
            "to": platforms_text(&self.st, " + "),
            "numbers": [
                [format!("{dropped:.1}%"), "dropped by your internet", dropped >= 0.5],
                [skipped_now.map(|v| format!("{v:.1}%")).unwrap_or_else(|| "–".into()), "skipped by your PC", skipped_now.unwrap_or(0.0) >= 0.5],
            ],
        });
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
            "strip": strip,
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

/// Colour for a lost-frames percentage, on the same steps as the verdict:
/// green under 0.5%, amber under 2%, red from 2%.
pub(super) fn loss_colour(pct: f32) -> Tone {
    if pct >= 2.0 {
        Tone::Bad
    } else if pct >= 0.5 {
        Tone::Warn
    } else {
        Tone::Good
    }
}

/// The strip's word, whose problem it is and what to do, and its colour.
/// Dropped and skipped frames count from the start of the stream.
fn strip_words(
    dropped: f32,
    skipped: Option<f32>,
    low_now: bool,
    any_reading: bool,
) -> (&'static str, &'static str, &'static str) {
    let skipped = skipped.unwrap_or(0.0);
    if !any_reading {
        return ("Live", "The first numbers come in a few seconds.", "muted");
    }
    if skipped >= 0.5 && skipped >= dropped {
        let tone = if skipped >= 2.0 { "bad" } else { "warn" };
        return (
            "PC behind",
            "It's your PC, not your internet. Capping your game's frame rate helps.",
            tone,
        );
    }
    if low_now {
        return (
            "Upload dip",
            "It's your internet, not your PC. Leave OBS running.",
            if dropped >= 2.0 { "bad" } else { "warn" },
        );
    }
    if dropped >= 2.0 {
        return (
            "Losing frames",
            "It's your internet, not your PC. Pausing downloads helps.",
            "bad",
        );
    }
    if dropped >= 0.5 {
        return (
            "Some loss",
            "Your internet lost a few frames. Your bitrate is fine right now.",
            "warn",
        );
    }
    ("Smooth", "Nothing to do. Have fun.", "good")
}

/// Does the bitrate in OBS fit? Only says "your upload" when it was tested.
fn bitrate_line(
    now: u32,
    goal: Option<u32>,
    kept: bool,
    tested_upload: bool,
    platform: &str,
) -> Value {
    let (ok, text, sub) = match goal {
        // "Don't suggest again": your choice, so nothing to look at.
        Some(g) if g < now && kept => (
            true,
            format!("{now} kbps, as you chose"),
            format!("Preflight would use up to {g} kbps"),
        ),
        Some(g) if g < now => (
            false,
            format!("{now} kbps is too high"),
            format!("Up to {g} kbps fits"),
        ),
        _ if tested_upload => (
            true,
            format!("{now} kbps fits your upload"),
            format!("and {platform}'s limit"),
        ),
        _ => (
            true,
            format!("{now} kbps is within {platform}'s limit"),
            "Your upload hasn't been tested".to_string(),
        ),
    };
    json!({"ok": ok, "text": text, "sub": sub})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bitrate_line_claims_only_what_was_checked() {
        let t = |now, goal, up| bitrate_line(now, goal, false, up, "Twitch")["text"].clone();
        assert_eq!(t(9000, Some(4500), true), "9000 kbps is too high");
        assert_eq!(t(4500, None, true), "4500 kbps fits your upload");
        assert_eq!(t(6000, None, false), "6000 kbps is within Twitch's limit");
        let kept = bitrate_line(9000, Some(4500), true, false, "Twitch");
        assert_eq!(kept["text"], "9000 kbps, as you chose");
        assert_eq!(kept["ok"], true);
    }

    #[test]
    fn the_strip_says_whose_problem_it_is() {
        assert_eq!(strip_words(0.0, Some(0.0), false, true).0, "Smooth");
        assert_eq!(strip_words(0.2, Some(0.0), true, true).0, "Upload dip");
        assert_eq!(strip_words(0.8, None, false, true).0, "Some loss");
        assert_eq!(strip_words(3.0, Some(0.1), false, true).0, "Losing frames");
        assert_eq!(strip_words(0.6, Some(2.5), true, true).0, "PC behind");
        // Nothing read yet isn't "Smooth".
        assert_eq!(strip_words(0.0, None, false, false).0, "Live");
    }
}
