// SPDX-License-Identifier: GPL-3.0-or-later
// The Deck: Get started on its own the first time, then one answer (Go, or
// what's in the way), the preflight checklist and the last stream.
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

    // What a change or a retest did, in one line, while something else is
    // still to fix. Otherwise it's part of the answer.
    Rectangle {
        visible: !!p.payoff
        Layout.fillWidth: true
        radius: 12
        color: p.payoff ? Theme.toneBg(p.payoff.tone) : "transparent"
        border.color: p.payoff ? Theme.alpha(Theme.tone(p.payoff.tone), 0.45) : "transparent"
        implicitHeight: pr.implicitHeight + 24
        Flow {
            id: pr
            anchors.fill: parent
            anchors.margins: 12
            anchors.leftMargin: 18
            anchors.rightMargin: 18
            spacing: 12
            Body { text: p.payoff?.head ?? ""; strong: true; size: 15; color: p.payoff ? Theme.tone(p.payoff.tone) : Theme.text }
            Body { text: p.payoff?.sub ?? ""; topPadding: 1 }
        }
    }

    AnswerCard { visible: !!p.hero; d: p.hero ?? null }

    Card {
        visible: !!p.checklist
        spacing: 2
        Body { text: "Preflight checklist"; strong: true; size: 16; color: Theme.text; Layout.bottomMargin: 4 }
        Repeater {
            model: p.checklist ?? []
            delegate: CheckRow { required property var modelData; d: modelData }
        }
    }
    TickBox {
        visible: !!p.hero?.measuring && !!p.auto
        text: "Measure every recording by itself"
        checked: !!p.auto
        onToggled: Store.act("measure_recordings", checked)
    }

    // Nothing important left: the small ones, as one line.
    Card {
        visible: !!p.wins
        RowLayout {
            spacing: 14
            Body { text: "Optional:"; strong: true; color: Theme.text }
            Body { text: p.wins?.text ?? ""; Layout.fillWidth: true }
            SoftButton { text: p.wins?.button ?? ""; onClicked: Store.act("fixes") }
        }
    }
    LastStreamCard { last: p.last_stream ?? null }
}
