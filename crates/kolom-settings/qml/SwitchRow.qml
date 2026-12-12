import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import app.kolom

// One setting: what it does, and a switch. Clicking the text also toggles.
Item {
    id: row
    property string title
    property string detail
    property bool checked
    signal toggled(bool on)
    Layout.fillWidth: true
    implicitHeight: Math.max(60, texts.implicitHeight + 26)

    ColumnLayout {
        id: texts
        anchors.left: parent.left
        anchors.right: sw.left
        anchors.leftMargin: 18
        anchors.rightMargin: 16
        anchors.verticalCenter: parent.verticalCenter
        spacing: 3
        Text {
            text: row.title
            color: Theme.ink
            font.family: Theme.sans
            font.pointSize: Theme.pt(14)
            font.weight: Font.Medium
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
        Text {
            text: row.detail
            visible: text !== ""
            color: Theme.muted
            font.family: Theme.sans
            font.pointSize: Theme.pt(12)
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
    }
    MouseArea {
        anchors.fill: texts
        cursorShape: Qt.PointingHandCursor
        onClicked: row.toggled(!row.checked)
    }
    Switch {
        id: sw
        anchors.right: parent.right
        anchors.rightMargin: 18
        anchors.verticalCenter: parent.verticalCenter
        checked: row.checked
        padding: 0
        Accessible.name: row.title
        Accessible.description: row.detail
        implicitWidth: 44
        implicitHeight: 24
        onToggled: {
            row.toggled(checked)
            checked = Qt.binding(() => row.checked)
        }
        contentItem: Item {}
        indicator: Rectangle {
            implicitWidth: 44
            implicitHeight: 24
            x: 0
            y: (sw.height - height) / 2
            radius: 12
            color: sw.checked ? Theme.accent : Theme.line
            border.width: sw.visualFocus ? 2 : 0
            border.color: Theme.ink
            Rectangle {
                width: 18
                height: 18
                radius: 9
                y: 3
                x: sw.checked ? parent.width - width - 3 : 3
                color: "#ffffff"
                Behavior on x { NumberAnimation { duration: 140; easing.type: Easing.OutCubic } }
            }
        }
    }
}
