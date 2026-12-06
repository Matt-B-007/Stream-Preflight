// SPDX-License-Identifier: GPL-3.0-or-later
// Help: common questions, the words Preflight uses, and how to report.
import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: hp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.s.screen === "help" ? (Store.s.page || ({})) : ({})

    Caps { text: "Help"; tint: Theme.accent }
    Body { text: "How can we help?"; titleFont: true; size: 22; color: Theme.text }
    Card {
        Repeater {
            model: p.topics || []
            delegate: ColumnLayout {
                id: topic
                required property var modelData
                required property int index
                Layout.fillWidth: true
                Rectangle { visible: index > 0; Layout.fillWidth: true; height: 1; color: Theme.border }
                Fold {
                    open: modelData.open
                    title: modelData.q
                    Repeater {
                        model: modelData.steps
                        delegate: RowLayout {
                            required property string modelData
                            required property int index
                            Layout.fillWidth: true
                            Body { text: (index + 1) + "."; monoFont: true; color: Theme.accent; Layout.alignment: Qt.AlignTop }
                            Body { text: modelData; Layout.fillWidth: true }
                        }
                    }
                    SoftButton { visible: topic.index === 0; text: "Open OBS connection settings"; onClicked: Store.act("settings_tab", 4) }
                    Body { visible: !!(topic.index === 3 && p.ffmpeg); text: "ffmpeg is installed."; size: 12; color: Theme.muted }
                }
            }
        }
    }
    Card {
        Body { text: "Something wrong?"; strong: true; size: 16; color: Theme.text }
        Body { text: "A report has your settings and measurements, with names, folders and IDs taken out. You see it before anything is sent."; Layout.fillWidth: true }
        RowLayout {
            GlowButton { text: "Send a report"; onClicked: Store.act("open_report", "From Help") }
            SoftButton { text: "Take the tour"; onClicked: Store.act("tour", "start") }
            SoftButton { text: "Keyboard shortcuts"; onClicked: Store.act("shortcuts", true) }
        }
        Body { visible: !p.ffmpeg; text: "Viewer previews need ffmpeg: sudo pacman -S ffmpeg"; size: 12; color: Theme.muted }
        Body { visible: !!p.own; text: p.own || ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
    }
    Fold {
        title: "Words Preflight uses"
        Repeater {
            model: p.glossary || []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 0
                Body { text: modelData[0]; strong: true; color: Theme.text }
                Body { text: modelData[1]; size: 13; Layout.fillWidth: true }
            }
        }
    }
    Fold {
        title: "Where Preflight keeps its files"
        Repeater {
            model: p.folders || []
            delegate: Body { required property string modelData; text: modelData; monoFont: true; size: 12; color: Theme.muted; Layout.fillWidth: true }
        }
    }
}
