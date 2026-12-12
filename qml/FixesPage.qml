// SPDX-License-Identifier: GPL-3.0-or-later
// Fixes: one change at a time, where it is, what you get, and the other ways.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: fp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "fixes" ? (Store.view.page || ({})) : ({})
    readonly property var i: p.issue || null

    PageHeader { kick: p.kick || "Fixes"; title: p.title || ""; scores: p.scores }
    PreflightExtras {}

    HeroCard {
        RowLayout {
            Layout.fillWidth: true
            Caps { text: "Do this next"; tint: Theme.accent; Layout.fillWidth: true }
            LinkButton {
                visible: !!fp.i
                text: p.list_open ? "Hide the list" : "All fixes (" + (p.count || 0) + ")"
                size: 12
                onClicked: Store.act("toggle_fix_list")
            }
            Body { visible: !!p.done; text: "All done"; size: 12; color: Theme.muted }
        }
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
        Fold {
            visible: !!p.list && !!p.list_open
            open: true
            title: p.list?.head ?? ""
            strong: false
            Repeater {
                model: p.list?.rows ?? []
                delegate: QQC2.AbstractButton {
                    required property var modelData
                    Layout.fillWidth: true
                    implicitHeight: lr.implicitHeight + 6
                    enabled: !modelData.now
                    onClicked: Store.act("fix", "jump:" + modelData.idx)
                    Accessible.role: Accessible.Button
                    Accessible.name: modelData.label + ": " + modelData.title
                    contentItem: RowLayout {
                        id: lr
                        Pill { text: modelData.label; tone: modelData.now ? "accent" : (modelData.label === "Done" ? "good" : "muted") }
                        Body { text: modelData.title; color: modelData.now ? Theme.text : Theme.textSoft; Layout.fillWidth: true }
                    }
                    background: Item {}
                }
            }
        }

        // Nothing left.
        ColumnLayout {
            visible: !!p.done
            Layout.fillWidth: true
            spacing: 6
            Body { text: p.done?.msg ?? ""; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
            Body { visible: !!p.done?.check; text: "Click Check my changes to run a short test and see the difference, before and after."; Layout.fillWidth: true }
            Body { visible: !!p.done?.skipped; text: "Skipped issues stay in Setup, so you can come back to them."; Layout.fillWidth: true }
            Body { visible: (p.done?.kept.length ?? 0) > 0; text: "You chose to keep"; strong: true; color: Theme.text }
            Repeater {
                model: p.done?.kept ?? []
                delegate: RowLayout {
                    required property var modelData
                    Pill { text: "Kept"; tone: "muted" }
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
            Body { text: p.pause?.head ?? ""; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
            SoftButton { visible: !!p.pause?.back; text: "Go back to the skipped ones"; onClicked: Store.act("fix", "back_skipped") }
            Body { text: p.pause?.left ?? ""; Layout.fillWidth: true }
            RowLayout {
                spacing: 10
                SoftButton { text: "Go through them"; onClicked: Store.act("fix", "optional_ok") }
                SoftButton { text: "Skip them: back to the Deck"; onClicked: Store.act("fix", "skip_optional") }
            }
        }

        // The fix.
        ColumnLayout {
            visible: !!fp.i
            Layout.fillWidth: true
            spacing: 6
            Caps { text: fp.i?.where ?? ""; tint: Theme.success }
            Body { text: fp.i?.heading ?? ""; titleFont: true; size: 22; color: Theme.text; Layout.fillWidth: true }
            Body { visible: !!fp.i?.sub; text: fp.i && fp.i.sub ? fp.i.sub : ""; size: 15; color: Theme.text; Layout.fillWidth: true }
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
                spacing: 6
                Body { visible: !!fp.i?.no_options; text: "You've turned off every suggestion for this one. Restore them in Settings › General › You chose to keep."; Layout.fillWidth: true }
                OptionView { opt: fp.i?.main ?? null; showName: false }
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
                Body { text: fp.i?.title ?? ""; Layout.fillWidth: true; Layout.topMargin: 4 }
                Flow {
                    visible: !!fp.i?.main
                    Layout.fillWidth: true
                    spacing: 6
                    Body { text: "You get:"; strong: true; color: Theme.success }
                    Body { text: fp.i && fp.i.main ? fp.i.main.gain : ""; color: Theme.text }
                    Body { text: "· Trade-off:"; color: Theme.muted }
                    Body { text: fp.i && fp.i.main ? fp.i.main.cost : ""; color: Theme.muted }
                }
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
                        Rectangle {
                            width: 10; height: 10; radius: 5; color: Theme.accent
                            SequentialAnimation on opacity {
                                running: !!fp.i?.watching && !Theme.reduceMotion
                                loops: Animation.Infinite
                                NumberAnimation { to: 0.35; duration: 900 }
                                NumberAnimation { to: 1; duration: 900 }
                            }
                        }
                        Body { id: wlText; text: "Watching OBS. When you change it and click Apply, Preflight moves on by itself."; color: Theme.text; Layout.fillWidth: true }
                    }
                }
                Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border; Layout.topMargin: 6 }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 10
                    GlowButton { visible: !fp.i?.watching; text: "I changed it"; onClicked: Store.act("fix", "manual") }
                    SoftButton {
                        text: "Keep as is"
                        QQC2.ToolTip.visible: hovered
                        QQC2.ToolTip.text: "Stays listed under \"You chose to keep\" and stops counting against your score."
                        onClicked: Store.act("fix", "keep")
                    }
                    SoftButton { text: "Skip for now"; onClicked: Store.act("fix", "skip") }
                    Item { Layout.fillWidth: true }
                    LinkButton { text: "This looks wrong"; tint: Theme.textSoft; size: 12; onClicked: Store.act("fix", "report") }
                }
                Fold {
                    open: !!(fp.i?.advanced ?? false)
                    title: fp.i && fp.i.others.length > 0 ? "Why? And " + fp.i.others.length + " other way" + (fp.i.others.length === 1 ? "" : "s") + " to fix it" : "Why?"
                    Body { text: fp.i?.why ?? ""; Layout.fillWidth: true }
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
                    LinkButton { visible: !!fp.i?.main; text: "Don't suggest this again"; size: 12; onClicked: Store.act("fix", "hide:" + fp.i.main.id) }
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
                                    LinkButton { text: "Don't suggest this again"; size: 12; onClicked: Store.act("fix", "hide:" + modelData.id) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
