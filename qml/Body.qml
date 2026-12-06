// SPDX-License-Identifier: GPL-3.0-or-later
// Wrapping text in the body font.
import QtQuick
import QtQuick.Controls as QQC2

QQC2.Label {
    property real size: 14
    property bool strong: false
    property bool monoFont: false
    property bool titleFont: false
    color: Theme.textSoft
    wrapMode: Text.WordWrap
    textFormat: Text.PlainText
    font.family: titleFont ? Theme.title : (monoFont ? Theme.mono : Theme.sans)
    font.pixelSize: Theme.px(size)
    font.weight: (strong || titleFont) ? Font.DemiBold : Font.Normal
}
