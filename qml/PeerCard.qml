// SPDX-License-Identifier: GPL-3.0-or-later
// Two PCs, paired: what the other PC has left to fix.
import QtQuick
import QtQuick.Layouts

Card {
    id: pc
    // {title, rows}, or null when there's nothing to show.
    property var peer: null
    visible: peer !== null
    Body { text: pc.peer?.title ?? ""; strong: true; size: 15; color: Theme.text }
    Repeater {
        model: pc.peer?.rows ?? []
        delegate: Body { required property string modelData; text: "• " + modelData; Layout.fillWidth: true }
    }
    Body { text: "Make these changes on that PC."; size: 12; color: Theme.muted; Layout.fillWidth: true }
}
