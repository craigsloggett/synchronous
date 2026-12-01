#!/bin/sh
#
# Installs a pinned cargo-deny release on a Linux x86-64 GitHub Actions runner
# for the Lint workflow. The archive must match its pinned SHA-256 checksum, and
# the binary goes on the PATH of the job's later steps.

set -euf

die() {
  printf '%s\n' "$1" >&2
  exit 1
}

: "${CARGO_DENY_VERSION:?CARGO_DENY_VERSION is required}"
: "${CARGO_DENY_SHA256:?CARGO_DENY_SHA256 is required}"
: "${RUNNER_TEMP:?RUNNER_TEMP is required}"
: "${GITHUB_PATH:?GITHUB_PATH is required}"

for tool in curl sha256sum tar; do
  command -v "${tool}" >/dev/null 2>&1 || die "${tool} is required."
done

release="cargo-deny-${CARGO_DENY_VERSION}-x86_64-unknown-linux-musl"
archive="${RUNNER_TEMP}/${release}.tar.gz"
bin_dir="${RUNNER_TEMP}/cargo-deny"

curl -fsSLo "${archive}" "https://github.com/EmbarkStudios/cargo-deny/releases/download/${CARGO_DENY_VERSION}/${release}.tar.gz" ||
  die "Couldn't download cargo-deny ${CARGO_DENY_VERSION}."
printf '%s  %s\n' "${CARGO_DENY_SHA256}" "${archive}" | sha256sum -c - >/dev/null ||
  die "The cargo-deny ${CARGO_DENY_VERSION} archive doesn't match CARGO_DENY_SHA256."

mkdir -p "${bin_dir}"
tar -xzf "${archive}" -C "${bin_dir}" --strip-components=1 "${release}/cargo-deny" ||
  die "Couldn't extract cargo-deny ${CARGO_DENY_VERSION}."
printf '%s\n' "${bin_dir}" >>"${GITHUB_PATH}"
