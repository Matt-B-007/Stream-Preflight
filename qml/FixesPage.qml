// SPDX-License-Identifier: GPL-3.0-or-later
// Fixes: one change at a time as the headline, where it is, and the whole round
// beside it. Reasons, the trade-off and other ways are under Why.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: fp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "fixes" ? (Store.view.page || ({})) : ({})
    readonly property var i: p.issue || null

    PreflightExtras {}

    GridLayout {
        Layout.fillWidth: true
        columns: fp.width >= 820 ? 2 : 1
        columnSpacing: 16
        rowSpacing: 12
        HeroCard {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 7
            spacing: 12
            Caps { text: (p.kick || "Fixes") + (fp.i ? " · " + fp.i.where : ""); tint: Theme.accent; Layout.fillWidth: true }
            Rectangle {
                visible: !!p.confirm
                Layout.fillWidth: true
                radius: 8
                color: p.confirm ? Theme.toneBg(p.confirm.tone) : "transparent"
                implicitHeight: cfr.implicitHeight + 16
                RowLayout {
                    id: cfr
                    anchors.fill: parent
                    anchors.margins: 8
                    anchors.leftMargin: 12
                    Body { text: p.confirm?.text ?? ""; color: p.confirm ? Theme.tone(p.confirm.tone) : Theme.text; Layout.fillWidth: true }
                    SoftButton { visible: !!p.confirm?.ok; text: "OK"; onClicked: Store.act("fix", "confirm_ok") }
                }
            }
            // Nothing left.
            ColumnLayout {
                visible: !!p.done
                Layout.fillWidth: true
                spacing: 6
                Body { text: p.done?.msg ?? ""; titleFont: true; size: 26; color: Theme.text; Layout.fillWidth: true }
                Body { visible: !!p.done?.check; text: "Click Check my changes to run a short test and see the difference, before and after."; Layout.fillWidth: true }
                Body { visible: !!p.done?.skipped; text: "The ones you left for later stay in Details."; Layout.fillWidth: true }
                Body { visible: (p.done?.kept.length ?? 0) > 0; text: "Not suggested again"; strong: true; color: Theme.text }
                Repeater {
                    model: p.done?.kept ?? []
                    delegate: RowLayout {
                        required property var modelData
                        Body { text: modelData.title; Layout.fillWidth: true }
                        SoftButton { text: "Fix it after all"; onClicked: Store.act("fix", "unkeep:" + modelData.id) }
                    }
                }
                RowLayout {
                    spacing: 10
                    SoftButton { visible: !!p.done?.check; text: "Check my changes"; onClicked: Store.act("fix", "check") }
                    SoftButton { visible: !!p.done?.ready; text: "Back to the Deck"; onClicked: Store.act("ready") }
                }
            }

            // The pause before the optional ones.
            ColumnLayout {
                visible: !!p.pause
                Layout.fillWidth: true
                spacing: 6
                Body { text: p.pause?.head ?? ""; titleFont: true; size: 26; color: Theme.text; Layout.fillWidth: true }
                SoftButton { visible: !!p.pause?.back; text: p.pause?.back ?? ""; onClicked: Store.act("fix", "back_skipped") }
                Body { text: p.pause?.left ?? ""; Layout.fillWidth: true }
                RowLayout {
                    spacing: 10
                    SoftButton { text: "Go through them"; onClicked: Store.act("fix", "optional_ok") }
                    SoftButton { text: "Later: back to the Deck"; onClicked: Store.act("fix", "skip_optional") }
                }
            }

            // The fix.
            ColumnLayout {
                visible: !!fp.i
                Layout.fillWidth: true
                spacing: 12
                Body { text: fp.i?.heading ?? ""; titleFont: true; size: 32; color: Theme.text; Layout.fillWidth: true }
                Rectangle {
                    visible: !!fp.i?.detected
                    Layout.fillWidth: true
                    radius: 12
                    color: Theme.successBg
                    border.color: Theme.alpha(Theme.success, 0.45)
                    implicitHeight: dc.implicitHeight + 28
                    ColumnLayout {
                        id: dc
                        anchors.fill: parent
                        anchors.margins: 14
                        Body { text: fp.i && fp.i.detected ? fp.i.detected.text : ""; strong: true; color: Theme.success; Layout.fillWidth: true }
                        Fold {
                            visible: !!(fp.i && fp.i.detected && fp.i.detected.more.length > 0)
                            title: "Show all"
                            strong: false
                            Repeater {
                                model: fp.i && fp.i.detected ? fp.i.detected.more : []
                                delegate: Body { required property string modelData; text: "• " + modelData; size: 13; Layout.fillWidth: true }
                            }
                        }
                        Body { text: fp.i && fp.i.detected ? fp.i.detected.note : ""; size: 12; Layout.fillWidth: true }
                        LinkButton { text: "Next fix now"; size: 12; onClicked: Store.act("fix", "next") }
                    }
                }
                ColumnLayout {
                    visible: !!(fp.i && !fp.i.detected)
                    Layout.fillWidth: true
                    spacing: 10
                    Body { visible: !!fp.i?.no_options; text: "You've turned off every suggestion for this one. Bring them back in Details, under Not suggested again."; Layout.fillWidth: true }
                    OptionView { opt: fp.i?.main ?? null; showName: false; large: true }
                    // The game's FPS, when Preflight couldn't measure it.
                    Rectangle {
                        visible: !!(fp.i && fp.i.fps && !!fp.i.fps.ask)
                        Layout.fillWidth: true
                        radius: 10
                        color: Theme.inset
                        implicitHeight: fpc.implicitHeight + 20
                        ColumnLayout {
                            id: fpc
                            anchors.fill: parent
                            anchors.margins: 10
                            Body { text: fp.i && fp.i.fps ? (fp.i.fps.ask || "") : ""; strong: true; color: Theme.text }
                            Body { text: "Preflight couldn't measure it. Your answer makes the suggested limit fit your game."; size: 12; Layout.fillWidth: true }
                            Flow {
                                Layout.fillWidth: true
                                spacing: 6
                                Repeater {
                                    model: [45, 60, 90, 120, 144, 165, 200, 240]
                                    delegate: SoftButton { required property int modelData; text: modelData === 240 ? "240+" : "About " + modelData; onClicked: Store.act("fix", "fps:" + modelData) }
                                }
                                SoftButton { text: "Not sure"; onClicked: Store.act("fix", "fps:0") }
                            }
                        }
                    }
                    RowLayout {
                        visible: !!(fp.i && fp.i.fps && (!!fp.i.fps.said || !!fp.i.fps.measured))
                        Body { text: fp.i && fp.i.fps ? (fp.i.fps.said || fp.i.fps.measured || "") : ""; size: 12; Layout.fillWidth: true }
                        LinkButton { visible: !!(fp.i && fp.i.fps && !!fp.i.fps.said); text: "Change"; size: 12; onClicked: Store.act("fix", "fps_ask") }
                    }
                    Body { text: fp.i?.title ?? ""; size: 15; Layout.fillWidth: true }
                    Body { visible: !fp.i?.watching; text: fp.i?.watch ?? ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
                    Rectangle {
                        visible: !!fp.i?.watching
                        Layout.fillWidth: true
                        radius: 10
                        color: Theme.accentBg
                        border.color: Theme.alpha(Theme.accent, 0.35)
                        implicitHeight: wl.implicitHeight + 22
                        Accessible.role: Accessible.StaticText
                        Accessible.name: wlText.text
                        RowLayout {
                            id: wl
                            anchors.fill: parent
                            anchors.margins: 11
                            anchors.leftMargin: 16
                            spacing: 12
                            PulseDot { size: 10; color: Theme.accent; active: !!fp.i?.watching }
                            Body { id: wlText; text: "Watching OBS. Change it and click Apply, and the next fix opens by itself."; color: Theme.text; Layout.fillWidth: true }
                        }
                    }
                    Divider { Layout.topMargin: 6 }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 10
                        GlowButton { visible: !fp.i?.watching; text: "I changed it"; onClicked: Store.act("fix", "manual") }
                        SoftButton {
                            text: "Later"
                            QQC2.ToolTip.visible: hovered
                            QQC2.ToolTip.text: "Goes to the next one. This stays in Details and counts until it's changed."
                            onClicked: Store.act("fix", "skip")
                        }
                        LinkButton {
                            text: "Don't suggest again"
                            tint: Theme.textSoft
                            QQC2.ToolTip.visible: hovered
                            QQC2.ToolTip.text: "Stops counting against your score. Bring it back in Details, under Not suggested again."
                            onClicked: Store.act("fix", "keep")
                        }
                        Item { Layout.fillWidth: true }
                        LinkButton { text: "This looks wrong"; tint: Theme.textSoft; size: 12; onClicked: Store.act("fix", "report") }
                    }
                    Fold {
                        open: !!(fp.i?.advanced ?? false)
                        title: fp.i && fp.i.others.length > 0 ? "Why, the trade-off and " + fp.i.others.length + " other way" + (fp.i.others.length === 1 ? "" : "s") : "Why, and the trade-off"
                        Body { visible: !!fp.i?.goal; text: fp.i?.goal ?? ""; strong: true; color: Theme.text; Layout.fillWidth: true }
                        Body { text: fp.i?.why ?? ""; Layout.fillWidth: true }
                        Flow {
                            visible: !!fp.i?.main
                            Layout.fillWidth: true
                            spacing: 6
                            Body { text: "You get:"; strong: true; color: Theme.success }
                            Body { text: fp.i?.main?.gain ?? ""; color: Theme.text }
                            Body { text: "· Trade-off:"; color: Theme.muted }
                            Body { text: fp.i?.main?.cost ?? ""; color: Theme.muted }
                        }
                        Flow {
                            Layout.fillWidth: true
                            spacing: 6
                            Body { text: "Fixing it:"; color: Theme.muted }
                            Body { text: fp.i?.impact ?? ""; color: Theme.success }
                            Body { text: fp.i?.points ?? ""; color: Theme.muted }
                            Pill { visible: !!fp.i?.measured; text: "Measured"; tone: "info" }
                        }
                        Body { text: fp.i?.learn ?? ""; color: Theme.muted; Layout.fillWidth: true }
                        Body { text: fp.i?.who ?? ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
                        Flow {
                            visible: (fp.i?.terms.length ?? 0) > 0
                            Layout.fillWidth: true
                            spacing: 6
                            Repeater {
                                model: fp.i?.terms ?? []
                                delegate: Rectangle {
                                    id: term
                                    required property var modelData
                                    radius: height / 2
                                    color: "transparent"
                                    border.color: Theme.border
                                    implicitWidth: tl.implicitWidth + 18
                                    implicitHeight: tl.implicitHeight + 6
                                    Accessible.role: Accessible.StaticText
                                    Accessible.name: modelData[0] + ": " + modelData[1]
                                    Body { id: tl; anchors.centerIn: parent; text: term.modelData[0]; size: 12; color: Theme.muted; wrapMode: Text.NoWrap }
                                    HoverHandler { id: th }
                                    QQC2.ToolTip.visible: th.hovered
                                    QQC2.ToolTip.text: modelData[1]
                                }
                            }
                        }
                        LinkButton { visible: !!fp.i?.main && fp.i.others.length > 0; text: "Suggest another way instead"; size: 12; onClicked: Store.act("fix", "hide:" + fp.i.main.id) }
                        Repeater {
                            model: fp.i?.others ?? []
                            delegate: Rectangle {
                                required property var modelData
                                Layout.fillWidth: true
                                radius: 10
                                color: Theme.inset
                                implicitHeight: oc.implicitHeight + 24
                                ColumnLayout {
                                    id: oc
                                    anchors.fill: parent
                                    anchors.margins: 12
                                    OptionView { opt: modelData; showName: true }
                                    Flow {
                                        Layout.fillWidth: true
                                        spacing: 6
                                        Body { text: "You get:"; color: Theme.success }
                                        Body { text: modelData.gain; color: Theme.text }
                                        Body { text: "· Trade-off:"; color: Theme.muted }
                                        Body { text: modelData.cost; color: Theme.muted }
                                    }
                                    RowLayout {
                                        SoftButton { text: "Use this one"; onClicked: Store.act("fix", "pick:" + modelData.id) }
                                        LinkButton { text: "Hide this way"; size: 12; onClicked: Store.act("fix", "hide:" + modelData.id) }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        Card {
            visible: (p.round ?? []).length > 0
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 3
            spacing: 8
            Body { text: "This round"; strong: true; size: 16; color: Theme.text }
            Repeater {
                model: p.round ?? []
                delegate: QQC2.AbstractButton {
                    id: rr
                    required property var modelData
                    readonly property bool now: modelData.state === "now"
                    readonly property string note: ({done: "done", later: "later", off: "not suggested"}[modelData.state] || (modelData.optional ? "optional" : ""))
                    Layout.fillWidth: true
                    implicitHeight: rrl.implicitHeight + 10
                    enabled: modelData.state === "open" || modelData.state === "later"
                    hoverEnabled: true
                    focusPolicy: Qt.StrongFocus
                    onClicked: Store.act("fix", "jump:" + modelData.idx)
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData.title + (rr.now ? ", now" : "") + (rr.note ? ", " + rr.note : "")
                    contentItem: RowLayout {
                        id: rrl
                        spacing: 10
                        StepDot { text: rr.modelData.idx + 1; done: rr.modelData.state === "done"; now: rr.now }
                        ColumnLayout {
                            Layout.fillWidth: true
                            spacing: 0
                            Body { text: rr.modelData.title; strong: rr.now; color: rr.now ? Theme.text : (rr.enabled ? Theme.textSoft : Theme.muted); Layout.fillWidth: true }
                            Body { visible: rr.note.length > 0; text: rr.note; size: 12; color: Theme.muted }
                        }
                    }
                    background: Rectangle {
                        radius: 6
                        color: rr.hovered && rr.enabled ? Theme.control : "transparent"
                        border.color: Theme.accent
                        border.width: rr.visualFocus ? 1.5 : 0
                    }
                }
            }
            Divider {}
            Body { visible: !!fp.i; text: "After the last one you're back on the Deck."; size: 13; color: Theme.muted; Layout.fillWidth: true }
            LinkButton { text: "Every setting"; onClicked: Store.act("nav", "details") }
        }
    }

    PeerCard { peer: p.peer ?? null }
}
