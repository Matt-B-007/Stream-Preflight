// SPDX-License-Identifier: GPL-3.0-or-later
//! Preflight checking itself, for bug reports: text and numbers on screen that
//! can't be right, counts that disagree, and moments when the window was slow.

use super::*;
use serde_json::Value;
use std::fmt::Write;

/// Words that must not follow a lone "1".
const PLURALS: [&str; 20] = [
    "fixes",
    "settings",
    "changes",
    "frames",
    "seconds",
    "minutes",
    "hours",
    "days",
    "games",
    "streams",
    "tests",
    "programs",
    "moments",
    "files",
    "problems",
    "places",
    "sources",
    "things",
    "findings",
    "improvements",
];

/// A logic pass longer than this makes the window feel stuck.
const SLOW_MS: u128 = 250;

/// Text and numbers in a snapshot that can't be right, as "where: what".
/// Only the wrong part is quoted, never the whole text.
pub(super) fn text_problems(v: &Value) -> Vec<String> {
    let mut out = Vec::new();
    walk(v, &mut String::new(), &mut out);
    out
}

fn walk(v: &Value, path: &mut String, out: &mut Vec<String>) {
    match v {
        Value::String(s) => {
            if let Some(what) = wrong_text(s) {
                out.push(format!("{path}: {what}"));
            }
        }
        Value::Number(n) => {
            let key = path.rsplit('.').next().unwrap_or("");
            let score = matches!(key, "score" | "smooth" | "setup_score");
            if score && n.as_f64().is_some_and(|x| !(0.0..=100.0).contains(&x)) {
                out.push(format!("{path}: score {n} is outside 0 to 100"));
            }
        }
        Value::Array(a) => {
            let len = path.len();
            for x in a {
                path.push_str("[]");
                walk(x, path, out);
                path.truncate(len);
            }
        }
        Value::Object(m) => {
            let len = path.len();
            for (k, x) in m {
                if !path.is_empty() {
                    path.push('.');
                }
                path.push_str(k);
                walk(x, path, out);
                path.truncate(len);
            }
        }
        _ => {}
    }
}

/// What's wrong with one piece of text, if anything.
fn wrong_text(s: &str) -> Option<String> {
    let mut before = "";
    for word in s.split([' ', '\n', '\u{a0}']) {
        let bare = word.trim_matches(|c: char| !c.is_alphanumeric());
        let number = bare.trim_end_matches(|c: char| c.is_alphabetic());
        if bare == "NaN" || (bare == "inf" && s.contains(' ')) {
            return Some("a number is missing (NaN or inf)".into());
        }
        if before == "1" && PLURALS.contains(&bare) {
            return Some(format!("\"1 {bare}\""));
        }
        if word.starts_with("{}") || word.starts_with("{:") {
            return Some("a value wasn't filled in".into());
        }
        before = if word == number { word } else { "" };
    }
    None
}

/// Measurements that can't be right.
pub(super) fn test_problems(t: &crate::livetest::TestResult) -> Vec<String> {
    let mut out = Vec::new();
    let mut pct = |name: &str, v: Option<f32>| {
        if let Some(v) = v
            && !(0.0..=100.5).contains(&v)
        {
            out.push(format!("Test: {name} is {v:.1}%"));
        }
    };
    pct("average GPU use", t.gpu_avg);
    pct("average processor use", Some(t.cpu_avg));
    pct("average encoder use", t.enc_avg);
    pct("highest encoder use", t.enc_max);
    if let (Some(a), Some(m)) = (t.enc_avg, t.enc_max)
        && a > m + 0.5
    {
        out.push(format!(
            "Test: encoder average {a:.1}% is above its highest {m:.1}%"
        ));
    }
    if !t.seconds.is_finite() || t.seconds <= 0.0 {
        out.push(format!("Test: length is {} s", t.seconds));
    }
    for o in t.outputs.iter().filter(|o| o.dropped > o.total) {
        out.push(format!(
            "Test: {} dropped {} of {} frames",
            o.label, o.dropped, o.total
        ));
    }
    out
}

/// Actions whose argument is one of Preflight's own words or numbers. For all
/// others only the name is kept: the argument can be a password, a path, an
/// address or something typed.
const ARG_IS_SAFE: [&str; 29] = [
    "nav",
    "settings_tab",
    "style",
    "default_style",
    "cmd",
    "platform",
    "mode",
    "quick",
    "remember",
    "notify",
    "sound",
    "fix",
    "fix_this",
    "unkeep",
    "unkeep_go",
    "stream_sel",
    "ack",
    "tick",
    "pc_role",
    "help_open",
    "help_toggle",
    "whats_new",
    "shortcuts",
    "tour",
    "inflight_auto",
    "measure_recordings",
    "strip",
    "report_github",
    "undo",
];

/// Not steps: the window telling Preflight about itself, or typing.
const NOT_A_STEP: [&str; 5] = [
    "focus",
    "cmd_query",
    "report_summary",
    "report_note",
    "host",
];

/// How an action shows in a report, or None when it isn't worth a line.
pub(super) fn step_text(name: &str, arg: &str) -> Option<String> {
    if NOT_A_STEP.contains(&name) {
        return None;
    }
    if name == "set" {
        let (key, val) = arg.split_once('=').unwrap_or((arg, ""));
        // "live_…" looks like a Twitch stream key and would be blanked out.
        let key = match key.strip_prefix("live_") {
            Some(k) => format!("{k}_when_live"),
            None => key.to_string(),
        };
        let plain = matches!(val, "true" | "false") || val.parse::<f64>().is_ok();
        return Some(if plain {
            format!("set {key} = {val}")
        } else {
            format!("set {key}")
        });
    }
    Some(if arg.is_empty() || !ARG_IS_SAFE.contains(&name) {
        name.to_string()
    } else {
        format!("{name} {arg}")
    })
}

/// Versions of the packages the window and OBS depend on, from pacman's own
/// list. Only these names are looked up.
pub fn package_versions() -> Vec<String> {
    const NAMES: [&str; 14] = [
        "stream-preflight",
        "stream-preflight-bin",
        "qt6-base",
        "qt6-declarative",
        "qt6-wayland",
        "kirigami",
        "qqc2-desktop-style",
        "plasma-workspace",
        "kwin",
        "obs-studio",
        "pipewire",
        "xdg-desktop-portal-kde",
        "nvidia-utils",
        "mesa",
    ];
    let dirs: Vec<String> = std::fs::read_dir("/var/lib/pacman/local")
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    NAMES
        .iter()
        .filter_map(|n| package_version(&dirs, n).map(|v| format!("{n} {v}")))
        .collect()
}

/// "qt6-base-6.12.1-1" for "qt6-base" → "6.12.1-1" (names can hold dashes too).
fn package_version(dirs: &[String], name: &str) -> Option<String> {
    dirs.iter().find_map(|d| {
        let mut parts = d.rsplitn(3, '-');
        let (rel, ver, n) = (parts.next()?, parts.next()?, parts.next()?);
        (n == name).then(|| format!("{ver}-{rel}"))
    })
}

impl App {
    /// The page's name as the window shows it.
    pub(super) fn page_name(&self) -> &'static str {
        match (self.screen, self.step) {
            (Screen::TestAndFixes, STEP_TEST) => "Test",
            (Screen::TestAndFixes, STEP_FIXES) => "Fixes",
            (Screen::Deck | Screen::TestAndFixes, _) => "Deck",
            (Screen::Live, _) => "Live",
            (Screen::History, _) => "History",
            (Screen::Details, _) => "Details",
            (Screen::GetStarted, _) => "Connect OBS",
            (Screen::Settings, _) => "Settings",
            (Screen::Help, _) => "Help",
        }
    }

    /// Notes a click, with the page it was on.
    pub(super) fn note_step(&self, name: &str, arg: &str) {
        if let Some(t) = step_text(name, arg) {
            crate::logger::step(&format!("[{}] {t}", self.page_name()));
        }
    }

    /// Looks at what the window is about to show (its text and numbers at
    /// most every 5 seconds).
    /// Returns how many new problems there were (the checks fail on any).
    pub fn check_snapshot(&mut self, snap: &Value, always: bool) -> usize {
        let page = self.page_name();
        let mut n = 0;
        if always || self.clock >= self.lint_next {
            self.lint_next = self.clock + 5.0;
            // Pop-ups are left out: the report itself is one of them.
            for part in ["shell", "page", "readings"] {
                for p in text_problems(&snap[part]) {
                    let line = format!("{page} › {part} › {p}");
                    if self.lint_seen.len() < 40 && self.lint_seen.insert(line.clone()) {
                        log::warn!("Looks wrong on screen: {line}");
                        n += 1;
                    }
                }
            }
        }
        // OBS coming and going, as the window sees it.
        let obs = self.obs_connected();
        if self.obs_shown != Some(obs) {
            if self.obs_shown.is_some() || obs {
                crate::logger::step(&format!(
                    "[{page}] {}",
                    if obs { "OBS connected" } else { "OBS gone" }
                ));
            }
            self.obs_shown = Some(obs);
        }
        // The problem line at the top, when it comes, changes or goes.
        let now = snap["shell"]["problem"]["text"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if now != self.problem_shown {
            crate::logger::step(&if now.is_empty() {
                format!("[{page}] problem line gone")
            } else {
                format!("[{page}] problem line: {now}")
            });
            self.problem_shown = now;
        }
        n
    }

    /// One pass of the window's logic took this long.
    pub fn note_pass(&mut self, took: std::time::Duration) {
        let ms = took.as_millis();
        self.passes += 1;
        self.pass_max_ms = self.pass_max_ms.max(ms);
        if ms > SLOW_MS {
            self.passes_slow += 1;
            log::warn!(
                "The window waited {ms} ms for Preflight ({})",
                self.page_name()
            );
        }
    }

    /// Counts and numbers that should agree, for the report.
    fn number_problems(&self) -> Vec<String> {
        let mut out: Vec<String> = self.lint_seen.iter().cloned().collect();
        out.sort();
        if let Some(t) = &self.test {
            out.extend(test_problems(t));
        }
        let a = &self.analysis;
        for (name, v) in [
            ("How smooth it ran", a.smoothness),
            ("Your settings", a.setup_shown()),
        ] {
            if let Some(v) = v.filter(|v| *v > 100) {
                out.push(format!("Score \"{name}\" is {v}"));
            }
        }
        for l in self.streams.iter().take(10) {
            let p = crate::streamwatch::summarize(l);
            for (name, v) in [
                ("internet dropped", p.net_frac),
                ("encoder skipped", p.enc_frac),
                ("rendering skipped", p.render_frac),
            ] {
                if !(0.0..=1.0).contains(&v) {
                    out.push(format!(
                        "Stream {}: {name} is {v:.3} of all frames",
                        history::fmt_time(l.started_at)
                    ));
                }
            }
        }
        out
    }

    /// The report's "Preflight checking itself" section.
    pub(super) fn checkup_text(&self) -> String {
        let mut t = String::new();
        let bad = self.number_problems();
        if bad.is_empty() {
            let _ = writeln!(t, "Numbers and text on screen: nothing looks wrong");
        } else {
            let _ = writeln!(t, "Numbers and text that look wrong:");
            for b in bad {
                let _ = writeln!(t, "- {b}");
            }
        }
        let (imp, opt) = self.open_counts();
        let pl = place_in_round(
            &self.fix_queue,
            self.fix_idx,
            &self.fixed,
            &self.skipped,
            &self.st.kept_issues,
        );
        let _ = writeln!(
            t,
            "Fix counts: found now {imp} to fix + {opt} optional · this round {} in all, {} left, at {} · changed {} · skipped {} · kept {}",
            pl.total,
            pl.left,
            pl.pos,
            self.fixed.len(),
            self.skipped.len(),
            self.st.kept_issues.len()
        );
        // Found since the round started, or gone without being marked.
        let queued: Vec<&str> = self.fix_queue.iter().map(|i| i.id.as_str()).collect();
        let found: Vec<&str> = self
            .analysis
            .issues
            .iter()
            .map(|i| i.id.as_str())
            .filter(|i| !self.st.kept_issues.iter().any(|k| k == i))
            .collect();
        if !queued.is_empty() {
            let new: Vec<&&str> = found.iter().filter(|i| !queued.contains(i)).collect();
            let gone: Vec<&&str> = queued.iter().filter(|i| !found.contains(i)).collect();
            let _ = writeln!(
                t,
                "New since this round started: {new:?} · no longer found: {gone:?}"
            );
        }
        let _ = writeln!(
            t,
            "Window: {} passes, {} slow (over {SLOW_MS} ms), longest {} ms · open {:.0} min",
            self.passes,
            self.passes_slow,
            self.pass_max_ms,
            self.clock / 60.0
        );
        if let Some((c, m)) = self.own_usage {
            let _ = writeln!(
                t,
                "Preflight itself: {} · {m:.0} MB",
                crate::util::one_core(c)
            );
        }
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_text_that_cannot_be_right() {
        let v =
            json!({"hero": {"head": "1 fixes left", "score": 104}, "rows": [{"t": "NaN% busy"}]});
        let p = text_problems(&v);
        assert_eq!(p.len(), 3, "{p:?}");
        assert!(p.iter().any(|x| x == "hero.head: \"1 fixes\""));
        assert!(p.iter().any(|x| x.starts_with("hero.score")));
        assert!(p.iter().any(|x| x.starts_with("rows[].t")));
        for ok in [
            "1 fix left",
            "21 fixes left",
            "Fixes · 1 of 3 fixes",
            "2.1 seconds",
            "Alt+1 … Alt+5",
            "Halo Infinite",
        ] {
            assert_eq!(wrong_text(ok), None, "{ok}");
        }
    }

    #[test]
    fn steps_never_hold_typed_text() {
        for (name, arg) in [
            ("password", "hunter2"),
            ("host", "192.168.1.20"),
            ("pair_code", "123456"),
            ("save_setup", "Sam's setup"),
            ("rec_delete", "/home/sam/a.mkv"),
            ("report_note", "my name is Sam"),
            ("open_report", "Sam"),
            ("set", "obs_host=\"192.168.1.20\""),
            ("set", "monitor_name=\"Sam's TV\""),
        ] {
            let t = step_text(name, arg).unwrap_or_default();
            assert!(!t.contains(arg), "{t}");
            assert!(!t.contains("Sam") && !t.contains("192"), "{t}");
        }
        assert_eq!(step_text("nav", "fixes").as_deref(), Some("nav fixes"));
        assert_eq!(
            step_text("set", "live_alerts=true").as_deref(),
            Some("set alerts_when_live = true")
        );
        // And the scrubber leaves it alone.
        let t = step_text("set", "live_opens_window=true").unwrap();
        assert_eq!(crate::util::scrub(&t), t);
        assert_eq!(step_text("focus", "true"), None);
    }

    #[test]
    fn impossible_measurements_are_named() {
        let mut t = crate::livetest::TestResult {
            seconds: 120.0,
            ..Default::default()
        };
        assert!(test_problems(&t).is_empty());
        t.gpu_avg = Some(140.0);
        t.outputs.push(crate::livetest::OutputStat {
            label: "Stream".into(),
            dropped: 5,
            total: 2,
        });
        assert_eq!(test_problems(&t).len(), 2);
    }

    #[test]
    fn package_names_with_dashes() {
        let d: Vec<String> = ["qt6-base-6.12.1-1", "qt6-base-doc-6.0-1", "kwin-6.5.2-3"]
            .map(String::from)
            .to_vec();
        assert_eq!(package_version(&d, "qt6-base").as_deref(), Some("6.12.1-1"));
        assert_eq!(package_version(&d, "kwin").as_deref(), Some("6.5.2-3"));
        assert_eq!(package_version(&d, "mesa"), None);
    }
}
