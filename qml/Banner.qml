// SPDX-License-Identifier: GPL-3.0-or-later
// A banner across the top of the page: tinted, a bold line, text, buttons.
import QtQuick
import QtQuick.Layouts

Rectangle {
    id: b
    property string tone: "warn"
    property string title: ""
    property string text: ""
    property var buttons: []
    signal clicked(string act)
    color: Theme.toneBg(tone)
    radius: 12
    border.color: Theme.alpha(Theme.tone(tone), 0.5)
    implicitHeight: lay.implicitHeight + 28
    Layout.fillWidth: true
    Accessible.role: Accessible.AlertMessage
    Accessible.name: title + " " + text
    ColumnLayout {
        id: lay
        anchors.fill: parent
        anchors.margins: 14
        spacing: 6
        Body { text: b.title; strong: true; color: Theme.tone(b.tone); Layout.fillWidth: true; visible: text.length > 0 }
        Body { text: b.text; Layout.fillWidth: true; visible: text.length > 0 }
        Flow {
            Layout.fillWidth: true
            spacing: 8
            visible: b.buttons.length > 0
            Repeater {
                model: b.buttons
                delegate: SoftButton {
                    required property var modelData
                    text: modelData[0]
                    onClicked: b.clicked(modelData[1])
                }
            }
        }
    }
}
