---
status: proposed
supersedes:
superseded_by:
---

# ADR-0005: Engine Bindings for Platform Shells

## Context

The engine is Rust, and each platform gets a native app, called a shell, that
looks the way its platform's users expect. The first two shells are a macOS app
for the laptop and an Android app for the phone. Every decision about files,
peers, and sync belongs in the engine, so one implementation serves every shell
and the [brief](../brief.md)'s user never meets two behaviors. Swift and Kotlin
can't call Rust directly, so the shells need generated bindings.

## Decision

- The `ffi` crate is the only crate a shell links. It wraps the engine and
  exports its interface with UniFFI's proc macros.
- UniFFI generates each shell's bindings from the compiled `ffi` library. The
  `uniffi-bindgen` crate runs the generator at the same UniFFI version as
  `ffi`.
- Each shell is a self-contained project under `shells/`, and its build
  produces the engine library and bindings it needs. The macOS shell runs
  `build-engine.sh`, and the Android shell's `engine` module runs Gradle tasks.
- The macOS shell links `ffi` as a static library inside an XCFramework, and
  imports the generated Swift as the `SynchronousEngine` module.
- The Android shell packages `ffi` as a shared library for `arm64-v8a` and
  `x86_64`. `cargo-ndk` builds it with the NDK version that the Gradle build
  pins, and the generated Kotlin in `com.craigsloggett.synchronous.engine`
  loads it through JNA.
- The engine owns all state and logic. A shell holds one `Engine` for the life
  of the app, calls its methods, and shows what they return. A shell doesn't
  decide what to sync or when.
- The engine reports changes through callback interfaces that a shell
  implements. The macOS shell moves each callback onto the main actor. The
  Android shell writes each one to a `StateFlow`, and any thread can write to
  one.
- The Android shell excludes its data from cloud backup and from
  device-to-device transfer. A new phone starts as a new device, as
  [ADR-0001](0001-device-identity-and-pairing.md) requires, and no copy of the
  user's keys reaches a cloud service.

## Alternatives Rejected

- A hand-written C interface with a `cbindgen` header: every type that crosses
  needs unsafe glue in Rust and a wrapper in each shell.
- Hand-written JNI through the `jni` crate: every function would need glue on
  both sides, for Android alone. It would save JNA's per-call cost.
- `swift-bridge`: it covers Swift alone, so Android would need a second binding
  layer.
- A background engine process that the app talks to over a local socket: the
  user would have to keep a second process running and couldn't debug it when
  it stopped.
- UniFFI interface definition files: a second copy of the interface that can
  drift from the Rust code.

## Consequences

- UniFFI is MPL-2.0, so `deny.toml` allows that license.
- UniFFI's macros still use `syn` 2, so `deny.toml` skips that duplicate until
  UniFFI moves to `syn` 3.
- A call into the engine copies records and errors, and passes objects as
  reference-counted handles. JNA adds a per-call cost on Android. The interface
  should return a whole result from one call instead of a field per call.
- R8 must keep JNA's classes and the generated Kotlin, so the Android `engine`
  module ships keep rules with it.
- A shell can't build until its bindings exist, so each shell's build starts
  with a Rust build. The Android build compiles the engine once for each ABI.
- The Android shell targets Android 17. Android 17 blocks an app's local network
  traffic until the user grants `ACCESS_LOCAL_NETWORK` at runtime. Discovery and
  sessions ([ADR-0002](0002-local-peer-discovery.md)) need that permission, and
  the system's mDNS picker doesn't fit, since it asks the user to choose a
  device each time.

## Open Questions

- How the macOS shell gets packaged and signed as an app bundle.
- When the Android shell asks for local network access, and what the user sees
  if they decline.
