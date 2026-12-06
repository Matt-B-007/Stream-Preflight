// SPDX-License-Identifier: GPL-3.0-or-later
// The viewer preview: a frame from your recording next to what viewers got.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts

QQC2.Popup {
    id: ps
    property var d: null
    property int i: 0
    readonly property var pair: d && d.pairs && d.pairs.length > 0 ? d.pairs[Math.min(i, d.pairs.length - 1)] : null
    onOpened: i = d ? (d.worst || 0) : 0
    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(1100, parent.width - 48)
    modal: true
    padding: 22
    background: Rectangle { radius: 16; color: Theme.card; border.color: Theme.border }
    QQC2.Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.6) }
    contentItem: ColumnLayout {
        spacing: 10
        Body { text: "What viewers see"; titleFont: true; size: 20; color: Theme.text }
        Body { text: ps.d ? ps.d.head + " " + ps.d.meaning : ""; Layout.fillWidth: true }
        Body { visible: !!(ps.d && ps.d.simulated); text: ps.d && ps.d.simulated ? ps.d.simulated : ""; size: 12; color: Theme.muted; Layout.fillWidth: true }
        RowLayout {
            Layout.fillWidth: true
            spacing: 12
            Repeater {
                model: [["Your recording", "original"], ["What viewers got", "viewer"]]
                delegate: ColumnLayout {
                    required property var modelData
                    Layout.fillWidth: true
                    Layout.preferredWidth: 1
                    Caps { text: modelData[0] }
                    Rectangle {
                        Layout.fillWidth: true
                        Layout.preferredHeight: width * 9 / 16
                        radius: 8
                        color: Theme.inset
                        clip: true
                        Flickable {
                            anchors.fill: parent
                            contentWidth: zoom.checked ? img.implicitWidth : width
                            contentHeight: zoom.checked ? img.implicitHeight : height
                            interactive: zoom.checked
                            clip: true
                        Image {
                            id: img
                            width: zoom.checked ? implicitWidth : parent.width
                            height: zoom.checked ? implicitHeight : parent.height
                            fillMode: Image.PreserveAspectFit
                            asynchronous: true
                            cache: false
                            source: ps.pair && ps.pair[modelData[1]] ? ps.pair[modelData[1]] : ""
                            Accessible.role: Accessible.Graphic
                            Accessible.name: modelData[0] + (ps.pair ? " at " + ps.pair.when : "")
                        }
                        }
                        Body { anchors.centerIn: parent; visible: !(ps.pair && ps.pair[modelData[1]]); text: "No picture"; color: Theme.muted }
                    }
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            Body {
                text: ps.pair ? ps.pair.when + (ps.pair.match ? " · " + ps.pair.match : "") + (ps.pair.aligned ? "" : " · frames didn't line up exactly") : ""
                color: Theme.textSoft
                Layout.fillWidth: true
            }
            QQC2.CheckBox { id: zoom; text: "Zoom to actual size" }
            SoftButton { text: "Earlier"; enabled: ps.i > 0; onClicked: ps.i-- }
            SoftButton { text: "Later"; enabled: !!(ps.d && ps.i < ps.d.pairs.length - 1); onClicked: ps.i++ }
            SoftButton { visible: !!(ps.d && ps.d.can_open); text: "Open the recording"; onClicked: Store.act("preview_open") }
            LinkButton { text: "This looks wrong"; size: 12; tint: Theme.textSoft; onClicked: { ps.close(); Store.act("preview_report", ps.i) } }
            SoftButton { text: "Close"; onClicked: ps.close() }
        }
    }
}
