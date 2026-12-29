// SPDX-License-Identifier: GPL-3.0-or-later
//! Details: every setting Preflight read, your games, saved setups, what you
//! chose not to be told about and the last test's numbers.

use super::*;
use serde_json::{Value, json};

pub(super) fn tag_name(t: analysis::Tag) -> &'static str {
    match t {
        analysis::Tag::Keep => "keep",
        analysis::Tag::Change => "change",
        analysis::Tag::Optional => "optional",
        analysis::Tag::Kept => "kept",
        analysis::Tag::Unknown => "unknown",
    }
}

/// Details' headline. Its numbers always add up to the "All" tab.
/// other: not suggested, or not readable.
pub(super) fn details_headline(
    change: usize,
    optional: usize,
    other: usize,
    good: usize,
) -> String {
    let mut v = vec![if change == 0 {
        "Nothing to change".to_string()
    } else {
        format!("{change} to change")
    }];
    if optional > 0 {
        v.push(format!("{optional} optional"));
    }
    if other > 0 {
        v.push(format!("{other} not suggested or not checked"));
    }
    v.push(format!("{good} good"));
    v.join(" · ")
}

impl App {
    pub(super) fn snap_details(&self) -> Value {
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
                        analysis::Tag::Kept => ("Not suggested".to_string(), "muted"),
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
        let rows_all: Vec<analysis::Tag> = (a.setup.obs.iter())
            .chain(&a.setup.game)
            .chain(&a.setup.pc)
            .map(|r| r.tag)
            .collect();
        let tagged = |t: analysis::Tag| rows_all.iter().filter(|x| **x == t).count();
        let changes = tagged(analysis::Tag::Change);
        let optional = tagged(analysis::Tag::Optional);
        let good = tagged(analysis::Tag::Keep);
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
            "sub": format!("{} tested", crate::util::count(f.tested.len(), "game")),
            "setup": f.setup, "warning": f.warning,
            "games": f.tested.iter().map(|l| json!({"game": l.game, // "Change the game, not OBS" is about sharing one setup between
                // games; with one game, Fixes has the answer.
                "verdict": if l.needs_room && self.fleet.tested.len() == 1 { "Needs more room: see Fixes".to_string() } else { l.verdict.clone() }, "needs_room": l.needs_room,
                "line": format!("GPU maxed {:.0}% · skipped {:.2}%", l.maxed_pct, l.skipped_pct)})).collect::<Vec<_>>(),
            "untested": f.untested,
        }));
        let encoders: Vec<Value> = self.encoders.iter().map(|e| json!({"kind": e.kind, "gpu": e.gpu,
            "chips": e.chips, "codecs": e.codecs.join(", "), "use": e.use_text(), "busy": e.in_use()})).collect();
        json!({
            "scanning": self.scan.is_some(),
            "last_scan": self.last_scan.map(|t| format!("Read {}", history::fmt_time(t))),
            "summary": details_headline(changes, optional, rows_all.len() - changes - optional - good, good),
            "check": !self.fixed.is_empty() && self.test.is_some(),
            "obs": rows(&a.setup.obs),
            "game_name": a.setup.game_name,
            "game": rows(&a.setup.game),
            "game_note": game_note.join(" · "),
            "report_helps": a.setup.report_helps,
            "pc": rows(&a.setup.pc),
            "fleet": fleet,
            "kept": self.kept_list(),
            "peer": self.peer_fixes_card(),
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

    /// "Not suggested again": fixes, kept go-live checks, options not to suggest.
    pub(super) fn kept_list(&self) -> Vec<Value> {
        self.st.kept_issues.iter().map(|id| {
            let title = self.analysis.issues.iter().find(|i| &i.id == id).map(|i| i.title.trim_end_matches('.').to_string()).unwrap_or_else(|| id.clone());
            json!({"title": title, "act": format!("unkeep:{id}"), "button": "Fix it after all"})
        }).chain(self.st.go_kept.iter().map(|k| json!({
            "title": match k.as_str() { "mic" => "Before you go live: microphone check", "audio" => "Before you go live: game audio check", "capture" => "Before you go live: whole-screen capture",
                "cam" => "Before you go live: hidden webcam", "rec" => "Before you go live: other recorders running", _ => "Before you go live: OBS check" },
            "act": format!("unkeep_go:{k}"), "button": "Check it again"}))).chain(self.st.hidden_options.iter().enumerate().map(|(i, h)| json!({
            "title": format!("One way to fix it: {}", h.label), "act": format!("unhide:{i}"), "button": "Suggest again"}))).collect()
    }

    /// Your games, and what Preflight read for each.
    pub(super) fn games_list(&self) -> Vec<Value> {
        self.games.iter().filter(|g| g.relevant() || g.installed).map(|g| {
            let (tone, label, detail) = if g.settings_read > 0 {
                ("good", "Read", format!("{} read", crate::util::count(g.current.len(), "setting")))
            } else if g.installed {
                ("warn", "Waiting", "Not launched on this PC yet. Launch it once and change any setting, and Preflight will read it.".to_string())
            } else {
                ("muted", "Not found", "Not installed on this PC.".to_string())
            };
            json!({"name": g.name, "tone": tone, "label": label, "detail": detail,
                "looked": g.files.iter().map(|f| format!("{} {}", if f.found { "Found:" } else { "Not found:" }, f.shown_path)).collect::<Vec<_>>()})
        }).collect()
    }

    /// The one-time "Do you stream from a second PC?" question, when OBS looks
    /// like it's fed from another PC.
    pub(super) fn two_pc_ask(&self) -> Value {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_details_headline_adds_up() {
        assert_eq!(
            details_headline(0, 3, 0, 10),
            "Nothing to change · 3 optional · 10 good"
        );
        assert_eq!(
            details_headline(2, 0, 1, 9),
            "2 to change · 1 not suggested or not checked · 9 good"
        );
    }
}
