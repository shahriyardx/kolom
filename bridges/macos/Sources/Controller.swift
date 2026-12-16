import Cocoa
import InputMethodKit

/// One engine for all apps, like fcitx5.
let session = kolom_session_new()
/// The word list panel, made in main.swift.
var candidatesWindow: IMKCandidates!

private let nowhere = NSRange(location: NSNotFound, length: NSNotFound)
/// Key codes of 1–9, for number labels.
private let numberKeys: [Any] = [18, 19, 20, 21, 23, 22, 26, 28, 25]

/// A string from the core, freed.
func take(_ p: UnsafeMutablePointer<CChar>?) -> String {
    guard let p else { return "" }
    defer { kolom_string_free(p) }
    return String(cString: p)
}

@objc(KolomController)
final class KolomController: IMKInputController {
    /// The app the open word belongs to.
    private static weak var owner: AnyObject?
    private var shown: [String] = []

    override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask.keyDown.rawValue)
    }

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard let event, event.type == .keyDown, let session,
              let client = sender as? (IMKTextInput & NSObjectProtocol) else { return false }
        // A word belongs to the app it was typed in.
        if let old = Self.owner, old !== client { finish(old as? IMKTextInput) }
        Self.owner = client
        let k = keyPress(keyCode: event.keyCode, characters: event.charactersIgnoringModifiers,
                         modifiers: event.modifierFlags.rawValue)
        var commit: UnsafeMutablePointer<CChar>?
        let used = kolom_handle(session, k.key, k.ch, k.flags, &commit)
        insert(take(commit), client)
        show(client)
        return used
    }

    override func candidates(_ sender: Any!) -> [Any]! { shown }

    override func candidateSelected(_ candidateString: NSAttributedString!) {
        guard let session, let client = client(),
              let i = shown.firstIndex(of: candidateString.string) else { return }
        insert(take(kolom_pick(session, i, 0)), client)
        show(client)
    }

    override func commitComposition(_ sender: Any!) { finish(sender as? IMKTextInput) }

    override func deactivateServer(_ sender: Any!) {
        finish(sender as? IMKTextInput)
        candidatesWindow.hide()
    }

    /// Type the open word and clear the screen.
    private func finish(_ client: IMKTextInput?) {
        guard let session, kolom_in_session(session) else { return }
        let text = take(kolom_finish(session, 0))
        if let client {
            insert(text, client)
            show(client)
        }
    }

    private func insert(_ text: String, _ client: IMKTextInput) {
        if !text.isEmpty { client.insertText(text, replacementRange: nowhere) }
    }

    /// The underlined word in the app, and the list.
    private func show(_ client: IMKTextInput) {
        guard let session else { return }
        let preedit = take(kolom_preedit(session))
        let marked = NSAttributedString(string: preedit,
                                        attributes: [.underlineStyle: NSUnderlineStyle.single.rawValue])
        client.setMarkedText(marked, selectionRange: NSRange(location: preedit.utf16.count, length: 0),
                             replacementRange: nowhere)
        shown = (0..<kolom_count(session)).map { take(kolom_candidate(session, $0)) }
        if shown.isEmpty || kolom_lonely(session) {
            candidatesWindow.hide()
            return
        }
        candidatesWindow.setPanelType(kolom_horizontal(session)
            ? kIMKSingleRowSteppingCandidatePanel : kIMKSingleColumnScrollingCandidatePanel)
        candidatesWindow.setSelectionKeys(kolom_number_keys(session) ? numberKeys : [])
        candidatesWindow.update()
        candidatesWindow.show(kIMKLocateCandidatesBelowHint)
        // By word, not line: a "line" of the one-row panel is the whole row.
        let i = Int(kolom_selected(session))
        if shown.indices.contains(i) {
            candidatesWindow.selectCandidate(withIdentifier: candidatesWindow.candidateStringIdentifier(shown[i]))
        }
    }
}
