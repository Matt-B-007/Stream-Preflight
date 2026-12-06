// SPDX-License-Identifier: GPL-3.0-or-later
// Your setup: every setting Preflight read, what it thinks, and why.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: sp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.s.screen === "setup" ? (Store.s.page || ({})) : ({})

    PageHeader { kick: "Your setup"; title: p.summary || ""; scores: p.scores }
    RowLayout {
        spacing: 10
        Body { text: p.last_scan || ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
        QQC2.BusyIndicator { visible: !!p.scanning; running: visible; implicitWidth: 20; implicitHeight: 20 }
        SoftButton { text: "Read again"; enabled: !p.scanning; onClicked: Store.act("rescan") }
        SoftButton { visible: !!p.check; text: "Check my changes"; onClicked: Store.act("check_changes") }
        SoftButton {
            text: "Copy as text"
            onClicked: { copier.text = Store.be ? Store.be.setupText() : ""; copier.selectAll(); copier.copy(); Store.act("copied_setup") }
        }
    }

    Card {
        visible: !!p.two_pc_ask
        Body { text: "Do you stream from a second PC?"; strong: true; size: 16; color: Theme.text }
        Body { text: p.two_pc_ask ? p.two_pc_ask.why : ""; color: Theme.muted; Layout.fillWidth: true }
        RowLayout {
            SoftButton { text: "This is my streaming PC"; onClicked: Store.act("pc_role", "streaming") }
            SoftButton { text: "This is my gaming PC"; onClicked: Store.act("pc_role", "gaming") }
            SoftButton { text: "No, one PC"; onClicked: Store.act("pc_role", "one") }
        }
    }

    component Section: Card {
        id: sec
        property string title: ""
        property var d: null
        property string note: ""
        visible: !!(d !== null && d.rows.length > 0)
        RowLayout {
            Body { text: sec.title; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
            Body { text: sec.d ? sec.d.sub : ""; size: 12; color: sec.d && sec.d.warn ? Theme.warn : Theme.success }
        }
        Body { visible: sec.note.length > 0; text: sec.note; size: 12; color: Theme.muted; Layout.fillWidth: true }
        Repeater {
            model: sec.d ? sec.d.rows : []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 2
                Accessible.role: Accessible.StaticText
                Accessible.name: modelData.setting + ": " + modelData.now + ". " + modelData.status
                Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border }
                RowLayout {
                    Layout.topMargin: 5
                    spacing: 12
                    Body { text: modelData.setting; color: Theme.text; Layout.preferredWidth: 210; elide: Text.ElideRight; wrapMode: Text.NoWrap }
                    Body { text: modelData.now; monoFont: true; size: 13; color: Theme.textSoft; Layout.preferredWidth: 170; elide: Text.ElideRight; wrapMode: Text.NoWrap }
                    Body { text: modelData.fixed ? "Changed, test to confirm" : modelData.status; color: modelData.fixed ? Theme.success : Theme.tone(modelData.tone); Layout.fillWidth: true }
                    SoftButton { visible: !!(modelData.tag === "change" && !!modelData.id && !modelData.fixed); text: "Fix this"; onClicked: Store.act("fix_this", modelData.id) }
                    SoftButton { visible: !!(modelData.tag === "kept" && !!modelData.id); text: "Fix it after all"; onClicked: Store.act("unkeep", modelData.id) }
                }
                Body { visible: !!modelData.detail; text: modelData.detail || ""; size: 12; color: Theme.muted; Layout.fillWidth: true; Layout.leftMargin: 222 }
            }
        }
    }

    Section { title: "OBS"; d: p.obs || null }
    Section {
        title: p.game_name ? p.game_name : "Game"
        d: p.game || null
        note: (p.game_note || "") + (p.report_helps ? " Sending a report helps Preflight learn this game's settings." : "")
    }
    Section { title: "Your PC"; d: p.pc || null }

    Card {
        Body { text: "What viewers get"; strong: true; size: 16; color: Theme.text }
        RowLayout {
            Body { text: "Now:"; color: Theme.muted }
            Body { text: p.viewers ? p.viewers.now : ""; monoFont: true; color: Theme.text }
            Body { visible: !!(p.viewers && !!p.viewers.recommended); text: "· Suggested:"; color: Theme.muted }
            Body { visible: !!(p.viewers && !!p.viewers.recommended); text: p.viewers && p.viewers.recommended ? p.viewers.recommended : ""; monoFont: true; color: Theme.accent }
        }
    }

    Card {
        visible: (p.checks || []).length > 0
        Body { text: "What the test measured"; strong: true; size: 16; color: Theme.text }
        Repeater {
            model: p.checks || []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 12
                Pill { text: modelData.label; tone: modelData.tone; Layout.preferredWidth: 80 }
                Body { text: modelData.name; color: Theme.text; Layout.preferredWidth: 180 }
                Body { text: modelData.metric; monoFont: true; size: 13; Layout.preferredWidth: 140 }
                Body { text: modelData.note; size: 12; color: Theme.muted; Layout.fillWidth: true }
            }
        }
    }

    Card {
        visible: (p.encoders || []).length > 0
        Body { text: "Encoders on this PC"; strong: true; size: 16; color: Theme.text }
        Repeater {
            model: p.encoders || []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 1
                RowLayout {
                    Body { text: modelData.kind + (modelData.gpu ? " · " + modelData.gpu : ""); strong: true; color: Theme.text; Layout.fillWidth: true }
                    Pill { visible: modelData.busy; text: "In use"; tone: "info" }
                }
                Body { text: modelData.codecs; monoFont: true; size: 12; color: Theme.muted }
                Body { text: modelData.use; size: 12; Layout.fillWidth: true }
            }
        }
    }

    Card {
        visible: !!p.fleet
        RowLayout {
            Body { text: "Your games"; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
            Body { text: p.fleet ? p.fleet.sub : ""; size: 12; color: Theme.muted }
        }
        Body { visible: !!(p.fleet && !!p.fleet.setup); text: p.fleet && p.fleet.setup ? p.fleet.setup : ""; Layout.fillWidth: true }
        Body { visible: !!(p.fleet && !!p.fleet.warning); text: p.fleet && p.fleet.warning ? p.fleet.warning : ""; color: Theme.warn; Layout.fillWidth: true }
        Repeater {
            model: p.fleet ? p.fleet.games : []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                Body { text: modelData.game; color: Theme.text; Layout.preferredWidth: 200 }
                Body { text: modelData.verdict; color: modelData.needs_room ? Theme.warn : Theme.success; Layout.preferredWidth: 160 }
                Body { text: modelData.line; monoFont: true; size: 12; color: Theme.muted; Layout.fillWidth: true }
            }
        }
        Body { visible: !!(p.fleet && p.fleet.untested.length > 0); text: p.fleet ? "Not tested yet: " + p.fleet.untested.join(", ") : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
    }

    Fold {
        visible: (p.scan_items || []).length > 0
        title: "Everything Preflight read (" + (p.scan_items || []).length + ")"
        Repeater {
            model: p.scan_items || []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                Pill { text: modelData.label; tone: modelData.tone; Layout.preferredWidth: 80 }
                Body { text: modelData.name; color: Theme.text; Layout.preferredWidth: 200 }
                Body { text: modelData.detail; size: 12; Layout.fillWidth: true }
            }
        }
    }
    TextEdit { id: copier; visible: false }
}
