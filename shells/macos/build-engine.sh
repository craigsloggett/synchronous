#!/bin/sh
#
# Builds the engine for the macOS shell. The Rust crate that exports the engine
# compiles to a static library for this Mac, UniFFI generates the Swift bindings
# from it, and the library and its C header go into an XCFramework. SwiftPM
# reads both from the Generated directory, so run this script before the first
# Swift build and after any change to the Rust code.

set -euf

module="SynchronousEngine"
library="libsynchronous.a"

die() {
  printf '%s\n' "$1" >&2
  exit 1
}

# Prints the Apple name of the architecture the Rust compiler builds for, or
# fails when the Rust toolchain doesn't target macOS.
architecture() (
  host="$(rustc -vV | sed -n 's/^host: //p')"

  case "${host}" in
    aarch64-apple-darwin) printf '%s\n' "arm64" ;;
    x86_64-apple-darwin) printf '%s\n' "x86_64" ;;
    *) return 1 ;;
  esac
)

# Prints the Cargo target directory, wherever the environment or a Cargo config
# puts it.
target_directory() (
  cargo metadata --format-version 1 --no-deps --locked |
    sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p'
)

# Prints the Info.plist of an XCFramework that holds one macOS static library.
# Xcode can create the same file, but this script also runs with only the
# Command Line Tools installed.
info_plist() (
  arch="${1:?architecture is required}"

  cat <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>AvailableLibraries</key>
  <array>
    <dict>
      <key>BinaryPath</key>
      <string>${library}</string>
      <key>HeadersPath</key>
      <string>Headers</string>
      <key>LibraryIdentifier</key>
      <string>macos-${arch}</string>
      <key>LibraryPath</key>
      <string>${library}</string>
      <key>SupportedArchitectures</key>
      <array>
        <string>${arch}</string>
      </array>
      <key>SupportedPlatform</key>
      <string>macos</string>
    </dict>
  </array>
  <key>CFBundlePackageType</key>
  <string>XFWK</string>
  <key>XCFrameworkFormatVersion</key>
  <string>1.0</string>
</dict>
</plist>
EOF
)

# Moves the generated bindings out of BINDINGS and the static library from
# BUILT into OUT, laid out the way Package.swift expects.
assemble() (
  bindings="${1:?bindings directory is required}"
  built="${2:?built library is required}"
  out="${3:?output directory is required}"

  arch="$(architecture)"
  framework="${out}/${module}FFI.xcframework"
  slice="${framework}/macos-${arch}"

  mkdir -p "${slice}/Headers" "${out}/${module}"
  cp "${built}" "${slice}/${library}"
  mv "${bindings}/${module}FFI.h" "${slice}/Headers/"
  mv "${bindings}/${module}FFI.modulemap" "${slice}/Headers/module.modulemap"
  mv "${bindings}/${module}.swift" "${out}/${module}/"
  info_plist "${arch}" >"${framework}/Info.plist"

  rmdir "${bindings}" ||
    die "uniffi-bindgen wrote files that ${0##*/} doesn't place in ${bindings}."
)

main() {
  for tool in cargo rustc sed; do
    command -v "${tool}" >/dev/null 2>&1 || die "${tool} is required."
  done

  shell_dir="$(CDPATH='' cd -- "$(dirname -- "$0")" && pwd)"
  generated="${shell_dir}/Generated"
  cd -- "${shell_dir}/../.."

  architecture >/dev/null ||
    die "The macOS shell needs a Rust toolchain that builds for macOS."

  cargo build --package ffi --lib --release --locked ||
    die "Couldn't build the ffi crate."
  built="$(target_directory)/release/${library}"

  staging="$(mktemp -d "${generated}.XXXXXX")"
  readonly staging
  trap 'rm -rf "${staging}"' EXIT INT TERM HUP

  cargo run --package uniffi-bindgen --release --locked --quiet -- \
    generate --library "${built}" --language swift --out-dir "${staging}/bindings" ||
    die "Couldn't generate the Swift bindings."
  assemble "${staging}/bindings" "${built}" "${staging}"

  rm -rf "${generated}"
  mv "${staging}" "${generated}"
}

main "$@"
