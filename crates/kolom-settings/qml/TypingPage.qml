import QtQuick
import QtQuick.Layouts
import app.kolom

KPage {
    id: g
    property var info
    readonly property var s: info.settings
    readonly property bool broken: info.settings_error !== ""
    title: "Typing"
    subtitle: "How letters, digits and marks come out. Changes apply from the next word you type."

    function set(key, on) {
        const err = Backend.set(key, on)
        if (err !== "") console.warn(err)
    }

    Banner {
        visible: g.broken
        text: "Your settings file has a mistake, so these settings can't be changed now. Fix it on the General page."
    }

    Card {
        enabled: !g.broken
        opacity: enabled ? 1 : 0.5
        SwitchRow {
            title: "Curly quotes"
            detail: "Type “ ” and ‘ ’ instead of straight \" and ' marks."
            checked: g.s.typing.smart_quotes
            onToggled: on => g.set("typing.smart_quotes", on)
        }
        Divider {}
        SwitchRow {
            title: "English digits"
            detail: "Type 123 instead of ১২৩."
            checked: g.s.typing.english_digits
            onToggled: on => g.set("typing.english_digits", on)
        }
        Divider {}
        SwitchRow {
            title: "Full stop as ।"
            detail: "Off: a full stop types a normal “.”."
            checked: g.s.typing.dari
            onToggled: on => g.set("typing.dari", on)
        }
        Divider {}
        SwitchRow {
            title: "$ as ৳"
            detail: "Off: $ stays $."
            checked: g.s.typing.taka
            onToggled: on => g.set("typing.taka", on)
        }
        Divider {}
        SwitchRow {
            title: "Learn from my typing"
            detail: "Remember the words you pick and how often you use them. Off: Kolom learns nothing."
            checked: g.s.typing.learn
            onToggled: on => g.set("typing.learn", on)
        }
    }

}
