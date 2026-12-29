// SPDX-License-Identifier: GPL-3.0-or-later
// The narrow rail on the left: icons with their names under them.
import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami

Rectangle {
    id: rail
    color: Theme.sidebar
    implicitWidth: 84
    Rectangle { anchors.right: parent.right; width: 1; height: parent.height; color: Theme.border }
    ColumnLayout {
        anchors.fill: parent
        anchors.topMargin: 16
        anchors.bottomMargin: 14
        anchors.leftMargin: 8
        anchors.rightMargin: 8
        spacing: 4
        Logo { Layout.alignment: Qt.AlignHCenter; Layout.preferredWidth: 40; Layout.preferredHeight: 40 }
        Item { Layout.preferredHeight: 10 }
        Repeater {
            model: Store.shell.rail || []
            delegate: QQC2.AbstractButton {
                id: item
                required property var modelData
                Layout.fillWidth: true
                implicitHeight: 54
                focusPolicy: Qt.StrongFocus
                hoverEnabled: true
                Accessible.role: Accessible.PageTab
                Accessible.name: modelData.name
                Accessible.selected: modelData.here
                // Beside the rail, so it never covers the next button.
                QQC2.ToolTip {
                    parent: item
                    visible: item.hovered
                    delay: 600
                    text: item.modelData.what + " (Alt+" + item.modelData.key + ")"
                    x: item.width + 12
                    y: (item.height - height) / 2
                }
                onClicked: Store.act("nav", modelData.id)
                background: Rectangle {
                    radius: 10
                    color: item.modelData.here ? Theme.accentBg : (item.hovered ? Theme.control : "transparent")
                    border.color: Theme.accent
                    border.width: item.visualFocus ? 1.5 : 0
                }
                contentItem: Item {
                    Kirigami.Icon {
                        id: ic
                        source: "qrc:/qt/qml/org/streampreflight/app/assets/icon/rail-" + item.modelData.id + ".svg"
                        isMask: true
                        color: item.modelData.here ? Theme.accent : Theme.textSoft
                        width: 20
                        height: 20
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: 10
                    }
                    QQC2.Label {
                        text: item.modelData.name
                        anchors.horizontalCenter: parent.horizontalCenter
                        y: 33
                        color: item.modelData.here ? Theme.accent : Theme.muted
                        font.family: Theme.sans
                        font.pixelSize: 11
                    }
                    // Badge at the icon's top right.
                    Rectangle {
                        visible: item.modelData.badge.kind === "count"
                        x: ic.x + ic.width - 3; y: ic.y - 7
                        width: 16; height: 16; radius: 8
                        color: Theme.amber
                        QQC2.Label { anchors.centerIn: parent; text: Math.min(9, item.modelData.badge.n || 0); color: "#0c1016"; font.family: Theme.mono; font.pixelSize: 10 }
                    }
                    Rectangle {
                        visible: item.modelData.badge.kind === "dot"
                        x: ic.x + ic.width - 1; y: ic.y - 4
                        width: 9; height: 9; radius: 4.5
                        color: Theme.bad
                    }
                    Canvas {
                        visible: item.modelData.badge.kind === "tick"
                        x: ic.x + ic.width - 4; y: ic.y - 8
                        width: 12; height: 10
                        property color c: Theme.success
                        onCChanged: requestPaint()
                        onPaint: {
                            var ctx = getContext("2d"); ctx.reset(); ctx.strokeStyle = c; ctx.lineWidth = 2
                            ctx.beginPath(); ctx.moveTo(1, 5); ctx.lineTo(4, 8); ctx.lineTo(10, 2); ctx.stroke()
                        }
                    }
                }
                MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; acceptedButtons: Qt.NoButton }
            }
        }
        Item { Layout.fillHeight: true }
        Repeater {
            model: (Store.shell.version || "").split("-")
            delegate: QQC2.Label {
                required property string modelData
                required property int index
                Layout.alignment: Qt.AlignHCenter
                text: index === 0 ? "v" + modelData : modelData
                color: Theme.muted
                font.family: Theme.mono
                font.pixelSize: 10
            }
        }
    }
}
