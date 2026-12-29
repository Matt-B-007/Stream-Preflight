// SPDX-License-Identifier: GPL-3.0-or-later
// One way to fix something: the settings to change (now → change to), each
// with a plain explanation and "Show me where".
import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: ov
    property var opt: null
    property bool showName: false
    // The fix on screen, not one of the other ways.
    property bool large: false
    visible: opt !== null
    Layout.fillWidth: true
    spacing: 6
    Body { visible: ov.showName; text: ov.opt?.name ?? ""; strong: true; color: Theme.text; Layout.fillWidth: true }
    Body { visible: (ov.opt?.changes.length ?? 0) === 0; text: (ov.large ? "Where: " : "") + (ov.opt?.menu ?? ""); size: ov.large ? 15 : 12; color: ov.large ? Theme.text : Theme.muted; Layout.fillWidth: true }
    Body { visible: !!ov.opt?.explain; text: ov.opt && ov.opt.explain ? ov.opt.explain : ""; size: 12.5; Layout.fillWidth: true }
    Repeater {
        model: ov.opt?.changes ?? []
        delegate: Rectangle {
            required property var modelData
            Layout.fillWidth: true
            radius: 10
            color: Theme.inset
            border.color: Theme.border
            implicitHeight: cc.implicitHeight + 20
            Accessible.role: Accessible.StaticText
            Accessible.name: modelData.setting + ": now " + (modelData.now || "unknown") + ", change to " + modelData.to
            ColumnLayout {
                id: cc
                anchors.fill: parent
                anchors.margins: 10
                anchors.leftMargin: 14
                spacing: 4
                RowLayout {
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Body { text: modelData.setting; strong: true; color: Theme.text }
                        Body { text: modelData.menu; size: ov.large ? 14 : 12; color: ov.large ? Theme.textSoft : Theme.muted; Layout.fillWidth: true }
                    }
                    ColumnLayout {
                        visible: !!modelData.now
                        spacing: 0
                        Caps { text: "Now"; size: 10 }
                        Body { text: modelData.now || ""; monoFont: true; size: ov.large ? 18 : 14; color: Theme.textSoft }
                    }
                    Body { text: "→"; color: Theme.muted; Layout.leftMargin: 6; Layout.rightMargin: 6 }
                    ColumnLayout {
                        spacing: 0
                        Caps { text: "Change to"; size: 10; tint: Theme.accent }
                        Body { text: modelData.to; monoFont: true; size: ov.large ? 18 : 14; color: Theme.accent; strong: true }
                    }
                }
                Body { visible: !!modelData.explain; text: modelData.explain || ""; size: 12.5; Layout.fillWidth: true }
                Fold {
                    visible: !!modelData.where
                    title: "Show me where"
                    strong: false
                    Body { text: modelData.where ? "In OBS: " + modelData.menu + ". Look for \"" + modelData.setting + "\"." : ""; size: 13; Layout.fillWidth: true }
                    ObsSketch { menu: modelData.menu; setting: modelData.setting }
                }
            }
        }
    }
}
