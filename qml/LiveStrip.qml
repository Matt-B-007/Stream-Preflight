// SPDX-License-Identifier: GPL-3.0-or-later
// The whole window as one wide strip while you stream, for a small screen
// beside the game: how it's going in one or two words, and three numbers.
// Everything grows with the window, so it fits 1280×360 and 2560×720 alike.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

Rectangle {
    id: strip
    signal leave()
    readonly property var p: Store.view.screen === "live" ? (Store.view.page || ({})) : ({})
    readonly property var s: p.strip ?? null
    // 1 at 1280×360.
    readonly property real u: Math.max(0.55, Math.min(width / 1280, height / 360))
    readonly property string tone: s?.tone ?? "muted"
    readonly property color block: tone === "good" ? Theme.fill : tone === "warn" ? Theme.amber : tone === "bad" ? Theme.bad : Theme.control
    readonly property color ink: Theme.inkOn(block)
    color: Theme.bg

    component T: QQC2.Label {
        property real px: 16
        property bool mono: false
        color: Theme.textSoft
        font.family: mono ? Theme.mono : Theme.sans
        font.pixelSize: Math.round(px * strip.u)
        elide: Text.ElideRight
    }

    Rectangle {
        id: left
        anchors.left: parent.left
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        width: Math.min(460 * strip.u, parent.width * 0.42)
        color: strip.block
        Accessible.role: strip.tone === "warn" || strip.tone === "bad" ? Accessible.AlertMessage : Accessible.StaticText
        Accessible.name: (strip.p.live ? "Live for " + strip.p.clock + ". " : "") + (strip.s?.word ?? "") + ". " + (strip.s?.line ?? "")
        Row {
            x: 32 * strip.u
            y: 26 * strip.u
            spacing: 10 * strip.u
            visible: !!strip.p.live
            T { text: "LIVE"; mono: true; px: 20; color: strip.ink; font.weight: Font.Medium }
            T { text: strip.p.clock ?? ""; mono: true; px: 20; color: strip.ink; font.weight: Font.Medium }
        }
        Column {
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.bottom: parent.bottom
            anchors.leftMargin: 32 * strip.u
            anchors.rightMargin: 24 * strip.u
            anchors.bottomMargin: 28 * strip.u
            spacing: 10 * strip.u
            QQC2.Label {
                width: parent.width
                text: strip.s?.word ?? ""
                color: strip.ink
                font.family: Theme.title
                font.weight: Font.DemiBold
                font.pixelSize: Math.round(60 * strip.u)
                fontSizeMode: Text.HorizontalFit
                minimumPixelSize: 20
            }
            QQC2.Label {
                width: parent.width
                text: strip.s?.line ?? ""
                color: strip.ink
                font.family: Theme.sans
                font.weight: Font.Medium
                font.pixelSize: Math.round(19 * strip.u)
                wrapMode: Text.WordWrap
                maximumLineCount: 3
                elide: Text.ElideRight
            }
        }
    }
    ColumnLayout {
        anchors.left: left.right
        anchors.right: parent.right
        anchors.top: parent.top
        anchors.bottom: parent.bottom
        anchors.margins: 26 * strip.u
        anchors.leftMargin: 34 * strip.u
        anchors.rightMargin: 34 * strip.u
        spacing: 12 * strip.u
        RowLayout {
            Layout.fillWidth: true
            spacing: 14 * strip.u
            T { visible: !!strip.p.live; text: strip.p.kbps ?? ""; mono: true; px: 42; color: strip.s?.low ? Theme.warn : Theme.text; Layout.alignment: Qt.AlignBaseline }
            T { visible: !!strip.p.live; text: "kbps to " + (strip.s?.to ?? "") + ", last 10 minutes"; Layout.fillWidth: true; Layout.alignment: Qt.AlignBaseline }
            Item { visible: !strip.p.live; Layout.fillWidth: true }
            QQC2.AbstractButton {
                id: back
                implicitWidth: Math.max(36, 44 * strip.u)
                implicitHeight: implicitWidth
                focusPolicy: Qt.StrongFocus
                hoverEnabled: true
                Accessible.role: Accessible.Button
                Accessible.name: "Back to the full window"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.text: "Back to the full window (Esc)"
                onClicked: strip.leave()
                background: Rectangle {
                    radius: 8
                    color: back.hovered ? Theme.hover : Theme.control
                    border.width: back.visualFocus ? 2 : 1
                    border.color: back.visualFocus ? Theme.accent : Theme.borderStrong
                }
                contentItem: Canvas {
                    property color c: Theme.text
                    onCChanged: requestPaint()
                    onWidthChanged: requestPaint()
                    onPaint: {
                        var g = getContext("2d")
                        g.reset()
                        g.translate(width / 2, height / 2)
                        g.scale(width / 48, height / 48)
                        g.translate(-12, -12)
                        g.strokeStyle = c; g.lineWidth = 2; g.lineCap = "round"; g.lineJoin = "round"
                        g.beginPath(); g.moveTo(14, 4); g.lineTo(20, 4); g.lineTo(20, 10); g.moveTo(20, 4); g.lineTo(13, 11)
                        g.moveTo(10, 20); g.lineTo(4, 20); g.lineTo(4, 14); g.moveTo(4, 20); g.lineTo(11, 13); g.stroke()
                    }
                }
            }
        }
        Item {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Sparkline { visible: !!strip.p.live; anchors.fill: parent; values: strip.p.series ?? []; target: strip.p.target ?? null; fromZero: true; col: strip.s?.low ? Theme.warn : Theme.accent }
            T { anchors.centerIn: parent; visible: !!strip.p.live && (strip.p.series ?? []).length < 2; text: "The graph fills in as you stream"; color: Theme.muted }
            T { anchors.centerIn: parent; visible: !strip.p.live; text: "Your stream's summary is in the full window, under History."; color: Theme.muted }
        }
        Flow {
            visible: !!strip.p.live
            Layout.fillWidth: true
            spacing: 44 * strip.u
            Repeater {
                model: strip.s?.numbers ?? []
                delegate: Row {
                    required property var modelData
                    spacing: 8 * strip.u
                    T { text: modelData[0]; mono: true; px: 22; color: modelData[2] ? Theme.warn : Theme.text; anchors.baseline: words.baseline }
                    T { id: words; text: modelData[1] }
                }
            }
        }
    }
}
