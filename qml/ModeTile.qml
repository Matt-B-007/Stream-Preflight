// SPDX-License-Identifier: GPL-3.0-or-later
// One test choice: a radio dot and title, a green lead and what it measures.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

QQC2.AbstractButton {
    id: t
    property string lead: ""
    property string desc: ""
    checkable: false
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    implicitHeight: Math.max(92, col.implicitHeight + 28)
    Accessible.role: Accessible.RadioButton
    Accessible.name: text
    Accessible.checkable: true
    Accessible.checked: checked
    background: Rectangle {
        radius: 12
        color: t.checked ? Theme.accentBg : Theme.inset
        border.width: t.checked ? 2 : 1
        border.color: t.checked || t.visualFocus ? Theme.accent : (t.hovered ? Theme.borderStrong : Theme.border)
    }
    contentItem: ColumnLayout {
        id: col
        anchors.fill: parent
        anchors.margins: 14
        spacing: 6
        RowLayout {
            spacing: 8
            Rectangle {
                width: 16; height: 16; radius: 8
                color: "transparent"
                border.width: 1.5
                border.color: t.checked ? Theme.accent : Theme.muted
                Rectangle { anchors.centerIn: parent; width: 7; height: 7; radius: 3.5; color: Theme.accent; visible: t.checked }
            }
            Body { text: t.text; strong: true; size: 15; color: Theme.text }
        }
        Body { visible: t.lead.length > 0; text: t.lead; size: 13; color: Theme.success; Layout.fillWidth: true }
        Body { text: t.desc; size: 13; Layout.fillWidth: true }
        Item { Layout.fillHeight: true }
    }
    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.NoButton }
}
