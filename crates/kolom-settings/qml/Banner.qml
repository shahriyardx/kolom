import QtQuick
import QtQuick.Layouts
import app.kolom

// A problem or a hint, with at most one action.
Rectangle {
    id: b
    property string text
    property string action
    signal acted()
    Layout.fillWidth: true
    implicitHeight: lay.implicitHeight + 24
    radius: Theme.radius
    color: Theme.warnBg
    border.color: Theme.warn
    RowLayout {
        id: lay
        anchors.fill: parent
        anchors.margins: 12
        anchors.leftMargin: 16
        spacing: 14
        Text {
            text: b.text
            color: Theme.ink
            font.family: Theme.sans
            font.pointSize: Theme.pt(13)
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
        KButton {
            visible: b.action !== ""
            text: b.action
            onClicked: b.acted()
        }
    }
}
