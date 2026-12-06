// SPDX-License-Identifier: GPL-3.0-or-later
// The main button of a screen, the only thing that glows.
import QtQuick
import QtQuick.Controls as QQC2

QQC2.AbstractButton {
    id: btn
    implicitWidth: lab.implicitWidth + 48
    implicitHeight: 44
    focusPolicy: Qt.StrongFocus
    Accessible.role: Accessible.Button
    Accessible.name: text
    background: Item {
        Rectangle {
            anchors.fill: parent
            anchors.margins: -6
            radius: 14
            color: Theme.alpha(Theme.fill, btn.hovered ? 0.22 : 0.14)
            visible: Theme.dark
        }
        Rectangle {
            anchors.fill: parent
            radius: 8
            color: btn.down ? Qt.darker(Theme.fill, 1.08) : (btn.hovered ? Qt.lighter(Theme.fill, 1.06) : Theme.fill)
        }
        Rectangle {
            anchors.fill: parent
            anchors.margins: -3
            radius: 10
            color: "transparent"
            border.color: Theme.accent
            border.width: 1.5
            visible: btn.visualFocus
        }
    }
    contentItem: QQC2.Label {
        id: lab
        text: btn.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        color: Theme.fillText
        font.family: Theme.sans
        font.pixelSize: Theme.px(14)
        font.weight: Font.DemiBold
        font.capitalization: Font.AllUppercase
        font.letterSpacing: 1.2
    }
}
