// SPDX-License-Identifier: GPL-3.0-or-later
// An upper-case label with wide letter spacing, for the cockpit feel.
import QtQuick
import QtQuick.Controls as QQC2

QQC2.Label {
    property real size: 12
    property color tint: Theme.muted
    text: ""
    font.family: Theme.sans
    font.pixelSize: Theme.px(size)
    font.weight: Font.DemiBold
    font.capitalization: Font.AllUppercase
    font.letterSpacing: size * 0.16
    color: tint
    Accessible.name: text
}
