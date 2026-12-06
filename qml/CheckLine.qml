// SPDX-License-Identifier: GPL-3.0-or-later
// A checklist line: a ticked circle when done, a dashed one while waiting.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

RowLayout {
    id: line
    property bool done: false
    property string text: ""
    spacing: 10
    Accessible.role: Accessible.StaticText
    Accessible.name: text + ", " + (done ? "done" : "waiting")
    Canvas {
        id: icon
        implicitWidth: 22
        implicitHeight: 22
        property bool d: line.done
        property color ok: Theme.success
        property color wait: Theme.warn
        onDChanged: requestPaint()
        onOkChanged: requestPaint()
        onPaint: {
            var ctx = getContext("2d")
            ctx.reset()
            ctx.lineWidth = 1.5
            var cx = 11, cy = 11, r = 8
            if (d) {
                ctx.strokeStyle = ok
                ctx.beginPath(); ctx.arc(cx, cy, r, 0, 2 * Math.PI); ctx.stroke()
                ctx.beginPath(); ctx.moveTo(cx - 3.5, cy); ctx.lineTo(cx - 1, cy + 2.5); ctx.lineTo(cx + 3.5, cy - 2.5); ctx.stroke()
            } else {
                ctx.strokeStyle = wait
                for (var k = 0; k < 10; k++) {
                    var a0 = k * 2 * Math.PI / 10
                    ctx.beginPath(); ctx.arc(cx, cy, r, a0, a0 + 0.35); ctx.stroke()
                }
            }
        }
    }
    Body { text: line.text; color: line.done ? Theme.text : Theme.textSoft; Layout.fillWidth: true }
}
