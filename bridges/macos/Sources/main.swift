import Cocoa
import InputMethodKit

if CommandLine.arguments.contains("--install") { exit(installKolom()) }

guard let id = Bundle.main.bundleIdentifier,
      let server = IMKServer(name: "Kolom_Connection", bundleIdentifier: id) else { exit(1) }
candidatesWindow = IMKCandidates(server: server, panelType: kIMKSingleColumnScrollingCandidatePanel)
NSApplication.shared.run()
