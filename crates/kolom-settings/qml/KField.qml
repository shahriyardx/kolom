import QtQuick
import QtQuick.Controls.Basic
import app.kolom

TextField {
    id: f
    color: Theme.ink
    placeholderTextColor: Theme.muted
    selectionColor: Theme.accent
    selectedTextColor: Theme.accentText
    font.family: Theme.sans
    font.pointSize: Theme.pt(14)
    leftPadding: 12
    rightPadding: 12
    background: Rectangle {
        implicitHeight: 38
        implicitWidth: 160
        radius: 8
        color: Theme.card
        border.width: f.activeFocus ? 2 : 1
        border.color: f.activeFocus ? Theme.accent : Theme.line
    }
}
