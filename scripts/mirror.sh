#!/usr/bin/env bash
# Writes everything between Rust and Kotlin anew, from the types of rust/phone-core, of the features in rust/phone-all and of the crates
# below them: the schema of the bytes, the code that reads and writes them on both sides, and the types that Kotlin's screens see. To be run after each change of
# a type that crosses. The tool phone-mirror does the most of it, and flatc, the compiler of FlatBuffers, the rest.
#
# scripts/mirror.sh           writes it
# scripts/mirror.sh --check   only says whether it's up to date. It needs no flatc: what that has written is compared by its sums,
#                             which scripts/check.sh does without a compiler, too
# scripts/mirror.sh --pack    writes it into target/mirror.tgz and changes nothing else. For a build server, where the sources can't be
#                             written
# scripts/mirror.sh --unpack  takes over what is in that file, and compiles nothing
#
# The version of flatc is the one of the libraries, in rust/Cargo.toml and gradle/libs.versions.toml. The newest Java library
# decides, because it comes out more rarely than the others. All three change together.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

VERSION=25.2.10
MADE=(
  rust/Cargo.lock
  rust/phone-bytes/Cargo.toml
  rust/phone-flat/bridge.fbs
  rust/phone-bytes/src/generated
  bridge/src/generated/kotlin
  bridge/src/generatedTest/kotlin
)
JAVA=bridge/src/generated/java
RUST=rust/phone-flat/src/generated

# What the sums are about.
written() {
  echo rust/phone-flat/bridge.fbs
  find "$JAVA" "$RUST" -type f | LC_ALL=C sort
}

SUMS=rust/phone-flat/written.sha256
PACKED=target/mirror.tgz

if [ "${1:-}" = --unpack ]; then
  tar -tzf "$PACKED" >/dev/null
  # Emptied first, because a file that isn't made any more would stay.
  rm -rf "${MADE[@]}" "$JAVA" "$RUST" "$SUMS"
  tar -xzf "$PACKED"
  exit 0
fi

work="$(mktemp -d "${TMPDIR:-/tmp}/mirror.XXXXXX")"
trap 'rm -rf "$work"' EXIT

if [ "${1:-}" = --pack ]; then
  # On a server the files have times of their own, and Cargo could take an older phone-mirror for the present one.
  export CARGO_TARGET_DIR="$work/target"
fi
(cd rust && cargo run --locked --quiet --package phone-mirror -- . "$work")
rustfmt --edition 2024 "$work"/rust/phone-bytes/src/generated/*.rs

if [ "${1:-}" = --check ]; then
  for made in "${MADE[@]}"; do
    if ! diff -r "$work/$made" "$made" >"$work/difference"; then
      head -20 "$work/difference"
      echo "a type that crosses to Kotlin has changed: scripts/mirror.sh" >&2
      exit 1
    fi
  done
  shasum -a 256 --check --quiet "$SUMS"
  # A file that isn't made any more has no sum.
  diff <(cut -c67- "$SUMS") <(written)
  echo "everything between Rust and Kotlin is up to date"
  exit 0
fi

case "$(uname)" in
Darwin) archive=Mac.flatc.binary.zip sum=eabd8e8c4d8b9381b7ea4c6324c629f9200d8bb73f94b6b28ef406efc8c06c62 ;;
Linux) archive=Linux.flatc.binary.clang++-18.zip sum=e3f53135eeda08b30730fc3bc457a4e773d7bdebed76245b8effee345fd82673 ;;
*) echo "no flatc for $(uname)" >&2 && exit 1 ;;
esac
tools="target/tools/flatc-$VERSION"
if [ ! -x "$tools/flatc" ]; then
  mkdir -p "$tools"
  if [ ! -f "$tools/$archive" ]; then
    curl -fsSL -o "$tools/$archive" "https://github.com/google/flatbuffers/releases/download/v$VERSION/$archive"
  fi
  echo "$sum  $tools/$archive" | shasum -a 256 -c - >/dev/null
  unzip -qo "$tools/$archive" flatc -d "$tools"
fi
"$tools/flatc" --java -o "$work/$JAVA" "$work/rust/phone-flat/bridge.fbs"
"$tools/flatc" --rust -o "$work/$RUST" "$work/rust/phone-flat/bridge.fbs"

(cd "$work" && written | xargs shasum -a 256 >"$SUMS")

if [ "${1:-}" = --pack ]; then
  tar -czf "$PACKED" -C "$work" "${MADE[@]}" "$JAVA" "$RUST" "$SUMS"
  echo "it's in $PACKED"
  exit 0
fi
for made in "${MADE[@]}" "$JAVA" "$RUST" "$SUMS"; do
  rm -rf "$made"
  mkdir -p "$(dirname "$made")"
  cp -R "$work/$made" "$made"
done
