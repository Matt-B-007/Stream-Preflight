// SPDX-License-Identifier: GPL-3.0-or-later
// A step's circle: a tick when done, else its number (lime when it's the one
// to do now) or "!" when it needs a look.
import QtQuick

Rectangle {
    id: dot
    property string text: ""
    property bool done: false
    property bool now: false
    property bool warn: false
    implicitWidth: 24
    implicitHeight: 24
    radius: 12
    color: done ? Theme.successBg : "transparent"
    border.width: done ? 0 : 1.5
    border.color: warn ? Theme.warn : (now ? Theme.accent : Theme.placeholder)
    Canvas {
        anchors.fill: parent
        visible: dot.done
        property color c: Theme.success
        onCChanged: requestPaint()
        onPaint: {
            var ctx = getContext("2d")
            ctx.reset()
            ctx.strokeStyle = c
            ctx.lineWidth = 2
            ctx.beginPath(); ctx.moveTo(7, 12); ctx.lineTo(10.5, 15.5); ctx.lineTo(17, 9); ctx.stroke()
        }
    }
    Body {
        anchors.centerIn: parent
        visible: !dot.done
        text: dot.warn ? "!" : dot.text
        size: 12
        strong: true
        color: dot.warn ? Theme.warn : (dot.now ? Theme.accent : Theme.muted)
        wrapMode: Text.NoWrap
    }
}
