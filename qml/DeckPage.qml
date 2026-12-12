// SPDX-License-Identifier: GPL-3.0-or-later
// The Deck: one score, four instruments, the next fixes and the last stream.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: deck
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "deck" ? (Store.view.page || ({})) : ({})

    PreflightExtras {}

    Body {
        visible: !!p.welcome && !p.has_answer
        text: "Welcome to Stream Preflight"
        titleFont: true; size: 22; color: Theme.text
    }

    // Get started: four steps in any order.
    HeroCard {
        visible: !!p.get_started
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 8
            RowLayout {
                Caps { text: "Get started"; tint: Theme.accent; Layout.fillWidth: true }
                Body { text: p.get_started ? p.get_started.done + " of 2 done" : ""; size: 12; color: Theme.muted }
                LinkButton { text: "Hide"; tint: Theme.muted; onClicked: Store.act("hide_getstarted") }
            }
            Body { text: "Two quick things, then a 2-minute test tells you if your stream is ready"; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
            Repeater {
                model: p.get_started?.steps ?? []
                delegate: Rectangle {
                    required property var modelData
                    Layout.fillWidth: true
                    radius: 12
                    color: Theme.card
                    border.color: modelData.primary ? Theme.alpha(Theme.accent, 0.35) : Theme.border
                    implicitHeight: sr.implicitHeight + 18
                    RowLayout {
                        id: sr
                        anchors.fill: parent
                        anchors.margins: 9
                        anchors.leftMargin: 14
                        anchors.rightMargin: 14
                        spacing: 12
                        Rectangle {
                            width: 28; height: 28; radius: 14
                            color: modelData.done ? Theme.successBg : "transparent"
                            border.width: modelData.done ? 0 : 1.5
                            border.color: modelData.primary ? Theme.accent : Theme.placeholder
                            Body { anchors.centerIn: parent; visible: !modelData.done; text: modelData.n; monoFont: true; size: 13; color: modelData.primary ? Theme.accent : Theme.muted }
                            Body { anchors.centerIn: parent; visible: modelData.done; text: "OK"; size: 10; strong: true; color: Theme.success }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1
                            Body { text: modelData.title; strong: true; color: modelData.done ? Theme.textSoft : Theme.text; Layout.fillWidth: true }
                            Body { text: modelData.sub; size: 12; color: Theme.muted; Layout.fillWidth: true }
                        }
                        Body { visible: modelData.done; text: "Done"; size: 12; color: Theme.success }
                        GlowButton { visible: !!(!modelData.done && modelData.primary); text: modelData.button; onClicked: Store.act(modelData.act) }
                        SoftButton { visible: !modelData.done && !modelData.primary; text: modelData.button; onClicked: Store.act(modelData.act) }
                    }
                }
            }
            Body {
                visible: !!p.get_started?.games_open
                text: p.get_started ? "Tailored advice for: " + p.get_started.games + ". Any other game gets general advice from the test." : ""
                size: 12; Layout.fillWidth: true
            }
        }
    }

    // What Preflight does, before there's anything to say.
    Card {
        visible: !p.has_answer
        Caps { text: "What Preflight does" }
        GridLayout {
            columns: 3
            columnSpacing: 16
            Layout.fillWidth: true
            Repeater {
                model: [
                    ["Tests before you stream", "Plays alongside your game and measures what viewers would see."],
                    ["Tells you what to change", "One fix at a time, with where to find it in OBS."],
                    ["Watches while you're live", "Dropped frames, bitrate dips and what caused them."]
                ]
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.alignment: Qt.AlignTop
                    Body { text: modelData[0]; strong: true; color: Theme.text; Layout.fillWidth: true }
                    Body { text: modelData[1]; size: 12; color: Theme.muted; Layout.fillWidth: true }
                }
            }
        }
        Body { text: "Only reads. Never changes OBS or game settings, never touches anti-cheat, sends nothing unless you choose to."; size: 12; color: Theme.muted; Layout.fillWidth: true }
    }

    // After a retest: what your changes did.
    Rectangle {
        visible: !!p.payoff
        Layout.fillWidth: true
        radius: 12
        color: p.payoff ? Theme.toneBg(p.payoff.tone) : "transparent"
        border.color: p.payoff ? Theme.alpha(Theme.tone(p.payoff.tone), 0.45) : "transparent"
        implicitHeight: pr.implicitHeight + 24
        RowLayout {
            id: pr
            anchors.fill: parent
            anchors.margins: 12
            anchors.leftMargin: 18
            anchors.rightMargin: 18
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 2
                Body { text: p.payoff?.head ?? ""; strong: true; size: 15; color: p.payoff ? Theme.tone(p.payoff.tone) : Theme.text }
                Body { text: p.payoff?.sub ?? ""; size: 13 }
            }
            Body { text: p.payoff?.before ?? ""; monoFont: true; size: 18; color: Theme.muted }
            Body { text: "→"; size: 16; color: p.payoff ? Theme.tone(p.payoff.tone) : Theme.text }
            Body { text: p.payoff?.after ?? ""; monoFont: true; size: 24; color: p.payoff ? Theme.tone(p.payoff.tone) : Theme.text }
            Body { text: "How smooth it ran"; size: 12 }
        }
    }

    // The hero: one ring and one answer.
    HeroCard {
        visible: !!p.hero
        active: !!p.active
        RowLayout {
            Layout.fillWidth: true
            spacing: 24
            Ring {
                value: p.hero?.score ?? null
                word: p.hero?.word ?? ""
                Layout.leftMargin: 4
                HoverHandler { id: ringHover }
                QQC2.ToolTip.visible: ringHover.hovered
                QQC2.ToolTip.text: p.hero?.hover ?? ""
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 6
                Caps { text: "Your stream right now"; tint: Theme.accent }
                Body { text: p.hero?.head ?? ""; titleFont: true; size: 26; color: Theme.text; Layout.fillWidth: true }
                Body { text: p.hero?.when ?? ""; Layout.fillWidth: true }
                // One main button. Nothing left to fix: a quiet one, since
                // going live happens in OBS.
                RowLayout {
                    Layout.topMargin: 8
                    spacing: 18
                    GlowButton { visible: !p.hero?.calm; text: p.hero?.primary[0] ?? ""; onClicked: Store.act(p.hero.primary[1]) }
                    SoftButton { visible: !!p.hero?.calm; text: p.hero?.primary[0] ?? ""; onClicked: Store.act(p.hero.primary[1]) }
                    LinkButton { visible: !!p.hero?.secondary; text: p.hero?.secondary?.[0] ?? ""; tint: Theme.textSoft; onClicked: Store.act(p.hero.secondary[1]) }
                    LinkButton { text: "Details"; tint: Theme.textSoft; onClicked: Store.act("nav", "details") }
                }
            }
        }
    }

    // Four instruments.
    RowLayout {
        visible: !!p.tiles
        Layout.fillWidth: true
        spacing: 12
        Repeater {
            model: p.tiles || []
            delegate: Tile {
                required property var modelData
                Layout.fillWidth: true
                Layout.preferredWidth: 1
                label: modelData.label
                pill: modelData.pill
                value: modelData.value
                sub: modelData.sub
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.delay: 600
                QQC2.ToolTip.text: "See the details"
                onClicked: Store.act("setup")
            }
        }
    }

    // Nothing left to fix: the last look before going live.
    Card {
        visible: !!p.golive && !p.golive.ready
        Body { text: "Before you go live"; strong: true; size: 16; color: Theme.text }
        Body { text: "Preflight re-checks these by itself when you change them in OBS."; size: 12; color: Theme.muted }
        Repeater {
            model: p.golive?.problems ?? []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border }
                RowLayout {
                    Layout.topMargin: 6
                    spacing: 12
                    Pill { text: modelData.label; tone: modelData.tone; Layout.alignment: Qt.AlignTop }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Body { text: modelData.title; strong: true; color: Theme.text; Layout.fillWidth: true }
                        Body { text: modelData.detail; size: 13; Layout.fillWidth: true }
                    }
                    SoftButton { text: "Keep as is"; onClicked: Store.act("ack", modelData.key) }
                }
            }
        }
        Repeater {
            model: p.golive?.manual ?? []
            delegate: QQC2.CheckBox {
                required property var modelData
                Layout.fillWidth: true
                text: modelData.title
                checked: modelData.done
                onToggled: Store.act("tick", modelData.key)
            }
        }
        RowLayout {
            visible: !!p.golive?.skipped
            Body { text: p.golive?.skipped ?? ""; color: Theme.warn; Layout.fillWidth: true }
            SoftButton { text: "Review them"; onClicked: Store.act("review") }
        }
    }

    // Fix next (or what you changed today), and the last stream.
    RowLayout {
        visible: !!p.fix_next || !!p.last_stream
        Layout.fillWidth: true
        spacing: 12
        Card {
            visible: !!p.fix_next
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 1
            RowLayout {
                Body { text: (p.fix_next?.rows.length ?? 0) === 0 && (p.changed ?? []).length > 0 ? "Changed today" : "Fix next"; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
                LinkButton { visible: (p.fix_next?.rows.length ?? 0) > 0; text: "All fixes"; onClicked: Store.act("fixes") }
            }
            Body { visible: (p.fix_next?.rows.length ?? 0) === 0 && (p.changed ?? []).length === 0; text: "Nothing to change." }
            Repeater {
                model: (p.fix_next?.rows.length ?? 0) === 0 ? (p.changed ?? []) : []
                delegate: ColumnLayout {
                    required property string modelData
                    Layout.fillWidth: true
                    Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border }
                    CheckLine { done: true; text: modelData; Layout.fillWidth: true; Layout.topMargin: 6 }
                }
            }
            Repeater {
                model: p.fix_next?.rows ?? []
                delegate: QQC2.AbstractButton {
                    id: fr
                    required property var modelData
                    required property int index
                    Layout.fillWidth: true
                    implicitHeight: frl.implicitHeight + 16
                    hoverEnabled: true
                    focusPolicy: Qt.StrongFocus
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData.title + ". " + modelData.impact
                    onClicked: Store.act("fixes")
                    background: Rectangle {
                        color: fr.hovered ? Theme.control : "transparent"
                        radius: 6
                        border.color: Theme.accent
                        border.width: fr.visualFocus ? 1.5 : 0
                        Rectangle { width: parent.width; height: 1; color: Theme.border; anchors.top: parent.top }
                    }
                    contentItem: RowLayout {
                        id: frl
                        spacing: 10
                        Rectangle {
                            width: 24; height: 24; radius: 12; color: "transparent"
                            border.width: 1.2
                            border.color: fr.modelData.optional ? Theme.muted : Theme.amber
                            Body { anchors.centerIn: parent; text: fr.index + 1; size: 13; color: fr.modelData.optional ? Theme.muted : Theme.amber }
                        }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 1
                            Body { text: fr.modelData.title; color: Theme.text; elide: Text.ElideRight; wrapMode: Text.NoWrap; Layout.fillWidth: true }
                            Body { visible: fr.modelData.menu.length > 0; text: fr.modelData.menu; monoFont: true; size: 12; color: Theme.muted; elide: Text.ElideRight; wrapMode: Text.NoWrap; Layout.fillWidth: true }
                        }
                        Body { text: fr.modelData.impact; size: 13; color: fr.modelData.optional ? Theme.muted : Theme.amber; wrapMode: Text.NoWrap }
                    }
                }
            }
            Body { visible: (p.fix_next?.more ?? 0) > 0; text: p.fix_next ? "Plus " + p.fix_next.more + " more" : ""; size: 12; color: Theme.muted }
        }
        Card {
            visible: !!p.last_stream
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 1
            RowLayout {
                Body { text: "Last stream"; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
                Body { text: p.last_stream?.when ?? ""; size: 12; color: Theme.muted }
                LinkButton { text: "History"; onClicked: Store.act("nav", "history") }
            }
            Body { text: p.last_stream?.grade ?? ""; strong: true; color: p.last_stream ? Theme.tone(p.last_stream.tone) : Theme.text }
            Rectangle {
                visible: (p.last_stream?.series.length ?? 0) > 2
                Layout.fillWidth: true
                implicitHeight: 56
                radius: 8
                color: Theme.inset
                Sparkline { anchors.fill: parent; anchors.margins: 8; values: p.last_stream?.series ?? [] }
            }
            Flow {
                Layout.fillWidth: true
                spacing: 6
                Body { text: p.last_stream?.dropped ?? ""; monoFont: true; color: Theme.text }
                Body { text: "dropped   "; }
                Body { text: p.last_stream?.kbps ?? ""; monoFont: true; color: Theme.text }
                Body { text: "kbps average   " }
                Body { visible: (p.last_stream?.moments ?? 0) > 0; text: p.last_stream?.moments ?? ""; monoFont: true; color: Theme.text }
                Body { visible: (p.last_stream?.moments ?? 0) > 0; text: p.last_stream && p.last_stream.moments === 1 ? "moment to look at" : "moments to look at" }
            }
            Body { visible: !!p.last_stream?.recording; text: p.last_stream && p.last_stream.recording ? p.last_stream.recording : ""; size: 12; color: Theme.muted }
        }
    }
}
