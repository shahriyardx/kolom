import QtQuick
import QtQuick.Layouts
import app.kolom

KPage {
    id: g
    property var info
    property string importResult: ""
    // What "Add Kolom" said: done, or what went wrong.
    property string imeMessage: ""
    readonly property bool imeMissing: g.info.ime === "fcitx5-missing" || g.info.ime === "ibus-missing" || g.info.ime === "macos-missing"
    readonly property var s: info.settings
    readonly property bool broken: info.settings_error !== ""
    title: "General"
    subtitle: "Problems, offers and how this app looks."

    function set(key, on) {
        const err = Backend.set(key, on)
        if (err !== "") console.warn(err)
    }

    Card {
        visible: !g.info.app.welcomed && g.info.ime !== "test"
        ColumnLayout {
            Layout.fillWidth: true
            Layout.margins: 18
            spacing: 12
            Text {
                text: "Welcome to Kolom"
                color: Theme.ink
                font.family: Theme.sans
                font.pointSize: Theme.pt(17)
                font.weight: Font.DemiBold
            }
            Repeater {
                model: [
                    "Add Kolom to your input methods.",
                    Qt.platform.os === "osx"
                        ? "Switch to Kolom from the input menu in the menu bar, or with the Globe key."
                        : "Switch to Kolom with your input method key — often Ctrl+Space (fcitx5) or Super+Space (GNOME).",
                    "Type ami and press Space: you get আমি. Try it on the Try and convert page."
                ]
                RowLayout {
                    required property string modelData
                    required property int index
                    Layout.fillWidth: true
                    spacing: 12
                    Text {
                        text: (parent.index + 1) + "."
                        color: Theme.accent
                        font.family: Theme.sans
                        font.pointSize: Theme.pt(14)
                        font.weight: Font.DemiBold
                        Layout.alignment: Qt.AlignTop
                    }
                    Text {
                        text: parent.modelData
                        color: Theme.ink
                        font.family: Theme.sans
                        font.pointSize: Theme.pt(14)
                        wrapMode: Text.WordWrap
                        Layout.fillWidth: true
                    }
                    KButton {
                        visible: parent.index === 0
                        text: g.imeMissing ? "Add Kolom" : "Done"
                        primary: g.imeMissing
                        enabled: g.imeMissing
                        onClicked: g.imeMessage = Backend.addKolom()
                    }
                }
            }
            KButton {
                text: "Got it"
                Layout.alignment: Qt.AlignRight
                onClicked: Backend.setPref("welcomed", "true")
            }
        }
    }

    Banner {
        visible: g.info.update.newer
        text: "Kolom " + g.info.update.latest + " is out. " + g.info.update.command
        action: "Release notes"
        onActed: Qt.openUrlExternally(g.info.update.page)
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
        mainAction: "Add Kolom"
        onMainActed: g.imeMessage = Backend.addKolom()
    }
    Banner {
        visible: g.info.ime === "ibus-missing"
        text: "Kolom is not one of your input sources yet. Add “Bangla (Kolom)” in your keyboard settings."
        action: "Open keyboard settings"
        onActed: Backend.openImeSettings()
        mainAction: "Add Kolom"
        onMainActed: g.imeMessage = Backend.addKolom()
    }
    Banner {
        visible: g.info.ime === "macos-missing"
        text: "Kolom is not one of your input sources yet."
        action: "Open Keyboard settings"
        onActed: Backend.openImeSettings()
        mainAction: "Add Kolom"
        onMainActed: g.imeMessage = Backend.addKolom()
    }
    Text {
        visible: g.imeMessage !== ""
        text: g.imeMessage
        color: Theme.muted
        font.family: Theme.sans
        font.pointSize: Theme.pt(13)
        wrapMode: Text.WordWrap
        Layout.fillWidth: true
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

    SectionLabel { text: "Appearance and updates" }
    Card {
        SwitchRow {
            title: "Check for updates"
            detail: "Once a day, ask GitHub if a new Kolom is out. Nothing else is sent."
            checked: g.info.app.check_updates
            onToggled: on => Backend.setPref("check_updates", on ? "true" : "false")
        }
        Divider {}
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
