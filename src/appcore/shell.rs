// SPDX-License-Identifier: GPL-3.0-or-later
//! The frame around every screen: sidebar, top status bar, banners and toasts, and the next step for Ctrl+Enter.

use super::*;

impl App {
    pub(super) fn go(&mut self, s: Screen) {
        if self.screen == Screen::Preflight && s != Screen::Preflight {
            self.stop_watching_if_idle();
        }
        self.screen = s;
        crate::logger::activity(&format!("screen {s:?}"));
    }

    pub(super) fn set_step(&mut self, n: u8) {
        if self.step == 2 && n != 2 {
            self.stop_watching_if_idle();
        }
        if n != 4 && self.returning {
            self.returning = false;
        }
        let not_started = self.fix_idx == 0 && self.fixed.is_empty() && self.skipped.is_empty();
        if n == 3 && (self.fix_queue.is_empty() || not_started) && !self.returning {
            self.fix_queue = fix_order(&self.analysis.issues, &self.st.kept_issues);
            self.fix_idx = 0;
            self.baseline_findings = self.heavy_findings();
            self.baseline_mic_db = self.obs.as_ref().and_then(|o| o.mic_volume_db());
            self.baseline_obs = self.obs.clone();
        }
        self.step = n;
    }

    /// The main next action for the current screen, if there's one button to press.
    /// "Minimize to tray", or just "Minimize" on a desktop with no tray.
    pub(super) fn tray_word(&self) -> &'static str {
        if self.tray.is_some() {
            "Minimize to tray"
        } else {
            "Minimize"
        }
    }

    pub(super) fn next_button(&self) -> Option<(String, NextAct)> {
        match self.screen {
            Screen::InFlight => {
                if self.live.is_some() {
                    Some((self.tray_word().into(), NextAct::ToTray))
                } else {
                    Some(("Go to Test".into(), NextAct::Step(2)))
                }
            }
            Screen::Preflight => match self.step {
                2 => {
                    let measuring = self
                        .test_handle
                        .as_ref()
                        .map(|h| h.phase() == Phase::Measuring)
                        .unwrap_or(false);
                    if self.test.is_some() && !self.want_new_test && !measuring {
                        let open: Vec<&Issue> = self
                            .analysis
                            .issues
                            .iter()
                            .filter(|i| !self.st.kept_issues.contains(&i.id))
                            .collect();
                        let important = open.iter().filter(|i| !analysis::is_optional(i)).count();
                        if !self.fixed.is_empty() && self.compare.is_none() {
                            // Fixes made since this test: measuring them is the next step.
                            Some(("Check my changes".into(), NextAct::CheckChanges))
                        } else if open.is_empty() {
                            Some(("Back to the Deck".into(), NextAct::Step(4)))
                        } else if important == 0 {
                            Some(("See the optional fixes".into(), NextAct::Step(3)))
                        } else {
                            // The count is in the sentence beside it; the button just goes.
                            Some(("See the fixes".into(), NextAct::Step(3)))
                        }
                    } else if !self.obs.as_ref().map(|o| o.connected).unwrap_or(false) {
                        Some(("Connect OBS".into(), NextAct::ConnectObs))
                    } else if self.test_handle.is_none() {
                        Some(("Start the test".into(), NextAct::ArmTest))
                    } else if !measuring {
                        Some(("Help with OBS".into(), NextAct::ObsHelp))
                    } else {
                        None
                    }
                }
                3 => match (self.current_issue(), &self.detected) {
                    (Some(_), Some(_)) => Some(("Next fix".into(), NextAct::NextIssue)),
                    (Some(i), None) if analysis::is_optional(i) && !self.optional_ok => Some((
                        "Back to the Deck".into(),
                        NextAct::FixAction("skip_optional"),
                    )),
                    (Some(_), None) => Some(("I changed it".into(), NextAct::FixAction("manual"))),
                    (None, _) if self.test.is_some() || self.returning => {
                        if self.fixed.iter().any(|id| cur_measured(id)) || !self.fixed.is_empty() {
                            Some(("Check my changes".into(), NextAct::CheckChanges))
                        } else {
                            Some(("Back to the Deck".into(), NextAct::Step(4)))
                        }
                    }
                    (None, _) => Some(("Go to the test".into(), NextAct::Step(2))),
                },
                4 if self.go_ready || self.live.is_some() => {
                    Some((self.tray_word().into(), NextAct::ToTray))
                }
                _ => None,
            },
            Screen::Results => {
                if self.test.is_none() {
                    Some(("Run the test".into(), NextAct::Step(2)))
                } else if !self.fixed.is_empty() {
                    Some(("Check my changes".into(), NextAct::CheckChanges))
                } else if self
                    .analysis
                    .issues
                    .iter()
                    .any(|i| !self.st.kept_issues.contains(&i.id))
                {
                    Some(("Go to the next fix".into(), NextAct::Step(3)))
                } else {
                    Some(("Back to the Deck".into(), NextAct::Step(4)))
                }
            }
            Screen::PostFlight if self.streams.is_empty() && self.live.is_none() => {
                Some(("Start a pre-flight".into(), NextAct::Step(2)))
            }
            Screen::Home => {
                let (imp, opt) = self.open_counts();
                // While the Get started card shows, its glowing button is the one to press.
                let card = !self.st.hints_seen.iter().any(|h| h == "getstarted_hidden")
                    && !self.start_steps().iter().all(|s| s.done);
                let verdict = self.test.is_some()
                    || (self.obs_connected() && imp + opt > 0)
                    || !self.st.game_memory.is_empty();
                if card || verdict {
                    // Home has its own glowing button; the Next bar only gives the line.
                    None
                } else if !self.obs_connected() {
                    Some(("Connect OBS".into(), NextAct::ConnectObs))
                } else if self.test.is_none() || self.want_new_test {
                    Some(("Open Test".into(), NextAct::Step(2)))
                } else if imp > 0 {
                    Some(("See the fixes".into(), NextAct::Step(3)))
                } else if opt > 0 {
                    Some(("See the optional fixes".into(), NextAct::Step(3)))
                } else {
                    Some((self.tray_word().into(), NextAct::ToTray))
                }
            }
            Screen::Help | Screen::Settings => {
                Some(("Back to Home".into(), NextAct::Screen(Screen::Home)))
            }
            _ => None,
        }
    }

    pub(super) fn do_act(&mut self, ctx: &Ctx, a: NextAct) {
        match a {
            NextAct::Step(n) => {
                if self.screen != Screen::Preflight {
                    self.go(Screen::Preflight);
                }
                self.returning = false;
                self.set_step(n);
            }
            NextAct::Screen(s) => self.go(s),
            NextAct::NextIssue => {
                self.detected = None;
                self.show_other_fixes = false;
                self.fix_idx += 1;
            }
            NextAct::CheckChanges => self.check_changes(ctx),
            NextAct::ObsSettings => {
                self.settings_tab = settings::TAB_OBS;
                self.go(Screen::Settings);
            }
            NextAct::ObsHelp => {
                self.help_open = Some(0);
                self.go(Screen::Help);
            }
            NextAct::FixAction(a) => {
                self.queued_fix_action = Some(a.to_string());
                if self.screen != Screen::Preflight {
                    self.go(Screen::Preflight);
                }
                self.step = 3;
            }
            NextAct::ToTray => self.hide_to_tray(ctx),
            NextAct::ConnectObs => self.home_act(HomeAct::ConnectObs),
            NextAct::ArmTest => {
                self.want_new_test = true;
                self.watch_retry_at = 0.0;
                if self.screen != Screen::Preflight {
                    self.go(Screen::Preflight);
                }
                self.step = 2;
            }
        }
    }

    /// Starts a new test and compares it with the last one when it finishes.
    pub(super) fn check_changes(&mut self, _ctx: &Ctx) {
        if let Some(t) = self.test.clone() {
            self.prev_test = Some((t, self.analysis.smoothness.unwrap_or(self.analysis.score)));
        }
        self.compare = None;
        self.quick_next = true;
        self.show_bw_help = false;
        self.want_new_test = true;
        self.watch_retry_at = 0.0;
        self.returning = false;
        if self.screen != Screen::Preflight {
            self.go(Screen::Preflight);
        }
        self.set_step(2);
        log::info!("Check my changes: new test requested");
    }

    /// Only one banner shows at a time, most important first:
    /// 1 real-stream question, 2 remove the test flag, 3 something went wrong,
    /// 4 stream ended, 5 you're live.
    pub(super) fn banner_pick(&self) -> u8 {
        let testing = self.test_handle.is_some();
        if self.flag_question {
            1
        } else if self.st.bandwidth_test_pending && !testing {
            2
        } else if self.fail_banner.is_some() {
            3
        } else if self.stream_notice.is_some()
            && self.live.is_none()
            && !(self.screen == Screen::PostFlight && self.stream_sel == 0)
        {
            4
        } else {
            0
        }
    }

    pub(super) fn obs_connected(&self) -> bool {
        self.obs.as_ref().map(|o| o.connected).unwrap_or(false)
    }
}
