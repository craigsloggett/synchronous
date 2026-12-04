#!/bin/sh
#
# Installs a pinned cargo-mutants release on a Linux x86-64 GitHub Actions
# runner for the Test workflow. The archive must match its pinned SHA-256
# checksum, and the binary goes on the PATH of the job's later steps.

set -euf

die() {
  printf '%s\n' "$1" >&2
  exit 1
}

: "${CARGO_MUTANTS_VERSION:?CARGO_MUTANTS_VERSION is required}"
: "${CARGO_MUTANTS_SHA256:?CARGO_MUTANTS_SHA256 is required}"
: "${RUNNER_TEMP:?RUNNER_TEMP is required}"
: "${GITHUB_PATH:?GITHUB_PATH is required}"

for tool in curl sha256sum tar; do
  command -v "${tool}" >/dev/null 2>&1 || die "${tool} is required."
done

release="cargo-mutants-x86_64-unknown-linux-gnu"
archive="${RUNNER_TEMP}/${release}.tar.gz"
bin_dir="${RUNNER_TEMP}/cargo-mutants"

curl -fsSLo "${archive}" "https://github.com/sourcefrog/cargo-mutants/releases/download/v${CARGO_MUTANTS_VERSION}/${release}.tar.gz" ||
  die "Couldn't download cargo-mutants ${CARGO_MUTANTS_VERSION}."
printf '%s  %s\n' "${CARGO_MUTANTS_SHA256}" "${archive}" | sha256sum -c - >/dev/null ||
  die "The cargo-mutants ${CARGO_MUTANTS_VERSION} archive doesn't match CARGO_MUTANTS_SHA256."

mkdir -p "${bin_dir}"
tar -xzf "${archive}" -C "${bin_dir}" cargo-mutants ||
  die "Couldn't extract cargo-mutants ${CARGO_MUTANTS_VERSION}."
printf '%s\n' "${bin_dir}" >>"${GITHUB_PATH}"
