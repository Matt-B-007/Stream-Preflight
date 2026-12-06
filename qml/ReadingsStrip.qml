// SPDX-License-Identifier: GPL-3.0-or-later
// The readings strip above Fixes, Ready and Your setup: what the last test
// (or the stream, while live) measured, each with a small graph.
import QtQuick
import QtQuick.Layouts

RowLayout {
    id: rs
    readonly property var tiles: Store.s.readings || []
    visible: tiles.length > 0
    spacing: 12
    Repeater {
        model: rs.tiles
        delegate: Rectangle {
            required property var modelData
            Layout.fillWidth: true
            Layout.preferredWidth: 1
            Layout.maximumWidth: 300
            radius: 12
            color: Theme.card
            border.color: Theme.border
            implicitHeight: 74
            Accessible.role: Accessible.StaticText
            Accessible.name: modelData.label + ": " + modelData.value
            Caps { x: 14; y: 10; text: modelData.label; size: 11 }
            Body { x: 14; y: 30; text: modelData.value; monoFont: true; size: 20; color: Theme.tone(modelData.tone) }
            Sparkline {
                anchors.right: parent.right
                anchors.rightMargin: 12
                y: 22
                width: parent.width * 0.45
                height: 40
                values: modelData.series
                col: Theme.tone(modelData.tone)
            }
        }
    }
    Item { Layout.fillWidth: true; visible: rs.tiles.length < 4 }
}
