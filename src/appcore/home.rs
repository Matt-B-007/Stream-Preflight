// SPDX-License-Identifier: GPL-3.0-or-later
//! Home: the Get started card, then one plain answer and the latest results.

use super::*;

// ---------------------------------------------------------------------------
// Home, the top status bar and the simple sidebar

/// One step of the Get started card.
pub(super) struct StartStep {
    pub(super) done: bool,
    pub(super) title: &'static str,
    pub(super) sub: String,
    pub(super) button: &'static str,
    pub(super) act: HomeAct,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum HomeAct {
    PickStyle,
    ConnectObs,
    Games,
    FirstTest,
}

impl App {
    pub(super) fn start_steps(&self) -> Vec<StartStep> {
        let style_done = self.st.hints_seen.iter().any(|h| h == "picked_style");
        let platforms = if self.st.platforms.is_empty() {
            self.st.platform.name().to_string()
        } else {
            self.st.platforms.join(" + ")
        };
        let game_running = self
            .games
            .iter()
            .find(|g| g.running)
            .map(|g| g.name.clone());
        let tested = self.test.is_some() || !self.st.game_memory.is_empty();
        vec![
            StartStep {
                done: style_done,
                title: "Pick how you stream",
                sub: format!(
                    "{} · {platforms}. Change it any time from the bar at the top.",
                    style_label(self.st.style)
                ),
                button: "Choose",
                act: HomeAct::PickStyle,
            },
            StartStep {
                done: self.obs_connected(),
                title: "Connect OBS",
                sub: "Preflight only reads OBS. It never changes your settings.".into(),
                button: "Connect OBS",
                act: HomeAct::ConnectObs,
            },
            StartStep {
                done: game_running.is_some() || tested,
                title: "Start your game",
                sub: match &game_running {
                    Some(g) => format!("{g} is running."),
                    None => "Preflight spots it by itself and tailors the advice. Any game works."
                        .into(),
                },
                button: "Which games?",
                act: HomeAct::Games,
            },
            StartStep {
                done: tested,
                title: "Run your first test",
                sub: if self.obs_connected() {
                    "About 2 minutes while you play.".into()
                } else {
                    "About 2 minutes while you play. Needs OBS connected.".into()
                },
                button: "Open Test",
                act: HomeAct::FirstTest,
            },
        ]
    }

    pub(super) fn home_act(&mut self, a: HomeAct) {
        match a {
            HomeAct::PickStyle => {
                self.setup_page = SetupPage::HowYouStream;
                self.go(Screen::Setup);
            }
            HomeAct::ConnectObs => {
                self.setup_page = SetupPage::ConnectObs;
                self.go(Screen::Setup);
            }
            HomeAct::Games => self.home_games_open = !self.home_games_open,
            HomeAct::FirstTest => self.pending_act = Some(NextAct::Step(2)),
        }
    }

    /// The one number on the Deck: the weaker of how smoothly the last test
    /// ran and how good the settings are, so it never hides a problem.
    pub(super) fn deck_score(&self) -> Option<u8> {
        let a = &self.analysis;
        match (a.smoothness, a.setup_shown()) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        }
    }

    /// Whether an open, important fix belongs to a Deck tile.
    pub(super) fn tile_needs_check(&self, tile: &str) -> bool {
        self.analysis
            .issues
            .iter()
            .filter(|i| !self.st.kept_issues.contains(&i.id) && !self.fixed.contains(&i.id))
            .filter(|i| !analysis::is_optional(i))
            .any(|i| {
                let net = i.area == "Network" || i.id.starts_with("net");
                match tile {
                    "network" => net,
                    "game" => analysis::place_of(&i.id) == analysis::Place::Game,
                    "pc" => !net && analysis::place_of(&i.id) == analysis::Place::Pc,
                    _ => !net && analysis::place_of(&i.id) == analysis::Place::Obs,
                }
            })
    }
}
