// SPDX-License-Identifier: GPL-3.0-or-later
//! Live: the page shown while you stream.

use super::*;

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
            .is_some_and(|h| h.phase() == Phase::Measuring);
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
}

impl App {}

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
