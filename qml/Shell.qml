// SPDX-License-Identifier: GPL-3.0-or-later
// What sits above every page, always in the same place: the one problem
// (one sentence, one button), the scan's progress, a crash notice, and the
// one banner that matters most right now.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    spacing: 10
    readonly property var sh: Store.shell
    // The problem line: OBS unreachable, or a test that's waiting.
    Rectangle {
        visible: !!sh.problem
        Layout.fillWidth: true
        radius: 10
        color: Theme.warnBg
        border.color: Theme.alpha(Theme.warn, 0.5)
        implicitHeight: pl.implicitHeight + 20
        Accessible.role: Accessible.AlertMessage
        Accessible.name: sh.problem?.text ?? ""
        RowLayout {
            id: pl
            anchors.fill: parent
            anchors.margins: 10
            anchors.leftMargin: 16
            spacing: 12
            Rectangle { width: 8; height: 8; radius: 4; color: Theme.warn }
            Body { text: sh.problem?.text ?? ""; color: Theme.text; Layout.fillWidth: true }
            SoftButton {
                text: sh.problem?.button[0] ?? ""
                onClicked: Store.act(sh.problem.button[1], sh.problem.button[2] ?? "")
            }
        }
    }
    Rectangle {
        visible: !!sh.scan && Store.screen !== "details"
        Layout.fillWidth: true
        implicitHeight: 44
        radius: 10
        color: Theme.inset
        RowLayout {
            anchors.fill: parent
            anchors.margins: 10
            QQC2.BusyIndicator { running: parent.parent.visible; implicitWidth: 24; implicitHeight: 24 }
            Body { text: sh.scan?.step ?? ""; Layout.fillWidth: true }
            Body { visible: (sh.scan?.progress ?? 0) > 0; text: sh.scan ? Math.round(sh.scan.progress * 100) + "%" : ""; color: Theme.muted }
        }
    }
    Banner {
        visible: !!sh.crash
        tone: "bad"
        title: sh.crash?.title ?? ""
        text: sh.crash?.text ?? ""
        buttons: [["Report", "crash_report"], ["Dismiss", "crash_dismiss"]]
        onClicked: (a) => Store.act(a)
    }
    Banner {
        visible: !!sh.banner
        tone: sh.banner?.tone ?? "warn"
        title: sh.banner?.title ?? ""
        text: sh.banner?.text ?? ""
        buttons: sh.banner?.buttons ?? []
        onClicked: (a) => Store.act(a)
    }
}
