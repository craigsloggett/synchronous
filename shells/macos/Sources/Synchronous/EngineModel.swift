import Observation
import SynchronousEngine

@MainActor
@Observable
final class EngineModel {
    private(set) var version: String

    @ObservationIgnored private let engine: Engine

    init() {
        let engine = Engine()
        self.engine = engine
        version = engine.version()
    }
}
