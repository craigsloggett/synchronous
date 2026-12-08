import SwiftUI

struct SynchronousWindowView: View {
    @Environment(EngineModel.self) private var engine

    var body: some View {
        Text("Engine \(engine.version)")
            .padding()
    }
}
