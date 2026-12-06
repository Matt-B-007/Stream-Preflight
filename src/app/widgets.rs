// SPDX-License-Identifier: GPL-3.0-or-later
//! Small drawing helpers shared by every screen.

use super::*;

/// Plain-English meanings for terms that appear in fixes.
pub(super) const GLOSSARY: &[(&str, &str)] = &[
    (
        "bitrate",
        "How much data your stream sends each second, in kbps. Higher looks better but needs more upload speed.",
    ),
    (
        "kbps",
        "Kilobits per second: how bitrate is measured. 6000 kbps is 6 Mbps.",
    ),
    (
        "encoder",
        "The part that compresses your video so it can be streamed. It can run on your graphics card (fast) or your CPU (x264).",
    ),
    (
        "nvenc",
        "NVIDIA's video encoder, a separate chip on GeForce cards. It encodes your stream without slowing the game much.",
    ),
    (
        "x264",
        "A software encoder that runs on your CPU. Good quality, but it competes with your game for the CPU.",
    ),
    (
        "cbr",
        "Constant bitrate: the stream sends the same amount of data every second. What Twitch, YouTube and Kick expect.",
    ),
    (
        "vbr",
        "Variable bitrate: the bitrate rises in busy scenes. Good for recordings, risky for live streams.",
    ),
    (
        "keyframe",
        "A full picture in the video. Viewers can only start watching at a keyframe. Every 2 seconds is standard.",
    ),
    (
        "preset",
        "How hard the encoder works on each frame. Slower presets (like P5) look better but take more work.",
    ),
    (
        "db",
        "Decibels: how loudness is measured. 6 dB quieter sounds about half as loud.",
    ),
    (
        "fps",
        "Frames per second: how many pictures per second the game or stream shows.",
    ),
    (
        "downscale",
        "Shrinking the picture from your screen size to your stream size.",
    ),
    (
        "enhanced broadcasting",
        "A Twitch/YouTube feature where your PC encodes several quality versions of the stream at once.",
    ),
    (
        "replay buffer",
        "OBS keeps the last few minutes in memory so you can save a clip after something happens.",
    ),
    (
        "rate control",
        "How the encoder decides how much data to use. CBR is the right choice for streaming.",
    ),
    (
        "dlss",
        "NVIDIA's upscaling: the game renders smaller and sharpens it, which frees up your GPU.",
    ),
    (
        "fsr",
        "AMD's upscaling (works on most cards): the game renders smaller and sharpens it, which frees up your GPU.",
    ),
];

/// Small chips under a fix for terms it uses; hover to see what they mean.
pub(super) fn glossary_chips(ui: &mut Ui, text: &str) {
    let l = text.to_lowercase();
    let found: Vec<&(&str, &str)> = GLOSSARY
        .iter()
        .filter(|(k, _)| {
            let k = *k;
            l.match_indices(k).any(|(i, _)| {
                let before = l[..i]
                    .chars()
                    .last()
                    .map(|c| !c.is_alphanumeric())
                    .unwrap_or(true);
                let after = l[i + k.len()..]
                    .chars()
                    .next()
                    .map(|c| !c.is_alphanumeric() || k == "keyframe")
                    .unwrap_or(true);
                before && after
            })
        })
        .collect();
    if found.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new("What do these mean?")
                .size(12.0)
                .color(pal().muted),
        );
        for (k, d) in found {
            let label = match *k {
                "db" => "dB".to_string(),
                "kbps" => "kbps".to_string(),
                "nvenc" | "cbr" | "vbr" | "fps" | "dlss" | "fsr" => k.to_uppercase(),
                other => other.to_string(),
            };
            ui.add(
                egui::Label::new(
                    RichText::new(format!("{label} ?"))
                        .size(12.0)
                        .color(pal().info)
                        .underline(),
                )
                .sense(egui::Sense::hover()),
            )
            .on_hover_text(*d);
        }
    });
}

/// An outlined button: clickable, but not the main action (only the Next bar is lime).
pub(super) fn outlined(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).color(pal().text).size(14.0))
            .fill(Color32::TRANSPARENT)
            .stroke(egui::Stroke::new(1.0, pal().placeholder))
            .corner_radius(egui::CornerRadius::same(8))
            .min_size(Vec2::new(0.0, 32.0)),
    )
}

/// The same Keep / Change / Optional / Kept label everywhere a fix appears.
pub(super) fn tag_pill(ui: &mut Ui, t: analysis::Tag) {
    let (label, fg, bg) = match t {
        analysis::Tag::Keep => ("Keep", pal().success, pal().success_bg),
        analysis::Tag::Change => ("Change", pal().warn, pal().warn_bg),
        analysis::Tag::Optional => ("Optional", pal().text_soft, pal().control),
        analysis::Tag::Kept => ("Kept", pal().muted, pal().control),
        analysis::Tag::Unknown => ("Unknown", pal().muted, pal().control),
    };
    theme::pill(ui, fg, bg, label);
}

/// "2 to fix and 6 optional", always the same wording.
pub(super) fn count_words(imp: usize, opt: usize) -> String {
    match (imp, opt) {
        (0, 0) => "nothing to fix".into(),
        (i, 0) => format!("{i} to fix"),
        (0, o) => format!("{o} optional"),
        (i, o) => format!("{i} to fix and {o} optional"),
    }
}

pub(super) fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) if !s.starts_with("GPU") && !s.starts_with("OBS") && !s.starts_with("CPU") => {
            format!("{}{}", f.to_lowercase(), c.as_str())
        }
        Some(_) => s.to_string(),
        None => String::new(),
    }
}

/// A small action ("Dismiss", "This looks wrong"): a quiet button, not an
/// underlined link, so actions and navigation look different.
pub(super) fn link_small(ui: &mut Ui, text: &str) -> bool {
    small_btn(ui, text).clicked()
}

/// One compact Go-live row: pill, title, detail, optional action button.
pub(super) fn go_row(
    ui: &mut Ui,
    s: Status,
    label: &str,
    title: &str,
    detail: &str,
    button: Option<&str>,
    mut on_click: impl FnMut(),
) {
    egui::Frame::NONE
        .fill(pal().inset)
        .stroke(egui::Stroke::new(1.0, pal().border))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                theme::status_pill(ui, s, label);
                ui.label(RichText::new(title).strong());
                ui.label(RichText::new(detail).size(12.0).color(pal().muted));
                if let Some(b) = button {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if small_btn(ui, b).clicked() {
                            on_click();
                        }
                    });
                }
            });
        });
    ui.add_space(4.0);
}

/// A row the user ticks themselves. Returns true when clicked.
pub(super) fn go_tick_row(ui: &mut Ui, done: bool, title: &str) -> bool {
    let r = egui::Frame::NONE
        .fill(if done { pal().success_bg } else { pal().inset })
        .stroke(egui::Stroke::new(
            1.0,
            if done {
                alpha(pal().success, 110)
            } else {
                pal().border_strong
            },
        ))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if done {
                    theme::status_pill(ui, Status::Ok, "Done");
                } else {
                    theme::pill(ui, pal().text, pal().control, "Tick");
                }
                ui.label(RichText::new(title).strong().color(if done {
                    pal().text_soft
                } else {
                    pal().text
                }));
            });
        })
        .response
        .interact(egui::Sense::click());
    ui.add_space(4.0);
    r.clicked()
}

pub(super) fn status_row(ui: &mut Ui, s: Status, label: &str, title: &str, detail: &str) {
    theme::inset(ui, |ui| {
        ui.horizontal(|ui| {
            theme::status_pill(ui, s, label);
            ui.vertical(|ui| {
                ui.label(RichText::new(title).strong());
                if !detail.is_empty() {
                    theme::muted(ui, detail);
                }
            });
        });
    });
}

pub(super) fn load_tex(
    ctx: &egui::Context,
    path: &std::path::Path,
    name: &str,
) -> Option<egui::TextureHandle> {
    let img = image::open(path).ok()?.to_rgb8();
    let (w, h) = img.dimensions();
    let ci = egui::ColorImage::from_rgb([w as usize, h as usize], img.as_raw());
    Some(ctx.load_texture(name, ci, egui::TextureOptions::LINEAR))
}

pub(super) fn grade_color(level: u8) -> Color32 {
    match level {
        0 | 1 => pal().success,
        2 => pal().warn,
        _ => pal().bad,
    }
}

pub(super) fn style_label(s: Style) -> &'static str {
    match s {
        Style::Competitive => "Competitive",
        Style::Balanced => "Balanced",
        Style::Cinematic => "Cinematic",
        Style::Custom => "Custom",
    }
}

/// One line on what each style favours, the same on Get started and in Settings.
pub(super) const STYLE_LINES: [(Style, &str); 3] = [
    (
        Style::Competitive,
        "Highest frame rate. Lowers graphics first.",
    ),
    (
        Style::Balanced,
        "Smooth game and a clean stream. Upscaling first.",
    ),
    (
        Style::Cinematic,
        "Best-looking game. Caps the frame rate first.",
    ),
];

/// The app logo: a paper plane over a check mark.
pub(super) fn draw_logo(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    let p = ui.painter();
    let s = size / 128.0;
    let at = |x: f32, y: f32| egui::pos2(rect.min.x + x * s, rect.min.y + y * s);
    p.rect_filled(
        rect,
        egui::CornerRadius::same((28.0 * s) as u8),
        pal().control,
    );
    p.add(egui::Shape::convex_polygon(
        vec![
            at(40.0, 62.0),
            at(100.0, 32.0),
            at(80.0, 78.0),
            at(70.0, 64.0),
        ],
        pal().accent,
        egui::Stroke::NONE,
    ));
    p.add(egui::Shape::line(
        vec![at(30.0, 92.0), at(54.0, 114.0), at(104.0, 66.0)],
        egui::Stroke::new(10.0 * s, pal().accent),
    ));
}

/// The small "DO THIS NEXT" label over a step's title.
pub(super) fn do_next_label(ui: &mut Ui) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
        ui.painter()
            .rect_filled(r, egui::CornerRadius::same(2), pal().accent);
        ui.label(theme::caps("Do this next", 12.0, pal().accent));
    });
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Tick {
    /// Not yet, and not being watched yet.
    Wait,
    /// Preflight is watching for this right now.
    Watch,
    Done,
    /// Needs fixing before the test.
    Warn,
    /// Worth knowing.
    Info,
}

/// One checklist line: a circle that ticks itself, the text, a note, and any buttons.
pub(super) fn tick_row(ui: &mut Ui, state: Tick, text: &str, sub: &str, add: impl FnOnce(&mut Ui)) {
    egui::Frame::NONE
        .fill(pal().card)
        .stroke(egui::Stroke::new(
            1.0,
            if state == Tick::Warn {
                pal().warn
            } else {
                alpha(pal().text, 14)
            },
        ))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
                let c = r.center();
                let p = ui.painter();
                match state {
                    Tick::Done => {
                        p.circle_filled(c, 10.5, pal().success_bg);
                        p.add(egui::Shape::line(
                            vec![
                                egui::pos2(c.x - 4.5, c.y),
                                egui::pos2(c.x - 1.0, c.y + 3.5),
                                egui::pos2(c.x + 5.0, c.y - 3.5),
                            ],
                            egui::Stroke::new(2.4, pal().success),
                        ));
                    }
                    Tick::Watch => {
                        // "Watching": a still arc, so the page doesn't redraw while it waits.
                        let pts: Vec<egui::Pos2> = (0..=20)
                            .map(|k| {
                                let a = -std::f32::consts::FRAC_PI_2 + k as f32 / 20.0 * 4.2;
                                egui::pos2(c.x + 9.5 * a.cos(), c.y + 9.5 * a.sin())
                            })
                            .collect();
                        p.circle_stroke(c, 9.5, egui::Stroke::new(2.0, pal().border_strong));
                        p.add(egui::Shape::line(pts, egui::Stroke::new(2.0, pal().accent)));
                    }
                    Tick::Wait => {
                        for k in 0..12 {
                            let a0 = k as f32 / 12.0 * std::f32::consts::TAU;
                            let a1 = a0 + 0.28;
                            p.line_segment(
                                [
                                    egui::pos2(c.x + 9.5 * a0.cos(), c.y + 9.5 * a0.sin()),
                                    egui::pos2(c.x + 9.5 * a1.cos(), c.y + 9.5 * a1.sin()),
                                ],
                                egui::Stroke::new(1.8, pal().placeholder),
                            );
                        }
                    }
                    Tick::Warn => {
                        p.circle_filled(c, 10.5, pal().warn_bg);
                        p.text(
                            c,
                            egui::Align2::CENTER_CENTER,
                            "!",
                            egui::FontId::proportional(15.0),
                            pal().warn,
                        );
                    }
                    Tick::Info => {
                        p.circle_filled(c, 10.5, alpha(pal().info, 40));
                        p.text(
                            c,
                            egui::Align2::CENTER_CENTER,
                            "i",
                            egui::FontId::proportional(14.0),
                            pal().info,
                        );
                    }
                }
                // Leave room on the right for "Watching…" and a button, so long text wraps.
                let text_w = (ui.available_width() - 260.0).max(200.0);
                ui.vertical(|ui| {
                    ui.set_max_width(text_w);
                    ui.add(
                        egui::Label::new(RichText::new(text).color(if state == Tick::Done {
                            pal().text_soft
                        } else {
                            pal().text
                        }))
                        .wrap(),
                    );
                    if !sub.is_empty() {
                        ui.add(
                            egui::Label::new(RichText::new(sub).size(12.0).color(pal().muted))
                                .wrap(),
                        );
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if state == Tick::Done {
                        ui.label(RichText::new("Done").size(12.0).color(pal().success));
                    } else if state == Tick::Watch {
                        ui.label(RichText::new("Watching…").size(12.0).color(pal().muted));
                    }
                    add(ui);
                });
            });
        });
    ui.add_space(6.0);
}

#[derive(Clone, Default)]
pub(super) struct ReadingPoint {
    pub(super) gpu: Option<f32>,
    pub(super) enc: Option<f32>,
    pub(super) kbps: Option<f32>,
    pub(super) skipped: Option<f32>,
}

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Home,
    Test,
    Fix,
    Live,
    History,
    Setup,
}

#[derive(Clone, Copy)]
pub(super) enum Badge {
    None,
    Count(usize),
    Tick,
    Dot(Color32),
}

/// Draws one of the sidebar's line icons centred on `c`.
pub(super) fn paint_icon(p: &egui::Painter, c: egui::Pos2, icon: Icon, col: Color32) {
    let s = egui::Stroke::new(1.7, col);
    let pt = |x: f32, y: f32| egui::pos2(c.x + x, c.y + y);
    let line = |pts: Vec<egui::Pos2>| egui::Shape::line(pts, s);
    let arc = |cx: f32, cy: f32, r: f32, a0: f32, a1: f32| {
        let n = 16;
        egui::Shape::line(
            (0..=n)
                .map(|k| {
                    let a = (a0 + (a1 - a0) * k as f32 / n as f32).to_radians();
                    pt(cx + r * a.cos(), cy + r * a.sin())
                })
                .collect(),
            s,
        )
    };
    match icon {
        Icon::Home => {
            p.add(line(vec![pt(-9.0, -1.0), pt(0.0, -8.5), pt(9.0, -1.0)]));
            p.add(line(vec![
                pt(-6.5, -3.0),
                pt(-6.5, 8.0),
                pt(6.5, 8.0),
                pt(6.5, -3.0),
            ]));
            p.add(line(vec![
                pt(-2.0, 8.0),
                pt(-2.0, 3.0),
                pt(2.0, 3.0),
                pt(2.0, 8.0),
            ]));
        }
        Icon::Test => {
            p.add(arc(0.0, 1.5, 8.0, 0.0, 360.0));
            p.add(line(vec![pt(0.0, 1.5), pt(0.0, -3.0)]));
            p.add(line(vec![pt(0.0, 1.5), pt(3.0, 3.5)]));
            p.add(line(vec![pt(-2.5, -9.0), pt(2.5, -9.0)]));
        }
        Icon::Fix => {
            p.add(line(vec![pt(-7.0, 7.0), pt(1.0, -1.0)]));
            p.add(arc(4.0, -4.0, 4.5, 90.0, 360.0));
        }
        Icon::Live => {
            p.circle_filled(c, 2.2, col);
            p.add(arc(0.0, 0.0, 5.5, 135.0, 225.0));
            p.add(arc(0.0, 0.0, 5.5, -45.0, 45.0));
            p.add(arc(0.0, 0.0, 9.0, 135.0, 225.0));
            p.add(arc(0.0, 0.0, 9.0, -45.0, 45.0));
        }
        Icon::History => {
            p.add(arc(0.0, 0.0, 8.5, 0.0, 360.0));
            p.add(line(vec![pt(0.0, -4.5), pt(0.0, 0.0), pt(3.0, 2.0)]));
        }
        Icon::Setup => {
            // Three sliders.
            for (y, k) in [(-5.0, -3.0), (0.0, 3.0), (5.0, -1.0)] {
                p.add(line(vec![pt(-8.0, y), pt(8.0, y)]));
                p.circle_filled(pt(k, y), 2.3, col);
            }
        }
    }
}

pub(super) fn quiet_link(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            RichText::new(text)
                .size(14.0)
                .color(pal().text_soft)
                .underline(),
        )
        .frame(false),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A one-line banner: a coloured dot, the message (details on hover), and one button.
pub(super) fn slim_banner(
    ui: &mut Ui,
    col: Color32,
    text: &str,
    detail: &str,
    button: &str,
    clicked: &mut bool,
) {
    egui::Frame::NONE
        .fill(alpha(col, 24))
        .stroke(egui::Stroke::new(1.0, alpha(col, 120)))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin {
            left: 14,
            right: 8,
            top: 6,
            bottom: 6,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, col);
                ui.label(RichText::new(text).color(pal().text))
                    .on_hover_text(detail);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if outlined(ui, button).clicked() {
                        *clicked = true;
                    }
                });
            });
        });
}

/// A dialog on a dimmed backdrop: nothing behind it can be clicked, it never
/// grows taller than the window (the content scrolls instead), and Escape asks
/// to close it. Returns what `add` returned, and whether to close.
pub(super) fn modal<R>(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    width: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> (R, bool) {
    let screen = ctx.content_rect();
    let r = egui::Modal::new(egui::Id::unique(id)).show(ctx, |ui| {
        ui.set_width(width.min(screen.width() - 64.0));
        ui.label(RichText::new(title).size(16.0).strong());
        ui.add_space(4.0);
        // As tall as its content, up to the window's height; then it scrolls.
        let max_h = (screen.height() - 140.0).max(200.0);
        egui::ScrollArea::vertical()
            .max_height(max_h)
            .min_scrolled_height(max_h)
            .show(ui, add)
            .inner
    });
    // Escape closes it. A click outside doesn't: that would throw away what
    // was typed into a report by accident.
    let close = r.is_top_modal && ctx.input(|i| i.key_pressed(egui::Key::Escape));
    (r.inner, close)
}

/// A compact button for inside a row of text. (egui's own small button drops
/// its padding, which squashed it to a sliver with this app's spacing.)
pub(super) fn small_btn(ui: &mut Ui, text: impl Into<String>) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text.into()).size(12.0)).min_size(Vec2::new(0.0, 26.0)))
}

/// A checkbox that, while it can't be used, shows what will actually happen
/// (`off_value`) instead of the saved setting, and says why on hover.
/// Returns true when the user changed it.
pub(super) fn checkbox_if(
    ui: &mut Ui,
    enabled: bool,
    value: &mut bool,
    off_value: bool,
    label: &str,
    why_off: &str,
) -> bool {
    if enabled {
        ui.checkbox(value, label).changed()
    } else {
        let mut shown = off_value;
        ui.add_enabled(false, egui::Checkbox::new(&mut shown, label))
            .on_disabled_hover_text(why_off);
        false
    }
}

/// Two columns, the left one `frac` of the width; stacked in a narrow window.
/// `f` is called once per column with its index (0 left, 1 right).
pub(super) fn two_cols(ui: &mut Ui, frac: f32, mut f: impl FnMut(&mut Ui, usize)) {
    let w = ui.available_width();
    if w < 820.0 {
        f(ui, 0);
        ui.add_space(12.0);
        f(ui, 1);
        return;
    }
    let gap = 16.0;
    let lw = ((w - gap) * frac).floor();
    let rw = w - gap - lw;
    let normal = ui.spacing().item_spacing.x;
    ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (i, cw) in [(0usize, lw), (1, rw)] {
            ui.allocate_ui_with_layout(
                Vec2::new(cw, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = normal;
                    ui.set_width(cw);
                    f(ui, i);
                },
            );
        }
    });
}

/// A live reading tile: label, big number, a thin bar and a word for it.
pub(super) fn meter_tile(
    ui: &mut Ui,
    w: f32,
    label: &str,
    value: &str,
    frac: Option<f32>,
    word: &str,
    good: bool,
) {
    let col = if good { pal().success } else { pal().warn };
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
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.label(theme::caps(label, 12.0, pal().muted));
                    ui.label(
                        RichText::new(value)
                            .monospace()
                            .size(24.0)
                            .color(pal().text),
                    );
                    let (r, _) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 4.0),
                        egui::Sense::hover(),
                    );
                    ui.painter()
                        .rect_filled(r, egui::CornerRadius::same(2), alpha(pal().text, 18));
                    if let Some(f) = frac {
                        let mut fr = r;
                        fr.set_width(r.width() * f.clamp(0.0, 1.0));
                        ui.painter()
                            .rect_filled(fr, egui::CornerRadius::same(2), col);
                    }
                    ui.label(RichText::new(word).size(12.0).color(col));
                })
                .response
                .widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Label,
                        true,
                        format!("{label}: {value}, {word}"),
                    )
                });
        },
    );
}

/// A checklist line: a ticked circle when done, a dashed one while waiting.
pub(super) fn check_line(ui: &mut Ui, done: bool, text: &str) {
    ui.horizontal(|ui| {
        let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), egui::Sense::hover());
        let c = r.center();
        let p = ui.painter();
        if done {
            p.circle_stroke(c, 8.0, egui::Stroke::new(1.5, pal().success));
            p.add(egui::Shape::line(
                vec![
                    egui::pos2(c.x - 3.5, c.y),
                    egui::pos2(c.x - 1.0, c.y + 2.5),
                    egui::pos2(c.x + 3.5, c.y - 2.5),
                ],
                egui::Stroke::new(1.5, pal().success),
            ));
        } else {
            for k in 0..10 {
                let a0 = k as f32 * std::f32::consts::TAU / 10.0;
                let a1 = a0 + 0.35;
                p.line_segment(
                    [
                        egui::pos2(c.x + 8.0 * a0.cos(), c.y + 8.0 * a0.sin()),
                        egui::pos2(c.x + 8.0 * a1.cos(), c.y + 8.0 * a1.sin()),
                    ],
                    egui::Stroke::new(1.5, pal().warn),
                );
            }
        }
        // Read as one line: "OBS is recording, done".
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Label,
                true,
                format!("{text}, {}", if done { "done" } else { "waiting" }),
            )
        });
        ui.label(RichText::new(text).color(if done { pal().text } else { pal().text_soft }));
    });
}

/// One thing that affected a test: a Check pill, what happened, why, and the fix.
pub(super) fn cause_card(ui: &mut Ui, c: &crate::alsorunning::Cause) {
    egui::Frame::NONE
        .fill(pal().card)
        .stroke(egui::Stroke::new(1.0, alpha(pal().warn, 110)))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.add_space(1.0);
                    theme::pill(ui, pal().warn, pal().warn_bg, "Check");
                });
                ui.vertical(|ui| {
                    ui.label(RichText::new(c.title.trim_end_matches('.')).strong());
                    ui.add(egui::Label::new(RichText::new(&c.body).color(pal().text_soft)).wrap());
                    if let Some(f) = &c.fix {
                        ui.add(
                            egui::Label::new(
                                RichText::new(format!("Fix: {f}")).color(pal().text_soft),
                            )
                            .wrap(),
                        );
                    }
                });
            });
        });
}

/// Numbers in a 2 by 2 grid of small boxes; a warning colours the number.
pub(super) fn stat_grid(ui: &mut Ui, items: &[(&str, String, bool)]) {
    let gap = 8.0;
    let w = ((ui.available_width() - gap) / 2.0).max(100.0);
    for row in items.chunks(2) {
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for (label, value, warn) in row {
                ui.allocate_ui_with_layout(
                    Vec2::new(w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        egui::Frame::NONE
                            .fill(pal().inset)
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(12, 9))
                            .show(ui, |ui| {
                                ui.set_width(w - 24.0);
                                ui.label(theme::caps(label, 11.0, pal().muted));
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(value)
                                            .monospace()
                                            .size(17.0)
                                            .color(if *warn { pal().warn } else { pal().text }),
                                    )
                                    .truncate(),
                                );
                            });
                    },
                );
            }
        });
        ui.add_space(gap - ui.spacing().item_spacing.y);
    }
}

/// One test choice: a radio dot and title, a green lead ("Private: nobody
/// sees it.") and what it measures. Returns true when clicked.
pub(super) fn mode_tile(
    ui: &mut Ui,
    w: f32,
    on: bool,
    title: &str,
    lead: &str,
    desc: &str,
) -> bool {
    let inner = ui.allocate_ui_with_layout(
        Vec2::new(w, 0.0),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::Frame::NONE
                .fill(if on { pal().accent_bg } else { pal().inset })
                .stroke(egui::Stroke::new(
                    if on { 2.0 } else { 1.0 },
                    if on { pal().accent } else { pal().border },
                ))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(w - 30.0);
                    ui.set_min_height(92.0);
                    ui.horizontal(|ui| {
                        let (r, _) =
                            ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                        let p = ui.painter();
                        p.circle_stroke(
                            r.center(),
                            7.0,
                            egui::Stroke::new(1.5, if on { pal().accent } else { pal().muted }),
                        );
                        if on {
                            p.circle_filled(r.center(), 3.5, pal().accent);
                        }
                        ui.label(RichText::new(title).strong().size(15.0));
                    });
                    ui.add(
                        egui::Label::new(RichText::new(lead).color(pal().success).size(13.0))
                            .wrap(),
                    );
                    ui.add(
                        egui::Label::new(RichText::new(desc).color(pal().text_soft).size(13.0))
                            .wrap(),
                    );
                })
                .response
        },
    );
    let resp = ui
        .interact(
            inner.inner.rect,
            inner.inner.id.with("mode"),
            egui::Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.has_focus() {
        ui.painter().rect_stroke(
            inner.inner.rect.expand(2.0),
            egui::CornerRadius::same(13),
            egui::Stroke::new(1.5, pal().accent),
            egui::StrokeKind::Outside,
        );
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, title));
    resp.clicked()
}

/// Screen readers: the new controls say what they are and what state they're in.
#[cfg(test)]
mod a11y_tests {
    use super::*;
    use egui::accesskit;

    /// Draws `f` once with AccessKit on and returns every node's role and label.
    fn read(mut f: impl FnMut(&mut Ui)) -> Vec<(accesskit::Role, String, Option<bool>)> {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1200.0, 800.0),
            )),
            ..Default::default()
        };
        let mut out = Vec::new();
        for _ in 0..2 {
            let mut o = ctx.run_ui(input.clone(), |ui| {
                egui::CentralPanel::default().show(ui, |ui| f(ui));
            });
            // No GPU here: the font texture isn't uploaded anywhere.
            o.textures_delta.clear();
            if let Some(u) = o.platform_output.accesskit_update {
                out = u
                    .nodes
                    .iter()
                    .map(|(_, n)| {
                        (
                            n.role(),
                            // Labels carry their text as the value.
                            n.label().or(n.value()).unwrap_or_default().to_string(),
                            // Radio buttons say "checked"; pages say "selected".
                            n.toggled()
                                .map(|t| t == accesskit::Toggled::True)
                                .or(n.is_selected()),
                        )
                    })
                    .collect();
            }
        }
        out
    }

    #[test]
    fn controls_are_named_for_screen_readers() {
        let nodes = read(|ui| {
            mode_tile(ui, 300.0, true, "Record only", "Private.", "Checks the PC.");
            mode_tile(
                ui,
                300.0,
                false,
                "Stream and record",
                "Hidden.",
                "Tests upload.",
            );
            check_line(ui, true, "OBS is recording");
            check_line(ui, false, "Two minutes of play");
            theme::instrument_tile(
                ui,
                250.0,
                "Network",
                Some(("Good", true)),
                "18 Mbps up",
                "Tested today",
            );
            theme::ring(ui, Some(85), "Ready", 132.0);
        });
        let find = |label: &str| nodes.iter().find(|n| n.1 == label).cloned();
        let radio = |label: &str| {
            nodes
                .iter()
                .find(|n| n.0 == accesskit::Role::RadioButton && n.1 == label)
                .map(|n| n.2)
        };
        assert_eq!(radio("Record only"), Some(Some(true)), "{nodes:?}");
        assert_eq!(radio("Stream and record"), Some(Some(false)));
        assert!(find("OBS is recording, done").is_some(), "{nodes:?}");
        assert!(find("Two minutes of play, waiting").is_some());
        assert!(nodes.iter().any(|n| n.1.starts_with("Network: 18 Mbps up")));
        assert!(find("85 of 100, Ready").is_some());
    }
}
