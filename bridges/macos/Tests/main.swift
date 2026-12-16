// Key mapping checks: macOS key codes and modifier bits → Kolom keys and flags.
// Built with Sources/KeyMap.swift by test-keymap.sh. Stops on any wrong answer.
let shift: UInt = 1 << 17, control: UInt = 1 << 18, option: UInt = 1 << 19, command: UInt = 1 << 20
var failed = 0
var count = 0

func check(_ what: String, _ got: KeyPress, _ key: KolomKey, _ ch: UInt32 = 0, _ flags: UInt32 = 0) {
    count += 1
    let want = KeyPress(key: key, ch: ch, flags: flags)
    if got != want {
        print("FAIL \(what): got \(got), want \(want)")
        failed += 1
    }
}

check("a", keyPress(keyCode: 0, characters: "a", modifiers: 0), KOLOM_KEY_CHAR, 97)
check("Shift+a", keyPress(keyCode: 0, characters: "A", modifiers: shift), KOLOM_KEY_CHAR, 65, KOLOM_SHIFT)
check("3", keyPress(keyCode: 20, characters: "3", modifiers: 0), KOLOM_KEY_CHAR, 51)
check("Space", keyPress(keyCode: 49, characters: " ", modifiers: 0), KOLOM_KEY_SPACE)
check("Return", keyPress(keyCode: 36, characters: "\r", modifiers: 0), KOLOM_KEY_ENTER)
check("keypad Enter", keyPress(keyCode: 76, characters: "\u{3}", modifiers: 0), KOLOM_KEY_ENTER)
check("Escape", keyPress(keyCode: 53, characters: "\u{1b}", modifiers: 0), KOLOM_KEY_ESCAPE)
check("Backspace", keyPress(keyCode: 51, characters: "\u{7f}", modifiers: 0), KOLOM_KEY_BACKSPACE)
check("Delete", keyPress(keyCode: 117, characters: "\u{f728}", modifiers: 0), KOLOM_KEY_DELETE)
check("Tab", keyPress(keyCode: 48, characters: "\t", modifiers: 0), KOLOM_KEY_TAB)
check("Shift+Tab", keyPress(keyCode: 48, characters: "\u{19}", modifiers: shift), KOLOM_KEY_TAB, 0, KOLOM_SHIFT)
check("Left", keyPress(keyCode: 123, characters: "\u{f702}", modifiers: 0), KOLOM_KEY_LEFT)
check("Right", keyPress(keyCode: 124, characters: "\u{f703}", modifiers: 0), KOLOM_KEY_RIGHT)
check("Down", keyPress(keyCode: 125, characters: "\u{f701}", modifiers: 0), KOLOM_KEY_DOWN)
check("Up", keyPress(keyCode: 126, characters: "\u{f700}", modifiers: 0), KOLOM_KEY_UP)
// Shortcuts reach the app: Command and Option count as Alt, Control as Ctrl.
check("Cmd+C", keyPress(keyCode: 8, characters: "c", modifiers: command), KOLOM_KEY_CHAR, 99, KOLOM_ALT)
check("Option+e", keyPress(keyCode: 14, characters: "e", modifiers: option), KOLOM_KEY_CHAR, 101, KOLOM_ALT)
check("Ctrl+a", keyPress(keyCode: 0, characters: "a", modifiers: control), KOLOM_KEY_CHAR, 97, KOLOM_CTRL)
// Function keys give private-use characters: never typed.
check("F1", keyPress(keyCode: 122, characters: "\u{f704}", modifiers: 0), KOLOM_KEY_OTHER)
check("Home", keyPress(keyCode: 115, characters: "\u{f729}", modifiers: 0), KOLOM_KEY_OTHER)
check("no characters", keyPress(keyCode: 63, characters: nil, modifiers: 0), KOLOM_KEY_OTHER)
check("two characters", keyPress(keyCode: 0, characters: "ab", modifiers: 0), KOLOM_KEY_OTHER)

if failed > 0 { fatalError("\(failed) of \(count) key checks failed") }
print("key map: all \(count) checks pass")
