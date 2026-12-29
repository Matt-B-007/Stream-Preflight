// SPDX-License-Identifier: GPL-3.0-or-later
// A checkbox drawn in the app's own colours, so it's clear on every theme.
import QtQuick
import QtQuick.Controls as QQC2

QQC2.CheckBox {
    id: box
    spacing: 10
    padding: 4
    hoverEnabled: true
    indicator: Rectangle {
        x: box.leftPadding
        y: (box.height - height) / 2
        width: 18
        height: 18
        radius: 5
        color: box.checked ? Theme.fill : Theme.inset
        border.width: box.visualFocus ? 2 : 1
        border.color: box.checked || box.visualFocus || box.hovered ? Theme.accent : Theme.muted
        Canvas {
            anchors.fill: parent
            visible: box.checked
            property color c: Theme.fillText
            onCChanged: requestPaint()
            onPaint: {
                var ctx = getContext("2d"); ctx.reset(); ctx.strokeStyle = c; ctx.lineWidth = 2.2
                ctx.beginPath(); ctx.moveTo(4, 9.5); ctx.lineTo(7.6, 13); ctx.lineTo(14, 5.5); ctx.stroke()
            }
        }
    }
    contentItem: Body {
        leftPadding: box.indicator.width + box.spacing
        text: box.text
        color: Theme.text
        verticalAlignment: Text.AlignVCenter
    }
}
