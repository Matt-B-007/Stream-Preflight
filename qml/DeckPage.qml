// SPDX-License-Identifier: GPL-3.0-or-later
// The Deck: Get started on its own the first time, then one score, four instruments, the next fixes and the last stream.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: deck
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "deck" ? (Store.view.page || ({})) : ({})
    // First run only.
    readonly property var gs: p.get_started ?? null

    PreflightExtras {}

    // First run: only this until OBS is connected and you've said how you stream.
    HeroCard {
        visible: !!deck.gs
        spacing: 14
        RowLayout {
            Layout.fillWidth: true
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 4
                Caps { text: "Get started"; tint: Theme.accent }
                Body { text: deck.gs?.head ?? ""; titleFont: true; size: 26; color: Theme.text; Layout.fillWidth: true }
            }
            LinkButton { text: "Hide"; tint: Theme.muted; Layout.alignment: Qt.AlignTop; onClicked: Store.act("hide_getstarted") }
        }
        RowLayout {
            Layout.fillWidth: true
            spacing: 12
            StepDot { text: "1"; done: !!deck.gs?.obs; now: !deck.gs?.obs }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1
                Body { text: deck.gs?.obs ? "OBS is connected" : "Connect OBS"; strong: true; size: 16; color: Theme.text }
                Body { text: "Preflight only reads it. It never changes your settings."; size: 13; color: Theme.muted; Layout.fillWidth: true }
            }
            GlowButton { visible: !!deck.gs && !deck.gs.obs; text: "Connect OBS"; onClicked: Store.act("connect_obs") }
        }
        Divider {}
        RowLayout {
            spacing: 12
            StepDot { text: "2"; now: !!deck.gs?.obs }
            Body { text: "What matters most to you?"; strong: true; size: 16; color: deck.gs?.obs ? Theme.text : Theme.muted; Layout.fillWidth: true }
        }
        GridLayout {
            visible: !!deck.gs?.obs
            Layout.fillWidth: true
            columns: deck.width >= 700 ? 3 : 1
            columnSpacing: 12
            rowSpacing: 12
            Repeater {
                model: deck.gs?.styles ?? []
                delegate: ModeTile {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    checked: deck.gs?.style === modelData.id
                    text: modelData.name
                    desc: modelData.line
                    onClicked: Store.act("style", modelData.id)
                }
            }
        }
        Flow {
            visible: !!deck.gs?.obs
            Layout.fillWidth: true
            spacing: 20
            Body { text: "Where do you stream?"; strong: true; color: Theme.text; topPadding: 4 }
            Repeater {
                model: deck.gs?.platforms ?? []
                delegate: TickBox {
                    required property var modelData
                    text: modelData.name
                    checked: modelData.on
                    onToggled: Store.act("platform", modelData.name + ":" + (checked ? "on" : "off"))
                }
            }
        }
        RowLayout {
            visible: !!deck.gs?.obs
            Layout.topMargin: 6
            spacing: 18
            GlowButton { text: deck.gs?.next ?? ""; onClicked: Store.act("style_done") }
            Body { text: "You can change all of this in Settings."; color: Theme.muted; Layout.fillWidth: true }
        }
    }
    Card {
        visible: !!deck.gs
        Body { text: "What you'll get"; strong: true; size: 16; color: Theme.text }
        Body { text: "Your score, what viewers would see, and what to fix first. All three show here once you've tested."; Layout.fillWidth: true }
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
        RowLayout {
            Layout.fillWidth: true
            spacing: 24
            Ring {
                value: p.hero?.score ?? null
                word: p.hero?.word ?? ""
                warn: !!p.hero?.warn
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
                Divider {}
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
                    SoftButton { text: "Don't check again"; onClicked: Store.act("ack", modelData.key) }
                }
            }
        }
        Repeater {
            model: p.golive?.manual ?? []
            delegate: TickBox {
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
                    Divider {}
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
        LastStreamCard {
            last: p.last_stream ?? null
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 1
        }
    }
}
