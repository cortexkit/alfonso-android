#!/usr/bin/env bash
# Plays many more random worlds than the tests do each time: many-worlds.sh <first seed> <how many> [processes]
# For each world that fails it prints what went wrong and what had happened before.
set -uo pipefail
cd "$(dirname "$0")/.."
first="$1" many="$2" at_once="${3:-$(nproc)}"
logs="$(mktemp -d)"
cargo test --locked --release -p phone-chat --no-run 2>&1 | grep -E "^(error|warning: unused)" -A 20
each=$(((many + at_once - 1) / at_once))
# The test ends at the first world that fails. So it begins again behind that one, or the rest would never be played.
play() {
  local from="$1" to="$2" log="$3" run seed
  while [ "$from" -lt "$to" ]; do
    run="$(SEEDS="$from..$to" cargo test --locked --release -p phone-chat random 2>&1)"
    printf '%s\n' "$run" >>"$log"
    seed="$(printf '%s\n' "$run" | sed -n 's/^seed \([0-9]*\) .*/\1/p' | head -n 1)"
    [ -n "$seed" ] || return
    from=$((seed + 1))
  done
}
for nth in $(seq 0 $((at_once - 1))); do
  from=$((first + nth * each))
  play "$from" "$((from + each))" "$logs/$nth" &
done
wait
# The status says whether every world was right.
failed=0
grep -q "^test result: FAILED\|^error" "$logs"/* && failed=1
grep -h "^test result: " "$logs"/* | grep -v " 0 passed; 0 failed"
for log in "$logs"/*; do
  sed -n '/^thread /,/^failures:/p' "$log" | grep -v "^transcript: " | head -n "${LINES_EACH:-60}"
done
# At the very end, because this is what one needs to play a world again: SEEDS=<number> cargo test --release -p phone-chat random
grep -h "^seed " "$logs"/*
exit "$failed"
