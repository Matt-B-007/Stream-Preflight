// SPDX-License-Identifier: GPL-3.0-or-later
//! Did your last change help? Compares the stream or test before it with the
//! one after it, using only what Preflight measured.

use crate::config::ChangeNote;

/// How long a result stays on the Deck.
const SHOW_FOR: i64 = 7 * 86400;
/// The stream before the change must be this recent to compare with.
const BEFORE_WITHIN: i64 = 30 * 86400;

/// What shows whether a fix worked.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shows {
    /// Frames lost on the way to the platform: only a stream can tell.
    Internet,
    /// Frames the PC skipped: a test or a stream can tell.
    Pc,
}

/// Most fixes (mic, colours, keyframes…) have no number to compare.
fn shows(issue: &str) -> Option<Shows> {
    match issue {
        "bitrate_network" | "bitrate_platform" | "bitrate_past" | "net_unsteady" => {
            Some(Shows::Internet)
        }
        "gpu_maxed" | "gpu_maybe" | "gpu_near" | "encoder" | "encoder_lag" | "enc_load"
        | "preset" | "cpu_high" | "cpu_encodes" | "encode_budget" | "rec_encoder"
        | "replay_buffer" | "multitrack" | "heat" | "hogs" => Some(Shows::Pc),
        _ => None,
    }
}

/// One finished stream: when it started, and frames lost in percent.
#[derive(Clone, Copy, Debug)]
pub(super) struct StreamPoint {
    pub time: i64,
    pub internet: f32,
    pub pc: f32,
}

/// One finished test.
#[derive(Clone, Debug)]
pub(super) struct TestPoint {
    pub time: i64,
    pub game: Option<String>,
    pub skipped: Option<f32>,
    pub smooth: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Verdict {
    Better,
    Same,
    Worse,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Outcome {
    pub verdict: Verdict,
    pub head: String,
    /// The number as text, and its bar from 0 to 1.
    pub before: (String, f32),
    pub after: (String, f32),
    /// What was changed.
    pub what: String,
    /// "stream" or "test".
    pub by: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum LastChange {
    /// Measurable, but nothing has run since: "stream", or "test or stream".
    Waiting {
        what: String,
        by: &'static str,
    },
    Done(Outcome),
}

/// A clear difference is at least 0.2 points, or half of what it was.
fn judge(before: f32, after: f32) -> Verdict {
    let diff = before - after;
    if diff >= 0.2 || (before >= 0.1 && after <= before / 2.0) {
        Verdict::Better
    } else if diff <= -0.2 {
        Verdict::Worse
    } else {
        Verdict::Same
    }
}

fn pct(v: f32) -> String {
    format!("{v:.1}%")
}

fn lost(label: &str, before: f32, after: f32, what: String, by: &'static str) -> Outcome {
    let verdict = judge(before, after);
    let top = before.max(after).max(0.01);
    let (b, a) = (pct(before), pct(after));
    Outcome {
        verdict,
        head: if b == a {
            format!("{label}: {a} before and after")
        } else {
            format!("{label} went from {b} to {a}")
        },
        before: (b, before / top),
        after: (a, after / top),
        what,
        by,
    }
}

pub(super) fn last_change(
    changes: &[ChangeNote],
    streams: &[StreamPoint],
    tests: &[TestPoint],
    now: i64,
) -> Option<LastChange> {
    let c = changes.iter().rev().find(|c| shows(&c.issue).is_some())?;
    let kind = shows(&c.issue)?;
    let recent = |t: i64| now - t < SHOW_FOR;
    // Several changes between the two runs share one result.
    let what = |since: i64, until: i64, by: &str| {
        let n = changes
            .iter()
            .filter(|x| x.time > since && x.time <= until && !x.issue.is_empty())
            .count();
        if n > 1 {
            format!(
                "{} You also made {} before the same {by}.",
                c.what,
                crate::util::count(n - 1, "other change")
            )
        } else {
            c.what.clone()
        }
    };

    if kind == Shows::Pc {
        let after = tests
            .iter()
            .filter(|t| t.time > c.time && recent(t.time) && t.game.is_some())
            .max_by_key(|t| t.time);
        let before = after.and_then(|a| {
            tests
                .iter()
                .filter(|t| t.time <= c.time && t.game == a.game)
                .max_by_key(|t| t.time)
        });
        if let (Some(b), Some(a)) = (before, after) {
            let what = what(b.time, a.time, "test");
            if let (Some(x), Some(y)) = (b.skipped, a.skipped)
                && (x >= 0.1 || y >= 0.1)
            {
                return Some(LastChange::Done(lost("Skipped frames", x, y, what, "test")));
            }
            if let (Some(x), Some(y)) = (b.smooth, a.smooth) {
                let verdict = match i32::from(y) - i32::from(x) {
                    3.. => Verdict::Better,
                    ..=-3 => Verdict::Worse,
                    _ => Verdict::Same,
                };
                return Some(LastChange::Done(Outcome {
                    verdict,
                    head: if x == y {
                        format!("How smoothly it ran: {y} of 100 before and after")
                    } else {
                        format!("How smoothly it ran went from {x} to {y} of 100")
                    },
                    before: (x.to_string(), f32::from(x) / 100.0),
                    after: (y.to_string(), f32::from(y) / 100.0),
                    what,
                    by: "test",
                }));
            }
        }
    }

    let after = streams
        .iter()
        .filter(|s| s.time > c.time && recent(s.time))
        .max_by_key(|s| s.time);
    let before = streams
        .iter()
        .filter(|s| s.time <= c.time && c.time - s.time < BEFORE_WITHIN)
        .max_by_key(|s| s.time);
    match (before, after) {
        (Some(b), Some(a)) => {
            let (label, x, y) = match kind {
                Shows::Internet => ("Lost frames", b.internet, a.internet),
                Shows::Pc => ("Skipped frames", b.pc, a.pc),
            };
            // Nothing was lost before or after: no result to show.
            (x >= 0.05 || y >= 0.05).then(|| {
                LastChange::Done(lost(label, x, y, what(b.time, a.time, "stream"), "stream"))
            })
        }
        (_, None) if recent(c.time) => Some(LastChange::Waiting {
            what: c.what.clone(),
            by: match kind {
                Shows::Internet => "stream",
                Shows::Pc => "test or stream",
            },
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_000_000_000;

    fn change(time: i64, issue: &str) -> ChangeNote {
        ChangeNote {
            time,
            text: "x".into(),
            issue: issue.into(),
            what: format!("Changed {issue}."),
        }
    }
    fn stream(time: i64, internet: f32) -> StreamPoint {
        StreamPoint {
            time,
            internet,
            pc: 0.0,
        }
    }
    fn test(time: i64, game: &str, skipped: f32, smooth: u8) -> TestPoint {
        TestPoint {
            time,
            game: Some(game.into()),
            skipped: Some(skipped),
            smooth: Some(smooth),
        }
    }
    fn done(l: Option<LastChange>) -> Outcome {
        match l {
            Some(LastChange::Done(o)) => o,
            other => panic!("no result: {other:?}"),
        }
    }

    #[test]
    fn the_next_stream_says_whether_a_bitrate_change_worked() {
        let c = [change(NOW - 500, "bitrate_past")];
        let before = stream(NOW - 900, 1.0);
        assert!(matches!(
            last_change(&c, &[before], &[], NOW),
            Some(LastChange::Waiting { by: "stream", .. })
        ));
        let o = done(last_change(&c, &[before, stream(NOW - 100, 0.1)], &[], NOW));
        assert_eq!(o.verdict, Verdict::Better);
        assert_eq!(o.head, "Lost frames went from 1.0% to 0.1%");
        assert!(o.after.1 < 0.11 && o.before.1 == 1.0);
        let o = done(last_change(
            &c,
            &[before, stream(NOW - 100, 0.95)],
            &[],
            NOW,
        ));
        assert_eq!(o.verdict, Verdict::Same);
        let o = done(last_change(&c, &[before, stream(NOW - 100, 2.0)], &[], NOW));
        assert_eq!(o.verdict, Verdict::Worse);
    }

    #[test]
    fn a_test_cant_judge_the_internet() {
        let c = [change(NOW - 500, "bitrate_past")];
        let t = [
            test(NOW - 900, "Halo", 2.0, 50),
            test(NOW - 100, "Halo", 0.0, 95),
        ];
        assert!(matches!(
            last_change(&c, &[], &t, NOW),
            Some(LastChange::Waiting { .. })
        ));
    }

    #[test]
    fn tests_are_compared_in_the_same_game_only() {
        let c = [change(NOW - 500, "gpu_maxed")];
        let t = [
            test(NOW - 900, "Halo", 1.8, 62),
            test(NOW - 100, "Halo", 0.0, 95),
        ];
        let o = done(last_change(&c, &[], &t, NOW));
        assert_eq!(o.head, "Skipped frames went from 1.8% to 0.0%");
        assert_eq!(o.by, "test");
        let t = [
            test(NOW - 900, "Doom", 1.8, 62),
            test(NOW - 100, "Halo", 0.0, 95),
        ];
        assert!(matches!(
            last_change(&c, &[], &t, NOW),
            Some(LastChange::Waiting { .. })
        ));
        // Nothing skipped either time: the score tells.
        let t = [
            test(NOW - 900, "Halo", 0.0, 80),
            test(NOW - 100, "Halo", 0.0, 95),
        ];
        let o = done(last_change(&c, &[], &t, NOW));
        assert_eq!(o.verdict, Verdict::Better);
        assert_eq!(o.head, "How smoothly it ran went from 80 to 95 of 100");
    }

    #[test]
    fn nothing_is_claimed_without_numbers() {
        // No issue noted (older versions), or one no number can judge.
        let old = [change(NOW - 500, ""), change(NOW - 400, "mic_quiet")];
        assert_eq!(last_change(&old, &[stream(NOW - 100, 0.0)], &[], NOW), None);
        // Clean before and after.
        let c = [change(NOW - 500, "bitrate_platform")];
        let s = [stream(NOW - 900, 0.0), stream(NOW - 100, 0.0)];
        assert_eq!(last_change(&c, &s, &[], NOW), None);
        // Too long ago.
        let c = [change(NOW - 20 * 86400, "bitrate_past")];
        assert_eq!(last_change(&c, &[], &[], NOW), None);
    }

    #[test]
    fn changes_made_together_share_the_result() {
        let c = [
            change(NOW - 600, "preset"),
            change(NOW - 500, "bitrate_past"),
        ];
        let s = [stream(NOW - 900, 1.0), stream(NOW - 100, 0.0)];
        let o = done(last_change(&c, &s, &[], NOW));
        assert_eq!(
            o.what,
            "Changed bitrate_past. You also made 1 other change before the same stream."
        );
    }
}
