// SPDX-License-Identifier: GPL-3.0-or-later
// History: your last stream in detail, then everything that happened.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: hp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.s.screen === "history" ? (Store.s.page || ({})) : ({})
    readonly property var s: p.stream || null

    Caps { text: "History"; tint: Theme.accent }
    Body { text: hp.s ? "Your last stream" : "Nothing here yet"; titleFont: true; size: 22; color: Theme.text }

    Banner {
        visible: !!p.live
        tone: "good"
        title: p.live ? p.live.head : ""
        text: p.live ? p.live.text : ""
        buttons: [["See it live", "nav:live"]]
        onClicked: (a) => Store.act("nav", "live")
    }
    Card {
        visible: !!(!hp.s && (p.timeline || []).length === 0)
        Body { text: "After your first test or stream, this page shows what happened and what changed in between."; Layout.fillWidth: true }
    }

    HeroCard {
        visible: !!hp.s
        RowLayout {
            Layout.fillWidth: true
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3
                Body { text: hp.s ? hp.s.grade : ""; titleFont: true; size: 24; color: hp.s ? Theme.tone(hp.s.tone) : Theme.text }
                Body { text: hp.s ? hp.s.line : ""; Layout.fillWidth: true }
                Body { visible: !!(hp.s && hp.s.partial); text: "Preflight wasn't running for the whole stream, so this covers part of it."; size: 12; color: Theme.muted }
                Body { visible: !!(hp.s && hp.s.test); text: "This was a bandwidth test: viewers didn't see it."; size: 12; color: Theme.muted }
            }
            QQC2.ComboBox {
                visible: !!(hp.s && hp.s.past.length > 1)
                model: hp.s ? hp.s.past.map(function (x) { return x.label }) : []
                currentIndex: hp.s ? Math.max(0, hp.s.past.findIndex(function (x) { return x.sel })) : 0
                onActivated: (i) => Store.act("stream_sel", i)
                implicitWidth: 300
            }
        }
        Body { text: "What to change"; strong: true; color: Theme.text; Layout.topMargin: 6 }
        Body { visible: !!(hp.s && hp.s.advice.length === 0); text: hp.s ? hp.s.no_advice : ""; Layout.fillWidth: true }
        Repeater {
            model: hp.s ? hp.s.advice : []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 1
                Body { text: modelData.title; strong: true; color: Theme.warn; Layout.fillWidth: true }
                Body { text: modelData.why; Layout.fillWidth: true }
                Body { text: modelData.menu; monoFont: true; size: 12; color: Theme.muted; Layout.fillWidth: true }
            }
        }
    }
    RowLayout {
        visible: !!hp.s
        Layout.fillWidth: true
        spacing: 12
        Repeater {
            model: hp.s ? hp.s.cards : []
            delegate: Card {
                required property var modelData
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                Layout.fillHeight: true
                RowLayout {
                    Caps { text: modelData.name; Layout.fillWidth: true }
                    Pill { text: modelData.label; tone: modelData.tone }
                }
                Body { text: modelData.head; strong: true; color: Theme.text; Layout.fillWidth: true }
                Body { text: modelData.meaning; size: 12; Layout.fillWidth: true }
            }
        }
    }
    Card {
        visible: !!hp.s
        Body { text: "Bitrate"; strong: true; size: 16; color: Theme.text }
        Body { text: hp.s ? hp.s.bitrate : ""; Layout.fillWidth: true }
        Body { visible: !!(hp.s && !!hp.s.low); text: hp.s && hp.s.low ? hp.s.low : ""; size: 13; Layout.fillWidth: true }
        Rectangle {
            visible: !!(hp.s && hp.s.series.length > 2)
            Layout.fillWidth: true
            implicitHeight: 120
            radius: 8
            color: Theme.inset
            Sparkline { anchors.fill: parent; anchors.margins: 8; values: hp.s ? hp.s.series : []; fromZero: true; maxValue: hp.s ? hp.s.max : 0 }
        }
        Body { text: hp.s ? hp.s.pc : ""; size: 13; Layout.fillWidth: true }
        Body { visible: !!(hp.s && hp.s.reconnects > 0); text: hp.s ? "OBS reconnected " + hp.s.reconnects + " time" + (hp.s.reconnects === 1 ? "" : "s") + "." : ""; color: Theme.warn }
        Body { visible: !!(hp.s && hp.s.outputs.length > 0); text: hp.s ? "Outputs: " + hp.s.outputs : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
        Body { visible: !!(hp.s && !!hp.s.recording); text: hp.s && hp.s.recording ? hp.s.recording : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
        Body { visible: !!(hp.s && hp.s.moments.length > 0); text: "Moments to look at"; strong: true; color: Theme.text; Layout.topMargin: 4 }
        Repeater {
            model: hp.s ? hp.s.moments : []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                Body { text: modelData.when; monoFont: true; size: 13; color: Theme.accent; Layout.preferredWidth: 110 }
                Body { text: modelData.text; Layout.fillWidth: true }
            }
        }
        LinkButton { text: "Something looks wrong? Send a report"; size: 12; onClicked: Store.act("report_stream") }
    }

    Card {
        visible: (p.timeline || []).length > 0
        Body { text: "Tests, changes and streams"; strong: true; size: 16; color: Theme.text }
        Repeater {
            model: p.timeline || []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 12
                Body { text: modelData.when; size: 12; color: Theme.muted; Layout.preferredWidth: 130; Layout.alignment: Qt.AlignTop }
                Pill { text: modelData.kind; tone: modelData.tone; Layout.preferredWidth: 70; Layout.alignment: Qt.AlignTop }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 0
                    Body { text: modelData.text; color: Theme.text; Layout.fillWidth: true }
                    Body { visible: modelData.sub.length > 0; text: modelData.sub; size: 12; color: Theme.muted; Layout.fillWidth: true }
                }
            }
        }
    }

    Fold {
        visible: (p.hours || []).length > 0
        title: "Your upload by time of day"
        Repeater {
            model: p.hours || []
            delegate: RowLayout {
                required property var modelData
                Body { text: modelData[0]; monoFont: true; Layout.preferredWidth: 70 }
                Body { text: modelData[1]; monoFont: true; color: Theme.text; Layout.preferredWidth: 100 }
                Body { text: modelData[2] + " readings"; size: 12; color: Theme.muted }
            }
        }
    }
    Fold {
        visible: (p.originals || []).length > 0
        title: "Your settings before Preflight"
        Repeater {
            model: p.originals || []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                Body { text: modelData.game; strong: true; color: Theme.text }
                Repeater {
                    model: modelData.rows
                    delegate: RowLayout {
                        required property var modelData
                        Body { text: modelData[0]; Layout.preferredWidth: 220 }
                        Body { text: modelData[1]; color: Theme.muted; Layout.preferredWidth: 160 }
                        Body { text: modelData[2]; color: modelData[3] ? Theme.accent : Theme.muted }
                    }
                }
            }
        }
    }
    Fold {
        title: "Saved setups (" + (p.setups || []).length + ")"
        RowLayout {
            Layout.fillWidth: true
            QQC2.TextField { id: setupName; placeholderText: "Name this setup, for example \"Tournament\""; Layout.fillWidth: true; Accessible.name: "Setup name" }
            SoftButton { text: "Save"; enabled: setupName.text.trim().length > 0; onClicked: { Store.act("save_setup", setupName.text); setupName.text = "" } }
        }
        Repeater {
            model: p.setups || []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                Body { text: modelData[0]; strong: true; color: Theme.text; Layout.preferredWidth: 180 }
                Body { text: modelData[1]; size: 12; color: Theme.muted; Layout.preferredWidth: 130 }
                Body { text: "score " + modelData[2]; monoFont: true; size: 12; Layout.preferredWidth: 80 }
                Body { text: modelData[3]; size: 12; Layout.fillWidth: true }
            }
        }
    }
}
