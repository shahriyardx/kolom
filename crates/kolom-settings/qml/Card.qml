import QtQuick
import QtQuick.Layouts
import app.kolom

Rectangle {
    default property alias content: col.data
    Layout.fillWidth: true
    implicitHeight: col.implicitHeight
    radius: Theme.radius
    color: Theme.card
    border.color: Theme.line
    ColumnLayout {
        id: col
        anchors.left: parent.left
        anchors.right: parent.right
        spacing: 0
    }
}
