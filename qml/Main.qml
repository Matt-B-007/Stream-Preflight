// SPDX-License-Identifier: GPL-3.0-or-later
// The window: the rail, the top bar, banners, the page, toasts
// and dialogs. Rust (Backend) does the work; this file lays it out.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import QtQuick.Window
import org.kde.kirigami as Kirigami
import org.streampreflight.app

Kirigami.ApplicationWindow {
    id: win
    title: "Stream Preflight"
    width: 1280
    height: 820
    minimumWidth: stripOn ? 640 : 900
    minimumHeight: stripOn ? 180 : 600
    visible: true
    color: Theme.bg

    // Set by the checks (scripts/check.sh): open every page, settings tab and
    // pop-up once, then quit, so a QML mistake anywhere shows up as an error.
    property bool checkMode: false
    readonly property var checkSteps: [
        ["nav", "deck"], ["nav", "test"], ["nav", "fixes"], ["ready", ""], ["nav", "live"], ["strip", "true"], ["strip", "false"], ["nav", "history"],
        ["nav", "details"], ["nav", "help"], ["settings_tab", "0"], ["settings_tab", "1"], ["settings_tab", "2"],
        ["settings_tab", "3"], ["settings_tab", "4"], ["settings_tab", "5"], ["connect_obs", ""], ["shortcuts", "true"],
        ["shortcuts", "false"], ["whats_new", "true"], ["whats_new", "false"], ["open_report", "Check"], ["report_close", ""],
        ["tour", "start"], ["tour", "close"], ["search", ""], ["nav", "deck"]
    ]
    property int checkIndex: 0
    Timer {
        running: win.checkMode
        interval: 300
        repeat: true
        onTriggered: {
            if (win.checkIndex >= win.checkSteps.length) {
                Qt.exit(0)
                return
            }
            var st = win.checkSteps[win.checkIndex++]
            if (st[0] === "search") dialogs.openSearch()
            else if (st[0] === "strip") win.setStrip(st[1] === "true")
            else Store.act(st[0], st[1])
        }
    }
    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None
    pageStack.columnView.columnResizeMode: Kirigami.ColumnView.SingleColumn

    // The desktop's own controls (Breeze on KDE) take the flight-deck colours.
    Kirigami.Theme.inherit: false
    Kirigami.Theme.colorSet: Kirigami.Theme.Window
    Kirigami.Theme.backgroundColor: Theme.bg
    Kirigami.Theme.alternateBackgroundColor: Theme.card
    Kirigami.Theme.textColor: Theme.text
    Kirigami.Theme.disabledTextColor: Theme.muted
    Kirigami.Theme.highlightColor: Theme.accent
    Kirigami.Theme.highlightedTextColor: Theme.fillText
    Kirigami.Theme.linkColor: Theme.accent
    Kirigami.Theme.hoverColor: Theme.accent
    Kirigami.Theme.focusColor: Theme.accent
    Kirigami.Theme.positiveTextColor: Theme.success
    Kirigami.Theme.neutralTextColor: Theme.warn
    Kirigami.Theme.negativeTextColor: Theme.bad
    palette.window: Theme.bg
    palette.windowText: Theme.text
    palette.base: Theme.inset
    palette.alternateBase: Theme.card
    palette.text: Theme.text
    palette.button: Theme.control
    palette.buttonText: Theme.text
    palette.highlight: Theme.accent
    palette.highlightedText: Theme.fillText
    palette.placeholderText: Theme.muted
    palette.toolTipBase: Theme.control
    palette.toolTipText: Theme.text
    palette.mid: Theme.border
    palette.dark: Theme.borderStrong
    palette.light: Theme.hover
    palette.midlight: Theme.control
    palette.shadow: "#000000"

    Backend { id: be }

    // The Live strip: the same window in another shape. The shape it had
    // comes back afterwards.
    property bool stripOn: false
    property var before: null
    function setStrip(on) {
        if (on === stripOn)
            return
        if (on) {
            before = { w: width, h: height, full: visibility === Window.Maximized || visibility === Window.FullScreen }
            stripOn = true
            // A wide, low screen is already the right shape: fill it.
            if (screen.width >= screen.height * 3) {
                showMaximized()
            } else {
                showNormal()
                resize.ask(Math.min(1280, screen.desktopAvailableWidth), 360)
            }
        } else {
            stripOn = false
            if (before.full) {
                showMaximized()
            } else {
                showNormal()
                resize.ask(before.w, before.h)
            }
        }
        Store.act("strip", on)
    }
    // Set again a moment later: a window leaving "maximized" gets its old size
    // back from the desktop first.
    Timer {
        id: resize
        property int w: 0
        property int h: 0
        interval: 150
        function ask(nw, nh) { w = nw; h = nh; win.width = nw; win.height = nh; restart() }
        onTriggered: { win.width = w; win.height = h }
    }
    Connections {
        target: Store
        function onStrip(on) { win.setStrip(on) }
        // Another page opened (from the tray, say): it needs the full window.
        function onScreenChanged() { if (Store.screen !== "live") win.setStrip(false) }
    }

    function pump() {
        handle(be.tick())
    }
    function handle(js) {
        var cmds = JSON.parse(js || "[]")
        for (var i = 0; i < cmds.length; i++) {
            switch (cmds[i]) {
            case "show": win.show(); win.raise(); win.requestActivate(); break
            case "hide": win.hide(); break
            case "minimize": win.showMinimized(); break
            case "raise": win.raise(); win.requestActivate(); break
            case "attention": win.alert(0); break
            case "quit": Qt.quit(); break
            }
        }
    }
    Connections {
        target: be
        function onShellChanged() {
            Store.shell = JSON.parse(be.shell)
            Theme.scale = Store.shell.text_scale || 1.0
            Theme.reduceMotion = !!Store.shell.reduce_motion
        }
        function onViewChanged() { Store.view = JSON.parse(be.view) }
        function onDialogsChanged() { Store.dialogs = JSON.parse(be.dialogs) }
        function onPaletteChanged() { Theme.p = JSON.parse(be.palette) }
    }
    Connections { target: Store; function onPump() { win.pump() } }
    Timer {
        interval: win.visible && win.visibility !== Window.Minimized ? 250 : 1000
        running: true
        repeat: true
        onTriggered: win.pump()
    }
    Component.onCompleted: {
        Store.be = be
        be.setSystemDark(Qt.styleHints.colorScheme !== Qt.ColorScheme.Light)
        pump()
    }
    Connections {
        target: Qt.styleHints
        function onColorSchemeChanged() { be.setSystemDark(Qt.styleHints.colorScheme !== Qt.ColorScheme.Light); win.pump() }
    }
    onClosing: (close) => {
        close.accepted = false
        Store.act("close_requested")
    }
    onActiveChanged: Store.act("focus", active)
    onVisibilityChanged: (v) => Store.act("minimized", v === Window.Minimized)

    // Keyboard: Alt+1…6, Ctrl+K, Ctrl+, , ?, Ctrl+Q, Ctrl+Enter, Escape.
    Shortcut { sequence: "Alt+1"; onActivated: Store.act("nav", "deck") }
    Shortcut { sequence: "Alt+2"; onActivated: Store.act("nav", "test") }
    Shortcut { sequence: "Alt+3"; onActivated: Store.act("nav", "fixes") }
    Shortcut { sequence: "Alt+4"; onActivated: Store.act("nav", "live") }
    Shortcut { sequence: "Alt+5"; onActivated: Store.act("nav", "history") }
    Shortcut { sequence: "Alt+6"; onActivated: Store.act("nav", "details") }
    Shortcut { sequence: "Escape"; enabled: win.stripOn; onActivated: win.setStrip(false) }
    Shortcut { sequence: "Ctrl+K"; onActivated: dialogs.openSearch() }
    Shortcut { sequence: "Ctrl+,"; onActivated: Store.act("nav", "settings") }
    Shortcut { sequence: "Ctrl+Q"; onActivated: Store.act("quit") }
    Shortcut { sequence: "Ctrl+Return"; onActivated: Store.act("next") }
    Shortcut { sequence: "?"; enabled: !!(!(win.activeFocusItem && win.activeFocusItem.hasOwnProperty("cursorPosition"))); onActivated: Store.act("shortcuts", "on") }

    pageStack.initialPage: Kirigami.Page {
        padding: 0
        globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None
        background: Rectangle { color: Theme.bg }

        Loader {
            anchors.fill: parent
            active: win.stripOn
            sourceComponent: LiveStrip { onLeave: win.setStrip(false) }
        }
        RowLayout {
            visible: !win.stripOn
            anchors.fill: parent
            spacing: 0
            Rail { Layout.fillHeight: true; Layout.preferredWidth: 84 }
            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true
                // The faint grid behind everything.
                Canvas {
                    anchors.fill: parent
                    visible: !!Store.shell.grid
                    property color c: Theme.alpha(Theme.text, Theme.dark ? 0.035 : 0.05)
                    onCChanged: requestPaint()
                    onWidthChanged: requestPaint()
                    onHeightChanged: requestPaint()
                    onPaint: {
                        var ctx = getContext("2d"); ctx.reset(); ctx.strokeStyle = c; ctx.lineWidth = 1
                        for (var x = 0.5; x < width; x += 32) { ctx.beginPath(); ctx.moveTo(x, 0); ctx.lineTo(x, height); ctx.stroke() }
                        for (var y = 0.5; y < height; y += 32) { ctx.beginPath(); ctx.moveTo(0, y); ctx.lineTo(width, y); ctx.stroke() }
                    }
                }
                ColumnLayout {
                    anchors.fill: parent
                    spacing: 0
                    TopBar { Layout.fillWidth: true; side: scroll.side; onOpenSearch: dialogs.openSearch() }
                    QQC2.ScrollView {
                        id: scroll
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        contentWidth: availableWidth
                        // Up to 1200 wide, and centred in a bigger window.
                        readonly property real side: Math.max(32, (availableWidth - 1200) / 2)
                        clip: true
                        ColumnLayout {
                            width: scroll.availableWidth - 2 * scroll.side
                            x: scroll.side
                            spacing: 12
                            Item { Layout.preferredHeight: 10 }
                            Shell { Layout.fillWidth: true }
                            ReadingsStrip { Layout.fillWidth: true }
                            Loader {
                                id: pageLoader
                                Layout.fillWidth: true
                                sourceComponent: pages[Store.screen] || deck
                                readonly property var pages: ({
                                    deck: deck, test: test, fixes: fixes, live: live,
                                    details: details, history: history, settings: settings, help: help,
                                    get_started: getStarted
                                })
                                onLoaded: scroll.QQC2.ScrollBar.vertical.position = 0
                            }
                            Item { Layout.preferredHeight: 24 }
                        }
                    }
                }
                Toast { anchors.right: parent.right; anchors.bottom: parent.bottom; anchors.margins: 24; anchors.bottomMargin: 110 }
            }
        }
        Component { id: deck; DeckPage {} }
        Component { id: test; TestPage {} }
        Component { id: fixes; FixesPage {} }
        Component { id: live; LivePage {} }
        Component { id: details; DetailsPage {} }
        Component { id: history; HistoryPage {} }
        Component { id: settings; SettingsPage {} }
        Component { id: help; HelpPage {} }
        Component { id: getStarted; GetStartedPage {} }
        Dialogs { id: dialogs; anchors.fill: parent }
    }
}
