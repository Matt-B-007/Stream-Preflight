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

/// Terms from the glossary that a fix's text uses, as whole words (shown as
/// small chips you can hover for the meaning).
pub(super) fn glossary_terms(text: &str) -> Vec<(&'static str, &'static str)> {
    let l = text.to_lowercase();
    GLOSSARY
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
        .copied()
        .collect()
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

pub(super) fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => format!("{}{}", f.to_uppercase(), c.as_str()),
        None => String::new(),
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

#[derive(Clone, Default)]
pub(super) struct ReadingPoint {
    pub(super) gpu: Option<f32>,
    pub(super) enc: Option<f32>,
    pub(super) kbps: Option<f32>,
    pub(super) skipped: Option<f32>,
}

/// A colour by meaning; the window picks the actual colour for the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    Accent,
    Good,
    Warn,
    Bad,
    Muted,
}

/// A stream's grade (0 smooth .. 3 rough) as a colour.
pub(super) fn grade_color(level: u8) -> Tone {
    match level {
        0 | 1 => Tone::Good,
        2 => Tone::Warn,
        _ => Tone::Bad,
    }
}
