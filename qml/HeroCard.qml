// SPDX-License-Identifier: GPL-3.0-or-later
// The "do this next" card: radius 16, a lime edge and corner brackets.
import QtQuick
import QtQuick.Layouts

Rectangle {
    id: hero
    default property alias content: col.data
    property alias spacing: col.spacing
    property bool active: true
    color: Theme.card
    radius: 16
    border.width: 1
    border.color: Theme.alpha(Theme.accent, active ? 0.47 : 0.18)
    implicitHeight: col.implicitHeight + 48
    Layout.fillWidth: true
    ColumnLayout {
        id: col
        anchors.fill: parent
        anchors.margins: 24
        spacing: 8
    }
    Repeater {
        model: hero.active ? 4 : 0
        delegate: Item {
            required property int index
            readonly property bool isRight: index % 2 === 1
            readonly property bool isBottom: index >= 2
            x: isRight ? hero.width - 8 - 12 : 8
            y: isBottom ? hero.height - 8 - 12 : 8
            width: 12
            height: 12
            Rectangle { x: parent.isRight ? 0 : 0; y: parent.isBottom ? 10 : 0; width: 12; height: 2; color: Theme.alpha(Theme.accent, 0.86) }
            Rectangle { x: parent.isRight ? 10 : 0; y: 0; width: 2; height: 12; color: Theme.alpha(Theme.accent, 0.86) }
        }
    }
}
