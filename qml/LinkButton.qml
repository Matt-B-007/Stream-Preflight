// SPDX-License-Identifier: GPL-3.0-or-later
// An underlined link that goes somewhere or does a small thing.
import QtQuick
import QtQuick.Controls as QQC2

QQC2.AbstractButton {
    id: link
    property color tint: Theme.accent
    property real size: 13
    implicitWidth: lab.implicitWidth
    implicitHeight: lab.implicitHeight + 4
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    Accessible.role: Accessible.Link
    Accessible.name: text
    contentItem: QQC2.Label {
        id: lab
        text: link.text
        color: link.hovered ? Qt.lighter(link.tint, 1.15) : link.tint
        font.family: Theme.sans
        font.pixelSize: Theme.px(link.size)
        font.underline: true
    }
    background: Rectangle {
        color: "transparent"
        border.color: Theme.accent
        border.width: link.visualFocus ? 1.5 : 0
        radius: 4
    }
    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.NoButton }
}
