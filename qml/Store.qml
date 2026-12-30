// SPDX-License-Identifier: GPL-3.0-or-later
// The app's state, as Rust last described it, and the way back to Rust.
pragma Singleton
import QtQuick

QtObject {
    id: store
    property var be: null
    // Three parts, each replaced only when Rust says it changed.
    property var shell: ({})
    // The page with its screen name (and the readings strip), as one part.
    property var view: ({})
    property var dialogs: ({})
    readonly property var page: view.page || ({})
    readonly property string screen: view.screen || "deck"

    // The window runs the logic straight after an action, so it shows at once.
    signal pump()
    // The Live page asks for the strip; the window changes its shape.
    signal strip(bool on)

    function act(name, arg) {
        if (!be)
            return
        be.act(name, arg === undefined ? "" : String(arg))
        pump()
    }
}
