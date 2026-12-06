// SPDX-License-Identifier: GPL-3.0-or-later
//! Live: the page shown while you stream.

use super::*;

/// Colour for a lost-frames percentage, on the same steps as the verdict:
/// green under 0.5%, amber under 2%, red from 2%.
pub(super) fn loss_colour(pct: f32) -> Color32 {
    if pct >= 2.0 {
        pal().bad
    } else if pct >= 0.5 {
        theme::pal().amber
    } else {
        theme::pal().success
    }
}

/// One output while live: its name, a line of numbers, and Good or Check.
pub(super) fn output_row(ui: &mut Ui, name: &str, sub: &str, good: bool) {
    ui.add(egui::Separator::default().spacing(10.0));
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(name).color(pal().text));
            ui.label(RichText::new(sub).monospace().size(12.0).color(pal().muted));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if good {
                theme::pill(ui, pal().success, pal().success_bg, "Good");
            } else {
                theme::pill(ui, pal().warn, pal().warn_bg, "Check");
            }
        });
    });
}

impl App {
    /// While live, a notification when the stream gets worse (a few lost
    /// frames, then rough), at most every 5 minutes, so you hear about it in
    /// the game. Never while a test stream is being measured.
    pub(super) fn live_alert(&mut self, ctx: &egui::Context) {
        let Some(l) = &self.live else {
            self.live_alert_level = 0;
            return;
        };
        let level = crate::streamwatch::live_level(l);
        let now = ctx.input(|i| i.time);
        let quiet = now - self.live_alert_at < 300.0;
        let testing = self
            .test_handle
            .as_ref()
            .is_some_and(|h| h.phase() == Phase::Measuring);
        if self.st.live_alerts && level > self.live_alert_level && !quiet && !testing {
            let (title, body) = if l.dropped_pct >= l.enc_skipped_pct.unwrap_or(0.0) {
                (
                    "Your internet is dropping frames",
                    format!(
                        "{:.1}% so far. Viewers may see buffering. Pausing downloads helps.",
                        l.dropped_pct
                    ),
                )
            } else {
                (
                    "The encoder is falling behind",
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

/// The bitrate over time, with the target as a dashed line.
pub(super) fn bitrate_graph(ui: &mut Ui, kbps: &[f32], target: Option<f32>, h: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), egui::Sense::hover());
    let p = ui.painter();
    if kbps.len() < 2 {
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "The graph fills in as you stream",
            egui::FontId::proportional(13.0),
            pal().muted,
        );
        return;
    }
    let top = kbps.iter().cloned().fold(target.unwrap_or(0.0), f32::max) * 1.08;
    let y = |v: f32| rect.max.y - (v / top.max(1.0)) * rect.height();
    let n = kbps.len().max(2);
    let pts: Vec<egui::Pos2> = kbps
        .iter()
        .enumerate()
        .map(|(i, v)| egui::pos2(rect.min.x + i as f32 * rect.width() / (n - 1) as f32, y(*v)))
        .collect();
    let fill = alpha(pal().accent, 16);
    for pair in pts.windows(2) {
        p.add(egui::Shape::convex_polygon(
            vec![
                pair[0],
                pair[1],
                egui::pos2(pair[1].x, rect.max.y),
                egui::pos2(pair[0].x, rect.max.y),
            ],
            fill,
            egui::Stroke::NONE,
        ));
    }
    if let Some(t) = target {
        let ty = y(t);
        let mut x = rect.min.x;
        while x < rect.max.x {
            p.line_segment(
                [egui::pos2(x, ty), egui::pos2((x + 5.0).min(rect.max.x), ty)],
                egui::Stroke::new(1.0, alpha(pal().accent, 140)),
            );
            x += 9.0;
        }
    }
    p.add(egui::Shape::line(pts, egui::Stroke::new(2.0, pal().accent)));
}

impl App {
    /// While you're live: big, calm numbers and plain alerts. Nothing to click.
    pub(super) fn ui_inflight(&mut self, ui: &mut Ui) {
        let Some(l) = self.live.clone() else {
            ui.label(theme::caps("Live · while you stream", 12.0, pal().muted));
            ui.label(
                RichText::new("Not live right now")
                    .size(22.0)
                    .family(theme::title_family())
                    .strong(),
            );
            ui.add_space(6.0);
            theme::card(ui, |ui| {
                ui.label(
                    RichText::new("This page opens by itself when you start streaming in OBS, with your bitrate, lost frames and PC load.")
                        .color(pal().text_soft),
                );
                if let (Some(s), Some(p)) = (self.streams.first(), self.stream_sums.first()) {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "Last stream: {} · {} · {}",
                                history::fmt_time(s.started_at),
                                crate::streamwatch::fmt_duration(p.duration),
                                p.grade
                            ))
                            .color(pal().text),
                        );
                        if outlined(ui, "See the summary").clicked() {
                            self.stream_sel = 0;
                            self.pending_act = Some(NextAct::Screen(Screen::PostFlight));
                        }
                    });
                }
                ui.checkbox(
                    &mut self.st.inflight_auto,
                    "Open this page by itself when I go live",
                );
            });
            return;
        };
        let h: Vec<ReadingPoint> = self.reading_hist.iter().cloned().collect();
        let kbps: Vec<f32> = h.iter().filter_map(|p| p.kbps).collect();
        let target = self
            .obs
            .as_ref()
            .and_then(|o| o.bitrate_kbps)
            .map(|b| b as f32);
        let dropped = l.dropped_pct;
        // From OBS every 5 s while live (the snapshot from before the stream is stale).
        let skipped_now = l.enc_skipped_pct;
        let gpu = h.last().and_then(|p| p.gpu);
        let enc = h.last().and_then(|p| p.enc);
        // One verdict.
        let low_bitrate = match (target, kbps.last()) {
            (Some(t), Some(k)) => *k < t * 0.75,
            _ => false,
        };
        let (verdict, vcol, vline) = if dropped >= 2.0 || skipped_now.unwrap_or(0.0) >= 2.0 {
            (
                "Rough",
                pal().bad,
                "Viewers are seeing stutter. The note below says why.",
            )
        } else if dropped >= 0.5 || skipped_now.unwrap_or(0.0) >= 0.5 || low_bitrate {
            (
                "Watch it",
                theme::pal().amber,
                "A few problems; most viewers won't notice yet.",
            )
        } else {
            (
                "All smooth",
                theme::pal().success,
                "Viewers are getting a clean stream",
            )
        };
        let platforms = if self.st.platforms.is_empty() {
            self.st.platform.name().to_string()
        } else {
            self.st.platforms.join(" + ")
        };
        let game = self.current_game();
        // The LIVE pill and clock, the verdict, and what's live where.
        ui.horizontal(|ui| {
            egui::Frame::NONE
                .fill(alpha(pal().bad, 26))
                .stroke(egui::Stroke::new(1.0, alpha(pal().bad, 150)))
                .corner_radius(egui::CornerRadius::same(99))
                .inner_margin(egui::Margin::symmetric(14, 6))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                        let t = ui.input(|i| i.time) as f32;
                        // The halo breathes in step with the clock: one redraw a second.
                        let pulse = if (t as i64) % 2 == 0 { 1.0 } else { 0.35 };
                        ui.painter().circle_filled(
                            r.center(),
                            4.0 + pulse * 2.0,
                            alpha(pal().bad, (40.0 * (1.0 - pulse)) as u8 + 20),
                        );
                        ui.painter().circle_filled(r.center(), 4.0, pal().bad);
                        ui.label(theme::caps("Live", 12.0, pal().bad));
                        ui.label(
                            RichText::new(crate::streamwatch::fmt_t(l.elapsed))
                                .monospace()
                                .size(15.0)
                                .color(pal().text),
                        );
                    });
                });
            theme::repaint_in(ui.ctx(), 1000);
            ui.label(
                RichText::new(match &game {
                    Some(g) => format!("{g} · {platforms}"),
                    None => platforms.clone(),
                })
                .color(pal().text_soft),
            );
            ui.add_space(8.0);
            theme::pill(ui, vcol, alpha(vcol, 30), verdict);
            ui.label(RichText::new(vline).size(13.0).color(pal().muted));
        });
        ui.add_space(12.0);
        // One plain message when something happened: what, and whose it is.
        let outs: Vec<crate::obs::OutputInfo> = l
            .outputs
            .iter()
            .filter(|o| o.total.unwrap_or(0) > 0)
            .cloned()
            .collect();
        let worst_stream = outs
            .iter()
            .filter(|o| o.label != "Recording" && o.label != "Replay buffer")
            .filter_map(|o| match (o.skipped, o.total) {
                (Some(s), Some(t)) if t > 0 && s > 0 => Some((o, s, s as f32 * 100.0 / t as f32)),
                _ => None,
            })
            .max_by(|a, b| a.2.total_cmp(&b.2));
        let dip = target.and_then(|t| kbps.iter().rposition(|k| *k < t * 0.75));
        let message: Option<(String, String)> = if dropped >= 0.5 {
            let who = worst_stream
                .map(|(o, s, _)| {
                    format!(
                        "{} has dropped {s} frames ({dropped:.1}%).",
                        o.platform_hint
                            .clone()
                            .unwrap_or_else(|| "Your stream".into())
                    )
                })
                .unwrap_or_else(|| format!("Your stream is dropping frames ({dropped:.1}%)."));
            Some((
                who,
                "That's your upload, not your PC. If it keeps happening, lower the bitrate next time or use a cable instead of Wi-Fi.".into(),
            ))
        } else if skipped_now.unwrap_or(0.0) >= 0.5 {
            Some((
                format!("OBS is skipping frames ({:.1}%).", skipped_now.unwrap_or(0.0)),
                "That's your PC: the encoder is falling behind because the game uses the whole GPU. Capping the game's frame rate helps.".into(),
            ))
        } else if let Some(i) = dip {
            let ago = (kbps.len() - i) as f32;
            let steady = kbps
                .iter()
                .rev()
                .take(10)
                .all(|k| target.map(|t| *k >= t * 0.85).unwrap_or(true));
            Some((
                format!(
                    "Your bitrate dipped about {} ago.",
                    crate::streamwatch::fmt_t(ago)
                ),
                if steady {
                    "It's steady again; nothing to do.".into()
                } else {
                    "If it keeps dipping, your upload is struggling: lower the bitrate a little next time.".into()
                },
            ))
        } else {
            None
        };
        if let Some((bold, rest)) = &message {
            egui::Frame::NONE
                .fill(pal().warn_bg)
                .stroke(egui::Stroke::new(1.0, alpha(pal().warn, 130)))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::symmetric(16, 12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(theme::icon(crate::icons::INFO, 15.0).color(pal().warn));
                        ui.label(RichText::new(bold).strong().color(pal().warn));
                        ui.label(RichText::new(rest).color(pal().text_soft));
                    });
                });
            ui.add_space(12.0);
        }
        let steady_word = {
            let recent: Vec<f32> = kbps.iter().rev().take(30).cloned().collect();
            match target {
                _ if recent.len() < 5 => None,
                Some(t) if recent.iter().all(|k| *k >= t * 0.85) => Some(("Steady", pal().success)),
                Some(_) => Some(("Unsteady", pal().warn)),
                None => None,
            }
        };
        let rec = l.rec.clone();
        two_cols(ui, 0.62, |ui, col| {
            if col == 0 {
                theme::card(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(theme::caps("Bitrate, last 10 minutes", 12.0, pal().muted));
                        if let Some((w, c)) = steady_word {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(RichText::new(w).size(13.0).color(c));
                                },
                            );
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                kbps.last()
                                    .map(|k| format!("{k:.0}"))
                                    .unwrap_or_else(|| "–".into()),
                            )
                            .monospace()
                            .size(40.0)
                            .color(pal().text),
                        );
                        ui.label(RichText::new("kbps").size(16.0).color(pal().muted));
                        if let Some(t) = target {
                            ui.label(
                                RichText::new(format!("· target {t:.0}"))
                                    .size(13.0)
                                    .color(pal().muted),
                            );
                        }
                    });
                    egui::Frame::NONE
                        .fill(pal().inset)
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(0, 8))
                        .show(ui, |ui| {
                            bitrate_graph(ui, &kbps, target, 150.0);
                        });
                });
            } else {
                theme::card(ui, |ui| {
                    ui.label(RichText::new("Where it's going").size(16.0).strong());
                    // Read from OBS every 10 s while live. Only outputs that
                    // have sent frames: an idle replay buffer has nothing to show.
                    if outs.is_empty() {
                        theme::small(ui, "OBS will list each stream and recording here.");
                    }
                    for o in &outs {
                        let (d, t) = (o.skipped.unwrap_or(0), o.total.unwrap_or(0));
                        let pct = if t > 0 {
                            d as f32 * 100.0 / t as f32
                        } else {
                            0.0
                        };
                        let is_rec = o.label == "Recording";
                        let name = o.platform_hint.clone().unwrap_or_else(|| o.label.clone());
                        let sub = match (&rec, is_rec) {
                            (Some(r), true) => format!(
                                "{}{}",
                                crate::streamwatch::fmt_t(r.seconds),
                                r.kbps
                                    .map(|k| format!(" · about {:.0} Mbps", k / 1000.0))
                                    .unwrap_or_default()
                            ),
                            _ => format!(
                                "{d} {} · {pct:.2}%",
                                if is_rec { "skipped" } else { "dropped" }
                            ),
                        };
                        output_row(ui, &name, &sub, pct < 0.5);
                    }
                    if let Some(r) = rec.as_ref().filter(|r| r.active && r.paused) {
                        theme::small(
                            ui,
                            format!(
                                "Recording paused at {}",
                                crate::streamwatch::fmt_t(r.seconds)
                            ),
                        );
                    }
                });
            }
        });
        ui.add_space(12.0);
        // The four numbers that say whose problem it is.
        let mut tiles: Vec<(&str, String, bool)> = vec![
            (
                "Dropped (network)",
                format!("{dropped:.2}%"),
                dropped >= 0.5,
            ),
            (
                "Skipped (encoder)",
                skipped_now
                    .map(|v| format!("{v:.2}%"))
                    .unwrap_or_else(|| "–".into()),
                skipped_now.unwrap_or(0.0) >= 0.5,
            ),
        ];
        if let Some(g) = gpu {
            tiles.push(("GPU", format!("{g:.0}%"), g >= 95.0));
        }
        if let Some(e) = enc {
            tiles.push(("Encoder chip", format!("{e:.0}%"), e >= 90.0));
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
            let gap = 12.0;
            ui.spacing_mut().item_spacing.x = gap;
            let n = tiles.len() as f32;
            let w = ((ui.available_width() - gap * (n - 1.0)) / n).max(120.0);
            for (label, value, warn) in &tiles {
                ui.allocate_ui_with_layout(
                    Vec2::new(w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::NONE
                            .fill(pal().card)
                            .stroke(egui::Stroke::new(1.0, pal().border))
                            .corner_radius(egui::CornerRadius::same(12))
                            .inner_margin(egui::Margin::symmetric(16, 12))
                            .show(ui, |ui| {
                                ui.set_width(w - 34.0);
                                ui.label(theme::caps(label, 12.0, pal().muted));
                                ui.label(
                                    RichText::new(value).monospace().size(24.0).color(if *warn {
                                        pal().warn
                                    } else {
                                        pal().text
                                    }),
                                );
                            });
                    },
                );
            }
        });
    }
}
