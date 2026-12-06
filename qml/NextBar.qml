// SPDX-License-Identifier: GPL-3.0-or-later
// The Next bar: one line on what to do, and its button.
import QtQuick
import QtQuick.Layouts

Item {
    implicitHeight: 80
    readonly property var n: Store.shell.next || ({})
    Rectangle {
        anchors.fill: parent
        anchors.leftMargin: 24
        anchors.rightMargin: 24
        anchors.topMargin: 6
        anchors.bottomMargin: 16
        radius: 16
        color: Theme.card
        border.color: Theme.border
        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: 24
            anchors.rightMargin: 14
            spacing: 12
            Caps { text: "Next"; tint: Theme.accent }
            Body { text: n.line || ""; color: Theme.text; Layout.fillWidth: true; elide: Text.ElideRight; maximumLineCount: 2 }
            GlowButton { visible: !!n.button; text: n.button || ""; onClicked: Store.act("next") }
        }
    }
}
