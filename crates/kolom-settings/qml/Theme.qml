pragma Singleton
import QtQuick
import app.kolom

// Colours and type. Ink on cool paper; Bangladesh green for actions; the red
// sun only in the logo. Dark mode is ink-night with the same roles.
QtObject {
    // $KOLOM_THEME (screenshots) wins, then the app's own choice, then the desktop's.
    readonly property string pref: JSON.parse(Backend.state).app.theme
    readonly property bool dark: Backend.theme !== "" ? Backend.theme === "dark"
                               : pref === "light" ? false
                               : pref === "dark" ? true
                               : Qt.styleHints.colorScheme === Qt.ColorScheme.Dark
    readonly property color bg: dark ? "#10141f" : "#f3f5f8"
    readonly property color side: dark ? "#0c101a" : "#e8ecf2"
    readonly property color card: dark ? "#171d2b" : "#ffffff"
    readonly property color line: dark ? "#26304a" : "#dbe1ea"
    readonly property color ink: dark ? "#e6e9f0" : "#1b2440"
    readonly property color muted: dark ? "#8d96ab" : "#5b6478"
    readonly property color accent: dark ? "#3dbe8b" : "#00694b"
    readonly property color accentText: dark ? "#08140f" : "#ffffff"
    readonly property color sun: dark ? "#ff5a66" : "#e0303f"
    readonly property color warnBg: dark ? "#2c2616" : "#fff6e0"
    readonly property color warn: dark ? "#e8b64c" : "#9a6200"
    readonly property string sans: "Noto Sans"
    readonly property string bangla: "Noto Serif Bengali"
    readonly property int radius: 12
    // Follow the desktop's font size and DPI: designs are in pixels at the
    // usual 10.5 pt (14 px) desktop font, and pt() turns them into points.
    readonly property real basePt: Qt.application.font.pointSize > 0 ? Qt.application.font.pointSize : 10.5
    function pt(px) { return px * basePt / 14 }
}
