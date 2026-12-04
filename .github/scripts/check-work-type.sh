#!/bin/sh
#
# Checks that a pull request changes only the files its work type allows. The
# Work Type workflow runs this script from the base branch, so a pull request
# can't loosen the rules it's checked against.
#
# WORK_TYPES is the work types file, and BASE and HEAD are the commits to
# compare. Standard input holds the pull request's labels, one per line, and
# exactly one of them must name a work type.

set -euf

die() {
  printf '%s\n' "$1" >&2
  exit 1
}

is_allowed() (
  file="${1:?file is required}"
  patterns="$2"

  while IFS= read -r pattern; do
    # shellcheck disable=SC2254 # The pattern is meant to match as a glob.
    case "${file}" in
      ${pattern}) return 0 ;;
    esac
  done <<EOF
${patterns}
EOF
  return 1
)

[ "$#" -eq 3 ] || die "Usage: check-work-type.sh WORK_TYPES BASE HEAD < LABELS"
work_types="$1"
base="$2"
head="$3"

for tool in git yq; do
  command -v "${tool}" >/dev/null 2>&1 || die "${tool} is required."
done

types="$(yq 'keys | .[]' "${work_types}")"

# Each line of TYPES is a separate fixed-string pattern.
work_type="$(grep -Fx -e "${types}" || :)"
[ -n "${work_type}" ] ||
  die "$(printf 'No work type label. Add one of:\n%s' "${types}")"

count="$(printf '%s\n' "${work_type}" | grep -c '')"
[ "${count}" -eq 1 ] ||
  die "$(printf 'More than one work type label:\n%s' "${work_type}")"

paths="$(TYPE="${work_type}" yq '.[strenv(TYPE)].paths[]' "${work_types}")"
patterns="$(printf '%s\n' "${paths}" | sed 's/\*\*/*/g')"

# Git quotes and escapes a non-ASCII file name unless core.quotePath is false,
# and a quoted name doesn't match its pattern.
changed="$(git -c core.quotePath=false diff --name-only --no-renames "${base}...${head}")"
outside="$(
  printf '%s\n' "${changed}" | while IFS= read -r file; do
    [ -n "${file}" ] ||
      continue
    is_allowed "${file}" "${patterns}" ||
      printf '%s\n' "${file}"
  done
)"

[ -z "${outside}" ] ||
  die "$(printf 'Files outside the %s work type:\n%s' "${work_type}" "${outside}")"

printf 'All changed files fit the %s work type.\n' "${work_type}"
