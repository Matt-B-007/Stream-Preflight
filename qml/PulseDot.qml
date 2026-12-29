// SPDX-License-Identifier: GPL-3.0-or-later
// A dot that breathes while something is going on (still with Reduce motion).
import QtQuick

Rectangle {
    id: dot
    property bool active: false
    property int size: 8
    width: size
    height: size
    radius: size / 2
    SequentialAnimation on opacity {
        running: dot.active && !Theme.reduceMotion
        loops: Animation.Infinite
        NumberAnimation { to: 0.35; duration: 900 }
        NumberAnimation { to: 1; duration: 900 }
    }
}
