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

/// One row of the Get started card.
pub(super) fn start_row(ui: &mut Ui, n: usize, s: &StartStep, primary: bool) -> bool {
    let mut clicked = false;
    let border = if primary {
        alpha(pal().accent, 90)
    } else {
        pal().border
    };
    egui::Frame::NONE
        .fill(pal().card)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(14, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(28.0), egui::Sense::hover());
                let c = r.center();
                let p = ui.painter();
                if s.done {
                    p.circle_filled(c, 14.0, pal().success_bg);
                    p.add(egui::Shape::line(
                        vec![
                            egui::pos2(c.x - 5.0, c.y),
                            egui::pos2(c.x - 1.5, c.y + 3.5),
                            egui::pos2(c.x + 5.0, c.y - 3.5),
                        ],
                        egui::Stroke::new(2.0, theme::pal().success),
                    ));
                } else {
                    p.circle_stroke(
                        c,
                        13.0,
                        egui::Stroke::new(
                            1.5,
                            if primary {
                                pal().accent
                            } else {
                                pal().placeholder
                            },
                        ),
                    );
                    p.text(
                        c,
                        egui::Align2::CENTER_CENTER,
                        n.to_string(),
                        egui::FontId::monospace(13.0),
                        if primary { pal().accent } else { pal().muted },
                    );
                }
                ui.vertical(|ui| {
                    ui.label(RichText::new(s.title).strong().color(if s.done {
                        pal().text_soft
                    } else {
                        pal().text
                    }));
                    ui.label(RichText::new(&s.sub).size(12.0).color(pal().muted));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if s.done {
                        ui.label(RichText::new("Done").size(12.0).color(theme::pal().success));
                    } else if primary {
                        clicked = theme::glow_button(ui, s.button).clicked();
                    } else {
                        clicked = outlined(ui, s.button).clicked();
                    }
                });
            });
        });
    clicked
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

    /// Home: the overview. Get started for new users, one plain answer after a test.
    pub(super) fn ui_home(&mut self, ui: &mut Ui) {
        let steps = self.start_steps();
        let all_done = steps.iter().all(|s| s.done);
        let hidden = self.st.hints_seen.iter().any(|h| h == "getstarted_hidden");
        let has_test = self.test.is_some();
        // New users get a heading; the Deck itself leads with the answer.
        if !has_test && self.streams.is_empty() {
            ui.label(
                RichText::new("Welcome to Stream Preflight")
                    .size(22.0)
                    .family(theme::title_family())
                    .strong(),
            );
            ui.add_space(8.0);
        }
        let mut act: Option<HomeAct> = None;
        if !all_done && !hidden {
            let done = steps.iter().filter(|s| s.done).count();
            let first_open = steps.iter().position(|s| !s.done);
            theme::hero_card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(theme::caps("Get started", 12.0, pal().accent));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if quiet_link(ui, "Hide")
                            .on_hover_text("You can still do all of this from the sidebar")
                            .clicked()
                        {
                            self.st.hints_seen.push("getstarted_hidden".into());
                            self.st.save();
                        }
                        ui.label(
                            RichText::new(format!("{done} of 4 done · do them in any order"))
                                .size(12.0)
                                .color(pal().muted),
                        );
                    });
                });
                ui.label(
                    RichText::new("Four quick things, then you'll know if your stream is ready")
                        .size(16.0)
                        .strong(),
                );
                ui.add_space(4.0);
                for (i, s) in steps.iter().enumerate() {
                    if start_row(ui, i + 1, s, Some(i) == first_open) {
                        act = Some(s.act);
                    }
                    if s.act == HomeAct::Games && self.home_games_open {
                        let names: Vec<String> = crate::games::profiles()
                            .iter()
                            .map(|p| p.name.clone())
                            .collect();
                        theme::small(
                            ui,
                            format!(
                                "Tailored advice for: {}. Any other game gets general advice from the test.",
                                names.join(", ")
                            ),
                        );
                    }
                    ui.add_space(4.0);
                }
            });
            ui.add_space(12.0);
        }
        let (imp, opt) = self.open_counts();
        // Lead with the answer once there's anything to say: a test, fixes from the scan, or earlier tests.
        if has_test || (self.obs_connected() && imp + opt > 0) || !self.st.game_memory.is_empty() {
            // Only one card is active: Get started while it's showing.
            self.home_payoff(ui);
            self.home_verdict(ui, all_done || hidden);
            ui.add_space(12.0);
            self.home_panels(ui);
        } else {
            theme::card(ui, |ui| {
                ui.label(theme::caps("What Preflight does", 12.0, pal().muted));
                ui.add_space(4.0);
                ui.columns(3, |c| {
                    for (i, (icon, t, d)) in [
                        (
                            Icon::Test,
                            "Tests before you stream",
                            "Plays alongside your game and measures what viewers would see.",
                        ),
                        (
                            Icon::Fix,
                            "Tells you what to change",
                            "One fix at a time, with where to find it in OBS.",
                        ),
                        (
                            Icon::Live,
                            "Watches while you're live",
                            "Dropped frames, bitrate dips and what caused them.",
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        c[i].horizontal(|ui| {
                            let (r, _) =
                                ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover());
                            ui.painter().rect_filled(
                                r,
                                egui::CornerRadius::same(10),
                                alpha(pal().accent, 20),
                            );
                            paint_icon(ui.painter(), r.center(), icon, pal().accent);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(t).strong());
                                ui.label(RichText::new(d).size(12.0).color(pal().muted));
                            });
                        });
                    }
                });
                ui.add_space(4.0);
                theme::small(
                    ui,
                    "Only reads. Never changes OBS or game settings, never touches anti-cheat, sends nothing unless you choose to.",
                );
            });
            if !self.streams.is_empty() {
                ui.add_space(12.0);
                self.home_last_stream(ui);
            }
        }
        if let Some(a) = act {
            self.home_act(a);
        }
    }

    /// After a retest: what your changes did, before and after.
    pub(super) fn home_payoff(&mut self, ui: &mut Ui) {
        let Some(c) = &self.compare else {
            return;
        };
        let (b, a) = (c.before_score, c.after_score);
        let made = self.fixed.len();
        let (col, bg, head) = if a > b {
            (
                theme::pal().success,
                pal().success_bg,
                "Your changes worked",
            )
        } else if a < b {
            (
                theme::pal().amber,
                pal().warn_bg,
                "It ran less smoothly this time",
            )
        } else {
            (pal().text_soft, pal().inset, "About the same as before")
        };
        let sub = if a < b {
            "Test shows what changed between the two tests.".to_string()
        } else if made > 0 {
            format!(
                "{made} fix{} made since the last test.",
                if made == 1 { "" } else { "es" }
            )
        } else {
            "Compared with your last test.".to_string()
        };
        egui::Frame::NONE
            .fill(bg)
            .stroke(egui::Stroke::new(1.0, alpha(col, 110)))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(18, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(head).strong().size(15.0).color(col));
                        ui.label(RichText::new(sub).size(13.0).color(pal().text_soft));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("How smooth it ran")
                                .size(12.0)
                                .color(pal().text_soft),
                        );
                        ui.label(
                            RichText::new(a.to_string())
                                .monospace()
                                .size(24.0)
                                .color(col),
                        );
                        ui.label(RichText::new("→").size(16.0).color(col));
                        ui.label(
                            RichText::new(b.to_string())
                                .monospace()
                                .size(18.0)
                                .color(pal().muted),
                        );
                    });
                });
            });
        ui.add_space(10.0);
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

    pub(super) fn home_verdict(&mut self, ui: &mut Ui, active: bool) {
        let (imp, opt) = self.open_counts();
        let a = &self.analysis;
        let (smooth, setup) = (a.smoothness, a.setup_shown());
        let head = if setup.is_none() {
            "Connect OBS to check your setup".to_string()
        } else if imp > 0 {
            format!(
                "{imp} thing{} to fix before you go live",
                if imp == 1 { "" } else { "s" }
            )
        } else {
            "Ready to go live".to_string()
        };
        let optional = if opt > 0 {
            format!(
                " {opt} small change{} would make it better.",
                if opt == 1 { "" } else { "s" }
            )
        } else {
            String::new()
        };
        let when = match self.test.as_ref() {
            Some(t) => {
                let game = t.game_running.clone().or_else(|| t.game_guess.clone());
                // Only the verdict's first sentence: the count is in the headline.
                let verdict = a
                    .verdict
                    .split(". ")
                    .next()
                    .unwrap_or("")
                    .trim_end_matches('.');
                format!(
                    "Tested {}{}. {verdict}.{optional}",
                    history::fmt_time(t.started_at),
                    game.map(|g| format!(" with {g}"))
                        .unwrap_or_else(|| " (no game running)".into())
                )
            }
            None => match self
                .current_game()
                .or_else(|| self.analysis.setup.game_name.clone())
            {
                _ if setup.is_none() => "Preflight hasn't read your OBS settings yet.".to_string(),
                Some(g) => format!(
                    "From OBS's settings.{optional} A 2-minute test while you play {g} shows how it really looks."
                ),
                None => format!(
                    "From OBS's settings.{optional} A 2-minute test while you play shows how it really looks."
                ),
            },
        };
        let tested = self.test.is_some();
        let score = self.deck_score();
        let word = match score {
            Some(v) if imp == 0 && v >= 75 => "Ready",
            Some(v) => theme::score_word(v),
            None => "No score yet",
        };
        let mut go: Option<NextAct> = None;
        theme::hero_card_active(ui, active, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(4.0);
                theme::ring(ui, score, word, 132.0).on_hover_text(match (smooth, setup) {
                    (Some(x), Some(y)) => format!(
                        "The weaker of two scores: how smoothly your last test ran ({x}) and your settings ({y})."
                    ),
                    (None, Some(y)) => format!("Your settings: {y} of 100. A test adds how smoothly it runs."),
                    _ => "Connect OBS for a score.".to_string(),
                });
                ui.add_space(24.0);
                ui.vertical(|ui| {
                    ui.label(theme::caps("Your stream right now", 12.0, pal().accent));
                    ui.label(
                        RichText::new(&head)
                            .size(26.0)
                            .family(theme::title_family())
                            .strong(),
                    );
                    ui.add(egui::Label::new(RichText::new(&when).size(14.0).color(pal().text_soft)).wrap());
                    if let (Some(x), Some(y)) = (smooth, setup) {
                        theme::small(ui, format!("How smooth it ran {x} · Your settings {y}"));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let test_word = if tested { "Test again" } else { "Run a 2-minute test" };
                        // The count that matches the headline: what needs fixing, else the optional ones.
                        let fixes_word = match if imp > 0 { imp } else { opt } {
                            0 => None,
                            1 => Some("See the fix".to_string()),
                            n => Some(format!("See the {n} fixes")),
                        };
                        // The main action glows: fixes when something needs fixing, else a test.
                        if imp > 0 {
                            if theme::glow_button(ui, fixes_word.as_deref().unwrap_or("See the fixes")).clicked() {
                                go = Some(NextAct::Step(3));
                            }
                            if theme::secondary(ui, test_word).clicked() {
                                go = Some(NextAct::ArmTest);
                            }
                        } else {
                            if theme::glow_button(ui, test_word).clicked() {
                                go = Some(NextAct::ArmTest);
                            }
                            match fixes_word {
                                Some(f) => {
                                    if theme::secondary(ui, &f).clicked() {
                                        go = Some(NextAct::Step(3));
                                    }
                                }
                                None => {
                                    if theme::secondary(ui, "See your setup").clicked() {
                                        go = Some(NextAct::Screen(Screen::Results));
                                    }
                                }
                            }
                        }
                    });
                });
            });
        });
        if let Some(g) = go {
            self.pending_act = Some(g);
        }
    }

    /// Whether an open, important fix belongs to a Deck tile.
    fn tile_needs_check(&self, tile: &str) -> bool {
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

    /// The four instruments: game, OBS, PC and network. Each opens Your setup.
    pub(super) fn home_tiles(&mut self, ui: &mut Ui) {
        let t = self.test.clone();
        let pill = |check: bool, known: bool| -> Option<(&'static str, bool)> {
            if !known {
                None
            } else if check {
                Some(("Check", false))
            } else {
                Some(("Good", true))
            }
        };
        // Game
        let game = self
            .current_game()
            .or_else(|| t.as_ref().and_then(|t| t.game_running.clone()));
        let (gv, gs) = match (t.as_ref().and_then(|t| t.game_fps), &game) {
            (Some(f), Some(g)) => (format!("{f:.0} fps"), format!("{g} · last test")),
            (Some(f), None) => (format!("{f:.0} fps"), "Last test".to_string()),
            (None, Some(g)) => (g.clone(), "No FPS reading yet".to_string()),
            (None, None) => (
                "No game".to_string(),
                "Start one and Preflight spots it".to_string(),
            ),
        };
        // OBS
        let o = self.obs.clone().filter(|o| o.connected);
        let (ov, os) = match &o {
            Some(o) => (
                o.bitrate_kbps
                    .map(|b| format!("{b} kbps"))
                    .unwrap_or_else(|| "Connected".into()),
                [o.encoder_kind.as_str(), o.preset.as_str()]
                    .iter()
                    .filter(|x| !x.is_empty())
                    .map(|x| {
                        if x.starts_with('p') && x.len() == 2 {
                            format!("preset {}", x.to_uppercase())
                        } else {
                            x.to_string()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" · "),
            ),
            None => (
                "Not connected".into(),
                "Connect to read your settings".into(),
            ),
        };
        // PC: the last test, else the live reading.
        let (pv, ps) = match t.as_ref() {
            Some(t) => (
                t.gpu_avg
                    .map(|g| format!("GPU {g:.0}%"))
                    .unwrap_or_else(|| format!("CPU {:.0}%", t.cpu_avg)),
                {
                    let room = if t.gpu_avg.unwrap_or(0.0) >= 92.0 || t.cpu_avg >= 85.0 {
                        "little headroom"
                    } else {
                        "plenty of headroom"
                    };
                    if t.gpu_avg.is_some() {
                        format!("CPU {:.0}% · {room}", t.cpu_avg)
                    } else {
                        format!("Test average · {room}")
                    }
                },
            ),
            None => (
                self.hw
                    .as_ref()
                    .and_then(|h| h.main_gpu().map(|g| g.name.clone()))
                    .filter(|g| !g.is_empty())
                    .unwrap_or_else(|| "Not tested".into()),
                "A test measures how busy it gets".to_string(),
            ),
        };
        // Network
        let n = self.net.clone().filter(|n| n.ok);
        let (nv, ns) = match &n {
            Some(n) => (
                format!("{:.0} Mbps up", n.avg_mbps),
                format!("Tested {}", history::fmt_time(n.tested_at)),
            ),
            None => (
                "Not tested".into(),
                "Upload is checked with your scan".into(),
            ),
        };
        let tiles = [
            (
                "Game",
                pill(self.tile_needs_check("game"), t.is_some() && game.is_some()),
                gv,
                gs,
            ),
            (
                "OBS",
                pill(self.tile_needs_check("obs"), o.is_some()),
                ov,
                os,
            ),
            ("PC", pill(self.tile_needs_check("pc"), t.is_some()), pv, ps),
            (
                "Network",
                pill(self.tile_needs_check("network"), n.is_some()),
                nv,
                ns,
            ),
        ];
        let mut open = false;
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
            let gap = 12.0;
            ui.spacing_mut().item_spacing.x = gap;
            let w = ((ui.available_width() - gap * 3.0) / 4.0).max(150.0);
            for (label, p, v, sub) in &tiles {
                if theme::instrument_tile(ui, w, label, *p, v, sub)
                    .on_hover_text("See your setup")
                    .clicked()
                {
                    open = true;
                }
            }
        });
        if open {
            self.pending_act = Some(NextAct::Screen(Screen::Results));
        }
    }

    pub(super) fn home_panels(&mut self, ui: &mut Ui) {
        self.home_tiles(ui);
        ui.add_space(12.0);
        let fixes: Vec<Issue> = fix_order(&self.analysis.issues, &self.st.kept_issues)
            .into_iter()
            .filter(|i| !self.fixed.contains(&i.id))
            .collect();
        let mut go: Option<NextAct> = None;
        let has_stream = !self.streams.is_empty();
        let body = |this: &mut Self, ui: &mut Ui, go: &mut Option<NextAct>| {
            theme::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Fix next").size(16.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !fixes.is_empty() && quiet_link(ui, "All fixes").clicked() {
                            *go = Some(NextAct::Step(3));
                        }
                    });
                });
                if fixes.is_empty() {
                    ui.label(RichText::new("Nothing to change.").color(pal().text_soft));
                }
                for (n, i) in fixes.iter().take(3).enumerate() {
                    ui.separator();
                    let col = if analysis::is_optional(i) {
                        pal().muted
                    } else {
                        theme::pal().amber
                    };
                    let menu = i
                        .options
                        .iter()
                        .find(|o| o.suggested)
                        .or(i.options.first())
                        .map(|o| o.menu.clone())
                        .unwrap_or_default();
                    let r = ui.horizontal(|ui| {
                        let (d, _) =
                            ui.allocate_exact_size(Vec2::splat(26.0), egui::Sense::hover());
                        ui.painter()
                            .circle_stroke(d.center(), 11.0, egui::Stroke::new(1.2, col));
                        ui.painter().text(
                            d.center(),
                            egui::Align2::CENTER_CENTER,
                            (n + 1).to_string(),
                            egui::FontId::proportional(13.0),
                            col,
                        );
                        let impact = analysis::impact_of(&i.id);
                        let right = ui
                            .painter()
                            .layout_no_wrap(
                                impact.to_string(),
                                egui::FontId::proportional(13.0),
                                col,
                            )
                            .size()
                            .x
                            + 16.0;
                        ui.vertical(|ui| {
                            ui.set_max_width((ui.available_width() - right).max(120.0));
                            ui.add(
                                egui::Label::new(
                                    RichText::new(analysis::goal_of(&i.id).unwrap_or(&i.title))
                                        .color(pal().text),
                                )
                                .truncate(),
                            );
                            if !menu.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&menu)
                                            .monospace()
                                            .size(12.0)
                                            .color(pal().muted),
                                    )
                                    .truncate(),
                                );
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(impact).size(13.0).color(col));
                        });
                    });
                    if ui
                        .interact(
                            r.response.rect,
                            egui::Id::unique(("homefix", &i.id)),
                            egui::Sense::click(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        *go = Some(NextAct::Step(3));
                    }
                }
                if fixes.len() > 3 {
                    theme::small(ui, format!("Plus {} more", fixes.len() - 3));
                }
            });
            let _ = this;
        };
        if has_stream {
            ui.columns(2, |c| {
                body(self, &mut c[0], &mut go);
                self.home_last_stream(&mut c[1]);
            });
        } else {
            body(self, ui, &mut go);
        }
        if let Some(g) = go {
            self.pending_act = Some(g);
        }
    }

    pub(super) fn home_last_stream(&mut self, ui: &mut Ui) {
        let (Some(s), Some(p)) = (self.streams.first(), self.stream_sums.first()) else {
            return;
        };
        let started = s.started_at;
        let mut open = false;
        theme::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Last stream").size(16.0).strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if quiet_link(ui, "History").clicked() {
                        open = true;
                    }
                    ui.label(
                        RichText::new(format!(
                            "{} · {}",
                            history::fmt_time(started),
                            crate::streamwatch::fmt_duration(p.duration)
                        ))
                        .size(12.0)
                        .color(pal().muted),
                    );
                });
            });
            ui.label(
                RichText::new(&p.grade)
                    .strong()
                    .color(grade_color(p.grade_level)),
            );
            if p.kbps_series.len() > 2 {
                egui::Frame::NONE
                    .fill(pal().inset)
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        let w = ui.available_width();
                        theme::sparkline(ui, &p.kbps_series, w, 40.0, pal().accent);
                    });
            }
            let dips = p.moments.len();
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(format!("{:.2}%", p.net_frac * 100.0)).monospace());
                ui.label(RichText::new("dropped").color(pal().text_soft));
                ui.add_space(10.0);
                ui.label(RichText::new(format!("{:.0}", p.avg_kbps)).monospace());
                ui.label(RichText::new("kbps average").color(pal().text_soft));
                if dips > 0 {
                    ui.add_space(10.0);
                    ui.label(RichText::new(dips.to_string()).monospace());
                    ui.label(
                        RichText::new(if dips == 1 {
                            "moment to look at"
                        } else {
                            "moments to look at"
                        })
                        .color(pal().text_soft),
                    );
                }
            });
            if let Some(r) = &p.recording {
                theme::small(ui, r);
            }
        });
        if open {
            self.stream_sel = 0;
            self.pending_act = Some(NextAct::Screen(Screen::PostFlight));
        }
    }
}
