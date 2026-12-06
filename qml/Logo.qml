// SPDX-License-Identifier: GPL-3.0-or-later
// The app's mark: a lime arrow and tick on a dark tile.
import QtQuick

Canvas {
    id: logo
    property color tile: Theme.control
    property color mark: Theme.accent
    onTileChanged: requestPaint()
    onMarkChanged: requestPaint()
    Accessible.role: Accessible.Graphic
    Accessible.name: "Stream Preflight"
    onPaint: {
        var ctx = getContext("2d")
        ctx.reset()
        var s = width / 128
        ctx.fillStyle = tile
        ctx.beginPath()
        ctx.roundedRect(0, 0, width, height, 28 * s, 28 * s)
        ctx.fill()
        ctx.fillStyle = mark
        ctx.beginPath()
        ctx.moveTo(40 * s, 62 * s); ctx.lineTo(100 * s, 32 * s); ctx.lineTo(80 * s, 78 * s); ctx.lineTo(70 * s, 64 * s)
        ctx.closePath(); ctx.fill()
        ctx.strokeStyle = mark
        ctx.lineWidth = 10 * s
        ctx.beginPath()
        ctx.moveTo(30 * s, 92 * s); ctx.lineTo(54 * s, 114 * s); ctx.lineTo(104 * s, 66 * s)
        ctx.stroke()
    }
}
