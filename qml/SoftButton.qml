// SPDX-License-Identifier: GPL-3.0-or-later
// A quiet button: outlined, in the deck's colours.
import QtQuick
import QtQuick.Controls as QQC2

QQC2.AbstractButton {
    id: btn
    property bool danger: false
    readonly property color ink: danger ? Theme.bad : Theme.text
    implicitWidth: lab.implicitWidth + 28
    implicitHeight: Math.max(34, lab.implicitHeight + 14)
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    opacity: enabled ? 1 : 0.45
    Accessible.role: Accessible.Button
    Accessible.name: text
    background: Rectangle {
        radius: 8
        color: btn.down ? Theme.hover : (btn.hovered ? Theme.control : Theme.alpha(Theme.control, 0.6))
        border.color: btn.visualFocus ? Theme.accent : (danger && btn.hovered ? Theme.alpha(Theme.bad, 0.6) : Theme.borderStrong)
        border.width: btn.visualFocus ? 1.5 : 1
    }
    contentItem: QQC2.Label {
        id: lab
        text: btn.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        color: btn.ink
        font.family: Theme.sans
        font.pixelSize: Theme.px(14)
        font.weight: Font.Medium
    }
}
