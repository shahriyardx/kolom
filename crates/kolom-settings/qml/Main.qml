import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
import app.kolom

ApplicationWindow {
    id: win
    width: 920
    height: 660
    minimumWidth: 740
    minimumHeight: 500
    visible: true
    title: "Kolom"
    color: Theme.bg
    // Check the input methods again when the user comes back (they may have
    // added Kolom elsewhere); not on the 2-second timer, which would run gsettings.
    onActiveChanged: if (active) Backend.refreshIme()

    // Once a day (when on): ask GitHub for the newest release.
    Component.onCompleted: {
        const u = win.info.update
        if (!u.due) return
        const x = new XMLHttpRequest()
        x.onreadystatechange = () => {
            if (x.readyState === XMLHttpRequest.DONE) Backend.updateResult(x.status === 200 ? x.responseText : "")
        }
        x.open("GET", u.url)
        x.setRequestHeader("Accept", "application/vnd.github+json")
        x.send()
        updateTimeout.request = x
        updateTimeout.start()
    }
    // A hung connection: give up after 5 s (status 0 → tried, next try tomorrow).
    Timer {
        id: updateTimeout
        property var request: null
        interval: 5000
        onTriggered: if (request && request.readyState !== XMLHttpRequest.DONE) request.abort()
    }

    readonly property var info: JSON.parse(Backend.state)
    readonly property var pages: [
        { id: "general", title: "General", bn: "সাধারণ" },
        { id: "typing", title: "Typing", bn: "লেখা" },
        { id: "suggestions", title: "Suggestions", bn: "পরামর্শ" },
        { id: "autocorrect", title: "Autocorrect", bn: "স্বয়ংশুদ্ধি" },
        { id: "learned", title: "Learned words", bn: "শেখা শব্দ" },
        { id: "try", title: "Try and convert", bn: "লিখে দেখুন" },
        { id: "about", title: "About", bn: "পরিচিতি" }
    ]
    property int page: Math.max(0, pages.findIndex(p => p.id === Backend.page))

    // The engine and other tools change files too: look again every 2 seconds.
    Timer { interval: 2000; running: true; repeat: true; onTriggered: Backend.refresh() }

    Rectangle {
        id: body
        anchors.fill: parent
        color: Theme.bg
    RowLayout {
        anchors.fill: parent
        spacing: 0
        Sidebar {
            Layout.fillHeight: true
            Layout.preferredWidth: 224
            pages: win.pages
            current: win.page
            onPicked: i => win.page = i
        }
        StackLayout {
            Layout.fillWidth: true
            Layout.fillHeight: true
            currentIndex: win.page
            GeneralPage { info: win.info; bn: win.pages[0].bn }
            TypingPage { info: win.info; bn: win.pages[1].bn }
            SuggestionsPage { info: win.info; bn: win.pages[2].bn }
            WordsPage { kind: "autocorrect"; bn: win.pages[3].bn }
            WordsPage { kind: "learned"; bn: win.pages[4].bn }
            TryPage { bn: win.pages[5].bn }
            AboutPage { info: win.info; bn: win.pages[6].bn }
        }
    }
    }

    // Test only (--focus-last): focus the page's last control, to check scrolling.
    Timer {
        running: Qt.application.arguments.includes("--focus-last")
        interval: 200
        onTriggered: win.contentItem.nextItemInFocusChain(false).forceActiveFocus()
    }

    // Screenshot mode ($KOLOM_SHOT): save the window and quit.
    Timer {
        running: Backend.shot !== ""
        interval: 600
        onTriggered: body.grabToImage(r => { r.saveToFile(Backend.shot); Qt.quit() })
    }
}
