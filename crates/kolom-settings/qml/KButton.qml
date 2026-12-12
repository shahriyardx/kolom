import QtQuick
import QtQuick.Controls.Basic
import app.kolom

Button {
    id: k
    property bool primary: false
    font.family: Theme.sans
    font.pointSize: Theme.pt(13)
    font.weight: Font.Medium
    leftPadding: 14
    rightPadding: 14
    topPadding: 7
    bottomPadding: 7
    opacity: enabled ? 1 : 0.45
    contentItem: Text {
        text: k.text
        font: k.font
        color: k.primary ? Theme.accentText : Theme.ink
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
    background: Rectangle {
        implicitHeight: 32
        radius: 8
        color: k.primary ? (k.down ? Qt.darker(Theme.accent, 1.15) : Theme.accent)
                         : (k.down ? Theme.line : k.hovered ? Qt.rgba(Theme.line.r, Theme.line.g, Theme.line.b, 0.6) : "transparent")
        border.width: k.visualFocus ? 2 : (k.primary ? 0 : 1)
        border.color: k.visualFocus ? Theme.ink : Theme.line
    }
}
