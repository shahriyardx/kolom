import QtQuick
import QtQuick.Layouts
import app.kolom

KPage {
    id: g
    property var info
    property string importResult: ""
    readonly property var s: info.settings
    readonly property bool broken: info.settings_error !== ""
    title: "General"
    subtitle: "Changes apply from the next word you type."

    function set(key, on) {
        const err = Backend.set(key, on)
        if (err !== "") console.warn(err)
    }

    Banner {
        visible: g.broken
        text: "Your settings file has a mistake, so Kolom keeps using your last working settings. " + g.info.settings_error
        action: "Reset settings"
        onActed: Backend.resetSettings()
    }
    Banner {
        visible: g.info.moved.length > 0
        text: "A word file was damaged, so Kolom set it aside and carried on without it: " + g.info.moved.join(", ")
        action: "Dismiss"
        onActed: Backend.dismissProblems()
    }
    Banner {
        visible: g.info.engine_error !== ""
        text: g.info.engine_error
        action: "Dismiss"
        onActed: Backend.dismissProblems()
    }
    Banner {
        visible: g.info.ime === "fcitx5-missing"
        text: "Kolom is not one of your fcitx5 input methods yet. In Fcitx 5 Configuration, move Kolom from Available to Current."
        action: "Open Fcitx 5 Configuration"
        onActed: Backend.openImeSettings()
    }
    Banner {
        visible: g.info.ime === "ibus-missing"
        text: "Kolom is not one of your input sources yet. Add “Bangla (Kolom)” in your keyboard settings."
        action: "Open keyboard settings"
        onActed: Backend.openImeSettings()
    }
    Banner {
        visible: g.info.ime === "none"
        text: "Kolom types through fcitx5 or ibus, and neither is set up. Install one of them, then add Kolom."
    }

    Card {
        visible: g.info.import_offer || g.importResult !== ""
        RowLayout {
            Layout.fillWidth: true
            Layout.margins: 16
            Layout.leftMargin: 18
            spacing: 12
            Text {
                text: g.importResult !== "" ? g.importResult
                      : "You used OpenBangla Keyboard before. Copy its learned words and autocorrect entries into Kolom?"
                color: Theme.ink
                font.family: Theme.sans
                font.pointSize: Theme.pt(14)
                wrapMode: Text.WordWrap
                Layout.fillWidth: true
            }
            KButton { text: "Not now"; visible: g.importResult === ""; onClicked: Backend.skipImport() }
            KButton {
                text: g.importResult === "" ? "Copy from OpenBangla" : "Done"
                primary: true
                onClicked: {
                    if (g.importResult === "") g.importResult = Backend.importOpenBangla()
                    else g.importResult = ""
                }
            }
        }
    }

    SectionLabel { text: "Suggestions" }
    Card {
        enabled: !g.broken
        opacity: enabled ? 1 : 0.5
        SwitchRow {
            title: "Emoji"
            detail: "Show emoji such as 😀 in the suggestion list."
            checked: g.s.suggestions.emoji
            onToggled: on => g.set("suggestions.emoji", on)
        }
        Divider {}
        SwitchRow {
            title: "English word"
            detail: "Keep what you typed in English letters as the last suggestion."
            checked: g.s.suggestions.include_english
            onToggled: on => g.set("suggestions.include_english", on)
        }
        Divider {}
        SwitchRow {
            title: "Suggestion list"
            detail: "Off: Kolom types its best word directly, with no list to pick from."
            checked: g.s.suggestions.show_list
            onToggled: on => g.set("suggestions.show_list", on)
        }
    }

    SectionLabel { text: "Typing" }
    Card {
        enabled: !g.broken
        opacity: enabled ? 1 : 0.5
        SwitchRow {
            title: "Curly quotes"
            detail: "Type “ ” and ‘ ’ instead of straight \" and ' marks."
            checked: g.s.typing.smart_quotes
            onToggled: on => g.set("typing.smart_quotes", on)
        }
    }

    SectionLabel { text: "Suggestion list" }
    Card {
        enabled: !g.broken && g.s.suggestions.show_list
        opacity: enabled ? 1 : 0.5
        SwitchRow {
            title: "Across"
            detail: "Off: the list runs down instead."
            checked: g.s.list.horizontal
            onToggled: on => g.set("list.horizontal", on)
        }
        Divider {}
        SwitchRow {
            title: "Enter types the word"
            detail: "Off: Enter types what you typed, in English letters."
            checked: g.s.list.enter_commits
            onToggled: on => g.set("list.enter_commits", on)
        }
    }
}
