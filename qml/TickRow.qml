// SPDX-License-Identifier: GPL-3.0-or-later
// One step of the test checklist: a state circle, text, a note and buttons.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

Rectangle {
    id: row
    property var d: ({})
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
            Rectangle {
                anchors.fill: parent
                radius: 12
                color: row.d.state === "done" ? Theme.successBg : "transparent"
                border.width: row.d.state === "done" ? 0 : 1.5
                border.color: row.d.state === "warn" ? Theme.warn : (row.d.state === "watch" ? Theme.accent : (row.d.state === "info" ? Theme.info : Theme.placeholder))
            }
            Canvas {
                anchors.fill: parent
                visible: row.d.state === "done"
                property color c: Theme.success
                onCChanged: requestPaint()
                onPaint: {
                    var ctx = getContext("2d")
                    ctx.reset()
                    ctx.strokeStyle = c
                    ctx.lineWidth = 2
                    ctx.beginPath(); ctx.moveTo(7, 12); ctx.lineTo(10.5, 15.5); ctx.lineTo(17, 9); ctx.stroke()
                }
            }
            QQC2.Label {
                anchors.centerIn: parent
                text: row.d.state === "warn" ? "!" : (row.d.state === "info" ? "i" : "")
                color: row.d.state === "done" ? Theme.success : (row.d.state === "warn" ? Theme.warn : Theme.info)
                font.pixelSize: Theme.px(12)
                font.weight: Font.Bold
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
