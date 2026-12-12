// SPDX-License-Identifier: GPL-3.0-or-later
// Test: start (which test, OBS steps, what else is running), running (time
// left, live readings, checklist) and done (verdict, causes, numbers).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: tp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "test" ? (Store.view.page || ({})) : ({})
    readonly property bool wide: width >= 820

    PreflightExtras {}

    // ---------------------------------------------------------------- start
    Rectangle {
        visible: !!(p.view === "start" && !!p.first_hint)
        Layout.fillWidth: true
        radius: 12
        color: Theme.alpha(Theme.success, 0.08)
        border.color: Theme.alpha(Theme.success, 0.4)
        implicitHeight: fh.implicitHeight + 18
        RowLayout {
            id: fh
            anchors.fill: parent
            anchors.margins: 9
            anchors.leftMargin: 14
            Caps { text: "First time"; tint: Theme.success }
            Body { text: "Start your game and get into real gameplay, then click Start Recording in OBS. Preflight does the rest."; color: Theme.text; Layout.fillWidth: true }
            LinkButton { text: "Got it"; onClicked: Store.act("first_hint_ok") }
        }
    }
    GridLayout {
        visible: p.view === "start"
        Layout.fillWidth: true
        columns: tp.wide ? 2 : 1
        columnSpacing: 16
        rowSpacing: 12
        HeroCard {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 6
            Caps { text: "Start a test"; tint: Theme.accent }
            Body { text: "How do you want to test?"; titleFont: true; size: 26; color: Theme.text }
            Body { text: p.quick ? "About 1 minute while you play. You can change this every time." : "About 2 minutes while you play. You can change this every time."; Layout.fillWidth: true }
            RowLayout {
                Layout.topMargin: 6
                Layout.fillWidth: true
                spacing: 12
                ModeTile {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    checked: !p.stream
                    text: "Record only"
                    lead: "Private: nobody sees it."
                    desc: "Checks your game, the encoder and your PC. Doesn't test your upload."
                    onClicked: Store.act("mode", p.quick ? "quick" : "record")
                }
                ModeTile {
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    checked: !!p.stream
                    text: "Stream and record"
                    lead: "Viewers don't see it."
                    desc: "Also tests your upload and dropped frames. Twitch uses bandwidth-test mode; YouTube an unlisted stream."
                    onClicked: Store.act("mode", "stream")
                }
            }
            Rectangle {
                visible: !!p.twitch
                Layout.fillWidth: true
                radius: 10
                color: Theme.inset
                border.color: Theme.border
                implicitHeight: tw.implicitHeight + 20
                Body {
                    id: tw
                    anchors.fill: parent
                    anchors.margins: 10
                    anchors.leftMargin: 14
                    text: "Preflight shows where to turn on Twitch's bandwidth test in OBS, and reminds you to turn it off before you go live for real."
                }
            }
            // The extras fold into one line; the line says how they're set.
            Fold {
                title: "Options · " + [p.quick ? "about 1 minute" : "about 2 minutes", p.remember ? "remembered" : "", p.notify ? "notify when done" : "", p.sound ? "with a sound" : ""].filter(function (x) { return x.length > 0 }).join(" · ")
                strong: false
                Flow {
                    Layout.fillWidth: true
                    spacing: 16
                    QQC2.CheckBox { text: "Remember my choice"; checked: !!p.remember; onToggled: Store.act("remember", checked) }
                    QQC2.CheckBox { text: "Quick check (1 minute, record only)"; checked: !!p.quick; onToggled: Store.act("quick", checked) }
                    QQC2.CheckBox { text: "Notify me when it's done"; checked: !!p.notify; onToggled: Store.act("notify", checked) }
                    QQC2.CheckBox { text: "Play a sound too"; checked: !!p.sound; onToggled: Store.act("sound", checked) }
                }
            }
            Body { text: "Then, in OBS"; strong: true; size: 15; color: Theme.text; Layout.topMargin: 6 }
            Repeater {
                model: p.rows || []
                delegate: TickRow {
                    required property var modelData
                    d: modelData
                    onClicked: (a) => {
                        if (a === "bw_copy") { copier.text = "?bandwidthtest=true"; copier.selectAll(); copier.copy(); Store.act("bw_copied") }
                        else if (a === "mode_stream") Store.act("mode", "stream")
                        else if (a.indexOf("private_ok:") === 0) Store.act("private_ok", a.substring(11))
                        else Store.act(a)
                    }
                }
            }
            Body { visible: !!p.twitch; text: "Afterwards, remove ?bandwidthtest=true again, or your next stream won't reach viewers. Preflight keeps reminding you until you confirm."; size: 12; color: Theme.muted; Layout.fillWidth: true }
            Rectangle {
                visible: !!p.last_time
                Layout.fillWidth: true
                radius: 10
                color: Theme.inset
                implicitHeight: lt.implicitHeight + 20
                ColumnLayout {
                    id: lt
                    anchors.fill: parent
                    anchors.margins: 10
                    Body { text: p.last_time?.head ?? ""; strong: true; color: Theme.text }
                    Body { text: p.last_time?.text ?? ""; Layout.fillWidth: true }
                    Body { visible: (p.last_time?.open.length ?? 0) > 0; text: p.last_time?.open ?? ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
                }
            }
            RecordingRow { rec: p.last_recording || null; label: "Your last test recording is still saved:" }
            Repeater {
                model: p.quick_notes || []
                delegate: Body { required property var modelData; text: modelData.text; size: 12; color: Theme.tone(modelData.tone); Layout.fillWidth: true }
            }
            SoftButton {
                text: "Test without OBS"
                QQC2.ToolTip.visible: hovered
                QQC2.ToolTip.text: "Measures your PC for 2 minutes, without OBS"
                onClicked: Store.act("system_test")
            }
        }
        Card {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 4
            RowLayout {
                Body { text: "Also running"; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
                Body {
                    text: (p.also || []).length === 0 ? "" : (p.also_checks > 0 ? p.also_checks + " to look at" : "All fine")
                    size: 12; color: Theme.muted
                }
            }
            Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border }
            Body { visible: (p.also || []).length === 0; text: "Nothing that usually affects a stream."; Layout.fillWidth: true }
            Repeater {
                model: p.also || []
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: 3
                    Accessible.role: Accessible.StaticText
                    Accessible.name: modelData.name + ": " + modelData.status + ". " + modelData.why
                    RowLayout {
                        spacing: 10
                        Rectangle { width: 8; height: 8; radius: 4; color: modelData.check ? Theme.warn : Theme.success }
                        Body { text: modelData.name; color: Theme.text; Layout.fillWidth: true }
                        Body { text: modelData.status; monoFont: true; size: 12; color: modelData.check ? Theme.warn : Theme.success }
                    }
                    Body { visible: modelData.why.length > 0; text: modelData.why; size: 13; Layout.fillWidth: true; Layout.leftMargin: 18 }
                    Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border; Layout.topMargin: 6 }
                }
            }
            Body { text: "Keep open what you'll have open while you stream: the test is more accurate that way. Preflight reads program names only, never window titles."; size: 12; color: Theme.muted; Layout.fillWidth: true }
        }
    }

    // -------------------------------------------------------------- running
    GridLayout {
        visible: p.view === "running"
        Layout.fillWidth: true
        columns: tp.wide ? 2 : 1
        columnSpacing: 16
        rowSpacing: 12
        ColumnLayout {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 6
            Layout.fillWidth: true
            spacing: 12
            HeroCard {
                RowLayout {
                    Layout.fillWidth: true
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 4
                        Caps { text: "Test in progress"; tint: Theme.accent }
                        Body { text: p.head || ""; titleFont: true; size: 26; color: Theme.text; Layout.fillWidth: true }
                        Body { text: p.view === "running" ? (p.sub || "") : ""; Layout.fillWidth: true }
                    }
                    ColumnLayout {
                        spacing: 0
                        Body { text: p.left || ""; monoFont: true; size: 44; color: Theme.text; Layout.alignment: Qt.AlignRight }
                        Body { text: "left of " + (p.of || ""); size: 12; color: Theme.muted; Layout.alignment: Qt.AlignRight }
                    }
                }
                Rectangle {
                    Layout.fillWidth: true
                    Layout.topMargin: 8
                    height: 8
                    radius: 4
                    color: Theme.alpha(Theme.text, 0.08)
                    Rectangle { width: parent.width * (p.frac || 0); height: 8; radius: 4; color: Theme.accent }
                    Accessible.role: Accessible.ProgressBar
                    Accessible.name: "Test progress " + Math.round((p.frac || 0) * 100) + "%"
                }
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: 12
                Repeater {
                    model: p.view === "running" ? p.tiles : []
                    delegate: MeterTile { required property var modelData; d: modelData; Layout.preferredWidth: 1 }
                }
            }
            RowLayout {
                spacing: 14
                SoftButton { text: "Stop the test"; onClicked: Store.act("stop_test") }
                LinkButton { visible: !!p.tray; text: "Hide to tray (keeps measuring)"; tint: Theme.textSoft; onClicked: Store.act("tray") }
            }
            Body { visible: !!p.encoders; text: p.encoders ? "Encoders: " + p.encoders : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
        }
        Card {
            Layout.alignment: Qt.AlignTop
            Layout.preferredWidth: 4
            Body { text: "Checklist"; strong: true; size: 16; color: Theme.text }
            Repeater {
                model: p.view === "running" ? p.checklist : []
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border }
                    CheckLine { done: modelData.done; text: modelData.text; Layout.fillWidth: true; Layout.topMargin: 6; Layout.bottomMargin: 4 }
                }
            }
            Body { text: "Preflight only reads OBS and your PC. You can delete the test recording afterwards."; size: 12; color: Theme.muted; Layout.fillWidth: true; Layout.topMargin: 6 }
        }
    }

    // ----------------------------------------------------------------- done
    HeroCard {
        visible: p.view === "done"
        RowLayout {
            Layout.fillWidth: true
            spacing: 16
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 6
                Caps { text: "Test finished"; tint: Theme.accent }
                Body { text: p.head || ""; titleFont: true; size: 26; color: Theme.text; Layout.fillWidth: true }
                Body { visible: !!p.sub; text: p.sub?.text ?? ""; color: p.sub ? Theme.tone(p.sub.tone) : Theme.text; Layout.fillWidth: true }
                Flow {
                    Layout.fillWidth: true
                    Layout.topMargin: 4
                    spacing: 6
                    Repeater {
                        model: p.chips || []
                        delegate: Rectangle {
                            required property string modelData
                            radius: height / 2
                            color: "transparent"
                            border.color: Theme.border
                            implicitWidth: cl.implicitWidth + 20
                            implicitHeight: cl.implicitHeight + 8
                            Body { id: cl; anchors.centerIn: parent; text: modelData; size: 12; wrapMode: Text.NoWrap }
                        }
                    }
                }
            }
            ColumnLayout {
                Layout.alignment: Qt.AlignVCenter
                spacing: 6
                GlowButton { Layout.alignment: Qt.AlignRight; text: p.primary ? p.primary[0] : ""; onClicked: Store.act(p.primary[1]) }
                SoftButton { Layout.alignment: Qt.AlignRight; text: p.secondary ? p.secondary[0] : ""; onClicked: Store.act(p.secondary[1]) }
            }
        }
    }
    // The result stays short: what else affected the test, one line each.
    // Every number is in Details.
    Card {
        visible: p.view === "done" && (p.causes ?? []).length > 0
        Body { text: "Also affected the test"; strong: true; size: 16; color: Theme.text }
        Repeater {
            model: p.view === "done" ? p.causes.filter(function (c) { return c.check }) : []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 2
                Accessible.role: Accessible.StaticText
                Accessible.name: "Check: " + modelData.title + ". " + (modelData.fix || modelData.body)
                Rectangle { Layout.fillWidth: true; height: 1; color: Theme.border }
                RowLayout {
                    Layout.topMargin: 6
                    spacing: 12
                    Rectangle { width: 8; height: 8; radius: 4; color: Theme.warn; Layout.alignment: Qt.AlignTop; Layout.topMargin: 6 }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 1
                        Body { text: modelData.title; strong: true; color: Theme.text; Layout.fillWidth: true }
                        Body { text: modelData.fix || modelData.body; size: 13; Layout.fillWidth: true }
                    }
                }
            }
        }
        RowLayout {
            visible: p.view === "done" && p.causes.some(function (c) { return !c.check })
            Layout.fillWidth: true
            spacing: 12
            Rectangle { width: 8; height: 8; radius: 4; color: Theme.success }
            Body {
                text: p.view === "done" ? p.causes.filter(function (c) { return !c.check }).map(function (c) { return c.title }).join(" · ") : ""
                size: 13
                Layout.fillWidth: true
            }
        }
    }
    Body { visible: p.view === "done" && !!p.old_test; text: "This test was made before Preflight looked at other programs. Test again to see what else affects it."; size: 12; color: Theme.muted; Layout.fillWidth: true }
        Rectangle {
            visible: !!p.compare
            Layout.fillWidth: true
            radius: 12
            color: p.compare ? (p.compare.tone === "good" ? Theme.successBg : (p.compare.tone === "bad" ? Theme.badBg : Theme.card)) : "transparent"
            border.color: p.compare ? Theme.alpha(Theme.tone(p.compare.tone), 0.45) : "transparent"
            implicitHeight: cmp.implicitHeight + 24
            ColumnLayout {
                id: cmp
                anchors.fill: parent
                anchors.margins: 12
                Body { text: p.compare?.line ?? ""; strong: true; color: Theme.text; Layout.fillWidth: true }
                RowLayout {
                    Body { text: ""; Layout.preferredWidth: 220 }
                    Body { text: "Before"; color: Theme.muted; Layout.preferredWidth: 150 }
                    Body { text: "After"; color: Theme.muted }
                }
                Repeater {
                    model: p.compare?.rows ?? []
                    delegate: RowLayout {
                        required property var modelData
                        Body { text: modelData[0]; color: Theme.muted; Layout.preferredWidth: 220 }
                        Body { text: modelData[1]; Layout.preferredWidth: 150 }
                        Body { text: modelData[2]; strong: true; color: Theme.text }
                    }
                }
                Body { visible: (p.compare?.changed.length ?? 0) > 0; text: p.compare?.changed ?? ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
            }
        }
    RowLayout {
        visible: p.view === "done" && !!p.preview?.making
        QQC2.BusyIndicator { running: parent.visible; implicitWidth: 22; implicitHeight: 22 }
        Body { text: "Making your viewer preview…"; color: Theme.muted }
    }
    Body {
        visible: p.view === "done" && (!!p.preview?.missing || !!p.preview?.error)
        text: p.preview?.missing ? "The viewer preview needs ffmpeg to read your recording: sudo pacman -S ffmpeg" : (p.preview?.error ? "Couldn't make the viewer preview: " + p.preview.error : "")
        size: 12; color: Theme.muted; Layout.fillWidth: true
    }
    // Links: the numbers, what viewers saw, the recording.
    Flow {
        visible: p.view === "done"
        Layout.fillWidth: true
        spacing: 18
        LinkButton { text: "Every number from this test (Details)"; size: 13; onClicked: Store.act("nav", "details") }
        LinkButton { visible: !!p.preview?.head; text: "See what viewers saw"; size: 13; tint: Theme.textSoft; onClicked: previewSheet.open() }
        LinkButton { visible: !!p.preview?.error; text: "Try the preview again"; size: 13; tint: Theme.textSoft; onClicked: Store.act("preview_retry") }
        LinkButton { visible: !!p.numbers?.record_only; text: "Test streaming and recording together"; size: 13; tint: Theme.textSoft; onClicked: Store.act("stream_record_now") }
    }
    RecordingRow { visible: p.view === "done" && !!p.recording; rec: p.view === "done" ? (p.recording || null) : null; label: "Test recording:" }
    PreviewSheet { id: previewSheet; d: p.preview || null }
    // For copying ?bandwidthtest=true to the clipboard.
    TextEdit { id: copier; visible: false }
}
