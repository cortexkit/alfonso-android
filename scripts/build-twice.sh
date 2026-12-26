#!/usr/bin/env bash
# Builds the same release twice on this computer, in two folders with names of different length, and compares the results.
#
#   scripts/build-twice.sh <number>
#
# It shows that no folder, time or random name gets into the app. It doesn't replace the second machine of a release: both
# builds here have the same tools, and would be wrong together.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

number="${1:?which number?}"
places="$(mktemp -d "${TMPDIR:-/tmp}/twice.XXXXXX")"
trap 'rm -rf "$places"' EXIT
other="$places/and/a/folder/with/a/much/longer/name"
mkdir -p "$places/a" "$other"

[ ! -e "target/release/$number-again" ] || { echo "target/release/$number-again is there already" >&2; exit 1; }
TMPDIR="$places/a" scripts/build-release.sh "$number"
mv "target/release/$number" "target/release/$number-again"
TMPDIR="$other" scripts/build-release.sh "$number"
scripts/compare-builds.py "target/release/$number-again" "target/release/$number"
