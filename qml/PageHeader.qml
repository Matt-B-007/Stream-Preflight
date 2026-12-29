// SPDX-License-Identifier: GPL-3.0-or-later
// A page title on the left, the two scores on the right.
import QtQuick
import QtQuick.Layouts

RowLayout {
    property string kick: ""
    property string title: ""
    property var scores: null
    Layout.fillWidth: true
    spacing: 16
    ColumnLayout {
        Layout.fillWidth: true
        spacing: 2
        Caps { text: kick; tint: Theme.accent }
        Body { text: title; titleFont: true; size: 22; color: Theme.text; Layout.fillWidth: true }
    }
    ScoreDial { value: scores?.smooth ?? null; label: "How smooth it ran"; open: !!scores?.open }
    ScoreDial { value: scores?.setup ?? null; label: "Your settings"; open: !!scores?.open }
}
