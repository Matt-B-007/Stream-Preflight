// SPDX-License-Identifier: GPL-3.0-or-later
// A flat icon button with a tooltip.
import QtQuick
import QtQuick.Controls as QQC2
import org.kde.kirigami as Kirigami

QQC2.AbstractButton {
    id: b
    property string glyph: ""
    property string label: ""
    implicitWidth: 30
    implicitHeight: 30
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    Accessible.role: Accessible.Button
    Accessible.name: label
    QQC2.ToolTip.visible: hovered
    QQC2.ToolTip.delay: 500
    QQC2.ToolTip.text: label
    background: Rectangle {
        radius: 8
        color: b.hovered ? Theme.control : "transparent"
        border.color: Theme.accent
        border.width: b.visualFocus ? 1.5 : 0
    }
    contentItem: Item {
        Kirigami.Icon {
            anchors.centerIn: parent
            width: 18
            height: 18
            source: "qrc:/qt/qml/org/streampreflight/app/assets/icon/" + b.glyph + ".svg"
            isMask: true
            color: Theme.text
        }
    }
}
