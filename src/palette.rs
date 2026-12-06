// SPDX-License-Identifier: GPL-3.0-or-later
//! The colours and fonts of the flight-deck look, for the Linux window (QML)
//! and for the self-test's contrast check. The same values as theme.rs, which
//! the Windows window still uses.

/// One theme's colours, as 0xRRGGBB.
#[derive(Clone, Copy, Debug)]
pub struct Pal {
    pub bg: u32,
    pub sidebar: u32,
    pub card: u32,
    pub inset: u32,
    pub control: u32,
    pub hover: u32,
    pub border: u32,
    pub border_strong: u32,
    pub text: u32,
    pub text_soft: u32,
    pub muted: u32,
    pub accent: u32,
    pub accent_bg: u32,
    pub fill: u32,
    pub on_fill: u32,
    pub success: u32,
    pub success_bg: u32,
    pub warn: u32,
    pub warn_bg: u32,
    pub bad: u32,
    pub bad_bg: u32,
    pub on_bad: u32,
    pub info: u32,
    pub amber: u32,
    pub placeholder: u32,
    pub dark: bool,
}

pub const DARK: Pal = Pal {
    bg: 0x0C1016,
    sidebar: 0x080B10,
    card: 0x131922,
    inset: 0x0F141C,
    control: 0x1A212C,
    hover: 0x212A37,
    border: 0x263040,
    border_strong: 0x344155,
    text: 0xE8EDF4,
    text_soft: 0xC7D0DC,
    muted: 0x9AA6B8,
    accent: 0xC6F36B,
    accent_bg: 0x232D17,
    fill: 0xC6F36B,
    on_fill: 0x0C1016,
    success: 0x6EE7B7,
    success_bg: 0x123024,
    warn: 0xFBBF24,
    warn_bg: 0x33270B,
    bad: 0xF87171,
    bad_bg: 0x3A1618,
    on_bad: 0x0C1016,
    info: 0x7DD3FC,
    amber: 0xFBBF24,
    placeholder: 0x4A5566,
    dark: true,
};

pub const LIGHT: Pal = Pal {
    bg: 0xF5F7FA,
    sidebar: 0xEDF1F5,
    card: 0xFFFFFF,
    inset: 0xF3F6F9,
    control: 0xF1F4F8,
    hover: 0xE9EEF4,
    border: 0xDCE3EB,
    border_strong: 0xC5CEDA,
    text: 0x0F1620,
    text_soft: 0x2B3645,
    muted: 0x556274,
    accent: 0x3F6212,
    accent_bg: 0xEAF3DA,
    fill: 0x3F6212,
    on_fill: 0xFFFFFF,
    success: 0x047857,
    success_bg: 0xDDF3EA,
    warn: 0x975A06,
    warn_bg: 0xFBF0D9,
    bad: 0xB91C1C,
    bad_bg: 0xFBE3E3,
    on_bad: 0xFFFFFF,
    info: 0x0369A1,
    amber: 0xD97706,
    placeholder: 0x9AA1AD,
    dark: false,
};

/// Fonts built into the program (never the computer's): Inter for text,
/// JetBrains Mono for numbers, Space Grotesk for titles.
pub const INTER: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
pub const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
pub const SPACE_GROTESK: &[u8] = include_bytes!("../assets/fonts/SpaceGrotesk-SemiBold.ttf");

impl Pal {
    /// The colours as "#rrggbb" by name, for QML.
    pub fn json(&self) -> serde_json::Value {
        let h = |c: u32| format!("#{c:06x}");
        serde_json::json!({
            "bg": h(self.bg),
            "sidebar": h(self.sidebar),
            "card": h(self.card),
            "inset": h(self.inset),
            "control": h(self.control),
            "hover": h(self.hover),
            "border": h(self.border),
            "border_strong": h(self.border_strong),
            "text": h(self.text),
            "text_soft": h(self.text_soft),
            "muted": h(self.muted),
            "accent": h(self.accent),
            "accent_bg": h(self.accent_bg),
            "fill": h(self.fill),
            "on_fill": h(self.on_fill),
            "success": h(self.success),
            "success_bg": h(self.success_bg),
            "warn": h(self.warn),
            "warn_bg": h(self.warn_bg),
            "bad": h(self.bad),
            "bad_bg": h(self.bad_bg),
            "on_bad": h(self.on_bad),
            "info": h(self.info),
            "amber": h(self.amber),
            "placeholder": h(self.placeholder),
            "dark": self.dark,
        })
    }
}

/// WCAG contrast ratio between two colours.
pub fn contrast(a: u32, b: u32) -> f32 {
    fn lum(c: u32) -> f32 {
        let ch = |v: u32| {
            let s = (v & 0xFF) as f32 / 255.0;
            if s <= 0.039_28 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c >> 16) + 0.7152 * ch(c >> 8) + 0.0722 * ch(c)
    }
    let (x, y) = (lum(a), lum(b));
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// Every text colour on every surface in both themes, plus filled buttons,
/// badges and status pills, below 4.5:1. Empty when all pass.
pub fn contrast_problems() -> Vec<String> {
    let mut fails = Vec::new();
    for (theme, c) in [("dark", DARK), ("light", LIGHT)] {
        let surfaces = [
            ("background", c.bg),
            ("sidebar", c.sidebar),
            ("card", c.card),
            ("control", c.control),
            ("hover", c.hover),
        ];
        let texts = [
            ("text", c.text),
            ("soft text", c.text_soft),
            ("muted text", c.muted),
            ("accent", c.accent),
            ("success", c.success),
            ("warning", c.warn),
            ("error", c.bad),
            ("info", c.info),
        ];
        for (sn, s) in surfaces {
            for (tn, t) in texts {
                let r = contrast(t, s);
                if r < 4.5 {
                    fails.push(format!("{theme}: {tn} on {sn} is {r:.2}:1"));
                }
            }
        }
        for (what, fg, bg) in [
            ("filled button", c.on_fill, c.fill),
            ("red button", c.on_bad, c.bad),
            ("amber badge", DARK.on_fill, c.amber),
            ("accent on its tint", c.accent, c.accent_bg),
            ("success pill", c.success, c.success_bg),
            ("warning pill", c.warn, c.warn_bg),
            ("error pill", c.bad, c.bad_bg),
            ("muted on inset", c.muted, c.inset),
        ] {
            let r = contrast(fg, bg);
            if r < 4.5 {
                fails.push(format!("{theme}: {what} is {r:.2}:1"));
            }
        }
    }
    fails
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_text_colour_passes_on_every_surface() {
        let fails = super::contrast_problems();
        assert!(fails.is_empty(), "{fails:#?}");
    }

    #[test]
    fn colours_for_qml() {
        let j = super::DARK.json();
        assert_eq!(j["accent"], "#c6f36b");
        assert_eq!(j["bg"], "#0c1016");
    }
}
