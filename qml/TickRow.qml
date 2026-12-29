// SPDX-License-Identifier: GPL-3.0-or-later
// One step of the test checklist: a state circle, text, a note and buttons.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

Rectangle {
    id: row
    property var d: ({})
    property int n: 0
    signal clicked(string act)
    color: Theme.card
    radius: 10
    border.color: d.state === "warn" ? Theme.alpha(Theme.warn, 0.55) : Theme.border
    implicitHeight: lay.implicitHeight + 22
    Layout.fillWidth: true
    Accessible.role: Accessible.StaticText
    Accessible.name: (d.text || "") + ", " + ({done: "done", watch: "watching", wait: "waiting", warn: "needs fixing", info: "note"}[d.state] || "")
    RowLayout {
        id: lay
        anchors.fill: parent
        anchors.margins: 11
        anchors.leftMargin: 14
        anchors.rightMargin: 14
        spacing: 12
        Item {
            implicitWidth: 24
            implicitHeight: 24
            StepDot {
                visible: row.d.state !== "watch"
                done: row.d.state === "done"
                warn: row.d.state === "warn"
                text: row.d.state === "info" ? "i" : row.n
            }
            QQC2.BusyIndicator {
                anchors.fill: parent
                running: row.d.state === "watch"
                visible: running
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2
            Body { text: row.d.text || ""; color: Theme.text; Layout.fillWidth: true }
            Body { text: row.d.sub || ""; visible: text.length > 0; size: 12; color: Theme.muted; Layout.fillWidth: true }
        }
        Repeater {
            model: row.d.buttons || []
            delegate: SoftButton {
                required property var modelData
                text: modelData[0]
                onClicked: row.clicked(modelData[1])
            }
        }
        Body {
            visible: !!(row.d.state === "done" && (row.d.buttons || []).length === 0)
            text: "Done"; size: 12; color: Theme.success
        }
        Body {
            visible: !!(row.d.state === "watch" && (row.d.buttons || []).length === 0)
            text: "Watching…"; size: 12; color: Theme.muted
        }
    }
}
