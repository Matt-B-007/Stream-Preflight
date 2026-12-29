// SPDX-License-Identifier: GPL-3.0-or-later
// Details (was Your setup): every setting Preflight read, what it thinks and
// why, in one list you can search; beside it your games, saved setups, your
// settings before Preflight, what isn't suggested again, and the last test's numbers.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: dp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "details" ? (Store.view.page || ({})) : ({})
    readonly property bool wide: width >= 860
    property string query: ""
    // "all", "look" (to change or optional) or "kept".
    property string mode: "all"
    readonly property var allRows: [].concat(p.obs?.rows ?? [], p.game?.rows ?? [], p.pc?.rows ?? [])
    function count(m) { return allRows.filter(function (r) { return match(r, m, "") }).length }
    function match(r, m, q) {
        if (m === "look" && !(r.tag === "change" || r.tag === "optional"))
            return false
        if (m === "kept" && r.tag !== "kept")
            return false
        if (q.length === 0)
            return true
        var t = (r.setting + " " + r.now + " " + r.status + " " + (r.detail || "")).toLowerCase()
        return q.toLowerCase().split(/\s+/).every(function (w) { return t.indexOf(w) >= 0 })
    }
    function keep(r) { return dp.match(r, dp.mode, dp.query) }

    RowLayout {
        Layout.fillWidth: true
        LinkButton { text: "‹ Deck"; tint: Theme.textSoft; onClicked: Store.act("nav", "deck") }
        Item { Layout.fillWidth: true }
    }
    PageHeader { kick: "Details"; title: p.summary || ""; scores: p.scores }
    RowLayout {
        Layout.fillWidth: true
        spacing: 10
        QQC2.TextField {
            Layout.fillWidth: true
            placeholderText: "Find a setting"
            Accessible.name: "Find a setting"
            onTextChanged: dp.query = text.trim()
        }
        QQC2.TabBar {
            Repeater {
                model: [["All " + dp.count("all"), "all"], ["To look at " + dp.count("look"), "look"], ["Not suggested " + dp.count("kept"), "kept"]]
                delegate: QQC2.TabButton {
                    required property var modelData
                    text: modelData[0]
                    width: implicitWidth + 8
                    onClicked: dp.mode = modelData[1]
                }
            }
        }
    }
    RowLayout {
        spacing: 10
        Body { text: p.last_scan || ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
        QQC2.BusyIndicator { visible: !!p.scanning; running: visible; implicitWidth: 20; implicitHeight: 20 }
        SoftButton { text: "Read again"; enabled: !p.scanning; onClicked: Store.act("rescan") }
        SoftButton { visible: !!p.check; text: "Check my changes"; onClicked: Store.act("check_changes") }
        SoftButton {
            text: "Copy all as text"
            onClicked: { copier.text = Store.be ? Store.be.setupText() : ""; copier.selectAll(); copier.copy(); Store.act("copied_setup") }
        }
    }

    Card {
        visible: !!p.two_pc_ask
        Body { text: "Do you stream from a second PC?"; strong: true; size: 16; color: Theme.text }
        Body { text: p.two_pc_ask?.why ?? ""; color: Theme.muted; Layout.fillWidth: true }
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
        visible: d !== null && d.rows.filter(dp.keep).length > 0
        RowLayout {
            Body { text: sec.title; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
            Body { text: sec.d?.sub ?? ""; size: 12; color: sec.d && sec.d.warn ? Theme.warn : Theme.success }
        }
        Body { visible: sec.note.length > 0; text: sec.note; size: 12; color: Theme.muted; Layout.fillWidth: true }
        Repeater {
            model: (sec.d?.rows ?? []).filter(dp.keep)
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 2
                Accessible.role: Accessible.StaticText
                Accessible.name: modelData.setting + ": " + modelData.now + ". " + modelData.status
                Divider {}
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

    GridLayout {
        Layout.fillWidth: true
        columns: dp.wide ? 2 : 1
        columnSpacing: 16
        rowSpacing: 12
        ColumnLayout {
            Layout.alignment: Qt.AlignTop
            Layout.fillWidth: true
            Layout.preferredWidth: 7
            spacing: 12
            Section { title: "OBS"; d: p.obs || null }
            Section {
                title: p.game_name ? p.game_name : "Game"
                d: p.game || null
                note: (p.game_note || "") + (p.report_helps ? " Sending a report helps Preflight learn this game's settings." : "")
            }
            Section { title: "Your PC"; d: p.pc || null }
            Body {
                visible: dp.allRows.length > 0 && dp.allRows.filter(dp.keep).length === 0
                text: "Nothing matches."
                color: Theme.muted
            }
            Card {
                Body { text: "What viewers get"; strong: true; size: 16; color: Theme.text }
                RowLayout {
                    Body { text: "Now:"; color: Theme.muted }
                    Body { text: p.viewers?.now ?? ""; monoFont: true; color: Theme.text }
                    Body { visible: !!p.viewers?.recommended; text: "· Suggested:"; color: Theme.muted }
                    Body { visible: !!p.viewers?.recommended; text: p.viewers && p.viewers.recommended ? p.viewers.recommended : ""; monoFont: true; color: Theme.accent }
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
        }
        ColumnLayout {
            Layout.alignment: Qt.AlignTop
            Layout.fillWidth: true
            Layout.preferredWidth: 3
            spacing: 12
            Card {
                visible: !!p.fleet
                RowLayout {
                    Layout.fillWidth: true
                    Body { text: "Your games"; strong: true; size: 15; color: Theme.text; Layout.fillWidth: true }
                    Body { text: p.fleet?.sub ?? ""; size: 12; color: Theme.muted; wrapMode: Text.NoWrap }
                }
                Body { visible: !!p.fleet?.setup; text: p.fleet && p.fleet.setup ? p.fleet.setup : ""; Layout.fillWidth: true }
                Body { visible: !!p.fleet?.warning; text: p.fleet && p.fleet.warning ? p.fleet.warning : ""; color: Theme.warn; Layout.fillWidth: true }
                Repeater {
                    model: p.fleet?.games ?? []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 1
                        Divider {}
                        Body { text: modelData.game; color: Theme.text; Layout.fillWidth: true; Layout.topMargin: 4 }
                        Body { text: modelData.verdict; size: 13; color: modelData.needs_room ? Theme.warn : Theme.success; Layout.fillWidth: true }
                        Body { text: modelData.line; size: 12; color: Theme.muted; Layout.fillWidth: true }
                    }
                }
                Body { visible: (p.fleet?.untested.length ?? 0) > 0; text: p.fleet ? "Not tested yet: " + p.fleet.untested.join(", ") : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
            }

            PeerCard { peer: p.peer ?? null }
            Card {
                visible: (p.games ?? []).length > 0
                Body { text: "Where Preflight looked"; strong: true; size: 15; color: Theme.text }
                Repeater {
                    model: p.games ?? []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 1
                        RowLayout {
                            Body { text: modelData.name; color: Theme.text; Layout.fillWidth: true }
                            Pill { text: modelData.label; tone: modelData.tone }
                        }
                        Body { text: modelData.detail; size: 12; color: Theme.muted; Layout.fillWidth: true }
                    }
                }
            }
            Card {
                Body { text: "Saved setups"; strong: true; size: 15; color: Theme.text }
                Repeater {
                    model: p.setups ?? []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        spacing: 0
                        Body { text: modelData[0] + " · " + modelData[1]; color: Theme.text; Layout.fillWidth: true }
                        Body { text: "score " + modelData[2] + " · " + modelData[3]; size: 12; color: Theme.muted; Layout.fillWidth: true }
                    }
                }
                RowLayout {
                    Layout.fillWidth: true
                    QQC2.TextField { id: setupName; placeholderText: "Name this setup"; Layout.fillWidth: true; Accessible.name: "Setup name" }
                    SoftButton { text: "Save"; enabled: setupName.text.trim().length > 0; onClicked: { Store.act("save_setup", setupName.text); setupName.text = "" } }
                }
            }
            Card {
                visible: (p.kept ?? []).length > 0
                Body { text: "Not suggested again"; strong: true; size: 15; color: Theme.text }
                Repeater {
                    model: p.kept ?? []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        Body { text: modelData.title; Layout.fillWidth: true }
                        LinkButton { text: modelData.button; size: 12; onClicked: { var a = modelData.act.split(":"); Store.act(a[0], a.slice(1).join(":")) } }
                    }
                }
            }
            Card {
                visible: !!p.last_test
                Body { text: p.last_test?.numbers?.title ?? "Last test"; strong: true; size: 15; color: Theme.text }
                Rectangle {
                    visible: (p.last_test?.numbers?.series?.length ?? 0) > 2
                    Layout.fillWidth: true
                    implicitHeight: 70
                    radius: 8
                    color: Theme.inset
                    Sparkline { anchors.fill: parent; anchors.margins: 8; values: p.last_test?.numbers?.series ?? [] }
                }
                StatGrid { items: p.last_test?.numbers?.stats ?? [] }
                Fold {
                    title: "Every measurement (" + (p.last_test?.details?.length ?? 0) + ")"
                    Repeater {
                        model: p.last_test?.notes ?? []
                        delegate: Body { required property string modelData; text: modelData; size: 12; color: Theme.muted; Layout.fillWidth: true }
                    }
                    Repeater {
                        model: p.last_test?.details ?? []
                        delegate: ColumnLayout {
                            required property var modelData
                            Layout.fillWidth: true
                            spacing: 1
                            Body { text: modelData.head; strong: true; color: Theme.tone(modelData.tone); Layout.fillWidth: true }
                            Body { text: modelData.meaning; size: 13; Layout.fillWidth: true }
                        }
                    }
                }
            }
            Fold {
                visible: (p.originals ?? []).length > 0
                title: "Before Preflight"
                Body { text: "Your settings the first time Preflight read them."; size: 12; color: Theme.muted; Layout.fillWidth: true }
                Repeater {
                    model: p.originals ?? []
                    delegate: ColumnLayout {
                        required property var modelData
                        Layout.fillWidth: true
                        Body { text: modelData.game; strong: true; color: Theme.text }
                        Repeater {
                            model: modelData.rows
                            delegate: ColumnLayout {
                                required property var modelData
                                Layout.fillWidth: true
                                spacing: 0
                                Body { text: modelData[0]; size: 13; Layout.fillWidth: true }
                                Body { text: modelData[1] + " · " + modelData[2]; size: 12; color: modelData[3] ? Theme.accent : Theme.muted; Layout.fillWidth: true }
                            }
                        }
                    }
                }
            }
        }
    }
    TextEdit { id: copier; visible: false }
}
