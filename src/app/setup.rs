// SPDX-License-Identifier: GPL-3.0-or-later
//! The Connect OBS and How you stream pages (opened from Get started).

use super::*;

pub(super) fn choice_tile(ui: &mut Ui, on: bool, title: &str, desc: &str) -> bool {
    egui::Frame::NONE
        .fill(if on { pal().accent_bg } else { pal().inset })
        .stroke(egui::Stroke::new(
            2.0,
            if on { pal().accent } else { pal().border },
        ))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(RichText::new(title).strong());
                if !desc.is_empty() {
                    ui.label(RichText::new(desc).size(12.0).color(pal().muted));
                }
            });
        })
        .response
        .interact(egui::Sense::click())
        .clicked()
}

impl App {
    /// One page, opened from a Get started step on Home: Connect OBS or How you stream.
    pub(super) fn ui_setup(&mut self, ui: &mut Ui, ctx: &egui::Context) {
        let connect_page = self.setup_page == SetupPage::ConnectObs;
        ui.horizontal(|ui| {
            draw_logo(ui, 34.0);
            ui.label(theme::caps("Stream Preflight", 16.0, pal().text));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Help and Settings are top right on every screen, this one too.
                self.ui_top_right(ui);
            });
        });
        ui.add_space(28.0);
        let mut finish = false;
        theme::hero_card(ui, |ui| {
            ui.label(theme::caps("Get started", 12.0, pal().accent));
            match self.setup_page {
                SetupPage::ConnectObs => {
                    self.ui_connect_guide(ui, ctx);
                    egui::CollapsingHeader::new("OBS runs on another PC (two-PC setup)").id_salt("setup-remote").show(ui, |ui| {
                        theme::small(ui, "Type that PC's address, and Preflight reads OBS there. You can pair the two PCs later in Settings.");
                        ui.horizontal(|ui| {
                            ui.label("Address");
                            if ui.add(egui::TextEdit::singleline(&mut self.st.obs_host).desired_width(200.0)).changed()
                                && !crate::twopc::is_local_host(&self.st.obs_host) {
                                    self.st.pc_role = "gaming".into();
                                    self.st.two_pc_asked = true;
                                }
                        });
                    });
                }
                SetupPage::HowYouStream => {
                    ui.label(
                        RichText::new("How do you stream?")
                            .size(22.0)
                            .family(theme::title_family())
                            .strong(),
                    );
                    ui.label(RichText::new("What matters most?").strong());
                    let mut picked: Option<Style> = None;
                    let cur = self.st.style;
                    ui.columns(3, |cols| {
                        for (i, (st, line)) in STYLE_LINES.into_iter().enumerate() {
                            let title = if st == Style::Balanced {
                                format!("{} · most people", style_label(st))
                            } else {
                                style_label(st).to_string()
                            };
                            if choice_tile(&mut cols[i], cur == st, &title, line) && cur != st {
                                picked = Some(st);
                            }
                        }
                    });
                    if let Some(st) = picked {
                        self.st.apply_style(st);
                        self.st.default_style = st;
                    }
                    ui.label(RichText::new("Where do you stream?").strong());
                    ui.horizontal(|ui| {
                        for name in ["Twitch", "YouTube", "Kick"] {
                            let mut on = self.st.platforms.iter().any(|p| p == name)
                                || (self.st.platforms.is_empty()
                                    && self.st.platform.name() == name);
                            if ui.checkbox(&mut on, name).changed() {
                                if self.st.platforms.is_empty() {
                                    self.st.platforms.push(self.st.platform.name().to_string());
                                }
                                self.st.platforms.retain(|p| p != name);
                                if on {
                                    self.st.platforms.push(name.to_string());
                                }
                                if let Some(first) = self.st.platforms.first() {
                                    self.st.platform = match first.as_str() {
                                        "YouTube" => Platform::YouTube,
                                        "Kick" => Platform::Kick,
                                        _ => Platform::Twitch,
                                    };
                                }
                            }
                        }
                    });
                    theme::small(
                        ui,
                        "Each game can have its own style later: change it from the bar at the top while that game is picked.",
                    );
                }
            }
        });
        ui.add_space(20.0);
        egui::Frame::NONE.fill(pal().card).stroke(egui::Stroke::new(1.0, pal().border)).corner_radius(egui::CornerRadius::same(16)).inner_margin(egui::Margin::symmetric(18, 10)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if outlined(ui, "Back to Home").clicked() {
                    self.screen = Screen::Home;
                }
                ui.label(RichText::new(if connect_page { "No OBS yet? You can connect it later." } else { "You can change all of this later from the bar at the top or in Settings." }).size(12.0).color(pal().muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::glow_button(ui, "Done").clicked() {
                        finish = true;
                    }
                });
            });
        });
        if finish {
            if self.st.obs_remember_password && !self.password.is_empty() {
                crate::config::save_secret(&self.password);
            }
            if !connect_page && !self.st.hints_seen.iter().any(|h| h == "picked_style") {
                self.st.hints_seen.push("picked_style".into());
            }
            // Back to Home; the Get started card ticks the step off by itself.
            self.st.save();
            self.screen = Screen::Home;
            self.start_poll(ctx);
        }
    }
}
