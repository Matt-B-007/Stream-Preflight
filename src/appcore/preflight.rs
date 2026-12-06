// SPDX-License-Identifier: GPL-3.0-or-later
//! The page header, game switch and style handling shared by Test and Fixes.

use super::*;

impl App {
    // -----------------------------------------------------------------------
    // First-run setup: 3 short screens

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
        self.toast(ctx, msg);
    }

    // -----------------------------------------------------------------------
    // Pre-flight
}
