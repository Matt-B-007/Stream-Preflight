// SPDX-License-Identifier: GPL-3.0-or-later
// The Deck's answer: a coloured block with one word (Go, Not yet, Measuring)
// and a small score, and beside it the one thing to do or how it went.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

Rectangle {
    id: card
    property var d: null
    // Side by side, or stacked in a narrow window.
    readonly property bool wide: width >= 760
    readonly property color block: !d ? Theme.card : d.tone === "go" ? Theme.fill : d.tone === "measuring" ? Theme.info : Theme.amber
    readonly property color ink: Theme.inkOn(block)
    Layout.fillWidth: true
    implicitHeight: grid.implicitHeight
    radius: 16
    color: Theme.card
    border.width: 1
    border.color: Theme.alpha(block, 0.45)

    GridLayout {
        id: grid
        anchors.fill: parent
        columns: card.wide ? 2 : 1
        columnSpacing: 0
        rowSpacing: 0
        Rectangle {
            Layout.preferredWidth: card.wide ? 340 : -1
            Layout.fillWidth: !card.wide
            Layout.fillHeight: true
            implicitHeight: word.implicitHeight + 56
            color: card.block
            radius: 16
            // Square corners where the block meets the rest of the card.
            Rectangle {
                color: card.block
                x: card.wide ? parent.width - 16 : 0
                y: card.wide ? 0 : parent.height - 16
                width: card.wide ? 16 : parent.width
                height: card.wide ? parent.height : 16
            }
            Accessible.role: Accessible.StaticText
            Accessible.name: card.d ? card.d.word + ". " + card.d.line + (card.d.score !== null ? " Score " + card.d.score + " of 100." : "") : ""
            ColumnLayout {
                id: word
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.verticalCenter: parent.verticalCenter
                anchors.leftMargin: 28
                anchors.rightMargin: 24
                spacing: 8
                Body {
                    text: card.d?.word ?? ""
                    titleFont: true
                    size: (card.d?.word ?? "").length > 7 ? 50 : 62
                    color: card.ink
                    wrapMode: Text.NoWrap
                }
                Body { text: card.d?.line ?? ""; size: 15; color: card.ink; Layout.fillWidth: true }
                Body {
                    id: score
                    visible: card.d ? card.d.score !== null : false
                    text: "Score " + (card.d?.score ?? 0) + " of 100"
                    monoFont: true
                    size: 13
                    color: card.ink
                    Layout.topMargin: 6
                    HoverHandler { id: over }
                    QQC2.ToolTip.visible: over.hovered && (card.d?.hover ?? "").length > 0
                    QQC2.ToolTip.text: card.d?.hover ?? ""
                }
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignVCenter
            Layout.margins: 26
            Layout.leftMargin: 30
            Layout.rightMargin: 30
            spacing: 10
            Caps { text: card.d?.cap ?? ""; tint: Theme.tone(card.d?.cap_tone ?? "soft") }
            Body { text: card.d?.head ?? ""; titleFont: true; size: 25; color: Theme.text; Layout.fillWidth: true }
            // Before and after.
            Repeater {
                model: card.d?.bars?.rows ?? []
                delegate: RowLayout {
                    required property var modelData
                    required property int index
                    Layout.fillWidth: true
                    Layout.maximumWidth: 470
                    spacing: 12
                    Accessible.role: Accessible.StaticText
                    Accessible.name: modelData[0] + ": " + modelData[1]
                    Body { text: modelData[0]; color: Theme.muted; Layout.preferredWidth: 58 }
                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: 12
                        radius: 3
                        color: Theme.inset
                        Rectangle {
                            width: Math.max(2, parent.width * modelData[2])
                            height: 12
                            radius: 3
                            color: index === 0 ? Theme.muted : Theme.tone(card.d?.bars?.tone ?? "soft")
                        }
                    }
                    Body { text: modelData[1]; monoFont: true; color: Theme.text; horizontalAlignment: Text.AlignRight; Layout.preferredWidth: 52 }
                }
            }
            // How much of a recording has been measured.
            Rectangle {
                visible: !!card.d?.measuring
                Layout.fillWidth: true
                implicitHeight: 10
                radius: 5
                color: Theme.inset
                Rectangle { width: parent.width * (card.d?.progress ?? 0); height: 10; radius: 5; color: Theme.accent }
                Accessible.role: Accessible.ProgressBar
                Accessible.name: "Enough to judge: " + Math.round((card.d?.progress ?? 0) * 100) + "%"
            }
            Body { visible: text.length > 0; text: card.d?.text ?? ""; Layout.fillWidth: true }
            RowLayout {
                visible: !card.d?.measuring || !!card.d?.quiet
                Layout.topMargin: 6
                spacing: 20
                GlowButton { visible: !!card.d?.primary; Layout.rightMargin: 4; text: card.d?.primary?.[0] ?? ""; onClicked: Store.act(card.d.primary[1]) }
                SoftButton { visible: !!card.d?.quiet; text: card.d?.quiet?.[0] ?? ""; onClicked: Store.act(card.d.quiet[1], card.d.quiet[2]) }
                LinkButton { visible: !!card.d?.secondary; text: card.d?.secondary?.[0] ?? ""; tint: Theme.textSoft; onClicked: Store.act(card.d.secondary[1]) }
                LinkButton { visible: !card.d?.measuring; text: "Details"; tint: Theme.textSoft; onClicked: Store.act("nav", "details") }
            }
        }
    }
}
