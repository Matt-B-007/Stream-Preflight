// SPDX-License-Identifier: GPL-3.0-or-later
// The Deck's big ring: one 0–100 score with a word under it.
import QtQuick
import QtQuick.Controls as QQC2

Item {
    id: ring
    property var value: null
    property string word: ""
    property real size: 132
    // Something important is left to fix: never green.
    property bool warn: false
    implicitWidth: size
    implicitHeight: size
    Accessible.role: Accessible.Graphic
    Accessible.name: value === null ? word : (value + " of 100, " + word)
    Canvas {
        id: cv
        anchors.fill: parent
        property color track: Theme.alpha(Theme.text, 0.08)
        property color col: ring.value === null ? Theme.muted : (ring.warn && ring.value >= 75 ? Theme.warn : Theme.scoreColor(ring.value))
        onColChanged: requestPaint()
        onTrackChanged: requestPaint()
        Connections { target: ring; function onValueChanged() { cv.requestPaint() } }
        onPaint: {
            var ctx = getContext("2d")
            ctx.reset()
            var w = ring.size * 0.09
            var r = ring.size / 2 - w / 2 - 1
            ctx.lineWidth = w
            ctx.strokeStyle = track
            ctx.beginPath()
            ctx.arc(width / 2, height / 2, r, 0, 2 * Math.PI)
            ctx.stroke()
            if (ring.value !== null) {
                ctx.strokeStyle = col
                ctx.beginPath()
                ctx.arc(width / 2, height / 2, r, -Math.PI / 2, -Math.PI / 2 + 2 * Math.PI * ring.value / 100)
                ctx.stroke()
            }
        }
    }
    Column {
        anchors.centerIn: parent
        spacing: 0
        QQC2.Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: ring.value === null ? "–" : ring.value
            color: Theme.text
            font.family: Theme.sans
            font.pixelSize: ring.size * 0.27
        }
        QQC2.Label {
            anchors.horizontalCenter: parent.horizontalCenter
            text: ring.word.toUpperCase()
            color: Theme.textSoft
            font.family: Theme.sans
            font.pixelSize: ring.size * 0.085
        }
    }
}
