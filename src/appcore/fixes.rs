// SPDX-License-Identifier: GPL-3.0-or-later
//! Fixes (one at a time) and Ready to go live.

use super::*;

impl App {
    /// Fixes still open, and how many there were in this round.
    pub(super) fn fix_progress(&self) -> (usize, usize) {
        let open = self
            .analysis
            .issues
            .iter()
            .filter(|i| {
                !self.st.kept_issues.contains(&i.id)
                    && !self.fixed.contains(&i.id)
                    && !self.skipped.contains(&i.id)
            })
            .count();
        let total = self.fix_queue.len().max(open);
        (open, total)
    }

    /// Games to switch between: saved results, the one shown, and the one running.
    pub(super) fn switch_options(&self) -> Vec<String> {
        let mut v = self.saved_games();
        for g in [
            self.current_game(),
            self.games
                .iter()
                .find(|g| g.running)
                .map(|g| g.name.clone()),
        ]
        .into_iter()
        .flatten()
        {
            if !v.contains(&g) {
                v.push(g);
            }
        }
        v
    }
}
