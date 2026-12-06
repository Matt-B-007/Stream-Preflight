// SPDX-License-Identifier: GPL-3.0-or-later
// A short message in the corner, with Undo when something can be brought back.
import QtQuick
import QtQuick.Layouts

Rectangle {
    readonly property var t: Store.shell.toast
    visible: !!t
    color: Theme.control
    radius: 10
    border.color: Theme.borderStrong
    implicitWidth: row.implicitWidth + 32
    implicitHeight: row.implicitHeight + 20
    Accessible.role: Accessible.AlertMessage
    Accessible.name: t ? t.msg : ""
    RowLayout {
        id: row
        anchors.centerIn: parent
        spacing: 10
        Body { text: t ? t.msg : ""; strong: true; color: Theme.text; wrapMode: Text.NoWrap }
        SoftButton { visible: !!(t && t.undo); text: "Undo"; onClicked: Store.act("toast_undo") }
        SoftButton { visible: !!(t && t.undo); text: "Close"; onClicked: Store.act("toast_close") }
    }
}
