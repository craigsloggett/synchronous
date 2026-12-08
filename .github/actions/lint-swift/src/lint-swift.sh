#!/bin/sh
#
# Lints the Swift code in the working directory for the lint-swift action. It
# installs pinned SwiftFormat and SwiftLint releases, checks each archive against
# its pinned SHA-256 checksum, and runs both tools with the configuration files
# in the working directory. SwiftLint loads SourceKit from the runner's Swift
# toolchain, so the runner image has to provide one.

set -euf

die() {
  printf '%s\n' "$1" >&2
  exit 1
}

# Downloads URL to ARCHIVE and fails unless it matches the SHA256 checksum.
fetch() (
  url="${1:?url is required}"
  sha256="${2:?checksum is required}"
  archive="${3:?archive is required}"

  curl -fsSLo "${archive}" "${url}" || return 1
  printf '%s  %s\n' "${sha256}" "${archive}" | sha256sum -c - >/dev/null
)

# Extracts MEMBER from the zip ARCHIVE into the binary directory as NAME.
extract() (
  archive="${1:?archive is required}"
  member="${2:?archive member is required}"
  name="${3:?binary name is required}"

  unzip -q -o -j "${archive}" "${member}" -d "${bin_dir}" || return 1
  mv "${bin_dir}/${member}" "${bin_dir}/${name}"
  chmod +x "${bin_dir}/${name}"
)

main() {
  : "${SWIFTFORMAT_VERSION:?SWIFTFORMAT_VERSION is required}"
  : "${SWIFTFORMAT_SHA256:?SWIFTFORMAT_SHA256 is required}"
  : "${SWIFTLINT_VERSION:?SWIFTLINT_VERSION is required}"
  : "${SWIFTLINT_SHA256:?SWIFTLINT_SHA256 is required}"
  : "${RUNNER_OS:?RUNNER_OS is required}"
  : "${RUNNER_ARCH:?RUNNER_ARCH is required}"
  : "${RUNNER_TEMP:?RUNNER_TEMP is required}"

  [ "${RUNNER_OS}" = Linux ] || die "lint-swift needs a Linux runner, not ${RUNNER_OS}."
  [ "${RUNNER_ARCH}" = X64 ] || die "lint-swift needs an x86-64 runner, not ${RUNNER_ARCH}."

  for tool in curl sha256sum unzip; do
    command -v "${tool}" >/dev/null 2>&1 || die "${tool} is required."
  done
  command -v swift >/dev/null 2>&1 || die "SwiftLint needs a Swift toolchain on the runner."

  work_dir="$(mktemp -d "${RUNNER_TEMP}/lint-swift.XXXXXX")"
  readonly work_dir
  trap 'rm -rf "${work_dir}"' EXIT INT TERM HUP
  bin_dir="${work_dir}/bin"
  mkdir -p "${bin_dir}"

  fetch "https://github.com/nicklockwood/SwiftFormat/releases/download/${SWIFTFORMAT_VERSION}/swiftformat_linux.zip" \
    "${SWIFTFORMAT_SHA256}" "${work_dir}/swiftformat.zip" ||
    die "SwiftFormat ${SWIFTFORMAT_VERSION} failed to download or doesn't match swiftformat-sha256."
  extract "${work_dir}/swiftformat.zip" swiftformat_linux swiftformat ||
    die "Couldn't extract SwiftFormat ${SWIFTFORMAT_VERSION}."

  fetch "https://github.com/realm/SwiftLint/releases/download/${SWIFTLINT_VERSION}/swiftlint_linux_amd64.zip" \
    "${SWIFTLINT_SHA256}" "${work_dir}/swiftlint.zip" ||
    die "SwiftLint ${SWIFTLINT_VERSION} failed to download or doesn't match swiftlint-sha256."
  extract "${work_dir}/swiftlint.zip" swiftlint-static swiftlint ||
    die "Couldn't extract SwiftLint ${SWIFTLINT_VERSION}."

  "${bin_dir}/swiftformat" --lint . || exit 2
  "${bin_dir}/swiftlint" lint --strict || exit 2
}

main "$@"
