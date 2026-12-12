// SPDX-License-Identifier: GPL-3.0-or-later
// Above Test, Fixes and Ready: connect OBS first, "you're now playing another
// game", and "welcome back, nothing changed".
import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: ex
    readonly property var e: Store.page.extras || ({})
    Layout.fillWidth: true
    spacing: 10
    // The problem line above the page already says when OBS is unreachable.
    readonly property bool obsMissing: !!e.obs_missing && !Store.shell.problem
    visible: obsMissing || !!e.switch || !!e.welcome

    Banner {
        visible: ex.obsMissing
        tone: "warn"
        title: "Connect OBS first"
        text: ex.e.obs_missing || ""
        buttons: [["Connect OBS", "connect_obs"]]
        onClicked: (a) => Store.act(a)
    }
    Rectangle {
        visible: !!ex.e.switch
        Layout.fillWidth: true
        radius: 12
        color: Theme.card
        border.color: Theme.accent
        border.width: 1.5
        implicitHeight: sw.implicitHeight + 28
        ColumnLayout {
            id: sw
            anchors.fill: parent
            anchors.margins: 14
            Body { text: ex.e.switch?.head ?? ""; strong: true; size: 16; color: Theme.text; Layout.fillWidth: true }
            Flow {
                Layout.fillWidth: true
                spacing: 8
                SoftButton { text: ex.e.switch?.test ?? ""; onClicked: Store.act("switch_test") }
                SoftButton { visible: !!ex.e.switch?.saved; text: ex.e.switch && ex.e.switch.saved ? ex.e.switch.saved : ""; onClicked: Store.act("switch_show") }
                SoftButton { text: ex.e.switch?.keep ?? ""; onClicked: Store.act("switch_keep") }
            }
        }
    }
    Rectangle {
        visible: !!ex.e.welcome
        Layout.fillWidth: true
        radius: 12
        color: Theme.successBg
        border.color: Theme.alpha(Theme.success, 0.45)
        implicitHeight: wb.implicitHeight + 28
        ColumnLayout {
            id: wb
            anchors.fill: parent
            anchors.margins: 14
            Body { text: "Welcome back. Nothing has changed since your last test."; strong: true; color: Theme.text; Layout.fillWidth: true }
            Body { text: ex.e.welcome?.text ?? ""; Layout.fillWidth: true }
            Body { visible: !!ex.e.welcome?.open; text: ex.e.welcome && ex.e.welcome.open ? ex.e.welcome.open : ""; color: Theme.warn; Layout.fillWidth: true }
            SoftButton { text: "Quick re-check"; onClicked: Store.act("quick_recheck") }
        }
    }
}
