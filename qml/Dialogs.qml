// SPDX-License-Identifier: GPL-3.0-or-later
// Pop-ups: the test-recording reminder, Send a report, What's new, keyboard
// shortcuts, the tour and the command search (Ctrl+K).
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

Item {
    id: dl
    anchors.fill: parent
    readonly property var d: Store.dialogs

    function openSearch() { search.open(); query.text = ""; query.forceActiveFocus() }

    component Sheet: QQC2.Popup {
        id: sh
        default property alias content: col.data
        property string title: ""
        parent: QQC2.Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(560, dl.width - 48)
        modal: true
        padding: 22
        closePolicy: QQC2.Popup.CloseOnEscape | QQC2.Popup.CloseOnPressOutside
        background: Rectangle { radius: 16; color: Theme.card; border.color: Theme.border }
        QQC2.Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.5) }
        contentItem: ColumnLayout {
            id: col
            spacing: 10
            Body { text: sh.title; titleFont: true; size: 20; color: Theme.text; Layout.fillWidth: true; visible: sh.title.length > 0 }
        }
    }

    // ----------------------------------------------------- Test recording
    Sheet {
        id: recPop
        title: "Delete the test recording?"
        visible: !!dl.d.recording
        closePolicy: QQC2.Popup.CloseOnEscape
        onClosed: if (dl.d.recording) Store.act("rec_later", dl.d.recording.path)
        Body { text: "Preflight's test left a recording on your drive. You can delete it now, or keep it to watch."; Layout.fillWidth: true }
        Body { text: dl.d.recording ? dl.d.recording.name + " · " + dl.d.recording.size : ""; monoFont: true; size: 13; color: Theme.muted; elide: Text.ElideMiddle; Layout.fillWidth: true }
        RowLayout {
            Layout.topMargin: 6
            GlowButton { text: "Delete it"; onClicked: Store.act("rec_delete", dl.d.recording.path) }
            SoftButton { text: "Keep it"; onClicked: Store.act("rec_keep", dl.d.recording.path) }
            SoftButton { text: "Ask me tomorrow"; onClicked: Store.act("rec_later", dl.d.recording.path) }
        }
    }

    // ------------------------------------------------------ Report a problem
    Sheet {
        id: rep
        title: "Report a problem"
        visible: !!dl.d.report
        width: Math.min(680, dl.width - 48)
        onClosed: if (dl.d.report) Store.act("report_close")
        readonly property var r: dl.d.report || null
        RowLayout {
            visible: !!(rep.r && rep.r.context.length > 0)
            Layout.fillWidth: true
            Body { text: "About:"; color: Theme.muted }
            Body { text: rep.r ? rep.r.context : ""; Layout.fillWidth: true }
        }
        Body { text: "Short summary"; strong: true; color: Theme.text }
        QQC2.TextField {
            id: repSummary
            Layout.fillWidth: true
            placeholderText: "e.g. The test never finishes"
            Accessible.name: "Short summary"
            text: rep.r ? rep.r.summary : ""
            onEditingFinished: if (rep.r && text !== rep.r.summary) Store.act("report_summary", text)
        }
        Body { text: "What happened, and what did you expect?"; strong: true; color: Theme.text }
        QQC2.TextArea {
            Layout.fillWidth: true
            Layout.preferredHeight: 76
            placeholderText: "e.g. V-Sync is off in my game, but Preflight says it's on"
            Accessible.name: "What happened, and what did you expect?"
            wrapMode: TextEdit.Wrap
            text: rep.r ? rep.r.note : ""
            onEditingFinished: if (rep.r && text !== rep.r.note) Store.act("report_note", text)
        }
        Body { text: "Details that will be included"; strong: true; color: Theme.text }
        Body { text: "Your PC, OBS settings (no stream key, no scene or source names), game settings files and recent activity. User names, home folders, Steam IDs and addresses are already removed."; size: 12; color: Theme.muted; Layout.fillWidth: true }
        QQC2.ScrollView {
            Layout.fillWidth: true
            Layout.preferredHeight: 200
            background: Rectangle { color: Theme.inset; radius: 8; border.color: Theme.border }
            QQC2.TextArea {
                id: repText
                readOnly: true
                selectByMouse: true
                wrapMode: TextEdit.Wrap
                text: rep.r ? rep.r.text : ""
                font.family: Theme.mono
                font.pixelSize: Theme.px(12)
                color: Theme.textSoft
                background: null
                Accessible.name: "The report"
            }
        }
        Body { visible: !!(rep.r && rep.r.error); text: rep.r && rep.r.error ? "Couldn't save the report: " + rep.r.error : ""; color: Theme.bad; Layout.fillWidth: true }
        RowLayout {
            visible: !!(rep.r && rep.r.saved)
            Layout.fillWidth: true
            Body { text: "Saved:"; color: Theme.success }
            QQC2.TextField { readOnly: true; selectByMouse: true; text: rep.r && rep.r.saved ? rep.r.saved : ""; font.family: Theme.mono; font.pixelSize: Theme.px(12); Layout.fillWidth: true; background: null; color: Theme.text; Accessible.name: "Saved report file" }
        }
        Flow {
            Layout.fillWidth: true
            Layout.topMargin: 4
            spacing: 8
            GlowButton { text: "Save to file"; onClicked: Store.act("report_save") }
            SoftButton {
                text: rep.r && rep.r.copied ? "Copied" : "Copy report"
                onClicked: { repText.selectAll(); repText.copy(); repText.deselect(); Store.act("report_copied") }
            }
            SoftButton { text: "Open log folder"; onClicked: Store.act("report_logs") }
            SoftButton { visible: !!(rep.r && rep.r.saved); text: "Open report"; onClicked: Store.act("report_open") }
            SoftButton { visible: !!(rep.r && rep.r.saved); text: "Show in folder"; onClicked: Store.act("report_show") }
            SoftButton { text: "Open on GitHub…"; onClicked: Store.act("report_github", true) }
            SoftButton { text: "Close"; onClicked: Store.act("report_close") }
        }
        Rectangle {
            visible: !!(rep.r && rep.r.github_confirm)
            Layout.fillWidth: true
            radius: 10
            color: Theme.inset
            border.color: Theme.alpha(Theme.warn, 0.5)
            implicitHeight: gh.implicitHeight + 24
            ColumnLayout {
                id: gh
                anchors.fill: parent
                anchors.margins: 12
                Body { text: "This creates a PUBLIC issue on GitHub."; strong: true; color: Theme.warn }
                Body { text: "Only the summary and the app and system lines are filled in. The report is saved to a file first; attach it to the issue yourself after reading it."; size: 12; Layout.fillWidth: true }
                RowLayout {
                    GlowButton { text: "Save and open GitHub"; onClicked: Store.act("report_github_go") }
                    SoftButton { text: "Cancel"; onClicked: Store.act("report_github", false) }
                }
            }
        }
        Body { text: "Nothing is sent until you choose to."; size: 12; color: Theme.muted }
    }

    // ---------------------------------------------------------- What's new
    Sheet {
        title: dl.d.whats_new ? "What's new in " + dl.d.whats_new.version : ""
        visible: !!dl.d.whats_new
        onClosed: if (dl.d.whats_new) Store.act("whats_new", false)
        Body { text: dl.d.whats_new ? dl.d.whats_new.summary : ""; Layout.fillWidth: true }
        Repeater {
            model: dl.d.whats_new ? dl.d.whats_new.items : []
            delegate: RowLayout {
                required property string modelData
                Layout.fillWidth: true
                Rectangle { width: 6; height: 6; radius: 3; color: Theme.accent; Layout.alignment: Qt.AlignTop; Layout.topMargin: 7 }
                Body { text: modelData; Layout.fillWidth: true }
            }
        }
        RowLayout {
            Layout.topMargin: 6
            Layout.fillWidth: true
            SoftButton { text: "Show the tour"; onClicked: { Store.act("whats_new", false); Store.act("tour", "start") } }
            SoftButton { text: "Full changelog"; onClicked: Store.act("open_url", "https://github.com/Matt-B-007/Stream-Preflight/blob/main/CHANGELOG.md") }
            Item { Layout.fillWidth: true }
            GlowButton { text: "Close"; onClicked: Store.act("whats_new", false) }
        }
    }

    // ---------------------------------------------------------- Shortcuts
    Sheet {
        title: "Keyboard shortcuts"
        visible: !!dl.d.shortcuts
        onClosed: if (dl.d.shortcuts) Store.act("shortcuts", false)
        Repeater {
            model: dl.d.shortcuts || []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                Rectangle {
                    radius: 6
                    color: Theme.control
                    border.color: Theme.border
                    implicitWidth: Math.max(90, kk.implicitWidth + 16)
                    implicitHeight: kk.implicitHeight + 8
                    Body { id: kk; anchors.centerIn: parent; text: modelData[0]; monoFont: true; size: 12; color: Theme.text }
                }
                Body { text: modelData[1]; Layout.fillWidth: true; Layout.leftMargin: 8 }
            }
        }
        SoftButton { text: "Close"; Layout.topMargin: 6; onClicked: Store.act("shortcuts", false) }
    }

    // --------------------------------------------------------------- Tour
    Sheet {
        title: dl.d.tour ? dl.d.tour.title : ""
        visible: !!dl.d.tour
        onClosed: if (dl.d.tour) Store.act("tour", "close")
        Body { text: dl.d.tour ? dl.d.tour.body : ""; Layout.fillWidth: true }
        RowLayout {
            Layout.topMargin: 6
            Body { text: dl.d.tour ? (dl.d.tour.i + 1) + " of " + dl.d.tour.n : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
            LinkButton { text: "Skip the tour"; tint: Theme.muted; onClicked: Store.act("tour", "close") }
            GlowButton { text: dl.d.tour && dl.d.tour.i + 1 >= dl.d.tour.n ? "Done" : "Next"; onClicked: Store.act("tour", "next") }
        }
    }

    // ----------------------------------------------------- Command search
    QQC2.Popup {
        id: search
        parent: QQC2.Overlay.overlay
        x: (parent.width - width) / 2
        y: 90
        width: Math.min(560, dl.width - 48)
        modal: true
        padding: 10
        background: Rectangle { radius: 14; color: Theme.card; border.color: Theme.border }
        QQC2.Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }
        // Rust matches the words typed (any order), the same as the tests check.
        readonly property var hits: dl.d.commands || []
        contentItem: ColumnLayout {
            spacing: 6
            QQC2.TextField {
                id: query
                Layout.fillWidth: true
                placeholderText: "Go to or do…"
                Accessible.name: "Search commands"
                Keys.onDownPressed: list.incrementCurrentIndex()
                Keys.onUpPressed: list.decrementCurrentIndex()
                onTextChanged: { Store.act("cmd_query", text); list.currentIndex = 0 }
                onAccepted: if (search.hits.length > 0) { Store.act("cmd", search.hits[Math.max(0, list.currentIndex)][1]); search.close() }
            }
            ListView {
                id: list
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(contentHeight, 360)
                clip: true
                model: search.hits
                currentIndex: 0
                delegate: QQC2.ItemDelegate {
                    required property var modelData
                    required property int index
                    width: ListView.view.width
                    highlighted: ListView.isCurrentItem
                    text: modelData[0]
                    onClicked: { Store.act("cmd", modelData[1]); search.close() }
                }
            }
            Body { visible: search.hits.length === 0; text: "Nothing matches."; size: 12; color: Theme.muted }
        }
    }
}
