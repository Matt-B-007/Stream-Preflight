// SPDX-License-Identifier: GPL-3.0-or-later
// Live: before you stream, whether you're ready and how the last one went.
// While you stream, the clock, one message on whose problem it is, the bitrate, where
// each output is going, and four numbers.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: lp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "live" ? (Store.view.page || ({})) : ({})
    readonly property bool wide: width >= 820

    // Not live: are you ready, and how did the last one go?
    HeroCard {
        visible: !p.live && !!p.head
        active: p.tone === "good"
        spacing: 10
        RowLayout {
            Layout.fillWidth: true
            spacing: 18
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 4
                Caps { text: "Not live"; tint: p.tone === "good" ? Theme.accent : Theme.warn }
                Body { text: p.head ?? ""; titleFont: true; size: 28; color: Theme.text; Layout.fillWidth: true }
                Body { text: "This page takes over when you go live: your bitrate, lost frames, and whether it's your upload or your PC."; Layout.fillWidth: true }
            }
            GlowButton { visible: !!p.button; text: p.button?.[0] ?? ""; onClicked: Store.act(p.button[1], p.button[2]) }
        }
        Divider { visible: (p.lines ?? []).length > 0; Layout.topMargin: 6; Layout.bottomMargin: 4 }
        Repeater {
            model: p.lines ?? []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 12
                Accessible.role: Accessible.StaticText
                Accessible.name: (modelData.ok ? "Good: " : "To look at: ") + modelData.text + ". " + modelData.sub
                StepDot { done: modelData.ok; warn: !modelData.ok }
                Body { text: modelData.text; color: Theme.text; wrapMode: Text.NoWrap }
                Body { text: modelData.sub; color: Theme.muted; elide: Text.ElideRight; wrapMode: Text.NoWrap; Layout.fillWidth: true }
            }
        }
    }
    LastStreamCard { last: p.live ? null : (p.last_stream ?? null) }
    TickBox { visible: !p.live; text: "Open this page by itself when I go live"; checked: !!p.auto; onToggled: Store.act("inflight_auto", checked) }

    // Live: the badge and clock, then one line that says how it's going
    // and whose problem it is (your upload or your PC).
    Rectangle {
        visible: !!p.live
        Layout.fillWidth: true
        radius: 16
        color: Theme.card
        border.color: p.message ? Theme.alpha(Theme.tone(p.vtone || "warn"), 0.55) : Theme.borderStrong
        implicitHeight: hl.implicitHeight + 36
        Accessible.role: p.message ? Accessible.AlertMessage : Accessible.StaticText
        Accessible.name: "Live for " + (p.clock || "") + ". " + (p.message ? p.message.bold + " " + p.message.rest : (p.vline || ""))
        RowLayout {
            id: hl
            anchors.fill: parent
            anchors.margins: 18
            anchors.leftMargin: 22
            spacing: 18
            Rectangle {
                radius: height / 2
                color: Theme.alpha(Theme.bad, 0.1)
                border.color: Theme.alpha(Theme.bad, 0.6)
                implicitWidth: lr.implicitWidth + 28
                implicitHeight: lr.implicitHeight + 14
                RowLayout {
                    id: lr
                    anchors.centerIn: parent
                    spacing: 8
                    PulseDot { color: Theme.bad; active: !!p.live }
                    Caps { text: "Live"; tint: Theme.bad }
                    Body { text: p.clock || ""; monoFont: true; size: 15; color: Theme.text }
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                Body {
                    text: p.message ? p.message.bold : (p.vline || "")
                    titleFont: true; size: 20
                    color: Theme.tone(p.vtone || "good")
                    Layout.fillWidth: true
                }
                Body {
                    text: p.message ? p.message.rest : (p.where || "")
                    size: 13; color: p.message ? Theme.textSoft : Theme.muted
                    Layout.fillWidth: true
                }
            }
            SoftButton {
                text: "Shrink to a strip"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: 600
                QQC2.ToolTip.text: "Only the essentials, for a small screen beside your game"
                onClicked: Store.strip(true)
            }
        }
    }
    GridLayout {
        visible: !!p.live
        Layout.fillWidth: true
        columns: lp.wide ? 2 : 1
        columnSpacing: 16
        rowSpacing: 12
        Card {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 6
            RowLayout {
                Caps { text: "Bitrate, last 10 minutes"; Layout.fillWidth: true }
                Body { visible: !!p.steady; text: p.steady?.word ?? ""; size: 13; color: p.steady ? Theme.tone(p.steady.tone) : Theme.text }
            }
            RowLayout {
                spacing: 8
                Body { text: p.kbps || "–"; monoFont: true; size: 40; color: Theme.text }
                Body { text: "kbps"; size: 16; color: Theme.muted }
                Body { visible: !!(p.target !== null && p.target !== undefined); text: "· target " + Math.round(p.target || 0); size: 13; color: Theme.muted }
            }
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: 166
                radius: 8
                color: Theme.inset
                Sparkline { anchors.fill: parent; anchors.margins: 8; values: p.series || []; target: p.target; fromZero: true }
                Body { anchors.centerIn: parent; visible: (p.series || []).length < 2; text: "The graph fills in as you stream"; size: 13; color: Theme.muted }
            }
        }
        Card {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 4
            Body { text: "Where it's going"; strong: true; size: 16; color: Theme.text }
            Body { visible: (p.outputs || []).length === 0; text: "OBS will list each stream and recording here."; size: 12; color: Theme.muted }
            Repeater {
                model: p.outputs || []
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    Divider {}
                    RowLayout {
                        Layout.topMargin: 6
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1
                            Body { text: modelData.name; color: Theme.text; Layout.fillWidth: true }
                            Body { text: modelData.sub; monoFont: true; size: 12; color: Theme.muted; Layout.fillWidth: true }
                        }
                        Pill { text: modelData.good ? "Good" : "Check"; tone: modelData.good ? "good" : "warn" }
                    }
                }
            }
            Body { visible: !!p.paused; text: p.paused || ""; size: 12; color: Theme.muted }
        }
    }
    RowLayout {
        visible: !!p.live
        Layout.fillWidth: true
        spacing: 12
        Repeater {
            model: p.tiles || []
            delegate: Rectangle {
                required property var modelData
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                radius: 12
                color: Theme.card
                border.color: Theme.border
                implicitHeight: tc.implicitHeight + 24
                Accessible.role: Accessible.StaticText
                Accessible.name: modelData.label + ": " + modelData.value
                ColumnLayout {
                    id: tc
                    anchors.fill: parent
                    anchors.margins: 12
                    anchors.leftMargin: 16
                    Caps { text: modelData.label }
                    Body { text: modelData.value; monoFont: true; size: 24; color: modelData.warn ? Theme.warn : Theme.text }
                }
            }
        }
    }
}
