import Carbon
import Foundation

private func fail(_ message: String) -> Int32 {
    FileHandle.standardError.write(Data((message + "\n").utf8))
    return 1
}

/// `Kolom --install`: add Kolom to the input sources, turn it on and pick it.
func installKolom() -> Int32 {
    let bundle = Bundle.main
    let status = TISRegisterInputSource(bundle.bundleURL as CFURL)
    guard status == noErr else { return fail("macOS did not add Kolom (error \(status)).") }
    // The mode, not the method above it: only the mode can be picked.
    let filter = [kTISPropertyBundleID as String: bundle.bundleIdentifier ?? "",
                  kTISPropertyInputSourceIsSelectCapable as String: true] as CFDictionary
    let found = TISCreateInputSourceList(filter, true)?.takeRetainedValue() as? [TISInputSource] ?? []
    guard let source = found.first else {
        return fail("Kolom is added, but macOS does not show it yet. Log out and in again.")
    }
    TISEnableInputSource(source)
    TISSelectInputSource(source)
    print("Kolom is on. Pick it from the input menu in the menu bar.")
    return 0
}
