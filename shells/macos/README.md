# macOS Shell

A SwiftUI app that shows the engine's state and passes the user's actions to
it. The engine logic lives in Rust, and the `ffi` crate exports it to Swift
through UniFFI.

## Build and Run

The app needs a full Xcode install. SwiftUI's `@State` macro ships with Xcode,
and the Command Line Tools leave it out.

```sh
./build-engine.sh
swift run
```

Run `build-engine.sh` again after a change to the Rust code. It writes the
static library and the Swift bindings to `Generated/`.
