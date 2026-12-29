// SPDX-License-Identifier: GPL-3.0-or-later
// History: streams, tests and changes in one list on the left; the stream you
// pick on the right.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: hp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "history" ? (Store.view.page || ({})) : ({})
    readonly property var s: p.stream || null
    readonly property bool wide: width >= 860
    // "all", "Stream" or "Test".
    property string show: "all"

    Banner {
        visible: !!p.live
        tone: "good"
        title: p.live?.head ?? ""
        text: p.live?.text ?? ""
        buttons: [["See it live", "nav:live"]]
        onClicked: (a) => Store.act("nav", "live")
    }
    Caps { text: "History"; tint: Theme.accent }
    Card {
        visible: !hp.s && (p.timeline || []).length === 0
        Body { text: "After your first test or stream, this page shows what happened and what changed in between."; Layout.fillWidth: true }
    }

    GridLayout {
        visible: !!hp.s || (p.timeline || []).length > 0
        Layout.fillWidth: true
        columns: hp.wide ? 2 : 1
        columnSpacing: 16
        rowSpacing: 12
        // The list.
        ColumnLayout {
            Layout.alignment: Qt.AlignTop
            Layout.fillWidth: true
            Layout.preferredWidth: 4
            spacing: 8
            Card {
                Body { text: "Streams and tests"; titleFont: true; size: 20; color: Theme.text; Layout.fillWidth: true }
                QQC2.TabBar {
                    Layout.fillWidth: true
                    Repeater {
                        model: [["All", "all"], ["Streams", "Stream"], ["Tests", "Test"]]
                        delegate: QQC2.TabButton {
                            required property var modelData
                            text: modelData[0]
                            onClicked: hp.show = modelData[1]
                        }
                    }
                }
                Repeater {
                    model: (p.timeline || []).filter(function (e) { return hp.show === "all" || e.kind === hp.show })
                    delegate: QQC2.AbstractButton {
                        id: row
                        required property var modelData
                        readonly property bool opens: modelData.i !== undefined && modelData.i !== null
                        Layout.fillWidth: true
                        implicitHeight: rl.implicitHeight + 16
                        enabled: opens
                        hoverEnabled: true
                        focusPolicy: opens ? Qt.StrongFocus : Qt.NoFocus
                        Accessible.role: opens ? Accessible.Button : Accessible.StaticText
                        Accessible.name: modelData.kind + ", " + modelData.when + ": " + modelData.text
                        onClicked: Store.act("stream_sel", modelData.i)
                        background: Rectangle {
                            radius: 8
                            color: row.modelData.sel ? Theme.accentBg : (row.hovered && row.opens ? Theme.control : "transparent")
                            border.color: row.modelData.sel ? Theme.alpha(Theme.accent, 0.35) : (row.visualFocus ? Theme.accent : "transparent")
                        }
                        padding: 8
                        contentItem: RowLayout {
                            id: rl
                            spacing: 10
                            Rectangle { width: 8; height: 8; radius: 4; color: Theme.tone(row.modelData.tone); Layout.alignment: Qt.AlignTop; Layout.topMargin: 6 }
                            ColumnLayout {
                                Layout.fillWidth: true
                                Layout.alignment: Qt.AlignTop
                                spacing: 0
                                Body { text: row.modelData.kind + " · " + row.modelData.text; color: Theme.text; Layout.fillWidth: true }
                                Body { text: row.modelData.when + (row.modelData.sub.length > 0 ? " · " + row.modelData.sub : ""); size: 12; color: Theme.muted; Layout.fillWidth: true }
                            }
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
        }
        // The stream you picked.
        ColumnLayout {
            Layout.alignment: Qt.AlignTop
            Layout.fillWidth: true
            Layout.preferredWidth: 6
            spacing: 12
            Card {
                visible: !hp.s
                Body { text: "No streams yet. After your first stream, its summary shows here."; Layout.fillWidth: true }
            }
            HeroCard {
                visible: !!hp.s
                RowLayout {
                    Layout.fillWidth: true
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 3
                        Body { text: hp.s?.grade ?? ""; titleFont: true; size: 24; color: hp.s ? Theme.tone(hp.s.tone) : Theme.text }
                        Body { text: hp.s?.line ?? ""; Layout.fillWidth: true }
                        Body { visible: !!hp.s?.partial; text: "Preflight wasn't running for the whole stream, so this covers part of it."; size: 12; color: Theme.muted }
                        Body { visible: !!hp.s?.test; text: "This was a bandwidth test: viewers didn't see it."; size: 12; color: Theme.muted }
                    }
                }
                Body { text: "What to change"; strong: true; color: Theme.text; Layout.topMargin: 6 }
                Body { visible: (hp.s?.advice.length ?? 0) === 0; text: hp.s?.no_advice ?? ""; Layout.fillWidth: true }
                Repeater {
                    model: hp.s?.advice ?? []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 1
                        Body { text: modelData.title; strong: true; color: modelData.done ? Theme.success : Theme.warn; Layout.fillWidth: true }
                        Body { text: modelData.why; Layout.fillWidth: true }
                        Body { text: modelData.menu; monoFont: true; size: 12; color: Theme.muted; Layout.fillWidth: true }
                    }
                }
            }
            GridLayout {
                visible: !!hp.s
                Layout.fillWidth: true
                columns: 3
                columnSpacing: 12
                rowSpacing: 12
                Repeater {
                    model: hp.s?.cards ?? []
                    delegate: Card {
                        required property var modelData
                        Layout.fillWidth: true
                        Layout.preferredWidth: 1
                        Layout.fillHeight: true
                        Pill { text: modelData.label; tone: modelData.tone }
                        Caps { text: modelData.name; size: 11; elide: Text.ElideRight; Layout.fillWidth: true }
                        Body { text: modelData.head; strong: true; color: Theme.text; Layout.fillWidth: true }
                        Body { text: modelData.meaning; size: 12; Layout.fillWidth: true }
                        Item { Layout.fillHeight: true }
                    }
                }
            }
            Card {
                visible: !!hp.s
                Body { text: "Bitrate"; strong: true; size: 16; color: Theme.text }
                Body { text: hp.s?.bitrate ?? ""; Layout.fillWidth: true }
                Body { visible: !!hp.s?.low; text: hp.s && hp.s.low ? hp.s.low : ""; size: 13; Layout.fillWidth: true }
                Rectangle {
                    visible: (hp.s?.series.length ?? 0) > 2
                    Layout.fillWidth: true
                    implicitHeight: 120
                    radius: 8
                    color: Theme.inset
                    Sparkline { anchors.fill: parent; anchors.margins: 8; values: hp.s?.series ?? []; fromZero: true; maxValue: hp.s?.max ?? 0 }
                }
                Body { text: hp.s?.pc ?? ""; size: 13; Layout.fillWidth: true }
                Body { visible: (hp.s?.reconnects ?? 0) > 0; text: hp.s ? "OBS reconnected " + hp.s.reconnects + " time" + (hp.s.reconnects === 1 ? "" : "s") + "." : ""; color: Theme.warn }
                Body { visible: (hp.s?.outputs.length ?? 0) > 0; text: hp.s ? "Outputs: " + hp.s.outputs : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
                Body { visible: !!hp.s?.recording; text: hp.s && hp.s.recording ? hp.s.recording : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
                Body { visible: (hp.s?.moments.length ?? 0) > 0; text: "Moments to look at"; strong: true; color: Theme.text; Layout.topMargin: 4 }
                Repeater {
                    model: hp.s?.moments ?? []
                    delegate: RowLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        Body { text: modelData.when; monoFont: true; size: 13; color: Theme.accent; Layout.preferredWidth: 110 }
                        Body { text: modelData.text; Layout.fillWidth: true }
                    }
                }
                RowLayout {
                spacing: 18
                LinkButton { text: "Settings Preflight saw (Details)"; size: 12; onClicked: Store.act("nav", "details") }
                LinkButton { text: "Something looks wrong? Report a problem"; size: 12; tint: Theme.textSoft; onClicked: Store.act("report_stream") }
            }
            }

        }
    }
}
