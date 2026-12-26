#!/usr/bin/env bash
# Draws the pictures of the screens anew, and the texts of what TalkBack says beside them. They lie in src/test/pictures of each module,
# and the tests compare each screen with them. Whoever runs this looks at every picture that has changed: git shows them.
#
#   scripts/pictures.sh --pack ui pairing     on a build server: draws those of these modules into target/pictures.tgz
#   scripts/pictures.sh --unpack              here: puts them into the modules, and the ones three times as large into target/pictures/
#
# A picture that no test draws any more is deleted.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

case "${1:-}" in
--pack)
  shift
  source scripts/android-env.sh
  rm -rf target/pictures target/pictures.tgz
  tasks=()
  for module in "$@"; do
    tasks+=(":${module//\//:}:testDebugUnitTest")
    # A build server keeps target/ from one branch to the next, and the pictures of the last one would be packed with those of this one.
    rm -rf "target/gradle/$module/pictures"
  done
  # The tests that compare nothing still have to be right, but the pictures come back also when one of them isn't.
  result=0
  ./gradlew --no-daemon --continue "${tasks[@]}" -Palfonso.pictures=new || result=$?
  for module in "$@"; do
    mkdir -p "target/pictures/$module"
    cp -R "target/gradle/$module/pictures/testDebugUnitTest/." "target/pictures/$module/" || true
  done
  tar -czf target/pictures.tgz -C target pictures
  exit "$result"
  ;;
--unpack)
  rm -rf target/pictures
  tar -xzf target/pictures.tgz -C target
  find target/pictures -type d -name new | while read -r new; do
    module="${new#target/pictures/}"
    module="${module%/new}"
    rm -rf "$module/src/test/pictures"
    mkdir -p "$module/src/test/pictures"
    cp "$new"/* "$module/src/test/pictures/"
    echo "$module: $(find "$module/src/test/pictures" -name '*.png' | wc -l | tr -d ' ') pictures"
  done
  ;;
*)
  sed -n '2,8p' "$0" >&2
  exit 2
  ;;
esac
