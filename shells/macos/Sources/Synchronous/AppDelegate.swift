import AppKit

/// SwiftPM builds the app as a bare executable, and macOS runs an executable outside an app bundle
/// as a background-only process, with its window behind the terminal, until it asks to be regular.
final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_: Notification) {
        NSApp.setActivationPolicy(.regular)
        NSApp.activate()
    }
}
