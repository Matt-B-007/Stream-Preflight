// SPDX-License-Identifier: GPL-3.0-or-later
// One of several choices (a radio button), in the app's own colours.
import QtQuick
import QtQuick.Controls as QQC2

QQC2.RadioButton {
    id: dot
    spacing: 10
    padding: 4
    hoverEnabled: true
    indicator: Rectangle {
        x: dot.leftPadding
        y: (dot.height - height) / 2
        width: 18
        height: 18
        radius: 9
        color: Theme.inset
        border.width: dot.checked || dot.visualFocus ? 2 : 1
        border.color: dot.checked || dot.visualFocus || dot.hovered ? Theme.accent : Theme.muted
        Rectangle { anchors.centerIn: parent; width: 8; height: 8; radius: 4; color: Theme.accent; visible: dot.checked }
    }
    contentItem: Body {
        leftPadding: dot.indicator.width + dot.spacing
        text: dot.text
        color: Theme.text
        verticalAlignment: Text.AlignVCenter
    }
}
