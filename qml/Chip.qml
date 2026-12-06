// SPDX-License-Identifier: GPL-3.0-or-later
// A chip in the top bar: a dot, a few words, and a chevron when it opens a menu.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

QQC2.AbstractButton {
    id: chip
    property var dot: null
    property string sub: ""
    property bool warn: false
    property bool menu: false
    implicitHeight: 34
    implicitWidth: row.implicitWidth + 26
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    Accessible.role: Accessible.Button
    Accessible.name: text + " " + sub
    background: Rectangle {
        radius: height / 2
        color: chip.hovered ? Theme.control : Theme.card
        border.width: chip.visualFocus ? 1.5 : 1
        border.color: chip.visualFocus ? Theme.accent : (chip.warn ? Theme.alpha(Theme.warn, 0.55) : Theme.border)
    }
    contentItem: Item {
        RowLayout {
            id: row
            anchors.centerIn: parent
            spacing: 7
            Rectangle { visible: chip.dot !== null; width: 8; height: 8; radius: 4; color: chip.dot || "transparent" }
            QQC2.Label { text: chip.text; color: Theme.text; font.family: Theme.sans; font.pixelSize: Theme.px(12) }
            QQC2.Label { visible: chip.sub.length > 0; text: chip.sub; color: Theme.muted; font.family: Theme.sans; font.pixelSize: Theme.px(12) }
            QQC2.Label { visible: chip.menu; text: "⌄"; color: Theme.muted; font.pixelSize: Theme.px(12) }
        }
    }
    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.NoButton }
}
