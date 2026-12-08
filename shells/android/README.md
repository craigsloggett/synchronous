# Android Shell

A Jetpack Compose app that shows the engine's state and passes the user's
actions to it. The `engine` module builds the `ffi` crate for each Android ABI
with `cargo-ndk` and generates the Kotlin bindings with UniFFI, so building the
`app` module builds the Rust code first.

## Build and Run

The build needs JDK 17 or later, the Android SDK with platform 37.1, NDK r30,
`cargo-ndk`, and the Rust standard library for both ABIs. Gradle's wrapper
scripts aren't in the repository yet, so create them once with Gradle 9.9.3
or later.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-ndk --locked
gradle wrapper --gradle-version 9.9.3 \
  --gradle-distribution-sha256-sum 4f2135b741f272acc88c168a52202a0a63fceee0cd61ee753da79694cd2b1e4b
./gradlew installDebug
```

Run `./gradlew spotlessApply` to format the Kotlin code with `ktlint`.
`./gradlew lint` runs Android Lint and fails on any warning.

Android Studio started from the Dock doesn't inherit the shell's `PATH`. If the
build can't find `cargo`, set `synchronous.cargo` in
`~/.gradle/gradle.properties` to the full path of the `cargo` binary.
