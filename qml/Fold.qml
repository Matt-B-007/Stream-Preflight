// SPDX-License-Identifier: GPL-3.0-or-later
// A heading that opens and closes what's under it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: fold
    property string title: ""
    property bool open: false
    property bool strong: true
    default property alias content: inner.data
    spacing: 6
    Layout.fillWidth: true
    QQC2.AbstractButton {
        id: head
        Layout.fillWidth: true
        implicitHeight: hl.implicitHeight + 6
        focusPolicy: Qt.StrongFocus
        Accessible.role: Accessible.Button
        Accessible.name: fold.title + (fold.open ? ", open" : ", closed")
        onClicked: fold.open = !fold.open
        contentItem: RowLayout {
            id: hl
            spacing: 6
            QQC2.Label { text: fold.open ? "▾" : "▸"; color: Theme.textSoft; font.pixelSize: Theme.px(12) }
            Body { text: fold.title; strong: fold.strong; color: Theme.text; Layout.fillWidth: true }
        }
        background: Rectangle { color: "transparent"; border.color: Theme.accent; border.width: head.visualFocus ? 1.5 : 0; radius: 4 }
    }
    ColumnLayout {
        id: inner
        visible: fold.open
        Layout.fillWidth: true
        Layout.leftMargin: 18
        spacing: 6
    }
}
