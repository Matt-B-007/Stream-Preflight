// SPDX-License-Identifier: GPL-3.0-or-later
// A live reading: label, big number, a thin bar and a word for it.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

Rectangle {
    id: m
    property var d: ({})
    readonly property color col: d.good ? Theme.success : Theme.warn
    color: Theme.card
    radius: 12
    border.color: Theme.border
    implicitHeight: c.implicitHeight + 24
    Layout.fillWidth: true
    Accessible.role: Accessible.StaticText
    Accessible.name: (d.label || "") + ": " + (d.value || "") + ", " + (d.word || "")
    ColumnLayout {
        id: c
        anchors.fill: parent
        anchors.margins: 12
        anchors.leftMargin: 16
        anchors.rightMargin: 16
        spacing: 5
        Caps { text: m.d.label || "" }
        QQC2.Label { text: m.d.value || ""; color: Theme.text; font.family: Theme.mono; font.pixelSize: Theme.px(24) }
        Rectangle {
            Layout.fillWidth: true
            height: 4
            radius: 2
            color: Theme.alpha(Theme.text, 0.07)
            Rectangle {
                visible: !!(m.d.frac !== null && m.d.frac !== undefined)
                width: parent.width * Math.max(0, Math.min(1, m.d.frac || 0))
                height: 4
                radius: 2
                color: m.col
            }
        }
        QQC2.Label { text: m.d.word || ""; color: m.col; font.family: Theme.sans; font.pixelSize: Theme.px(12) }
    }
}
