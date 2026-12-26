#!/usr/bin/env bash
# Take the iPhone's demo world without changing any of its files.
# Usage: scripts/take-demo-world.sh <tag> (alfonso-ios lives beside this repository by default).
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

if [ "$#" -ne 1 ]; then
  echo 'usage: scripts/take-demo-world.sh <tag>' >&2
  exit 2
fi
from="${ALFONSO_IOS_REPO:-../alfonso-ios}"
commit="$(git -C "$from" rev-parse --verify "refs/tags/$1^{commit}")"
to=rust/phone-demo/alfonso

mkdir -p target
work="$(mktemp -d "$PWD/target/take-demo-world.XXXXXX")"
trap 'rm -rf "$work"' EXIT
git -C "$from" archive "$commit" demo-world | tar -xf - -C "$work"

cmp rust/phone-demo/FORMAT.md "$work/demo-world/README.md"
diff -qr rust/phone-demo/check "$work/demo-world/check"
(
  cd "$work/demo-world/alfonso"
  # The upstream list also covers the generator. Check it here; Android only needs the generated data.
  shasum -a 256 --check --quiet SHA256SUMS
  diff <(cut -c67- SHA256SUMS | grep -Fxv ../make-world.py) \
    <(find . -type f ! -path './SHA256SUMS' ! -path './README.md' | LC_ALL=C sort | cut -c3-)
)

rm -rf "$to"
mv "$work/demo-world/alfonso" "$to"
# Keep the untouched manifest and the separately written README under the same copy check as the data.
shasum -a 256 "$to/SHA256SUMS" "$to/README.md" > rust/phone-demo/alfonso.sha256
echo "$to is $1 at $commit"
