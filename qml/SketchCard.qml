// SPDX-License-Identifier: GPL-3.0-or-later
// A simple drawing of one of OBS's windows (drawn by Preflight, not a
// screenshot): rows of [label, value, outlined?, ticked?].
import QtQuick
import QtQuick.Layouts

Rectangle {
    id: sc
    property string title: ""
    property var rows: []
    Layout.fillWidth: true
    implicitHeight: col.implicitHeight + 16
    radius: 8
    color: Theme.inset
    border.color: Theme.border
    Accessible.role: Accessible.Graphic
    Accessible.name: "Drawing of OBS: " + title
    Column {
        id: col
        x: 8; y: 8
        width: parent.width - 16
        spacing: 5
        Body { text: sc.title; size: 11; color: Theme.muted }
        Repeater {
            model: sc.rows
            delegate: Rectangle {
                required property var modelData
                width: col.width
                height: 24
                radius: 4
                color: modelData[2] ? Theme.alpha(Theme.accent, 0.12) : Theme.alpha(Theme.text, 0.04)
                border.color: modelData[2] ? Theme.accent : "transparent"
                Row {
                    anchors.left: parent.left
                    anchors.leftMargin: 8
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 6
                    Rectangle {
                        visible: !!modelData[3]
                        width: 12; height: 12; radius: 2
                        anchors.verticalCenter: parent.verticalCenter
                        color: Theme.accent
                        Canvas {
                            anchors.fill: parent
                            onPaint: {
                                var c = getContext("2d"); c.reset()
                                c.strokeStyle = Theme.fillText; c.lineWidth = 1.6
                                c.beginPath(); c.moveTo(2.5, 6.5); c.lineTo(5, 9); c.lineTo(9.5, 3.5); c.stroke()
                            }
                        }
                    }
                    Body { text: modelData[0]; size: 11; color: modelData[2] ? Theme.accent : Theme.textSoft; wrapMode: Text.NoWrap }
                }
                Body { anchors.right: parent.right; anchors.rightMargin: 8; anchors.verticalCenter: parent.verticalCenter; text: modelData[1]; monoFont: true; size: 11; color: Theme.muted; wrapMode: Text.NoWrap }
            }
        }
    }
}
