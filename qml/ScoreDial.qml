// SPDX-License-Identifier: GPL-3.0-or-later
// A small score with its word and what it measures (page headers).
import QtQuick
import QtQuick.Layouts

ColumnLayout {
    property var value: null
    property string label: ""
    // Something important is left to fix: never "Good".
    property bool open: false
    readonly property bool almost: open && value >= 75
    spacing: 0
    visible: !!(value !== null && value !== undefined)
    Accessible.role: Accessible.StaticText
    Accessible.name: label + ": " + value
    Body { text: value === null || value === undefined ? "" : value; monoFont: true; size: 22; color: Theme.text; Layout.alignment: Qt.AlignHCenter }
    Body { text: value === null || value === undefined ? "" : (almost ? "Almost" : value >= 90 ? "Great" : value >= 75 ? "Good" : value >= 50 ? "Needs work" : "Rough"); size: 13; color: value === null || value === undefined ? Theme.muted : almost ? Theme.warn : Theme.scoreColor(value); Layout.alignment: Qt.AlignHCenter }
    Body { text: label; size: 12; Layout.alignment: Qt.AlignHCenter }
}
