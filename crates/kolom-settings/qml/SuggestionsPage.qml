import QtQuick
import QtQuick.Layouts
import app.kolom

KPage {
    id: g
    property var info
    readonly property var s: info.settings
    readonly property bool broken: info.settings_error !== ""
    title: "Suggestions"
    subtitle: "What the suggestion list shows and how you pick from it. Changes apply from the next word you type."

    function set(key, on) {
        const err = Backend.set(key, on)
        if (err !== "") console.warn(err)
    }

    Banner {
        visible: g.broken
        text: "Your settings file has a mistake, so these settings can't be changed now. Fix it on the General page."
    }

    SectionLabel { text: "What to suggest" }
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
            title: "English words in Bangla"
            detail: "Type an English word like love to also get its Bangla spelling and meaning: লাভ, ভালোবাসা."
            checked: g.s.suggestions.english
            onToggled: on => g.set("suggestions.english", on)
        }
        Divider {}
        SwitchRow {
            title: "Suggestion list"
            detail: "Off: Kolom types its best word directly, with no list to pick from."
            checked: g.s.suggestions.show_list
            onToggled: on => g.set("suggestions.show_list", on)
        }
        Divider {}
        SwitchRow {
            title: "Next word"
            detail: "After a space, show words that often come next. Tab goes into the list."
            checked: g.s.suggestions.next_word
            onToggled: on => g.set("suggestions.next_word", on)
        }
        Divider {}
        SwitchRow {
            title: "Near spellings"
            detail: "Also find words when a letter is a little off, like bangala for বাংলা."
            checked: g.s.suggestions.near_spellings
            onToggled: on => g.set("suggestions.near_spellings", on)
        }
    }

    SectionLabel { text: "The list" }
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
        Divider {}
        SwitchRow {
            title: "Number keys pick"
            detail: "1 to 9 type a word from the open list. Digits then type only when no list is open."
            checked: g.s.list.number_keys
            onToggled: on => g.set("list.number_keys", on)
        }
        Divider {}
        SwitchRow {
            title: "Show what you typed"
            detail: "Your English letters above the list."
            checked: g.s.list.show_typed
            onToggled: on => g.set("list.show_typed", on)
        }
        Divider {}
        RowLayout {
            Layout.fillWidth: true
            Layout.margins: 12
            Layout.leftMargin: 18
            spacing: 10
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3
                Text { text: "Words in the list"; color: Theme.ink; font.family: Theme.sans; font.pointSize: Theme.pt(14); font.weight: Font.Medium }
                Text { text: "How many suggestions to show, 3 to 9."; color: Theme.muted; font.family: Theme.sans; font.pointSize: Theme.pt(12) }
            }
            KButton {
                text: "−"
                Accessible.name: "Fewer words in the list"
                enabled: g.s.list.size > 3
                onClicked: Backend.setNumber("list.size", g.s.list.size - 1)
            }
            Text {
                text: Math.max(3, Math.min(9, g.s.list.size))
                color: Theme.ink
                font.family: Theme.sans
                font.pointSize: Theme.pt(15)
                font.weight: Font.DemiBold
                horizontalAlignment: Text.AlignHCenter
                Layout.preferredWidth: 24
                Accessible.name: "Words in the list: " + text
            }
            KButton {
                text: "+"
                Accessible.name: "More words in the list"
                enabled: g.s.list.size < 9
                onClicked: Backend.setNumber("list.size", g.s.list.size + 1)
            }
        }
    }
}
