// SPDX-License-Identifier: GPL-3.0-or-later
// Get started: connect OBS, or choose how you stream.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: gp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.s.screen === "get_started" ? (Store.s.page || ({})) : ({})
    readonly property bool connect: p.page === "connect"

    LinkButton { text: "‹ Back"; onClicked: Store.act("get_started_back") }

    // ---------------------------------------------------------- Connect OBS
    HeroCard {
        visible: gp.connect
        Caps { text: "Get started · Connect OBS"; tint: Theme.accent }
        Body { text: "Let Preflight read OBS"; titleFont: true; size: 26; color: Theme.text }
        Body { text: "Preflight only reads. It never changes OBS settings, and never starts or stops your stream."; Layout.fillWidth: true }
        Body { text: "OBS 28 or newer has this built in."; size: 13; color: Theme.muted }
        GridLayout {
            Layout.fillWidth: true
            columns: gp.width >= 760 ? 3 : 1
            columnSpacing: 12
            rowSpacing: 12
            Repeater {
                model: [
                    ["Open the WebSocket settings", "In OBS: Tools › WebSocket Server Settings", "OBS › Tools",
                        [["Auto-Configuration Wizard", "", false, false], ["Output Timer", "", false, false], ["Scripts", "", false, false], ["WebSocket Server Settings", "", true, false]]],
                    ["Turn the server on", "Tick Enable WebSocket server, then click Apply.", "WebSocket Server Settings",
                        [["Enable WebSocket server", "", true, true], ["Server Port", "4455", false, false], ["Apply", "", true, false]]],
                    ["Copy the password", "Click Show Connect Info, then Copy next to the password.", "WebSocket Connect Info",
                        [["Server Port", "4455", false, false], ["Server Password", "••••••••  Copy", true, false]]]
                ]
                delegate: Rectangle {
                    required property var modelData
                    required property int index
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Layout.fillHeight: true
                    radius: 10
                    color: Theme.alpha(Theme.text, 0.02)
                    border.color: Theme.border
                    implicitHeight: stc.implicitHeight + 24
                    ColumnLayout {
                        id: stc
                        anchors.fill: parent
                        anchors.margins: 12
                        spacing: 6
                        RowLayout {
                            spacing: 8
                            Rectangle {
                                width: 22; height: 22; radius: 11; color: Theme.fill
                                Body { anchors.centerIn: parent; text: index + 1; size: 12; strong: true; color: Theme.fillText }
                            }
                            Body { text: modelData[0]; strong: true; size: 15; color: Theme.text; Layout.fillWidth: true }
                        }
                        Body { text: modelData[1]; size: 13; Layout.fillWidth: true }
                        Item { Layout.fillHeight: true }
                        SketchCard { title: modelData[2]; rows: modelData[3] }
                    }
                }
            }
        }
        Caps { text: "4 · Paste it here"; tint: Theme.accent; Layout.topMargin: 4 }
        RowLayout {
            Layout.topMargin: 6
            Layout.fillWidth: true
            spacing: 10
            QQC2.TextField {
                id: pw
                Layout.fillWidth: true
                echoMode: TextInput.Password
                placeholderText: "Paste the password here"
                Accessible.name: "OBS WebSocket password"
                onAccepted: Store.act("password", text)
                onTextChanged: if (text.length >= 6) Store.act("password", text)
            }
            GlowButton { visible: !(p.conn && p.conn.tone === "good"); text: "Connect"; onClicked: { Store.act("password", pw.text); Store.act("connect_now") } }
        }
        QQC2.CheckBox {
            text: "Remember the password on this PC (stored encrypted)"
            checked: !!p.remember
            onToggled: Store.act("set", "obs_remember_password=" + checked)
        }
        Banner {
            visible: !!p.conn
            tone: p.conn ? p.conn.tone : "info"
            title: p.conn ? p.conn.head : ""
            text: p.conn ? p.conn.line : ""
        }
        Fold {
            title: "OBS on another PC?"
            strong: false
            GridLayout {
                columns: 2
                Body { text: "Address" }
                QQC2.TextField { text: p.host || ""; Accessible.name: "OBS address"; Layout.preferredWidth: 220; onEditingFinished: Store.act("host", text) }
                Body { text: "Port" }
                QQC2.TextField { text: String(p.port || 4455); Accessible.name: "OBS port"; Layout.preferredWidth: 100; onEditingFinished: Store.act("port", text) }
            }
        }
        GlowButton {
            visible: !!(p.conn && p.conn.tone === "good")
            text: "Done"
            onClicked: Store.act("get_started_done")
        }
    }

    // ------------------------------------------------------ How you stream
    HeroCard {
        visible: !gp.connect
        Caps { text: "Get started · How you stream"; tint: Theme.accent }
        Body { text: "What matters most to you?"; titleFont: true; size: 26; color: Theme.text }
        Body { text: "Preflight leans its advice this way. You can change it any time from the top bar."; Layout.fillWidth: true }
        Repeater {
            model: p.style_lines || []
            delegate: ModeTile {
                required property var modelData
                Layout.fillWidth: true
                checked: p.style === modelData.id
                text: modelData.name
                desc: modelData.line
                onClicked: Store.act("style", modelData.id)
            }
        }
        Body { text: "Where do you stream?"; strong: true; size: 15; color: Theme.text; Layout.topMargin: 6 }
        Flow {
            Layout.fillWidth: true
            spacing: 12
            Repeater {
                model: p.platforms || []
                delegate: QQC2.CheckBox {
                    required property var modelData
                    text: modelData.name
                    checked: modelData.on
                    onToggled: Store.act("platform", modelData.name + ":" + (checked ? "on" : "off"))
                }
            }
        }
        GlowButton { text: "Done"; onClicked: Store.act("get_started_done") }
    }
}
