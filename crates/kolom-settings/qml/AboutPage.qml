import QtQuick
import QtQuick.Layouts
import app.kolom

KPage {
    id: a
    property var info
    title: "About"
    subtitle: "Kolom " + info.version + " — a Bangla keyboard for Linux and macOS."

    Card {
        Repeater {
            // [label, text, link (optional)]
            model: [
                ["Version", a.info.version + (a.info.update.newer ? "  ·  " + a.info.update.latest + " is out" : ""), ""],
                ["Website", "github.com/shahriyardx/kolom", "https://github.com/shahriyardx/kolom"],
                ["Report a problem", "github.com/shahriyardx/kolom/issues", "https://github.com/shahriyardx/kolom/issues"],
                ["Word suggestions", "riti, the engine of OpenBangla Keyboard (MPL-2.0)", ""],
                ["Phonetic rules", "Avro Phonetic, by OmicronLab; word search from upodesh (MIT)", ""],
                ["Word data", "wordfreq by Robyn Speer, and Bangla Wikipedia (CC-BY-SA 4.0)", ""],
                ["Licence", "GPL-3.0-or-later. Kolom is free software.", "https://www.gnu.org/licenses/gpl-3.0.html"],
                ["Your files", "Settings: ~/.config/kolom/config.toml\nApp: ~/.config/kolom/app.toml\nWords: ~/.local/share/kolom/", ""]
            ]
            delegate: ColumnLayout {
                id: row
                required property var modelData
                required property int index
                Layout.fillWidth: true
                spacing: 0
                Divider { visible: row.index > 0 }
                RowLayout {
                    Layout.fillWidth: true
                    Layout.margins: 14
                    Layout.leftMargin: 18
                    spacing: 16
                    Text {
                        text: row.modelData[0]
                        color: Theme.muted
                        font.family: Theme.sans
                        font.pointSize: Theme.pt(13)
                        Layout.preferredWidth: 200
                    }
                    Text {
                        text: row.modelData[1]
                        color: Theme.ink
                        font.family: Theme.sans
                        font.pointSize: Theme.pt(14)
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }
                    KButton {
                        visible: row.modelData[2] !== ""
                        text: "Open"
                        Accessible.name: "Open " + row.modelData[1]
                        onClicked: Qt.openUrlExternally(row.modelData[2])
                    }
                }
            }
        }
    }
}
