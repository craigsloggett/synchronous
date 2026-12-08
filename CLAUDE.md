# Agent Instructions

Synchronous keeps a person's files in sync across their own devices, with no
accounts, relays, or cloud. It has a Rust engine and thin platform shells.

## Read First

- `docs/brief.md` outlines who the app is for, and the hard lines.
- `docs/glossary.md` defines domain terms. Use them exactly as defined.
- `docs/adr/` state architecture decisions. Only ADRs with `status: accepted`
  are binding. Ignore proposed and superseded ADRs unless a task asks about
  them.
- `factory/work-types.yml` define what each kind of pull request may change.

## Rules

- Every pull request has exactly one work type label. Change only files that
  match its paths.
- If a task needs a domain term that isn't in the glossary, stop and ask.
- If a task conflicts with an accepted ADR, stop and ask instead of working
  around it.
- Take cryptographic algorithms and protocols from the ADRs. Don't pick them.
- Use Conventional Commits for commit messages and pull request titles.

## Tasks

A task is a GitHub issue. The pull request that closes it takes the issue's
work type label.

- If the issue leaves a decision open that no accepted ADR makes, stop and ask.
- Add a crate dependency only when the issue names it.
- Write a new ADR from `docs/adr/template.md` with `status: proposed`. Only the
  maintainer sets `accepted`.
- To change what an accepted ADR decides, write a new ADR that supersedes it.

## Checks

Run these before opening a pull request. CI runs the same checks.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo mutants --workspace
cargo deny check
cargo run --package xtask --locked -- adr
vale --no-global .
rumdl check .
yamllint .
tombi format --check
tombi lint
```

A change under `shells/` also needs its shell's checks. The `Swift` and `Kotlin`
lint jobs run on every pull request. The `macOS` and `Android` build jobs run
when the crates, the Rust toolchain, or that shell changes. The macOS build
needs a full Xcode install. The Android build needs JDK 17, the Android SDK and
NDK, `cargo-ndk`, and the Gradle wrapper scripts.

```sh
(cd shells/macos && swiftformat --lint . && swiftlint lint --strict)
shells/macos/build-engine.sh
swift build --package-path shells/macos
(cd shells/android && ./gradlew spotlessCheck lint assembleDebug assembleRelease)
```

## Current State

The repository holds specs, lint gates, a Cargo workspace, and two shells.
The workspace members are `xtask` and every crate under `crates/`. Those are the
`engine` and `sim` libraries, the `cli` binary, the `ffi` library that exports
the engine to the shells, and the `uniffi-bindgen` binary that generates the
shells' bindings. The crates are stubs, and the workspace doesn't contain any
product code yet. `xtask` checks the ADRs' status, structure, and supersession
links. A new crate under `crates/` joins the workspace without a change to
`Cargo.toml`.

Each shell under `shells/` is a self-contained project that its platform's IDE
opens, with its own lint configuration and ignore rules. `shells/macos/` is a
SwiftUI app built with SwiftPM. Its `build-engine.sh` compiles the `ffi` crate
and generates the Swift bindings the app imports as `SynchronousEngine`.
`shells/android/` is a Jetpack Compose app built with Gradle. Its `engine`
module compiles the `ffi` crate with `cargo-ndk` and generates the Kotlin
bindings in `com.craigsloggett.synchronous.engine`.

Pull requests must pass the `Format`, `Clippy`, `Dependencies`, `Test`,
`Mutants`, `ADRs`, and `TOML` checks, and `deny.toml` bans the crates ADR-0003
rules out.
