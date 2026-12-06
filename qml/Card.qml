// SPDX-License-Identifier: GPL-3.0-or-later
// A card: radius 12, 1 px border, content in a column.
import QtQuick
import QtQuick.Layouts

Rectangle {
    id: card
    default property alias content: col.data
    property alias spacing: col.spacing
    property int pad: 18
    property color edge: Theme.border
    color: Theme.card
    radius: 12
    border.color: edge
    border.width: 1
    implicitHeight: col.implicitHeight + pad * 2
    Layout.fillWidth: true
    ColumnLayout {
        id: col
        anchors.fill: parent
        anchors.margins: card.pad
        spacing: 8
    }
}
