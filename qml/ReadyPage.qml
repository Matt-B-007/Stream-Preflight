// SPDX-License-Identifier: GPL-3.0-or-later
// Ready to go live: OBS problems Preflight can see, and what only you can tick.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: rp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.s.screen === "ready" ? (Store.s.page || ({})) : ({})

    PageHeader { kick: p.kick || ""; title: p.head || ""; scores: p.scores }
    PreflightExtras {}

    Rectangle {
        Layout.fillWidth: true
        radius: 14
        color: p.status ? Theme.toneBg(p.status.tone) : Theme.card
        border.color: p.status ? Theme.alpha(Theme.tone(p.status.tone), 0.45) : Theme.border
        implicitHeight: sc.implicitHeight + 32
        Accessible.role: Accessible.StaticText
        Accessible.name: p.status ? p.status.head + ". " + p.status.text : ""
        RowLayout {
            id: sc
            anchors.fill: parent
            anchors.margins: 16
            anchors.leftMargin: 20
            spacing: 14
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 4
                Body { text: p.status ? p.status.head : ""; titleFont: true; size: 20; color: p.status ? Theme.tone(p.status.tone) : Theme.text; Layout.fillWidth: true }
                Body { text: p.status ? p.status.text : ""; Layout.fillWidth: true }
            }
            Pill { visible: !!p.pill; text: p.pill ? p.pill.text : ""; tone: p.pill && p.pill.good ? "good" : "warn" }
        }
    }

    Card {
        visible: (p.problems || []).length > 0
        Body { text: "In OBS"; strong: true; size: 16; color: Theme.text }
        Body { text: "Preflight re-checks these by itself when you change them."; size: 12; color: Theme.muted }
        Repeater {
            model: p.problems || []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border }
                RowLayout {
                    Layout.topMargin: 6
                    spacing: 12
                    Pill { text: modelData.label; tone: modelData.tone; Layout.alignment: Qt.AlignTop }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Body { text: modelData.title; strong: true; color: Theme.text; Layout.fillWidth: true }
                        Body { text: modelData.detail; size: 13; Layout.fillWidth: true }
                    }
                    SoftButton { text: "Keep as is"; onClicked: Store.act("ack", modelData.key) }
                }
            }
        }
    }

    Card {
        Body { text: "Only you can check these"; strong: true; size: 16; color: Theme.text }
        Repeater {
            model: p.manual || []
            delegate: QQC2.CheckBox {
                required property var modelData
                Layout.fillWidth: true
                text: modelData.title
                checked: modelData.done
                onToggled: Store.act("tick", modelData.key)
            }
        }
    }

    Card {
        visible: (p.passed || []).length > 0 || (p.acked || []).length > 0 || !!p.skipped
        Body { text: "Already fine"; strong: true; size: 16; color: Theme.text }
        Flow {
            Layout.fillWidth: true
            spacing: 8
            Repeater {
                model: p.passed || []
                delegate: Pill { required property string modelData; text: modelData; tone: "good" }
            }
            Repeater {
                model: p.acked || []
                delegate: Pill { required property string modelData; text: modelData; tone: "muted" }
            }
        }
        RowLayout {
            visible: !!p.skipped
            Body { text: p.skipped || ""; color: Theme.warn; Layout.fillWidth: true }
            SoftButton { text: "Review them"; onClicked: Store.act("review") }
        }
    }
}
