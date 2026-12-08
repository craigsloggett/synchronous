import SwiftUI

@main
struct SynchronousApp: App {
    @NSApplicationDelegateAdaptor private var appDelegate: AppDelegate
    @State private var engine = EngineModel()

    var body: some Scene {
        Window("Synchronous", id: "Synchronous") {
            SynchronousWindowView()
                .environment(engine)
        }
    }
}
