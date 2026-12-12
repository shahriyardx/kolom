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
    subtitle: "Problems, offers and how this app looks."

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

    Card {
        visible: !g.broken && g.info.moved.length === 0 && g.info.engine_error === "" && !g.info.import_offer && g.importResult === ""
        Text {
            text: "Kolom is set up. Typing and suggestion settings are on their own pages."
            color: Theme.muted
            font.family: Theme.sans
            font.pointSize: Theme.pt(14)
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
            Layout.margins: 18
        }
    }

    SectionLabel { text: "Appearance" }
    Card {
        RowLayout {
            Layout.fillWidth: true
            Layout.margins: 12
            Layout.leftMargin: 18
            spacing: 8
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 3
                Text { text: "Theme"; color: Theme.ink; font.family: Theme.sans; font.pointSize: Theme.pt(14); font.weight: Font.Medium }
                Text { text: "System follows your desktop's light or dark setting."; color: Theme.muted; font.family: Theme.sans; font.pointSize: Theme.pt(12); wrapMode: Text.WordWrap; Layout.fillWidth: true }
            }
            Repeater {
                model: [["system", "System"], ["light", "Light"], ["dark", "Dark"]]
                KButton {
                    required property var modelData
                    text: modelData[1]
                    primary: g.info.app.theme === modelData[0]
                    Accessible.name: "Theme: " + modelData[1]
                    onClicked: Backend.setPref("theme", modelData[0])
                }
            }
        }
    }
}
