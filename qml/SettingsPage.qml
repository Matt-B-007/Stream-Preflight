// SPDX-License-Identifier: GPL-3.0-or-later
// Settings, in five tabs.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

ColumnLayout {
    id: sp
    spacing: 12
    // Only this page's data: while the page changes, the old page sees an empty one.
    readonly property var p: Store.view.screen === "settings" ? (Store.view.page || ({})) : ({})
    readonly property var v: p.values || ({})
    // Old tab numbers (Advanced, About) land on the tab that has them now.
    readonly property int tab: ({ 6: 2, 7: 2 })[p.tab] ?? (p.tab || 0)

    function set(key, value) { Store.act("set", key + "=" + JSON.stringify(value)) }

    component SwitchRow: RowLayout {
        id: sr
        property string key: ""
        property string label: ""
        property string sub: ""
        property bool on: false
        Layout.fillWidth: true
        spacing: 12
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 1
            Body { text: sr.label; color: Theme.text; Layout.fillWidth: true }
            Body { visible: sr.sub.length > 0; text: sr.sub; size: 12; color: Theme.muted; Layout.fillWidth: true }
        }
        QQC2.Switch {
            checked: sr.on
            Accessible.name: sr.label
            onToggled: sp.set(sr.key, checked)
        }
    }
    component Heading: Body { strong: true; size: 16; color: Theme.text; Layout.topMargin: 4 }

    Caps { text: "Settings"; tint: Theme.accent }
    QQC2.TabBar {
        id: bar
        Layout.fillWidth: true
        currentIndex: Math.max(0, (p.tabs || []).findIndex(function (t) { return t[1] === sp.tab }))
        Repeater {
            model: p.tabs || []
            delegate: QQC2.TabButton {
                required property var modelData
                text: modelData[0].replace("&", "&&")
                width: implicitWidth + 12
                onClicked: Store.act("settings_tab", modelData[1])
            }
        }
    }

    // ------------------------------------------------------------- General
    Card {
        visible: sp.tab === 0
        Heading { text: "How you stream" }
        Body { text: "Preflight's advice leans towards this. To change it for one game, click the game in the top bar."; size: 12; color: Theme.muted; Layout.fillWidth: true }
        Repeater {
            model: p.style_lines || []
            delegate: Choice {
                required property var modelData
                Layout.fillWidth: true
                text: modelData.name + " · " + modelData.line
                checked: sp.v.default_style === modelData.id
                onClicked: Store.act("default_style", modelData.id)
            }
        }
        Fold {
            title: "Fine-tune"
            strong: false
            Body { text: "When your game and your stream compete for power, which wins?"; strong: true; color: Theme.text; Layout.fillWidth: true }
            RowLayout {
                Layout.fillWidth: true
                spacing: 10
                Repeater {
                    model: [["My gameplay", "Keep the game smooth. The stream can be a little softer."], ["Keep both good", "Small trade-offs on each side."], ["My stream", "Sharpest picture for viewers, even if I lose some FPS."]]
                    delegate: ModeTile {
                        required property var modelData
                        required property int index
                        Layout.fillWidth: true
                        Layout.preferredWidth: 1
                        Layout.fillHeight: true
                        checked: p.q?.[0] === index
                        text: modelData[0]
                        desc: modelData[1]
                        onClicked: Store.act("q_game", index)
                    }
                }
            }
            Body { text: "Inside the game, what do you prefer?"; strong: true; color: Theme.text; Layout.fillWidth: true; Layout.topMargin: 6 }
            RowLayout {
                Layout.fillWidth: true
                spacing: 10
                Repeater {
                    model: [["More FPS", "Lower graphics are fine if it feels faster."], ["A mix", "Good-looking and smooth."], ["Better graphics", "Ray tracing and high settings, even at lower FPS."]]
                    delegate: ModeTile {
                        required property var modelData
                        required property int index
                        Layout.fillWidth: true
                        Layout.preferredWidth: 1
                        Layout.fillHeight: true
                        checked: p.q?.[1] === index
                        text: modelData[0]
                        desc: modelData[1]
                        onClicked: Store.act("q_fps", index)
                    }
                }
            }
            Body { text: "Answering these sets your style to Custom."; size: 12; color: Theme.muted }
        }
        Heading { text: "Monitor you play on" }
        Body {
            visible: (p.monitors || []).length === 0
            text: p.monitors_looking ? "Looking for your monitors…" : "No monitors were detected automatically. Set your refresh rate below."
            size: 12; color: Theme.muted; Layout.fillWidth: true
        }
        Repeater {
            model: p.monitors || []
            delegate: ModeTile {
                required property var modelData
                Layout.fillWidth: true
                checked: modelData.on
                text: modelData.title
                desc: modelData.desc + (modelData.slow ? "\n" + modelData.slow : "")
                onClicked: Store.act("monitor", modelData.name)
            }
        }
        RowLayout {
            Body { text: "Refresh rate used for suggestions"; color: Theme.muted; Layout.fillWidth: true }
            QQC2.ComboBox {
                readonly property var rates: [60, 75, 100, 120, 144, 165, 180, 200, 240, 280, 360, 480, 500]
                model: rates.map(function (r) { return r + " Hz" })
                currentIndex: rates.indexOf(p.monitor_hz || 60)
                displayText: (p.monitor_hz || 60) + " Hz"
                Accessible.name: "Refresh rate used for suggestions"
                onActivated: (i) => Store.act("monitor_hz", rates[i])
            }
        }
        Heading { text: "Where you stream" }
        Flow {
            Layout.fillWidth: true
            spacing: 12
            Repeater {
                model: p.platforms || []
                delegate: TickBox {
                    required property var modelData
                    text: modelData.name
                    checked: modelData.on
                    onToggled: Store.act("platform", modelData.name + ":" + (checked ? "on" : "off"))
                }
            }
        }
        Body { text: p.limits_note || ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
        ColumnLayout {
            visible: !!p.several
            Layout.fillWidth: true
            Body { text: "How do you send to several platforms?"; color: Theme.text }
            Choice { text: "An OBS plugin (a separate output for each platform)"; checked: sp.v.multistream_how === "plugin"; onClicked: sp.set("multistream_how", "plugin") }
            Choice { text: "A restream service (Restream or similar: one upload)"; checked: sp.v.multistream_how === "service"; onClicked: sp.set("multistream_how", "service") }
        }
    }

    // ---------------------------------------------------------------- Look
    Card {
        visible: sp.tab === 1
        RowLayout {
            Body { text: "Theme"; color: Theme.text; Layout.fillWidth: true }
            Repeater {
                model: ["System", "Dark", "Light"]
                delegate: Choice { required property string modelData; text: modelData; checked: sp.v.theme === modelData; onClicked: sp.set("theme", modelData) }
            }
        }
        RowLayout {
            Body { text: "Text size"; color: Theme.text; Layout.fillWidth: true }
            QQC2.Slider {
                id: ts
                from: 0.8; to: 1.6; stepSize: 0.1
                value: sp.v.text_scale || 1.0
                Accessible.name: "Text size"
                onMoved: sp.set("text_scale", Math.round(value * 10) / 10)
            }
            Body { text: Math.round(ts.value * 100) + "%"; monoFont: true; Layout.preferredWidth: 48 }
        }
        SwitchRow { key: "backdrop_grid"; label: "Grid in the background"; on: !!sp.v.backdrop_grid }
        SwitchRow { key: "reduce_motion"; label: "Reduce motion (no animations, plain background)"; on: !!sp.v.reduce_motion }
        SwitchRow { key: "advanced_view"; label: "Advanced view: show the technical reasons by default"; on: !!sp.v.advanced_view }
    }

    // ---------------------------------------------------------- OBS & PCs
    Card {
        visible: sp.tab === 4
        Heading { text: "OBS connection" }
        Body { text: p.conn || "Not connected"; color: p.conn ? Theme.success : Theme.muted }
        Banner {
            visible: !!p.conn_state && !p.conn
            tone: p.conn_state?.tone ?? "info"
            title: p.conn_state?.head ?? ""
            text: p.conn_state?.line ?? ""
        }
        GridLayout {
            columns: 2
            columnSpacing: 12
            Body { text: "Address" }
            QQC2.TextField { text: sp.v.obs_host || ""; Accessible.name: "OBS address"; Layout.preferredWidth: 220; onEditingFinished: sp.set("obs_host", text) }
            Body { text: "Port" }
            QQC2.TextField { text: String(sp.v.obs_port || 4455); Accessible.name: "OBS port"; inputMethodHints: Qt.ImhDigitsOnly; Layout.preferredWidth: 100; onEditingFinished: sp.set("obs_port", parseInt(text) || 4455) }
            Body { text: "Password" }
            RowLayout {
                QQC2.TextField {
                    id: pw
                    echoMode: TextInput.Password
                    placeholderText: p.password_set ? "Saved" : "From OBS › Tools › WebSocket Server Settings"
                    Accessible.name: "OBS WebSocket password"
                    Layout.preferredWidth: 300
                    onAccepted: { Store.act("password", text); text = "" }
                }
                SoftButton { text: "Connect"; onClicked: { if (pw.text.length > 0) Store.act("password", pw.text); pw.text = ""; Store.act("connect_now") } }
                SoftButton { visible: !!p.password_set; text: "Forget OBS password"; onClicked: Store.act("forget_password") }
            }
        }
        SwitchRow { key: "obs_remember_password"; label: "Remember the password on this PC"; on: !!sp.v.obs_remember_password }
        Heading { text: "Recordings" }
        SwitchRow { key: "measure_recordings"; label: "Measure every recording by itself"; sub: "Press record in OBS and Preflight measures it, with no test to start. Also from the tray, once the window has been opened. While this is on, your recordings are never offered for deletion."; on: !!sp.v.measure_recordings }
        Heading { text: "Two PCs" }
        Body { text: "Stream from one PC while you play on another? Preflight can measure both."; size: 12; color: Theme.muted; Layout.fillWidth: true }
        RowLayout {
            Repeater {
                model: [["One PC", "one", "One"], ["This is my gaming PC", "gaming", "Gaming"], ["This is my streaming PC", "streaming", "Streaming"]]
                delegate: Choice {
                    required property var modelData
                    text: modelData[0]
                    checked: p.pcs?.role === modelData[2]
                    onClicked: Store.act("pc_role", modelData[1])
                }
            }
        }
        ColumnLayout {
            visible: !!(p.pcs && p.pcs.role !== "One")
            Layout.fillWidth: true
            Body { text: p.pcs ? (p.pcs.paired ? (p.pcs.peer || "Paired") : "Not paired yet") : ""; color: Theme.text; Layout.fillWidth: true }
            Body { visible: !!p.pcs?.status; text: p.pcs && p.pcs.status ? p.pcs.status : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
            RowLayout {
                visible: !!(p.pcs && !p.pcs.paired)
                Body { visible: !!p.pcs?.code; text: p.pcs && p.pcs.code ? "Code for the other PC: " + p.pcs.code : ""; monoFont: true; color: Theme.accent }
                QQC2.TextField { id: pcode; placeholderText: "Code from the other PC"; Accessible.name: "Pairing code" }
                SoftButton { text: "Pair"; onClicked: Store.act("pair_code", pcode.text) }
            }
            SoftButton { visible: !!p.pcs?.paired; text: "Unpair"; onClicked: Store.act("unpair") }
        }
    }

    // ------------------------------------------------- Notifications & tray
    Card {
        visible: sp.tab === 5
        Heading { text: "Notifications" }
        SwitchRow { key: "tray_notifications"; label: "Notifications when a test finishes, a stream ends, or the test flag may still be on"; on: !!sp.v.tray_notifications }
        SwitchRow { key: "notify_test_done"; label: "Tell me when a test finishes"; on: !!sp.v.notify_test_done }
        SwitchRow { key: "live_alerts"; label: "While live, tell me when frames start dropping"; on: !!sp.v.live_alerts }
        SwitchRow { key: "notify_sound"; label: "Play a sound with these"; on: !!sp.v.notify_sound }
        SwitchRow { key: "remind_delete_recording"; label: "Remind me I can delete test recordings"; on: !!sp.v.remind_delete_recording }
        Heading { text: "Tray" }
        Body { visible: !p.has_tray; text: "Your desktop doesn't show tray icons, so Preflight stays in a normal window."; size: 12; color: Theme.warn; Layout.fillWidth: true }
        SwitchRow { visible: !!p.has_tray; key: "minimize_to_tray"; label: "Minimising hides Preflight to the tray"; on: !!sp.v.minimize_to_tray }
        SwitchRow { visible: !!p.has_tray; key: "close_to_tray"; label: "Closing the window keeps Preflight in the tray"; on: !!sp.v.close_to_tray }
        SwitchRow { visible: !!p.has_tray; key: "live_opens_window"; label: "Open the window when you go live"; on: !!sp.v.live_opens_window }
        SwitchRow { key: "inflight_auto"; label: "Open the Live page by itself when you go live"; on: !!sp.v.inflight_auto }
        Heading { text: "Starting" }
        SwitchRow { key: "start_at_login"; label: "Start Preflight when you log in"; on: !!sp.v.start_at_login }
        SwitchRow { key: "start_in_tray"; label: "Start hidden in the tray"; on: !!sp.v.start_in_tray }
    }

    // ---------------------------------------------------- Privacy & data
    Card {
        visible: sp.tab === 3
        Heading { text: "What Preflight keeps" }
        Body { text: "Everything stays on this PC. Nothing is sent unless you choose Report a problem, and you see the report first. Reports delete themselves after 14 days."; Layout.fillWidth: true }
        Body { text: "Preflight never reads stream keys, passwords, chat, audio or video, and never reads window titles."; size: 12; color: Theme.muted; Layout.fillWidth: true }
        RowLayout {
            Body { text: p.recordings || ""; Layout.fillWidth: true }
            SoftButton { visible: !!p.has_recordings; text: "Delete all test recordings"; danger: true; onClicked: Store.act("delete_recordings") }
        }
        SwitchRow { key: "auto_delete_recordings"; label: "Delete test recordings automatically when Preflight is done with them"; sub: "Only the recordings Preflight's tests made. Your other recordings are never touched."; on: !!sp.v.auto_delete_recordings }
        Body { text: "Storage used by Preflight"; strong: true; color: Theme.text; Layout.topMargin: 4 }
        Repeater {
            model: p.storage || []
            delegate: RowLayout {
                required property var modelData
                Layout.fillWidth: true
                Body { text: modelData.name; color: Theme.text; Layout.preferredWidth: 200 }
                Body { text: modelData.size; monoFont: true; size: 13; Layout.preferredWidth: 150 }
                Body { text: modelData.note; size: 12; color: Theme.muted; Layout.fillWidth: true }
            }
        }
        SwitchRow { key: "network_test_on_scan"; label: p.net_test_label || ""; on: !!sp.v.network_test_on_scan }
        SwitchRow { key: "dns_fallback"; label: "If this PC can't find GitHub, ask a public DNS service"; on: !!sp.v.dns_fallback }

        Body { text: "Preflight's folders"; strong: true; color: Theme.text }
        Repeater {
            model: p.folders || []
            delegate: Body { required property string modelData; text: modelData; monoFont: true; size: 12; color: Theme.muted; Layout.fillWidth: true }
        }
        RowLayout {
            SoftButton { text: "Open data folder"; onClicked: Store.act("open_data") }
            SoftButton { visible: !p.confirm_clear; text: "Clear history"; danger: true; onClicked: Store.act("clear_history") }
            Body { visible: !!p.confirm_clear; text: "Clear all history, past streams and preview frames?"; color: Theme.warn }
            SoftButton { visible: !!p.confirm_clear; text: "Yes, clear it"; danger: true; onClicked: Store.act("clear_yes") }
            SoftButton { visible: !!p.confirm_clear; text: "Cancel"; onClicked: Store.act("clear_no") }
        }
    }

    // --------------------------------------------------------------- About
    Card {
        visible: sp.tab === 2
        Heading { text: "Stream Preflight " + (p.version || "") }
        RowLayout {
            visible: !!p.update?.text
            Layout.fillWidth: true
            spacing: 12
            QQC2.BusyIndicator { visible: !!p.update?.busy; running: visible; implicitWidth: 24; implicitHeight: 24 }
            Body { text: p.update?.text ?? ""; color: p.update?.bad ? Theme.warn : Theme.text; Layout.fillWidth: true }
        }
        Flow {
            Layout.fillWidth: true
            spacing: 12
            GlowButton { visible: !!p.update?.button; text: p.update?.button?.[0] ?? ""; onClicked: Store.act(p.update.button[1]) }
            SoftButton { visible: !p.update?.busy && !p.update?.done; text: "Check for a new version"; onClicked: Store.act("check_updates") }
            LinkButton { visible: !!p.update?.page; text: p.update?.page?.[0] ?? ""; onClicked: Store.act("open_url", p.update.page[1]) }
        }
        Body { text: p.last_checked || ""; size: 12; color: Theme.muted }
        SwitchRow { key: "updates_auto"; label: "Check for updates once a day"; on: !!sp.v.updates_auto }
        SwitchRow { key: "updates_beta"; label: "Include betas"; on: !!sp.v.updates_beta }
        Heading { text: "About" }
        Body { text: "Free software under the GPL-3.0-or-later. Source and issues: github.com/Matt-B-007/Stream-Preflight"; Layout.fillWidth: true }
        RowLayout {
            SoftButton { text: "What's new"; onClicked: Store.act("whats_new", true) }
            SoftButton { text: "Keyboard shortcuts"; onClicked: Store.act("shortcuts", true) }
            SoftButton { text: "Take the tour again"; onClicked: Store.act("tour", "start") }
        }
    }

    Card {
        visible: sp.tab === 2
        Heading { text: "Troubleshooting" }
        RowLayout {
            Body { text: "Self-test"; strong: true; color: Theme.text; Layout.fillWidth: true }
            SoftButton { text: "Run self-test"; onClicked: Store.act("self_test") }
        }
        Repeater {
            model: p.selftests || []
            delegate: ColumnLayout {
                required property var modelData
                Layout.fillWidth: true
                spacing: 1
                RowLayout {
                    Pill { text: modelData.label; tone: modelData.tone }
                    Body { text: modelData.name; strong: true; color: Theme.text; Layout.fillWidth: true }
                }
                Body { text: modelData.detail; size: 12; color: Theme.muted; Layout.fillWidth: true }
            }
        }
        Divider {}
        SwitchRow { key: "detailed_log"; label: "Record more detail (for problems that only happen sometimes)"; sub: "Turn this on, make the problem happen, then report it. It turns off when you close Preflight."; on: !!sp.v.detailed_log }
        SoftButton { text: "Open reports folder"; onClicked: Store.act("open_reports") }
    }
}
