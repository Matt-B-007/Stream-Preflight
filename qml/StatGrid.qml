// SPDX-License-Identifier: GPL-3.0-or-later
// Numbers in a two-column grid of small boxes; a warning colours the number.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

GridLayout {
    id: g
    property var items: []
    columns: 2
    columnSpacing: 8
    rowSpacing: 8
    Layout.fillWidth: true
    Repeater {
        model: g.items
        delegate: Rectangle {
            required property var modelData
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            color: Theme.inset
            radius: 8
            implicitHeight: c.implicitHeight + 18
            Accessible.role: Accessible.StaticText
            Accessible.name: modelData[0] + ": " + modelData[1]
            ColumnLayout {
                id: c
                anchors.fill: parent
                anchors.margins: 9
                anchors.leftMargin: 12
                spacing: 2
                Caps { text: modelData[0]; size: 11 }
                QQC2.Label {
                    text: modelData[1]
                    color: modelData[2] ? Theme.warn : Theme.text
                    font.family: Theme.mono
                    font.pixelSize: Theme.px(17)
                    elide: Text.ElideRight
                    Layout.fillWidth: true
                }
            }
        }
    }
}
