// SPDX-License-Identifier: GPL-3.0-or-later
//! Report a problem: the box, and what goes into a report.

use super::*;

/// A new issue on GitHub with the summary and the report header filled in.
pub(super) fn issue_url(summary: &str) -> String {
    let header = report::header();
    let field = |name: &str| {
        header
            .lines()
            .find_map(|l| l.strip_prefix(&format!("{name}: ")))
            .unwrap_or("")
            .to_string()
    };
    let system = format!(
        "{}, {} {}",
        field("Distro"),
        field("Desktop"),
        field("Session")
    );
    let title = if summary.trim().is_empty() {
        "Bug report".to_string()
    } else {
        summary.trim().to_string()
    };
    format!(
        "https://github.com/Matt-B-007/Stream-Preflight/issues/new?template=bug_report.yml&title={}&version={}&system={}",
        url_encode(&crate::util::scrub(&title)),
        url_encode(crate::util::VERSION),
        url_encode(&system)
    )
}

/// Percent-encoding for a URL query value.
pub(super) fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

impl App {
    pub(super) fn open_report(&mut self, context: impl Into<String>) {
        self.report = Some(ReportBox {
            context: context.into(),
            summary: String::new(),
            note: String::new(),
            id: crate::util::short_id(),
            text: String::new(),
            dirty: true,
            saved: None,
            error: None,
            copied: false,
            github_confirm: false,
        });
    }

    pub(super) fn save_report(&mut self) {
        let Some(mut rb) = self.report.take() else {
            return;
        };
        let sections = self.report_sections(&rb);
        match report::save(&sections, &rb.id) {
            Ok(p) => {
                rb.saved = Some(p);
                rb.error = None;
            }
            Err(e) => rb.error = Some(e),
        }
        self.report = Some(rb);
    }

    /// Builds the report's sections from what Preflight knows right now.
    pub(super) fn report_sections(&mut self, rb: &ReportBox) -> Vec<report::Section> {
        self.selftests = report::self_test(&report::SelfTestInput {
            hw: self.hw.as_ref(),
            games: &self.games,
            obs: self.obs.as_ref(),
            obs_error: self.obs_error.as_deref(),
            net: self.net.as_ref(),
        });
        self.measure_own_usage();
        let extra = self.report_extras();
        let description = match (rb.summary.trim(), rb.note.trim()) {
            ("", "") => String::new(),
            (s, "") => s.to_string(),
            ("", n) => n.to_string(),
            (s, n) => format!("{s}\n{n}"),
        };
        report::build_sections(&report::ReportInput {
            context: &rb.context,
            description: &description,
            hw: self.hw.as_ref(),
            games: &self.games,
            obs: self.obs.as_ref(),
            obs_error: self.obs_error.as_deref(),
            net: self.net.as_ref(),
            test: self.test.as_ref(),
            analysis: &self.analysis,
            selftests: &self.selftests,
            settings: &self.st,
            encoders: &self.encoders,
            extra: &extra,
        })
    }

    /// Extra bug-report sections: what the rest of the report can't see.
    /// Numbers, Preflight's own labels and setting ids only.
    pub(super) fn report_extras(&mut self) -> Vec<(&'static str, &'static str, String)> {
        use std::fmt::Write;
        // The Deck as it would show now: its answer, and what's left to look at.
        let (hero, golive) = {
            // Building the Deck can tick "checked"; a report mustn't.
            let done = std::mem::replace(&mut self.preflight_done, true);
            let d = self.snap_deck();
            self.preflight_done = done;
            (d["hero"].clone(), d["golive"].clone())
        };
        let mut v = vec![("checkup", "Preflight checking itself", self.checkup_text())];
        // Streams
        let mut t = String::new();
        match &self.live {
            Some(l) => {
                let _ = writeln!(
                    t,
                    "Live now: {} · {:.2}% dropped · {}",
                    crate::streamwatch::fmt_t(l.elapsed),
                    l.dropped_pct,
                    l.kbps
                        .map(|k| format!("{k:.0} kbps"))
                        .unwrap_or_else(|| "kbps unknown".into())
                );
            }
            None => {
                let _ = writeln!(t, "Not live.");
            }
        }
        let _ = writeln!(
            t,
            "Real-stream question showing: {} · user said real: {}",
            self.flag_question, self.flag_real
        );
        if let Some(l) = self.streams.first() {
            let p = crate::streamwatch::summarize(l);
            let _ = writeln!(
                t,
                "\nLast stream: started {} · {} · {} (level {}) · labelled {}",
                history::fmt_time(l.started_at),
                crate::streamwatch::fmt_duration(p.duration),
                p.grade,
                p.grade_level,
                if l.bandwidth_test {
                    "test stream"
                } else {
                    "real stream"
                }
            );
            let _ = writeln!(
                t,
                "Target {} kbps · avg {:.0} kbps · lowest 30 s {} · reconnects {}",
                l.target_kbps
                    .map(|k| k.to_string())
                    .unwrap_or_else(|| "?".into()),
                p.avg_kbps,
                p.low_kbps
                    .map(|(k, at)| format!("{k:.0} kbps at {at:.0} s"))
                    .unwrap_or_else(|| "-".into()),
                p.reconnects
            );
            let _ = writeln!(
                t,
                "Frames lost to: network {:.3}% · encoder {:.3}% · rendering {:.3}%",
                p.net_frac * 100.0,
                p.enc_frac * 100.0,
                p.render_frac * 100.0
            );
            let _ = writeln!(
                t,
                "CPU {:.0}% · GPU {} · GPU temp max {} · encoder {} · Preflight's own CPU {} / {}",
                p.cpu_avg,
                p.gpu_avg
                    .map(|g| format!("{g:.0}%"))
                    .unwrap_or_else(|| "-".into()),
                p.gpu_temp_max
                    .map(|g| format!("{g:.0}°C"))
                    .unwrap_or_else(|| "-".into()),
                p.enc_avg
                    .map(|g| format!("{g:.0}%"))
                    .unwrap_or_else(|| "-".into()),
                p.own_cpu_avg
                    .map(|g| format!("{} ({g:.3}% of all)", crate::util::one_core(g)))
                    .unwrap_or_else(|| "-".into()),
                match (p.own_mb_start, p.own_mb_end, p.own_mb_max) {
                    (Some(a), Some(b), Some(m)) =>
                        format!("RAM {a:.0} MB at start, {b:.0} MB at end, {m:.0} MB peak"),
                    _ => "-".into(),
                }
            );
            let _ = writeln!(
                t,
                "Recording during the stream: {}",
                p.recording.clone().unwrap_or_else(|| "none".into())
            );
            let _ = writeln!(t, "Encoder: {} · samples: {}", l.encoder, l.samples.len());
            for o in &l.outputs {
                let (s0, t0) = o.1;
                let (s1, t1) = o.2;
                let _ = writeln!(
                    t,
                    "Output {}: skipped {} of {} frames during the stream",
                    o.0,
                    s1.saturating_sub(s0),
                    t1.saturating_sub(t0)
                );
            }
            for o in &p.outputs {
                let _ = writeln!(t, "  {o}");
            }
            for a in &p.advice {
                let _ = writeln!(t, "Advice shown: {}", a.title);
            }
        }
        if self.streams.len() > 1 {
            let _ = writeln!(t, "\nEarlier streams:");
            for l in self.streams.iter().skip(1).take(10) {
                let p = crate::streamwatch::summarize(l);
                let _ = writeln!(
                    t,
                    "- {} · {} · {}{}",
                    history::fmt_time(l.started_at),
                    crate::streamwatch::fmt_duration(p.duration),
                    p.grade,
                    if l.bandwidth_test { " · test" } else { "" }
                );
            }
        }
        v.push(("postflight", "Stream summary (numbers only)", t));

        // Test history and what changed between tests
        let mut t = String::new();
        if let Some(c) = &self.compare {
            let _ = writeln!(
                t,
                "Last before/after: Smoothness {} → {}",
                c.before_score, c.after_score
            );
            if let (Some(a), Some(b)) = (&c.before.obs_settings, &c.after.obs_settings) {
                let ch = a.changes_to(b);
                let _ = writeln!(
                    t,
                    "Changed between the tests: {}",
                    if ch.is_empty() {
                        "nothing in OBS".into()
                    } else {
                        ch.join("; ")
                    }
                );
            }
        } else {
            let _ = writeln!(t, "No before/after comparison yet.");
        }
        if let Some((p, sc)) = &self.prev_test {
            let _ = writeln!(
                t,
                "Previous test: {} · {:.0} s · Smoothness {sc}",
                history::fmt_time(p.started_at),
                p.seconds
            );
        }
        for (g, m) in &self.st.game_memory {
            let _ = writeln!(
                t,
                "Saved results: {g} · {} · Smoothness {} · Setup {} · {} open",
                crate::util::fmt_local(m.time),
                m.smoothness,
                m.setup,
                m.open.len()
            );
        }
        for c in self.st.change_log.iter().rev().take(15) {
            let _ = writeln!(t, "Change note {}: {}", history::fmt_time(c.time), c.text);
        }
        v.push(("tests", "Test history and changes", t));

        // One setup for all games
        let f = &self.fleet;
        let mut t = format!(
            "Setup: {} · motion {} · busy {} · heaviest {} · warning {}\n",
            if f.setup.is_empty() { "-" } else { &f.setup },
            f.motion,
            f.busy,
            f.heaviest.clone().unwrap_or_else(|| "-".into()),
            f.warning.clone().unwrap_or_else(|| "none".into())
        );
        for l in &f.tested {
            let _ = writeln!(
                t,
                "- {} · GPU {} · maxed {:.0}% · skipped {:.2}% · motion {} · {}",
                l.game,
                l.gpu_avg
                    .map(|g| format!("{g:.0}%"))
                    .unwrap_or_else(|| "-".into()),
                l.maxed_pct,
                l.skipped_pct,
                l.motion,
                l.verdict
            );
        }
        if !f.untested.is_empty() {
            let _ = writeln!(t, "Not tested: {}", f.untested.join(", "));
        }
        v.push(("fleet", "One setup for all games", t));

        // What was on screen
        let mut t = String::new();
        let _ = writeln!(
            t,
            "Page {} ({:?}, step {}) · banner {} · game shown {:?} · style {}",
            self.page_name(),
            self.screen,
            self.step,
            self.banner_pick(),
            self.current_game(),
            style_label(self.st.style)
        );
        let _ = writeln!(
            t,
            "Problem line: {}",
            if self.problem_shown.is_empty() {
                "none"
            } else {
                &self.problem_shown
            }
        );
        let _ = writeln!(
            t,
            "Deck: score {} · {} · \"{}\" · button \"{}\"",
            hero["score"],
            hero["word"].as_str().unwrap_or("-"),
            hero["head"].as_str().unwrap_or("-"),
            hero["primary"][0].as_str().unwrap_or("-")
        );
        if !golive.is_null() {
            let open: Vec<String> = golive["problems"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|p| {
                    format!(
                        "{} ({})",
                        p["key"].as_str().unwrap_or("?"),
                        p["label"].as_str().unwrap_or("?")
                    )
                })
                .collect();
            let ticks: Vec<String> = golive["manual"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|m| format!("{}={}", m["key"].as_str().unwrap_or("?"), m["done"]))
                .collect();
            let _ = writeln!(
                t,
                "Before you go live: ready {} · open: {} · ticks: {}",
                golive["ready"],
                if open.is_empty() {
                    "none".to_string()
                } else {
                    open.join(", ")
                },
                ticks.join(", ")
            );
        }
        let phase = self
            .test_handle
            .as_ref()
            .map(|h| format!("{:?}", h.phase()))
            .unwrap_or_else(|| "no test running".into());
        let (rec, stream, el) = self
            .test_handle
            .as_ref()
            .and_then(|h| {
                h.state
                    .lock()
                    .ok()
                    .map(|s| (s.rec_active, s.stream_active, s.elapsed))
            })
            .unwrap_or((false, false, 0.0));
        let _ = writeln!(
            t,
            "Test chosen: {} · phase {phase} · OBS recording {rec} · streaming {stream} · elapsed {el:.0} s · flag help open {}",
            self.st.last_test, self.show_bw_help
        );
        let _ = writeln!(
            t,
            "Checklist: test flag marked added {} · ready to go live {} · pre-flight done {}",
            self.st.bandwidth_test_pending, self.go_ready, self.preflight_done
        );
        let r = self.round();
        let _ = writeln!(
            t,
            "Fixes: showing {} of {} · {} left · seen in OBS or the game: {}",
            r.pos,
            r.total,
            r.left,
            self.detected.as_deref().unwrap_or("nothing yet")
        );
        for (n, i) in self.fix_queue.iter().enumerate() {
            let st = if self.fixed.contains(&i.id) {
                "changed"
            } else if self.st.kept_issues.contains(&i.id) {
                "kept"
            } else if self.skipped.contains(&i.id) {
                "skipped"
            } else {
                "open"
            };
            let _ = writeln!(
                t,
                "  {}. {} · {st}{}",
                n + 1,
                i.id,
                if analysis::is_optional(i) {
                    " · optional"
                } else {
                    ""
                }
            );
        }
        if let Some(c) = &self.confirm {
            let _ = writeln!(
                t,
                "Change-saved check: {} change(s) · {}",
                c.changes.len(),
                c.result
                    .as_ref()
                    .map(|r| format!(
                        "{} · {}",
                        if r.0 { "all saved" } else { "not all saved" },
                        r.1
                    ))
                    .unwrap_or_else(|| "waiting".into())
            );
        }
        if let Some(p) = &self.preview {
            let aligned = p.pairs.iter().filter(|x| x.aligned).count();
            let _ = writeln!(
                t,
                "Viewer preview: {} moments · {aligned} lined up · simulated: {} · ffmpeg missing {} · error {}",
                p.pairs.len(),
                p.simulated.clone().unwrap_or_else(|| "no".into()),
                p.ffmpeg_missing,
                p.error.clone().unwrap_or_else(|| "none".into())
            );
            for x in &p.pairs {
                let _ = writeln!(
                    t,
                    "  {:.0} s · match {} · aligned {}",
                    x.t_sec,
                    x.match_db
                        .map(|d| format!("{d:.1} dB"))
                        .unwrap_or_else(|| "-".into()),
                    x.aligned
                );
            }
        }
        v.push(("ui", "What was on screen", t));

        // Tray and desktop
        let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        let mut t = format!(
            "Desktop: {} {} · window can hide: {} · hidden now: {}\n",
            if desktop.is_empty() {
                std::env::consts::OS
            } else {
                &desktop
            },
            session,
            self.can_hide,
            self.hidden
        );
        match &self.tray {
            Some(tr) => {
                let tv = tr.last_view();
                let _ = writeln!(
                    t,
                    "Tray: {} · needs you {} · \"{}\"",
                    tv.state.word(),
                    tv.attention,
                    tv.status
                );
            }
            None => {
                let _ = writeln!(
                    t,
                    "Tray: not available{}",
                    if self.tray_tried {
                        ""
                    } else {
                        " (not started yet)"
                    }
                );
            }
        }
        let notes: Vec<String> = crate::logger::recent(400)
            .into_iter()
            .filter(|l| l.contains("Notification:") || l.contains("Tray:"))
            .rev()
            .take(10)
            .collect();
        for n in notes.iter().rev() {
            let _ = writeln!(t, "{n}");
        }
        v.push(("tray", "Tray and desktop session", t));
        // Two PCs (no addresses, names or keys)
        let mut t = format!(
            "Role: {} · OBS on another computer: {} · paired: {} · link running: {}\n",
            self.st.pc_role,
            self.obs_remote(),
            self.st.paired,
            self.pairing_kind
        );
        if !self.pair_status.is_empty() {
            let _ = writeln!(t, "Pairing status: {}", self.pair_status);
        }
        if let Some(l) = self.peer_line() {
            let _ = writeln!(t, "{l}");
        }
        for c in self
            .obs
            .as_ref()
            .map(|o| o.captures.clone())
            .unwrap_or_default()
        {
            let _ = writeln!(
                t,
                "Capture: {} · range {} · in scene {} · audio offset {:?} ms",
                c.describe(),
                if c.range.is_empty() {
                    "default"
                } else {
                    &c.range
                },
                c.in_scene,
                c.audio_offset_ms
            );
        }
        if let Some(o) = &self.obs {
            let _ = writeln!(
                t,
                "OBS colour range {} · colour space {}",
                o.color_range, o.color_space
            );
        }
        if let Some(s) = &self.side_test {
            let _ = writeln!(t, "Gaming PC during the last test: {s:?}");
        }
        v.push(("twopc", "Two PCs", t));
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_link_is_encoded() {
        assert_eq!(url_encode("a b&c/ü"), "a%20b%26c%2F%C3%BC");
        let u = issue_url("Test never ends");
        assert!(u.starts_with("https://github.com/Matt-B-007/Stream-Preflight/issues/new?template=bug_report.yml&title=Test%20never%20ends&version="));
        assert!(!u.contains(' '));
    }
}
