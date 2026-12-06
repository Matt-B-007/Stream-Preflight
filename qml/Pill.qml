// SPDX-License-Identifier: GPL-3.0-or-later
// A small rounded label ("Good", "Check").
import QtQuick
import QtQuick.Controls as QQC2

Rectangle {
    property string text: ""
    property string tone: "good"
    property color fg: Theme.tone(tone)
    property color bgc: Theme.toneBg(tone)
    implicitWidth: lab.implicitWidth + 20
    implicitHeight: lab.implicitHeight + 6
    radius: height / 2
    color: bgc
    Accessible.role: Accessible.StaticText
    Accessible.name: text
    QQC2.Label {
        id: lab
        anchors.centerIn: parent
        text: parent.text
        color: parent.fg
        font.family: Theme.sans
        font.pixelSize: Theme.px(12)
        font.weight: Font.DemiBold
    }
}
