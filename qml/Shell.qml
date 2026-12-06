// SPDX-License-Identifier: GPL-3.0-or-later
// What sits above every page: the scan's progress, a crash notice, and the
// one banner that matters most right now.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    spacing: 10
    readonly property var sh: Store.shell
    Rectangle {
        visible: !!(!!sh.scan && Store.screen !== "setup")
        Layout.fillWidth: true
        implicitHeight: 44
        radius: 10
        color: Theme.inset
        RowLayout {
            anchors.fill: parent
            anchors.margins: 10
            QQC2.BusyIndicator { running: parent.parent.visible; implicitWidth: 24; implicitHeight: 24 }
            Body { text: sh.scan ? sh.scan.step : ""; Layout.fillWidth: true }
            Body { visible: !!(sh.scan && sh.scan.progress > 0); text: sh.scan ? Math.round(sh.scan.progress * 100) + "%" : ""; color: Theme.muted }
        }
    }
    Banner {
        visible: !!sh.crash
        tone: "bad"
        title: sh.crash ? sh.crash.title : ""
        text: sh.crash ? sh.crash.text : ""
        buttons: [["Report", "crash_report"], ["Dismiss", "crash_dismiss"]]
        onClicked: (a) => Store.act(a)
    }
    Banner {
        visible: !!sh.banner
        tone: sh.banner ? sh.banner.tone : "warn"
        title: sh.banner ? sh.banner.title : ""
        text: sh.banner ? sh.banner.text : ""
        buttons: sh.banner ? sh.banner.buttons : []
        onClicked: (a) => Store.act(a)
    }
}
