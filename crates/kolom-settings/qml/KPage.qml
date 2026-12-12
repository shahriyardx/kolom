import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import app.kolom

// A page: its Bangla name hangs from the matra (the ink line Bangla letters
// hang from), then the English title, then the body.
ScrollView {
    id: p
    property string bn
    property string title
    property string subtitle
    default property alias body: col.data
    clip: true
    contentWidth: availableWidth

    Item {
        implicitWidth: p.availableWidth
        implicitHeight: col.implicitHeight + 72
        ColumnLayout {
            id: col
            x: 44
            y: 36
            width: Math.min(parent.width - 88, 760)
            spacing: 12
            Rectangle { implicitWidth: 56; implicitHeight: 3; color: Theme.ink }
            Text {
                text: p.bn
                color: Theme.accent
                font.family: Theme.bangla
                font.pointSize: Theme.pt(16)
                Layout.topMargin: -4
            }
            Text {
                text: p.title
                color: Theme.ink
                font.family: Theme.sans
                font.pointSize: Theme.pt(28)
                font.weight: Font.DemiBold
                Layout.topMargin: -6
            }
            Text {
                text: p.subtitle
                visible: text !== ""
                color: Theme.muted
                font.family: Theme.sans
                font.pointSize: Theme.pt(14)
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
                Layout.bottomMargin: 10
            }
        }
    }
}
