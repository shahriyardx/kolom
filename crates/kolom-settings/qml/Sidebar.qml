import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import app.kolom

Rectangle {
    id: bar
    property var pages: []
    property int current: 0
    signal picked(int index)
    color: Theme.side

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 16
        spacing: 4

        // Logo: ক on ink, with the red sun dot.
        RowLayout {
            spacing: 12
            Layout.margins: 6
            Layout.bottomMargin: 22
            Rectangle {
                implicitWidth: 40
                implicitHeight: 40
                radius: 11
                color: Theme.ink
                Text {
                    anchors.centerIn: parent
                    anchors.verticalCenterOffset: 1
                    text: "ক"
                    color: Theme.bg
                    font.family: Theme.bangla
                    font.pointSize: Theme.pt(24)
                    font.weight: Font.Bold
                }
                Rectangle {
                    width: 9; height: 9; radius: 4.5
                    color: Theme.sun
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.margins: 5
                }
            }
            ColumnLayout {
                spacing: 0
                Text { text: "Kolom"; color: Theme.ink; font.family: Theme.sans; font.pointSize: Theme.pt(17); font.weight: Font.DemiBold }
                Text { text: "কলম"; color: Theme.muted; font.family: Theme.bangla; font.pointSize: Theme.pt(12) }
            }
        }

        Repeater {
            model: bar.pages
            delegate: ItemDelegate {
                id: d
                required property int index
                required property var modelData
                readonly property bool on: index === bar.current
                Layout.fillWidth: true
                implicitHeight: Math.max(42, contentItem.implicitHeight + 16)
                text: modelData.title
                Accessible.name: modelData.title
                onClicked: bar.picked(index)
                contentItem: RowLayout {
                    spacing: 10
                    Text {
                        text: d.modelData.title
                        color: Theme.ink
                        opacity: d.on ? 1 : 0.78
                        font.family: Theme.sans
                        font.pointSize: Theme.pt(14)
                        font.weight: d.on ? Font.DemiBold : Font.Normal
                        Layout.fillWidth: true
                    }
                    Text {
                        text: d.modelData.bn
                        visible: d.on
                        color: Theme.accent
                        font.family: Theme.bangla
                        font.pointSize: Theme.pt(12)
                    }
                }
                background: Rectangle {
                    radius: 8
                    color: d.on ? Theme.card : (d.hovered ? Qt.rgba(Theme.card.r, Theme.card.g, Theme.card.b, 0.5) : "transparent")
                    border.width: d.visualFocus ? 2 : 0
                    border.color: Theme.accent
                    // The current page hangs from a short matra.
                    Rectangle {
                        visible: d.on
                        x: 12
                        width: 22
                        height: 3
                        color: Theme.ink
                    }
                }
            }
        }
        Item { Layout.fillHeight: true }
        Text {
            text: "v" + JSON.parse(Backend.state).version
            color: Theme.muted
            font.family: Theme.sans
            font.pointSize: Theme.pt(11)
            Layout.leftMargin: 8
        }
    }
}
