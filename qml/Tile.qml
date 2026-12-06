// SPDX-License-Identifier: GPL-3.0-or-later
// One instrument of the Deck: label, Good or Check, a big value, a line under it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

QQC2.AbstractButton {
    id: tile
    property string label: ""
    property var pill: null
    property string value: ""
    property string sub: ""
    implicitHeight: col.implicitHeight + 28
    focusPolicy: Qt.StrongFocus
    hoverEnabled: true
    Accessible.role: Accessible.Button
    Accessible.name: label + ": " + value + ". " + sub + (pill ? ". " + pill.text : "")
    background: Rectangle {
        color: Theme.card
        radius: 12
        border.width: 1
        border.color: tile.visualFocus ? Theme.accent : (tile.hovered ? Theme.borderStrong : Theme.border)
    }
    contentItem: ColumnLayout {
        id: col
        spacing: 6
        anchors.fill: parent
        anchors.margins: 14
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        RowLayout {
            Layout.preferredHeight: 22
            Caps { text: tile.label; Layout.fillWidth: true }
            Pill { visible: tile.pill !== null; text: tile.pill ? tile.pill.text : ""; tone: tile.pill && tile.pill.good ? "good" : "warn" }
        }
        QQC2.Label {
            text: tile.value
            color: Theme.text
            font.family: Theme.mono
            font.pixelSize: Theme.px(21)
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
        QQC2.Label {
            text: tile.sub
            color: Theme.textSoft
            font.family: Theme.sans
            font.pixelSize: Theme.px(13)
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
    }
    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.NoButton }
}
