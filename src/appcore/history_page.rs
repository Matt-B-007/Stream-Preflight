// SPDX-License-Identifier: GPL-3.0-or-later
//! History: streams and tests in one list, and the stream you pick.

use super::*;
use serde_json::{Value, json};

impl App {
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
                "advice": p.advice.iter().map(|a| {
                    let (title, done) = bitrate_advice(a, self.obs.as_ref().and_then(|o| o.bitrate_kbps), self.bitrate_goal());
                    json!({"title": title, "why": a.why, "menu": a.menu, "done": done})
                }).collect::<Vec<_>>(),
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
}

/// "Lower your bitrate" in today's terms: the number Fixes gives, or that it's
/// already done. Other advice is unchanged.
fn bitrate_advice(
    a: &crate::streamwatch::Advice,
    now: Option<u32>,
    goal: Option<u32>,
) -> (String, bool) {
    match (a.kbps, now) {
        (Some(fits), Some(now)) if now <= fits && goal.is_none() => {
            (format!("Done: your bitrate is {now} kbps now"), true)
        }
        (Some(fits), _) => (
            format!("Lower your bitrate to {} kbps", goal.unwrap_or(fits)),
            false,
        ),
        _ => (a.title.clone(), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_gives_the_same_bitrate_as_fixes() {
        let a = crate::streamwatch::Advice {
            title: "Lower your bitrate to about 7000 kbps".into(),
            why: String::new(),
            menu: String::new(),
            kbps: Some(7000),
        };
        let t = |now, goal| bitrate_advice(&a, now, goal).0;
        // Fixes says 6000 (the platform's limit): so does History.
        assert_eq!(t(Some(9000), Some(6000)), "Lower your bitrate to 6000 kbps");
        assert_eq!(t(None, None), "Lower your bitrate to 7000 kbps");
        assert_eq!(t(Some(6000), None), "Done: your bitrate is 6000 kbps now");
    }
}
