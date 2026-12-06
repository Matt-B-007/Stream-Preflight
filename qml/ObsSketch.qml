// SPDX-License-Identifier: GPL-3.0-or-later
// A simple drawing of OBS's Settings window with the place outlined (drawn by
// Preflight, not a screenshot).
import QtQuick
import QtQuick.Layouts

Rectangle {
    id: sk
    property string menu: ""
    property string setting: ""
    readonly property var parts: menu.split("›").map(function (x) { return x.trim() })
    readonly property string section: parts.length > 2 ? parts[2] : (parts.length > 1 ? parts[1] : "")
    Layout.fillWidth: true
    Layout.maximumWidth: 460
    implicitHeight: 150
    radius: 8
    color: Theme.inset
    border.color: Theme.border
    Accessible.role: Accessible.Graphic
    Accessible.name: "Drawing of OBS settings: " + menu
    Rectangle { width: parent.width; height: 22; radius: 8; color: Theme.control; Body { anchors.left: parent.left; anchors.leftMargin: 10; anchors.verticalCenter: parent.verticalCenter; text: "OBS · Settings"; size: 11; color: Theme.muted } }
    Column {
        x: 10; y: 30
        spacing: 4
        Repeater {
            model: ["General", "Stream", "Output", "Audio", "Video", "Hotkeys", "Advanced"]
            delegate: Rectangle {
                required property string modelData
                width: 90; height: 14; radius: 3
                color: modelData === sk.section ? Theme.alpha(Theme.accent, 0.18) : "transparent"
                border.color: modelData === sk.section ? Theme.accent : "transparent"
                Body { anchors.left: parent.left; anchors.leftMargin: 4; anchors.verticalCenter: parent.verticalCenter; text: modelData; size: 10; color: modelData === sk.section ? Theme.accent : Theme.muted }
            }
        }
    }
    Column {
        x: 120; y: 34
        spacing: 8
        Repeater {
            model: 3
            delegate: Rectangle { required property int index; width: sk.width - 140; height: 10; radius: 3; color: Theme.alpha(Theme.text, 0.06) }
        }
        Rectangle {
            width: sk.width - 140; height: 22; radius: 4
            color: Theme.alpha(Theme.accent, 0.12)
            border.color: Theme.accent
            Body { anchors.left: parent.left; anchors.leftMargin: 8; anchors.verticalCenter: parent.verticalCenter; text: sk.setting; size: 11; color: Theme.accent; elide: Text.ElideRight; width: parent.width - 16 }
        }
        Rectangle { width: sk.width - 140; height: 10; radius: 3; color: Theme.alpha(Theme.text, 0.06) }
    }
}
