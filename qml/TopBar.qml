// SPDX-License-Identifier: GPL-3.0-or-later
// The top bar: the app's name, OBS, game, style and platforms, then search,
// help and settings.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Item {
    id: bar
    implicitHeight: 64
    readonly property var sh: Store.shell
    signal openSearch()
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.border }
    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 32
        anchors.rightMargin: 24
        spacing: 8
        QQC2.Label {
            visible: bar.width > 900
            text: "Stream Preflight"
            color: Theme.text
            font.family: Theme.title
            font.pixelSize: Theme.px(16)
            font.weight: Font.DemiBold
            Layout.rightMargin: 10
        }
        Chip {
            text: bar.sh.obs ? bar.sh.obs.text : ""
            sub: bar.sh.obs ? bar.sh.obs.sub : ""
            dot: bar.sh.obs && bar.sh.obs.connected ? Theme.success : Theme.warn
            warn: !(bar.sh.obs && bar.sh.obs.connected)
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.text: bar.sh.obs && bar.sh.obs.connected ? "Connection and two-PC settings" : "Turn on OBS's WebSocket server and connect"
            onClicked: bar.sh.obs && bar.sh.obs.connected ? Store.act("settings_tab", 4) : Store.act("connect_obs")
        }
        Chip {
            id: gameChip
            text: bar.sh.game ? bar.sh.game.name : ""
            dot: bar.sh.game && bar.sh.game.running ? Theme.success : null
            menu: bar.sh.game && bar.sh.game.choices.length > 0
            onClicked: if (menu) gameMenu.popup(gameChip, 0, gameChip.height + 4)
            QQC2.Menu {
                id: gameMenu
                Repeater {
                    model: bar.sh.game ? bar.sh.game.choices : []
                    delegate: QQC2.MenuItem {
                        required property string modelData
                        text: modelData
                        onTriggered: Store.act("game", modelData)
                    }
                }
            }
        }
        Chip {
            id: styleChip
            text: bar.sh.style || ""
            menu: true
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.text: "How Preflight orders your fixes"
            onClicked: styleMenu.popup(styleChip, 0, styleChip.height + 4)
            QQC2.Menu {
                id: styleMenu
                QQC2.MenuItem { text: "Competitive · highest frame rate first"; onTriggered: Store.act("style", "Competitive") }
                QQC2.MenuItem { text: "Balanced · smooth game and a clean stream"; onTriggered: Store.act("style", "Balanced") }
                QQC2.MenuItem { text: "Cinematic · best-looking game"; onTriggered: Store.act("style", "Cinematic") }
            }
        }
        Chip {
            text: bar.sh.platforms || ""
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.text: "Where you stream"
            onClicked: Store.act("settings_tab", 0)
        }
        Item { Layout.fillWidth: true }
        Rectangle {
            visible: !!bar.sh.update
            implicitHeight: 28
            implicitWidth: upd.implicitWidth + 24
            radius: 14
            color: Theme.accentBg
            border.color: Theme.accent
            QQC2.Label { id: upd; anchors.centerIn: parent; text: "Update available"; color: Theme.accent; font.pixelSize: Theme.px(12) }
            QQC2.ToolTip.visible: updMouse.containsMouse
            QQC2.ToolTip.text: bar.sh.update ? "Version " + bar.sh.update.version + " is out. Update with your AUR helper (for example: paru -Syu)." : ""
            MouseArea { id: updMouse; anchors.fill: parent; hoverEnabled: true; onClicked: updMenu.popup(parent, 0, parent.height + 4) }
            Accessible.role: Accessible.Button
            Accessible.name: "Update available"
            QQC2.Menu {
                id: updMenu
                QQC2.MenuItem { text: "Version " + (bar.sh.update ? bar.sh.update.version : "") + " is out: update with your AUR helper"; enabled: false }
                QQC2.MenuItem { text: "Updates & about"; onTriggered: Store.act("settings_tab", 2) }
                QQC2.MenuItem { text: "Skip this version"; onTriggered: Store.act("update_skip") }
            }
        }
        RowLayout {
            spacing: 6
            Rectangle { width: 8; height: 8; radius: 4; color: bar.sh.live ? Theme.bad : Theme.placeholder }
            QQC2.Label {
                visible: bar.width > 1000
                text: bar.sh.live ? "Live · " + bar.sh.live : "Not live"
                color: bar.sh.live ? Theme.bad : Theme.muted
                font.pixelSize: Theme.px(12)
            }
        }
        IconButton { glyph: "search"; label: "Find a page or command (Ctrl+K)"; onClicked: bar.openSearch() }
        IconButton {
            id: helpBtn
            glyph: "help"; label: "Help (?)"
            onClicked: helpMenu.popup(helpBtn, 0, helpBtn.height + 4)
            QQC2.Menu {
                id: helpMenu
                QQC2.MenuItem { text: "Help"; onTriggered: Store.act("nav", "help") }
                QQC2.MenuItem { text: "Report a problem"; onTriggered: Store.act("open_report", "") }
                QQC2.MenuItem { text: "What's new"; onTriggered: Store.act("whats_new", "on") }
                QQC2.MenuItem { text: "Keyboard shortcuts"; onTriggered: Store.act("shortcuts", "on") }
                QQC2.MenuItem { text: "Show the tour"; onTriggered: Store.act("tour", "start") }
                QQC2.MenuItem { text: "About"; onTriggered: Store.act("settings_tab", 2) }
            }
        }
        IconButton { glyph: "settings"; label: "Settings (Ctrl+,)"; onClicked: Store.act("nav", "settings") }
    }
}
