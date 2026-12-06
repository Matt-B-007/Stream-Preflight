// SPDX-License-Identifier: GPL-3.0-or-later
// The app's state, as Rust last described it, and the way back to Rust.
pragma Singleton
import QtQuick

QtObject {
    id: store
    property var be: null
    property var s: ({})
    readonly property var shell: s.shell || ({})
    readonly property var page: s.page || ({})
    readonly property var dialogs: s.dialogs || ({})
    readonly property string screen: s.screen || "deck"

    // The window runs the logic straight after an action, so it shows at once.
    signal pump()

    function act(name, arg) {
        if (!be)
            return
        be.act(name, arg === undefined ? "" : String(arg))
        pump()
    }
}
