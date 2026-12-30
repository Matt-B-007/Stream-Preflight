// SPDX-License-Identifier: GPL-3.0-or-later
// The flight-deck colours (from Rust's palette, dark or light) and fonts.
pragma Singleton
import QtQuick

QtObject {
    property var p: ({
        bg: "#0c1016", sidebar: "#080b10", card: "#131922", inset: "#0f141c", control: "#1a212c",
        hover: "#212a37", border: "#263040", border_strong: "#344155", text: "#e8edf4",
        text_soft: "#c7d0dc", muted: "#9aa6b8", accent: "#c6f36b", accent_bg: "#232d17",
        fill: "#c6f36b", on_fill: "#0c1016", success: "#6ee7b7", success_bg: "#123024",
        warn: "#fbbf24", warn_bg: "#33270b", bad: "#f87171", bad_bg: "#3a1618", on_bad: "#0c1016",
        info: "#7dd3fc", amber: "#fbbf24", placeholder: "#4a5566", dark: true
    })
    readonly property color bg: p.bg
    readonly property color sidebar: p.sidebar
    readonly property color card: p.card
    readonly property color inset: p.inset
    readonly property color control: p.control
    readonly property color hover: p.hover
    readonly property color border: p.border
    readonly property color borderStrong: p.border_strong
    readonly property color text: p.text
    readonly property color textSoft: p.text_soft
    readonly property color muted: p.muted
    readonly property color accent: p.accent
    readonly property color accentBg: p.accent_bg
    readonly property color fill: p.fill
    // Text on a filled button. (Not "onFill": QML reads on… names as signal handlers.)
    readonly property color fillText: p.on_fill
    readonly property color success: p.success
    readonly property color successBg: p.success_bg
    readonly property color warn: p.warn
    readonly property color warnBg: p.warn_bg
    readonly property color bad: p.bad
    readonly property color badBg: p.bad_bg
    readonly property color badText: p.on_bad
    readonly property color info: p.info
    readonly property color amber: p.amber
    readonly property color placeholder: p.placeholder
    readonly property bool dark: p.dark

    // Text size from Settings › Look, and motion.
    property real scale: 1.0
    property bool reduceMotion: false

    readonly property string sans: "Inter"
    readonly property string mono: "JetBrains Mono"
    // The bundled file calls its family this (SemiBold is its weight).
    readonly property string title: "Space Grotesk Light"

    function px(n) { return Math.round(n * scale) }

    // Readable text on a filled colour: dark on bright, white on deep.
    function inkOn(c) { return 0.299 * c.r + 0.587 * c.g + 0.114 * c.b > 0.5 ? "#0c1016" : "#ffffff" }

    function alpha(c, a) { return Qt.rgba(c.r, c.g, c.b, a) }

    // A meaning ("good", "warn"...) as a colour, and the tint behind it.
    function tone(t) {
        switch (t) {
        case "good": return success
        case "warn": return warn
        case "bad": return bad
        case "accent": return accent
        case "info": return info
        case "muted": return muted
        case "soft": return textSoft
        default: return text
        }
    }
    function toneBg(t) {
        switch (t) {
        case "good": return successBg
        case "warn": return warnBg
        case "bad": return badBg
        case "accent": return accentBg
        default: return control
        }
    }
    function scoreColor(v) { return v >= 75 ? success : (v >= 50 ? warn : bad) }
}
