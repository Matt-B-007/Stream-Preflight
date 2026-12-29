// SPDX-License-Identifier: GPL-3.0-or-later
// Your last stream in short: how it went, its bitrate and what was lost.
import QtQuick
import QtQuick.Layouts

Card {
    id: ls
    property var last: null
    visible: !!last
    RowLayout {
        Body { text: "Last stream"; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
        Body { text: ls.last?.when ?? ""; size: 12; color: Theme.muted }
        LinkButton { text: "History"; onClicked: Store.act("nav", "history") }
    }
    Body { text: ls.last?.grade ?? ""; strong: true; color: ls.last ? Theme.tone(ls.last.tone) : Theme.text }
    Rectangle {
        visible: (ls.last?.series.length ?? 0) > 2
        Layout.fillWidth: true
        implicitHeight: 56
        radius: 8
        color: Theme.inset
        Sparkline { anchors.fill: parent; anchors.margins: 8; values: ls.last?.series ?? [] }
    }
    Flow {
        Layout.fillWidth: true
        spacing: 18
        Repeater {
            model: ls.last ? [[ls.last.dropped, "dropped by your internet"], [ls.last.skipped, "skipped by your PC"], [ls.last.kbps, "kbps average"]].concat(ls.last.moments > 0 ? [[ls.last.moments, ls.last.moments === 1 ? "moment to look at" : "moments to look at"]] : []) : []
            // Number and words together, so a narrow card never splits them.
            delegate: Row {
                required property var modelData
                spacing: 6
                Body { text: modelData[0]; monoFont: true; color: Theme.text; wrapMode: Text.NoWrap }
                Body { text: modelData[1]; wrapMode: Text.NoWrap }
            }
        }
    }
    Body { visible: !!ls.last?.recording; text: ls.last && ls.last.recording ? ls.last.recording : ""; size: 12; color: Theme.muted }
}
