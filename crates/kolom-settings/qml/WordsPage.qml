import QtQuick
import QtQuick.Layouts
import app.kolom

KPage {
    id: w
    property string kind
    property var words: []
    property string query: ""
    readonly property bool auto: kind === "autocorrect"
    // Autocorrect: the shortcut being edited ("" = adding a new one).
    property string editing: ""
    // Learned words: "newest", "az" or "used".
    property string sortBy: "newest"
    readonly property var shown: {
        const list = words.filter(p => query === "" || p[0].toLowerCase().includes(query) || p[1].includes(query))
        if (auto) return list
        const byTyped = (a, b) => a[0].localeCompare(b[0])
        if (sortBy === "az") return list.sort(byTyped)
        if (sortBy === "used") return list.sort((a, b) => (b[2] - a[2]) || byTyped(a, b))
        return list.sort((a, b) => (b[3] - a[3]) || byTyped(a, b))
    }

    function save(overwrite) {
        const t = typed.text.trim(), v = value.text.trim()
        if (w.editing === "") {
            Backend.setWord(w.kind, t, v)
        } else if (Backend.renameWord(w.kind, w.editing, t, v, overwrite) === "exists") {
            replace.open()
            return
        }
        w.editing = ""
        typed.text = ""
        value.text = ""
        w.reload()
    }
    title: auto ? "Autocorrect" : "Learned words"
    subtitle: auto ? "Your own shortcuts. When you type the left side, Kolom suggests the right side first. Write the right side the way you would type it, in English letters, or paste Bangla."
                   : "When you pick a word that was not first in the list, Kolom remembers it and shows it first next time. Delete one to go back."

    function reload() { words = JSON.parse(Backend.words(kind)) }
    Component.onCompleted: reload()
    onVisibleChanged: if (visible) reload()

    Card {
        visible: w.auto
        RowLayout {
            Layout.fillWidth: true
            Layout.margins: 14
            spacing: 10
            KField { id: typed; placeholderText: "You type, like bd"; Layout.preferredWidth: 170; Accessible.name: "You type" }
            Text { text: "→"; color: Theme.muted; font.pointSize: Theme.pt(16) }
            KField { id: value; placeholderText: "Kolom writes, like bangladesh"; Layout.fillWidth: true; Accessible.name: "Kolom writes" }
            KButton {
                text: w.editing === "" ? "Add" : "Save"
                primary: true
                enabled: typed.text.trim() !== "" && value.text.trim() !== ""
                onClicked: w.save(false)
            }
            KButton {
                visible: w.editing !== ""
                text: "Cancel"
                onClicked: { w.editing = ""; typed.text = ""; value.text = "" }
            }
        }
        Text {
            visible: value.text.trim() !== ""
            text: "Kolom will write  " + Backend.convert(value.text.trim())
            color: Theme.accent
            font.family: Theme.bangla
            font.pointSize: Theme.pt(16)
            Layout.leftMargin: 18
            Layout.bottomMargin: 14
        }
    }

    RowLayout {
        Layout.fillWidth: true
        Layout.topMargin: 6
        spacing: 10
        KField {
            placeholderText: "Search"
            Layout.fillWidth: true
            Accessible.name: "Search"
            onTextChanged: w.query = text.toLowerCase()
        }
        Repeater {
            model: w.auto ? [] : [["newest", "Newest"], ["az", "A–Z"], ["used", "Most used"]]
            KButton {
                required property var modelData
                text: modelData[1]
                primary: w.sortBy === modelData[0]
                Accessible.name: "Sort by " + modelData[1]
                onClicked: w.sortBy = modelData[0]
            }
        }
        KButton {
            text: w.auto ? "Delete all" : "Forget all"
            visible: w.words.length > 0
            onClicked: confirm.open()
        }
    }

    Card {
        Repeater {
            model: w.shown
            delegate: ColumnLayout {
                id: r
                required property var modelData
                required property int index
                Layout.fillWidth: true
                spacing: 0
                Divider { visible: r.index > 0 }
                RowLayout {
                    Layout.fillWidth: true
                    Layout.margins: 10
                    Layout.leftMargin: 18
                    spacing: 14
                    Text {
                        text: r.modelData[0]
                        color: Theme.ink
                        font.family: "monospace"
                        font.pointSize: Theme.pt(14)
                        elide: Text.ElideRight
                        Layout.preferredWidth: 170
                    }
                    Text {
                        text: w.auto ? Backend.convert(r.modelData[1]) : r.modelData[1]
                        color: Theme.ink
                        font.family: Theme.bangla
                        font.pointSize: Theme.pt(16)
                        elide: Text.ElideRight
                        Layout.fillWidth: true
                    }
                    Text {
                        visible: !w.auto && r.modelData[2] > 0
                        text: r.modelData[2] === 1 ? "used once" : "used " + r.modelData[2] + " times"
                        color: Theme.muted
                        font.family: Theme.sans
                        font.pointSize: Theme.pt(12)
                    }
                    Text {
                        visible: w.auto
                        text: r.modelData[1]
                        color: Theme.muted
                        font.family: Theme.sans
                        font.pointSize: Theme.pt(12)
                    }
                    KButton {
                        visible: w.auto
                        text: "Edit"
                        Accessible.name: "Edit " + r.modelData[0]
                        onClicked: { w.editing = r.modelData[0]; typed.text = r.modelData[0]; value.text = r.modelData[1]; typed.forceActiveFocus() }
                    }
                    KButton {
                        text: "Delete"
                        Accessible.name: "Delete " + r.modelData[0]
                        onClicked: { Backend.removeWord(w.kind, r.modelData[0]); w.reload() }
                    }
                }
            }
        }
        Text {
            visible: w.shown.length === 0
            text: w.words.length > 0 ? "Nothing matches your search."
                  : w.auto ? "No shortcuts yet. Add one above."
                  : "Nothing learned yet. Pick a word that is not first in the list, and it shows up here."
            color: Theme.muted
            font.family: Theme.sans
            font.pointSize: Theme.pt(14)
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
            Layout.margins: 18
        }
    }

    ConfirmPopup {
        id: replace
        text: "“" + typed.text.trim() + "” is already a shortcut. Replace it?"
        action: "Replace"
        onConfirmed: w.save(true)
    }

    ConfirmPopup {
        id: confirm
        text: w.auto ? "Delete all your autocorrect shortcuts?" : "Forget every learned word? Kolom goes back to its first suggestions."
        action: w.auto ? "Delete all" : "Forget all"
        onConfirmed: { Backend.clearWords(w.kind); w.reload() }
    }
}
