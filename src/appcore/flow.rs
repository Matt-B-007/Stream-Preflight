// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts every app in the family shares: keyboard shortcuts, Ctrl+K command
//! search, the shortcuts page, What's new, and the first-run tour.

use super::*;

/// The changelog, built in, so a test can check it matches this version.
#[cfg(test)]
const CHANGELOG: &str = include_str!("../../CHANGELOG.md");

/// Shortcuts shown on the shortcuts page and in hover hints.
pub(super) const SHORTCUTS: [(&str, &str); 9] = [
    ("Ctrl+K", "Search for a command or page"),
    ("Ctrl+,", "Settings"),
    ("?", "This list of shortcuts"),
    ("Ctrl+Q", "Quit"),
    ("Ctrl+Enter", "Do the main next step"),
    ("Alt+1 … Alt+5", "Deck, Test, Fixes, Live, History"),
    ("Alt+6", "Details: every setting"),
    ("Esc", "Close a dialog"),
    ("↑ ↓ Enter", "Pick a result in command search"),
];

/// One entry in command search.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Cmd {
    Home,
    Test,
    Fixes,
    Live,
    History,
    Details,
    Settings(u8),
    Help,
    Report,
    WhatsNew,
    Shortcuts,
    Tour,
    CheckUpdates,
    ConnectObs,
}

pub(super) const COMMANDS: [(&str, Cmd); 20] = [
    ("Deck (home)", Cmd::Home),
    ("Test: before you stream", Cmd::Test),
    ("Fixes: what to change", Cmd::Fixes),
    ("Live", Cmd::Live),
    ("History: after you stream", Cmd::History),
    ("Details: every setting Preflight read", Cmd::Details),
    ("Settings", Cmd::Settings(settings::TAB_GENERAL)),
    (
        "Settings › Look (dark or light, text size)",
        Cmd::Settings(settings::TAB_APPEARANCE),
    ),
    (
        "Settings › OBS and your PCs",
        Cmd::Settings(settings::TAB_OBS),
    ),
    (
        "Settings › Notifications & tray",
        Cmd::Settings(settings::TAB_TRAY),
    ),
    (
        "Settings › Privacy & data",
        Cmd::Settings(settings::TAB_PRIVACY),
    ),
    (
        "Settings › About (updates, self-test, logs)",
        Cmd::Settings(settings::TAB_UPDATES),
    ),
    ("Help", Cmd::Help),
    ("Report a problem", Cmd::Report),
    ("What's new", Cmd::WhatsNew),
    ("Keyboard shortcuts", Cmd::Shortcuts),
    ("Show the tour", Cmd::Tour),
    ("Check for updates", Cmd::CheckUpdates),
    ("Connect to OBS", Cmd::ConnectObs),
    ("Ready to go live? Back to the Deck", Cmd::Home),
];

/// Commands whose name contains every word typed (any order, any case).
pub(super) fn matches(query: &str) -> Vec<(&'static str, Cmd)> {
    let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
    COMMANDS
        .iter()
        .filter(|(name, _)| {
            let n = name.to_lowercase();
            words.iter().all(|w| n.contains(w.as_str()))
        })
        .copied()
        .collect()
}

/// What's new, in plain words (the changelog has the technical details).
pub(super) const WHATS_NEW_SUMMARY: &str = "One plain answer: Not yet, Almost or Go.";
pub(super) const WHATS_NEW: [&str; 5] = [
    "The Deck says if you can go live, what to fix first, and has one checklist.",
    "After a fix, your next stream or test shows whether it helped, with both numbers.",
    "Live › Shrink to a strip: only the essentials, for a small screen beside your game.",
    "New, off until you turn it on: measure every OBS recording by itself (Settings › OBS & PCs).",
    "Please report anything that looks wrong or doesn't work: Help › Report a problem.",
];

/// The tour: 5 short steps.
pub(super) const TOUR: [(&str, &str); 5] = [
    (
        "Welcome to Stream Preflight",
        "It checks your game, OBS and PC before you go live, then explains what to fix and where. It only reads settings; it never changes them.",
    ),
    (
        "The top bar",
        "Your OBS connection and the game you're playing. Click the game to switch it or to change how you stream for it.",
    ),
    (
        "Test, then Fixes",
        "Test makes a short recording and measures how your stream would look. Fixes goes through what to change, one at a time, and moves on by itself when it sees the change in OBS.",
    ),
    (
        "Live and History",
        "While you stream, Live keeps an eye on dropped frames. History shows how past streams went.",
    ),
    (
        "Help is top right",
        "The ? menu has What's new, shortcuts and Report a problem. The gear opens Settings. Ctrl+K finds anything.",
    ),
];

impl App {
    pub(super) fn run_cmd(&mut self, c: Cmd) {
        match c {
            Cmd::Home => self.go(Screen::Deck),
            Cmd::Test | Cmd::Fixes => {
                self.tree_pf_open = true;
                if self.screen != Screen::TestAndFixes {
                    self.go(Screen::TestAndFixes);
                }
                self.returning = false;
                self.set_step(if c == Cmd::Test { 2 } else { 3 });
            }
            Cmd::Live => self.go(Screen::Live),
            Cmd::History => self.go(Screen::History),
            Cmd::Details => self.go(Screen::Details),
            Cmd::Settings(t) => {
                self.settings_tab = t;
                self.go(Screen::Settings);
            }
            Cmd::Help => self.go(Screen::Help),
            Cmd::Report => self.open_report(""),
            Cmd::WhatsNew => self.whats_new_open = true,
            Cmd::Shortcuts => self.shortcuts_open = true,
            Cmd::Tour => self.tour = Some(0),
            Cmd::CheckUpdates => {
                self.settings_tab = settings::TAB_UPDATES;
                self.go(Screen::Settings);
                if matches!(self.install, Some((_, crate::update::Progress::Failed(_)))) {
                    self.install = None;
                }
                if self.update_rx.is_none() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let beta = self.st.updates_beta;
                    std::thread::spawn(move || {
                        let _ = tx.send(crate::update::check(beta));
                    });
                    self.update_rx = Some(rx);
                }
            }
            Cmd::ConnectObs => self.go(Screen::GetStarted),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_search_matches_words() {
        assert!(matches("").len() == COMMANDS.len());
        let r = matches("set upd");
        assert_eq!(
            r.first().map(|c| c.1),
            Some(Cmd::Settings(settings::TAB_UPDATES))
        );
        assert!(matches("report").iter().any(|c| c.1 == Cmd::Report));
        assert!(matches("zzz").is_empty());
    }

    #[test]
    fn whats_new_matches_this_version() {
        // The top changelog entry is this version, and What's new has plain bullets.
        let top = CHANGELOG.lines().find(|l| l.starts_with("## ")).unwrap();
        assert_eq!(top.trim_start_matches("## v"), crate::util::VERSION);
        assert!(
            WHATS_NEW
                .iter()
                .all(|b| !b.contains('#') && !b.contains("**") && b.len() < 140)
        );
    }

    #[test]
    fn tour_has_three_to_six_steps() {
        assert!((3..=6).contains(&TOUR.len()));
    }
}
