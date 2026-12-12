import QtQuick
import QtQuick.Layouts
import app.kolom

// A problem or a hint, with up to two actions (the second is the main one).
Rectangle {
    id: b
    property string text
    property string action
    property string mainAction
    signal acted()
    signal mainActed()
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
        KButton {
            visible: b.mainAction !== ""
            text: b.mainAction
            primary: true
            onClicked: b.mainActed()
        }
    }
}
