// macOS key presses → Kolom keys. No AppKit here, so the checks also build on Linux.

/// NSEvent.ModifierFlags bits.
private let shiftBit: UInt = 1 << 17, controlBit: UInt = 1 << 18
private let optionBit: UInt = 1 << 19, commandBit: UInt = 1 << 20

struct KeyPress: Equatable {
    let key: KolomKey
    let ch: UInt32
    let flags: UInt32
}

/// `characters` is NSEvent.charactersIgnoringModifiers; `modifiers` is modifierFlags.rawValue.
func keyPress(keyCode: UInt16, characters: String?, modifiers: UInt) -> KeyPress {
    var flags: UInt32 = 0
    if modifiers & shiftBit != 0 { flags |= KOLOM_SHIFT }
    if modifiers & controlBit != 0 { flags |= KOLOM_CTRL }
    // Command shortcuts must finish the word and reach the app, like Alt and Super on Linux.
    if modifiers & (optionBit | commandBit) != 0 { flags |= KOLOM_ALT }
    let key: KolomKey
    switch keyCode {
    case 49: key = KOLOM_KEY_SPACE
    case 36, 76: key = KOLOM_KEY_ENTER
    case 53: key = KOLOM_KEY_ESCAPE
    case 51: key = KOLOM_KEY_BACKSPACE
    case 117: key = KOLOM_KEY_DELETE
    case 48: key = KOLOM_KEY_TAB
    case 123: key = KOLOM_KEY_LEFT
    case 124: key = KOLOM_KEY_RIGHT
    case 125: key = KOLOM_KEY_DOWN
    case 126: key = KOLOM_KEY_UP
    default:
        // One printable character; U+F700–U+F8FF are function keys (F1, Home, …).
        if let scalars = characters?.unicodeScalars, scalars.count == 1, let c = scalars.first,
           c.value >= 0x20, c.value != 0x7f, !(0xF700...0xF8FF).contains(c.value) {
            return KeyPress(key: KOLOM_KEY_CHAR, ch: c.value, flags: flags)
        }
        key = KOLOM_KEY_OTHER
    }
    return KeyPress(key: key, ch: 0, flags: flags)
}
