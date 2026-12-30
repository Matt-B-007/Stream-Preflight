// SPDX-License-Identifier: GPL-3.0-or-later
// One line of the preflight checklist: a mark, what it is, a dotted line and
// the answer. Each mark has its own shape: a ticked circle, a warning
// triangle, a dashed circle for "not known", and a box for your own ticks.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: row
    property var d: ({})
    readonly property bool mine: d.mark === "tick"
    readonly property bool warn: d.mark === "warn"
    Layout.fillWidth: true
    spacing: 0
    RowLayout {
        Layout.fillWidth: true
        Layout.minimumHeight: 42
        spacing: 14
        Canvas {
            visible: !row.mine
            implicitWidth: 24
            implicitHeight: 24
            property string mark: row.d.mark ?? ""
            property color ok: Theme.success
            property color amber: Theme.warn
            property color dim: Theme.muted
            property color ink: Theme.inkOn(Theme.warn)
            onMarkChanged: requestPaint()
            onOkChanged: requestPaint()
            onAmberChanged: requestPaint()
            Accessible.ignored: true
            onPaint: {
                var c = getContext("2d")
                c.reset()
                c.lineCap = "round"
                c.lineJoin = "round"
                if (mark === "ok") {
                    c.lineWidth = 2
                    c.strokeStyle = ok
                    c.beginPath(); c.arc(12, 12, 10, 0, 2 * Math.PI); c.stroke()
                    c.beginPath(); c.moveTo(7.6, 12.4); c.lineTo(10.8, 15.6); c.lineTo(16.6, 9); c.stroke()
                } else if (mark === "warn") {
                    c.fillStyle = amber
                    c.beginPath(); c.moveTo(12, 2); c.lineTo(23, 21.5); c.lineTo(1, 21.5); c.closePath(); c.fill()
                    c.strokeStyle = ink
                    c.lineWidth = 2.3
                    c.beginPath(); c.moveTo(12, 9.5); c.lineTo(12, 14.3); c.stroke()
                    c.beginPath(); c.moveTo(12, 18); c.lineTo(12, 18.1); c.stroke()
                } else {
                    c.lineWidth = 2
                    c.lineCap = "butt"
                    c.strokeStyle = dim
                    for (var k = 0; k < 9; k++) {
                        var a = k * 2 * Math.PI / 9
                        c.beginPath(); c.arc(12, 12, 10, a, a + 0.42); c.stroke()
                    }
                }
            }
        }
        TickBox {
            visible: row.mine
            leftPadding: 3
            spacing: 17
            text: row.d.name ?? ""
            checked: !!row.d.done
            onToggled: Store.act("tick", row.d.key)
        }
        Body {
            visible: !row.mine
            text: row.d.name ?? ""
            size: 15
            strong: row.warn
            color: Theme.text
            Layout.maximumWidth: 620
            Accessible.role: Accessible.StaticText
            Accessible.name: (row.d.name ?? "") + ": " + (row.warn ? "to look at, " : row.d.mark === "ok" ? "good, " : "not known, ") + (row.d.answer ?? "")
        }
        // The dotted line that leads to the answer.
        Canvas {
            id: dots
            Layout.fillWidth: true
            Layout.minimumWidth: 16
            implicitHeight: 6
            property color c: Theme.borderStrong
            onCChanged: requestPaint()
            onWidthChanged: requestPaint()
            Accessible.ignored: true
            onPaint: {
                var g = getContext("2d")
                g.reset()
                g.fillStyle = c
                for (var x = 1; x < width; x += 6) { g.beginPath(); g.arc(x, 4, 1, 0, 2 * Math.PI); g.fill() }
            }
        }
        Body {
            text: row.d.answer ?? ""
            monoFont: true
            color: row.warn ? Theme.warn : row.d.mark === "ok" ? Theme.textSoft : Theme.muted
            wrapMode: Text.NoWrap
        }
        SoftButton { visible: !!row.d.ack; text: "Don't check again"; onClicked: Store.act("ack", row.d.key) }
    }
    Body { visible: (row.d.detail ?? "").length > 0; text: row.d.detail ?? ""; size: 13; color: Theme.muted; Layout.fillWidth: true; Layout.leftMargin: 38; Layout.bottomMargin: 6 }
}
