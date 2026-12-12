import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import app.kolom

Popup {
    id: d
    property string text
    property string action
    signal confirmed()
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: 400
    modal: true
    focus: true   // Tab reaches the buttons, Escape closes
    padding: 22
    background: Rectangle { radius: Theme.radius; color: Theme.card; border.color: Theme.line }
    Overlay.modal: Rectangle { color: Qt.rgba(0, 0, 0, 0.4) }
    contentItem: ColumnLayout {
        spacing: 18
        Text {
            text: d.text
            color: Theme.ink
            font.family: Theme.sans
            font.pointSize: Theme.pt(14)
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
        RowLayout {
            Layout.alignment: Qt.AlignRight
            spacing: 8
            KButton { text: "Cancel"; onClicked: d.close() }
            KButton {
                text: d.action
                primary: true
                onClicked: { d.close(); d.confirmed() }
            }
        }
    }
}
