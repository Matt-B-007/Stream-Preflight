// SPDX-License-Identifier: GPL-3.0-or-later
// A line graph with a faint fill, and an optional dashed target line.
import QtQuick

Canvas {
    id: sp
    property var values: []
    property var target: null
    property color col: Theme.accent
    property bool fromZero: false
    property real maxValue: 0
    onValuesChanged: requestPaint()
    onColChanged: requestPaint()
    onWidthChanged: requestPaint()
    Accessible.role: Accessible.Graphic
    Accessible.name: values.length > 0 ? "Graph, latest " + Math.round(values[values.length - 1]) : "Graph"
    onPaint: {
        var ctx = getContext("2d")
        ctx.reset()
        var v = values || []
        if (v.length < 2)
            return
        var mn = fromZero ? 0 : Math.min.apply(null, v)
        var mx = Math.max.apply(null, v)
        if (target !== null && target !== undefined)
            mx = Math.max(mx, target)
        if (maxValue > 0)
            mx = Math.max(mx, maxValue)
        if (fromZero)
            mx = mx * 1.08
        var span = Math.max(mx - mn, 0.001)
        function px(i) { return i * width / (v.length - 1) }
        function py(x) { return height - 1 - (x - mn) / span * (height - 2) }
        ctx.beginPath()
        ctx.moveTo(0, height)
        for (var i = 0; i < v.length; i++)
            ctx.lineTo(px(i), py(v[i]))
        ctx.lineTo(width, height)
        ctx.closePath()
        ctx.fillStyle = Qt.rgba(col.r, col.g, col.b, 0.12)
        ctx.fill()
        if (target !== null && target !== undefined) {
            ctx.strokeStyle = Qt.rgba(col.r, col.g, col.b, 0.55)
            ctx.lineWidth = 1
            var ty = py(target)
            for (var x = 0; x < width; x += 9) {
                ctx.beginPath(); ctx.moveTo(x, ty); ctx.lineTo(Math.min(x + 5, width), ty); ctx.stroke()
            }
        }
        ctx.strokeStyle = col
        ctx.lineWidth = 2
        ctx.beginPath()
        for (var j = 0; j < v.length; j++) {
            if (j === 0) ctx.moveTo(px(j), py(v[j])); else ctx.lineTo(px(j), py(v[j]))
        }
        ctx.stroke()
    }
}
