// SPDX-License-Identifier: GPL-3.0-or-later
//! Which game is on screen, and each game's saved results.

use super::*;

impl App {
    pub(super) fn target_game(&self) -> Option<&GameResult> {
        let by_test = self.test.as_ref().and_then(|t| t.game_running.clone());
        let guess = self.test.as_ref().and_then(|t| t.game_guess.clone());
        self.games
            .iter()
            .find(|g| Some(&g.name) == by_test.as_ref())
            .or_else(|| {
                guess.as_ref().and_then(|gs| {
                    self.games
                        .iter()
                        .find(|g| g.processes.iter().any(|p| p == gs))
                })
            })
            .or_else(|| self.games.iter().find(|g| g.running))
            .or_else(|| self.games.iter().find(|g| !g.findings.is_empty()))
    }

    pub(super) fn gpu_changed(&self) -> bool {
        self.test.is_some()
            && !self.baseline_findings.is_empty()
            && self.heavy_findings() != self.baseline_findings
    }

    /// The last test, with the mic level adjusted for any change the user
    /// made to the OBS mic slider since then.
    pub(super) fn adjusted_test(&self) -> Option<TestResult> {
        let mut t = self.test.clone()?;
        if let (Some(b), Some(now), Some(m)) = (
            self.baseline_mic_db,
            self.obs.as_ref().and_then(|o| o.mic_volume_db()),
            t.mic_db,
        ) {
            t.mic_db = Some(m + (now - b));
        }
        if let (Some(b), Some(now), Some(d)) = (
            self.baseline_obs
                .as_ref()
                .and_then(|o| o.desktop_volume_db()),
            self.obs.as_ref().and_then(|o| o.desktop_volume_db()),
            t.desktop_db,
        ) {
            t.desktop_db = Some(d + (now - b));
        }
        Some(t)
    }

    /// The game the results are about: the tested game, else the one running.
    pub(super) fn current_game(&self) -> Option<String> {
        self.test
            .as_ref()
            .and_then(|t| t.game_running.clone().or_else(|| t.game_guess.clone()))
            .or_else(|| {
                self.games
                    .iter()
                    .find(|g| g.running)
                    .map(|g| g.name.clone())
            })
    }

    /// Program names of games Preflight has no profile for, seen in tests,
    /// so their settings are read even when they aren't running.
    pub(super) fn game_hints(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .test
            .as_ref()
            .and_then(|t| t.game_guess.clone())
            .into_iter()
            .collect();
        for g in self.games.iter().filter(|g| g.auto.is_some()) {
            v.extend(g.processes.iter().cloned());
        }
        for k in self.st.game_memory.keys() {
            if k.ends_with(".exe") && !v.contains(k) {
                v.push(k.clone());
            }
        }
        v.extend(self.st.auto_games.iter().cloned());
        v.sort();
        v.dedup();
        v
    }

    /// A game without a profile: use its real name (from Steam, Heroic,
    /// Lutris or its folder) instead of the program file name.
    pub(super) fn name_unknown_game(&mut self, r: &mut TestResult) {
        if r.game_running.is_some() {
            return;
        }
        let Some(guess) = r.game_guess.clone() else {
            return;
        };
        let matches = |g: &crate::games::GameResult| {
            g.auto.is_some()
                && g.processes
                    .iter()
                    .any(|p| p == &guess || crate::games::process_matches(&guess, p))
        };
        if !self.games.iter().any(&matches) {
            for g in crate::games::read_unknown(std::slice::from_ref(&guess)) {
                self.games.retain(|x| x.id != g.id);
                self.games.push(g);
            }
        }
        if let Some(g) = self.games.iter().find(|g| matches(g)) {
            log::info!(
                "Game without a profile: {guess} is {} ({} settings read)",
                g.name,
                g.settings_read
            );
            r.game_running = Some(g.name.clone());
            if !self.st.auto_games.contains(&guess) {
                self.st.auto_games.push(guess.clone());
                if self.st.auto_games.len() > 20 {
                    self.st.auto_games.remove(0);
                }
            }
        }
    }

    pub(super) fn game_test_path(game: &str) -> std::path::PathBuf {
        let slug: String = game
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '_'
                }
            })
            .collect();
        crate::util::dirs().tests.join(format!("{slug}.json"))
    }

    /// The last test run with no game open, kept until the next test.
    pub(super) fn no_game_test_path() -> std::path::PathBuf {
        crate::util::dirs().tests.join("_no_game.json")
    }

    /// Keeps each game's last full test, so switching games shows its results.
    /// A test with no game is kept too, until the next test of any kind.
    pub(super) fn save_game_test(t: &TestResult) {
        let Ok(j) = serde_json::to_string(t) else {
            return;
        };
        let path = match t.game_running.clone().or_else(|| t.game_guess.clone()) {
            Some(g) => {
                let _ = std::fs::remove_file(Self::no_game_test_path());
                Self::game_test_path(&g)
            }
            None => Self::no_game_test_path(),
        };
        let _ = crate::config::write_atomic(&path, j.as_bytes());
    }

    /// The newest saved test (any game, or the no-game one), shown after a restart.
    pub(super) fn newest_saved_test(&self) -> Option<TestResult> {
        let mut paths: Vec<std::path::PathBuf> = self
            .st
            .game_memory
            .keys()
            .map(|g| Self::game_test_path(g))
            .collect();
        paths.push(Self::no_game_test_path());
        let newest = paths
            .into_iter()
            .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
            .max_by_key(|(t, _)| *t)?;
        let t = std::fs::read_to_string(newest.1).ok()?;
        serde_json::from_str(&t).ok()
    }

    pub(super) fn load_game_test(game: &str) -> Option<TestResult> {
        let t = std::fs::read_to_string(Self::game_test_path(game)).ok()?;
        serde_json::from_str(&t).ok()
    }

    /// Keeps the past streams and their summaries (worked out once here, not
    /// every frame). Only the newest `OPEN_STREAMS` can be opened in History,
    /// so older ones keep just their summary, not every 5-second sample.
    pub(super) fn set_streams(&mut self, mut v: Vec<crate::streamwatch::StreamLog>) {
        self.stream_sums = v.iter().map(crate::streamwatch::summarize).collect();
        for l in v.iter_mut().skip(OPEN_STREAMS) {
            l.samples = Vec::new();
            l.outputs = Vec::new();
        }
        self.streams = v;
    }

    /// Games with saved results (as of the last recompute, so drawing a frame
    /// doesn't touch the disk).
    pub(super) fn saved_games(&self) -> Vec<String> {
        self.saved_list.clone()
    }

    /// Every saved game's test, re-read from disk only when its file changed.
    pub(super) fn saved_tests(&mut self) -> Vec<TestResult> {
        let mut games = Vec::new();
        let mut tests = Vec::new();
        for g in self.st.game_memory.keys() {
            let Some(when) = std::fs::metadata(Self::game_test_path(g))
                .and_then(|m| m.modified())
                .ok()
            else {
                continue;
            };
            games.push(g.clone());
            if self.game_tests.get(g).is_none_or(|(t, _)| *t != when)
                && let Some(t) = Self::load_game_test(g)
            {
                self.game_tests.insert(g.clone(), (when, t));
            }
            if let Some((_, t)) = self.game_tests.get(g) {
                tests.push(t.clone());
            }
        }
        self.game_tests.retain(|g, _| games.contains(g));
        self.saved_list = games;
        tests
    }

    /// Shows another game's saved results (or none yet).
    pub(super) fn show_game(&mut self, game: &str) {
        self.prev_test = None;
        self.compare = None;
        self.test = Self::load_game_test(game);
        self.preview = None;
        self.recompute();
        self.fix_queue = fix_order(&self.analysis.issues, &self.st.kept_issues);
        self.fix_idx = 0;
        self.fixed.clear();
        self.skipped.clear();
        self.detected = None;
        self.switch_dismissed = None;
    }

    /// "Don't suggest again" for game fixes belongs to that game; OBS and PC choices
    /// apply everywhere. Swap the game's choices in when the game changes.
    pub(super) fn sync_kept(&mut self) {
        let game = self.current_game();
        if game == self.kept_game {
            if let Some(g) = &game {
                let ids: Vec<String> = self
                    .st
                    .kept_issues
                    .iter()
                    .filter(|i| analysis::place_of(i) == analysis::Place::Game)
                    .cloned()
                    .collect();
                if self.st.kept_by_game.get(g) != Some(&ids) {
                    self.st.kept_by_game.insert(g.clone(), ids);
                }
            }
            return;
        }
        if let Some(old) = &self.kept_game {
            let ids: Vec<String> = self
                .st
                .kept_issues
                .iter()
                .filter(|i| analysis::place_of(i) == analysis::Place::Game)
                .cloned()
                .collect();
            self.st.kept_by_game.insert(old.clone(), ids);
        }
        self.st
            .kept_issues
            .retain(|i| analysis::place_of(i) != analysis::Place::Game);
        if let Some(g) = &game {
            if let Some(ids) = self.st.kept_by_game.get(g).cloned() {
                self.st.kept_issues.extend(ids);
            }
            // Each game keeps its own style.
            let style = match self.st.style_by_game.get(g).copied() {
                Some(s) => Some(s),
                None if self.st.default_style != Style::Custom => {
                    // First time: start from the default style for new games.
                    self.st
                        .style_by_game
                        .insert(g.clone(), self.st.default_style);
                    Some(self.st.default_style)
                }
                None => None,
            };
            if let Some(style) = style
                && style != self.st.style
                && style != Style::Custom
            {
                self.st.apply_style(style);
                log::info!("Style for {g}: {style:?}");
            }
        }
        self.kept_game = game;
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
