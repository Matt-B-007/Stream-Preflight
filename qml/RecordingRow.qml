// SPDX-License-Identifier: GPL-3.0-or-later
// A saved test recording, with Delete and Keep it.
import QtQuick
import QtQuick.Layouts

Rectangle {
    id: rr
    property var rec: null
    property string label: ""
    visible: rec !== null
    Layout.fillWidth: true
    radius: 10
    color: Theme.inset
    implicitHeight: row.implicitHeight + 18
    RowLayout {
        id: row
        anchors.fill: parent
        anchors.margins: 9
        anchors.leftMargin: 14
        spacing: 10
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 1
            Body { text: rr.label; size: 12; color: Theme.muted }
            Body { text: rr.rec ? rr.rec.name + " · " + rr.rec.size : ""; color: Theme.text; elide: Text.ElideMiddle; wrapMode: Text.NoWrap; Layout.fillWidth: true }
        }
        SoftButton { text: "Delete"; danger: true; onClicked: Store.act("rec_delete", rr.rec.path) }
        SoftButton { text: "Keep it"; onClicked: Store.act("rec_keep", rr.rec.path) }
    }
}
