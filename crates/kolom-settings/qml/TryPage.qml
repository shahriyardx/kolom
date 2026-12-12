import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import app.kolom

KPage {
    id: t
    property var res: ({ text: "", candidates: [], selected: 0 })
    title: "Try and convert"
    subtitle: "Type or paste English letters. Kolom writes them in Bangla with your settings. Nothing here is learned."

    TextArea {
        id: input
        Layout.fillWidth: true
        Layout.minimumHeight: 110
        wrapMode: TextEdit.Wrap
        color: Theme.ink
        placeholderTextColor: Theme.muted
        selectionColor: Theme.accent
        selectedTextColor: Theme.accentText
        font.family: Theme.sans
        font.pointSize: Theme.pt(17)
        padding: 12
        placeholderText: "ami banglay gan gai"
        Accessible.name: "Type or paste here"
        focus: true
        // Private: an input method (Kolom too) must not learn from this box.
        inputMethodHints: Qt.ImhSensitiveData | Qt.ImhNoPredictiveText
        onTextChanged: t.res = JSON.parse(Backend.preview(text))
        // Tab moves on to Copy instead of typing a tab.
        KeyNavigation.priority: KeyNavigation.BeforeItem
        KeyNavigation.tab: copyButton
        background: Rectangle {
            radius: 8
            color: Theme.card
            border.width: input.activeFocus ? 2 : 1
            border.color: input.activeFocus ? Theme.accent : Theme.line
        }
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
    RowLayout {
        spacing: 12
        KButton {
            id: copyButton
            text: "Copy"
            primary: true
            enabled: t.res.text !== ""
            onClicked: {
                clip.text = t.res.text
                clip.selectAll()
                clip.copy()
                copied.visible = true
                hide.restart()
            }
        }
        Text {
            id: copied
            visible: false
            text: "Copied"
            color: Theme.muted
            font.family: Theme.sans
            font.pointSize: Theme.pt(13)
        }
        Timer { id: hide; interval: 1500; onTriggered: copied.visible = false }
        // The clipboard is reached through a hidden text edit.
        TextEdit { id: clip; visible: false }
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
