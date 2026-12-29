// SPDX-License-Identifier: GPL-3.0-or-later
// The top bar: the app's name, OBS and the game, then search, help and
// settings. (How and where you stream are in Settings › General.)
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Item {
    id: bar
    property real side: 32
    implicitHeight: 64
    readonly property var sh: Store.shell
    signal openSearch()
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.border }
    RowLayout {
        anchors.fill: parent
        // In line with the page under it.
        anchors.leftMargin: bar.side
        anchors.rightMargin: bar.side - 8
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
            text: bar.sh.obs?.text ?? ""
            sub: bar.sh.obs?.sub ?? ""
            dot: bar.sh.obs && bar.sh.obs.connected ? Theme.success : Theme.warn
            warn: !(bar.sh.obs && bar.sh.obs.connected)
            QQC2.ToolTip.visible: hovered
            QQC2.ToolTip.text: bar.sh.obs && bar.sh.obs.connected ? "Connection and two-PC settings" : "Turn on OBS's WebSocket server and connect"
            onClicked: bar.sh.obs && bar.sh.obs.connected ? Store.act("settings_tab", 4) : Store.act("connect_obs")
        }
        Chip {
            id: gameChip
            text: bar.sh.game?.name ?? ""
            dot: bar.sh.game && bar.sh.game.running ? Theme.success : null
            // The game menu: switch game, and how you stream for this game
            // (the default for every game is in Settings › General).
            menu: !!bar.sh.game && (bar.sh.game.choices.length > 0 || !!bar.sh.game.style)
            onClicked: if (menu) gameMenu.popup(gameChip, 0, gameChip.height + 4)
            QQC2.Menu {
                id: gameMenu
                Repeater {
                    model: bar.sh.game?.choices ?? []
                    delegate: QQC2.MenuItem {
                        required property string modelData
                        text: modelData
                        onTriggered: Store.act("game", modelData)
                    }
                }
                QQC2.MenuSeparator { visible: (bar.sh.game?.choices.length ?? 0) > 0 && !!bar.sh.game?.style }
                Repeater {
                    model: bar.sh.game?.style ? [["Competitive", "highest frame rate first"], ["Balanced", "smooth game and a clean stream"], ["Cinematic", "best-looking game"]] : []
                    delegate: QQC2.MenuItem {
                        required property var modelData
                        text: "For this game: " + modelData[0] + " · " + modelData[1]
                        checkable: true
                        checked: bar.sh.game?.style === modelData[0]
                        onTriggered: Store.act("style", modelData[0])
                    }
                }
            }
        }
        Item { Layout.fillWidth: true }
        Rectangle {
            visible: !!bar.sh.update
            implicitHeight: 28
            implicitWidth: upd.implicitWidth + 24
            radius: 14
            color: Theme.accentBg
            border.color: Theme.accent
            QQC2.Label { id: upd; anchors.centerIn: parent; text: bar.sh.update?.done ? "Restart to update" : "Update available"; color: Theme.accent; font.pixelSize: Theme.px(12) }
            QQC2.ToolTip.visible: updMouse.containsMouse && !updMenu.visible
            QQC2.ToolTip.text: bar.sh.update ? "Version " + bar.sh.update.version + (bar.sh.update.done ? " is installed." : " is out.") : ""
            MouseArea { id: updMouse; anchors.fill: parent; hoverEnabled: true; onClicked: updMenu.popup(parent, 0, parent.height + 4) }
            Accessible.role: Accessible.Button
            Accessible.name: upd.text
            QQC2.Menu {
                id: updMenu
                QQC2.MenuItem {
                    text: bar.sh.update?.done ? "Restart Preflight" : "Install version " + (bar.sh.update?.version ?? "")
                    onTriggered: Store.act(bar.sh.update?.done ? "update_restart" : "update_install")
                }
                QQC2.MenuItem { text: "Settings › About"; onTriggered: Store.act("settings_tab", 2) }
                QQC2.MenuItem { text: "Skip this version"; enabled: !bar.sh.update?.done; onTriggered: Store.act("update_skip") }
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
