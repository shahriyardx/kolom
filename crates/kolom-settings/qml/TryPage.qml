import QtQuick
import QtQuick.Layouts
import app.kolom

KPage {
    id: t
    property var res: ({ text: "", candidates: [], selected: 0 })
    title: "Try it"
    subtitle: "Type in English letters to see what Kolom writes, with your current settings. Nothing you type here is learned."

    KField {
        id: input
        Layout.fillWidth: true
        font.pointSize: Theme.pt(17)
        placeholderText: "ami banglay gan gai"
        Accessible.name: "Type here"
        focus: true
        // Private: an input method (Kolom too) must not learn from this box.
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
        onTextChanged: t.res = JSON.parse(Backend.preview(text))
    }
    Card {
        Text {
            text: t.res.text !== "" ? t.res.text : "আমি বাংলায় গান গাই"
            color: t.res.text !== "" ? Theme.ink : Theme.line
            font.family: Theme.bangla
            font.pointSize: Theme.pt(30)
            lineHeight: 1.25
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
            Layout.margins: 24
        }
    }
    SectionLabel { text: "Suggestions for the last word"; visible: t.res.candidates.length > 0 }
    Flow {
        Layout.fillWidth: true
        spacing: 8
        visible: t.res.candidates.length > 0
        Repeater {
            model: t.res.candidates
            delegate: Rectangle {
                required property string modelData
                required property int index
                readonly property bool on: index === t.res.selected
                width: word.implicitWidth + 26
                height: 38
                radius: 8
                color: on ? Theme.accent : Theme.card
                border.color: on ? Theme.accent : Theme.line
                Text {
                    id: word
                    anchors.centerIn: parent
                    text: parent.modelData
                    color: parent.on ? Theme.accentText : Theme.ink
                    font.family: Theme.bangla
                    font.pointSize: Theme.pt(17)
                }
            }
        }
    }
}
