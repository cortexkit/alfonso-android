#!/usr/bin/env bash
# Takes the shared chat rules (the crate `alfonso-chat` of Alfonso for computers) into `rust/vendor/alfonso-chat`, as they
# are in one commit there. The three apps share them, so nothing is ever changed in the copy: a change belongs into the
# original. The copy exists because the newest rules are online there only with the next release. It goes as soon as the crate
# is published.
#
# With it comes the crate that it stands on, the one list of a chat (`occipital-chat-list` of Chat Views), into
# `rust/vendor/occipital-chat-list`, for as long as that isn't published either. Alfonso for computers has a copy of it, too,
# and sometimes a change that its owner hasn't taken over yet. Without a second commit that copy is taken. With one, it comes
# from its own repository. It may be newer there than the one that the rules were written for, if its owner says that nothing
# in its interface has changed.
#
# The third one says what the page of a tool's call shows (`occipital-call-view` of Chat Views), also until it's published. The
# chat takes the words of a call's row from it. It's taken alone, always from its own repository, and has to be at least as
# new as the copy that Alfonso for computers has at that commit: compare `src` there. Its sample calls come along as fixtures of `phone-display`, because our
# pages are made from them, too.
#
#   scripts/take-chat-rules.sh <commit of alfonso-desktop> [<commit of occipital>]
#   scripts/take-chat-rules.sh --pages <commit of occipital>
#
# Both repositories lie beside this one.
set -euo pipefail
cd "$(dirname "$0")/.."

from=../alfonso-desktop
lists=../occipital
to=rust/vendor/alfonso-chat
list=rust/vendor/occipital-chat-list
pages=rust/vendor/occipital-call-view
samples=rust/phone-display/fixtures/occipital-call-view
commit=""
list_commit=""
pages_commit=""
if [ "${1:-}" = --pages ]; then
  pages_commit="$(git -C "$lists" rev-parse --verify "${2:?which commit of occipital?}^{commit}")"
else
  commit="$(git -C "$from" rev-parse --verify "${1:?which commit of alfonso-desktop?}^{commit}")"
  if [ -n "${2:-}" ]; then
    list_commit="$(git -C "$lists" rev-parse --verify "$2^{commit}")"
  fi
fi

# The one that macOS brings along can't read TOML.
for python in python3 python3.14 python3.13 python3.12 python3.11 none; do
  "$python" -c 'import tomllib' 2>/dev/null && break
done
[ "$python" != none ] || { echo "this needs Python 3.11 or newer" >&2; exit 1; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# The tests of these crates stay behind: they read recordings that lie in the other repository, and they run there. With them go the
# lines that name them, and the modules that only tests use, whatever they're called. The compiler passes over such lines, but
# `cargo fmt` looks for the files.
without_tests() {
  find "$@" -name '*tests*' -depth -exec rm -rf {} +
  "$python" - "$@" <<'PYTHON'
import pathlib, re, shutil, sys

line = re.compile(r"^#\[cfg\(test\)\]\n(?:#\[[^\n]*\]\n)*(?:pub(?:\([a-z]+\))? )?mod (\w+);\n", re.M)
for root in sys.argv[1:]:
    for file in list(pathlib.Path(root).rglob("*.rs")):
        if not file.exists():
            continue
        text = file.read_text()
        beside = file.parent if file.name in ("lib.rs", "mod.rs") else file.with_suffix("")
        for name in line.findall(text):
            (beside / f"{name}.rs").unlink(missing_ok=True)
            shutil.rmtree(beside / name, ignore_errors=True)
        file.write_text(line.sub("", text))
PYTHON
  find "$@" -type d -empty -delete
}

# What a crate of Chat Views says about itself stands in its workspace. Outside of it, it has to be in the crate.
#   own_manifest <Cargo.toml of the workspace> <folder of the crate>
own_manifest() {
  "$python" - "$@" <<'PYTHON'
import json, pathlib, re, sys, tomllib

package = tomllib.loads(pathlib.Path(sys.argv[1]).read_text())["workspace"]["package"]
path = pathlib.Path(sys.argv[2]) / "Cargo.toml"
# A text or a list of texts is written in JSON as it is in TOML.
own = lambda its: f"{its[1]} = {json.dumps(package[its[1]], ensure_ascii=False)}"
text = re.sub(r"^(\w+)\.workspace = true$", own, path.read_text(), flags=re.M)
path.write_text("# Taken by scripts/take-chat-rules.sh. Don't change anything in this folder: see there.\n" + text)
PYTHON
}

# The lines that went have left empty ones behind.
formatted() {
  rustfmt --edition "$(sed -n 's/^edition = "\(.*\)"$/\1/p' "$1/Cargo.toml")" "$1/src/lib.rs"
}

# Says from which commit a folder is. A check compares it with the list, so that nobody mends something in the copy.
#   sealed <folder> <commit>
sealed() {
  echo "$2" > "$1/COMMIT"
  (cd "$1" && find . -type f ! -name SHA256SUMS | LC_ALL=C sort | xargs shasum -a 256 > SHA256SUMS)
}

if [ -n "$pages_commit" ]; then
  git -C "$lists" archive "$pages_commit" crates/occipital-call-view Cargo.toml | tar -x -C "$work"
  crate="$work/crates/occipital-call-view"
  rm -rf "$pages" "$samples"
  mkdir -p "$(dirname "$pages")" "$(dirname "$samples")"
  mv "$crate/tests/calls" "$samples"
  rm -rf "$crate/tests"
  without_tests "$crate/src"
  own_manifest "$work/Cargo.toml" "$crate"
  mv "$crate" "$pages"
  formatted "$pages"
  sealed "$pages" "$pages_commit"
  sealed "$samples" "$pages_commit"
  echo "$pages and its samples are at $pages_commit"
  exit 0
fi

git -C "$from" archive "$commit" crates/chat Cargo.toml | tar -x -C "$work"
git -C "$from" show "$commit:LICENSE" > "$work/crates/chat/LICENSE"
if [ -n "$list_commit" ]; then
  git -C "$lists" archive "$list_commit" crates/occipital-chat-list | tar -x -C "$work"
  git -C "$lists" show "$list_commit:Cargo.toml" > "$work/lists.toml"
else
  git -C "$from" archive "$commit" crates/chat-list-draft | tar -x -C "$work"
  mv "$work/crates/chat-list-draft" "$work/crates/occipital-chat-list"
  cp "$work/Cargo.toml" "$work/lists.toml"
  list_commit="$commit of alfonso-desktop"
fi

without_tests "$work/crates/chat/src" "$work/crates/occipital-chat-list/src"

# In the original, the versions stand in the workspace. Outside of it they have to be in the crate itself.
"$python" - "$work" <<'PYTHON'
import pathlib, sys, tomllib

work = pathlib.Path(sys.argv[1])
shared = tomllib.loads((work / "Cargo.toml").read_text())["workspace"]
crate = tomllib.loads((work / "crates/chat/Cargo.toml").read_text())


def value(given):
    if isinstance(given, bool):
        return str(given).lower()
    if isinstance(given, list):
        return "[" + ", ".join(value(each) for each in given) + "]"
    return '"' + given + '"'


def dependency(name, own):
    own = {"version": own} if isinstance(own, str) else dict(own)
    if own.pop("workspace", False):
        base = shared["dependencies"][name]
        base = {"version": base} if isinstance(base, str) else dict(base)
        features = base.get("features", []) + own.pop("features", [])
        own = base | own | ({"features": features} if features else {})
    if own.get("path") == "crates/chat-list-draft":
        own["path"] = "../occipital-chat-list"
    if own.get("path") == "crates/call-view":
        own["path"] = "../occipital-call-view"
    return name + " = { " + ", ".join(f"{key} = {value(each)}" for key, each in own.items()) + " }"


lines = [
    "# Written by scripts/take-chat-rules.sh. Don't change anything in this folder: see there.",
    "[package]",
    'name = "alfonso-chat"',
    f'version = "{crate["package"]["version"]}"',
    f'edition = "{crate["package"]["edition"]}"',
    f'license = "{shared["package"]["license"]}"',
    "publish = false",
    "",
    "[dependencies]",
]
lines += [dependency(name, own) for name, own in sorted(crate["dependencies"].items())]
lines += ["", "[features]"]
lines += [f"{name} = {value(each)}" for name, each in crate.get("features", {}).items()]
(work / "crates/chat/Cargo.toml").write_text("\n".join(lines) + "\n")
PYTHON
# The list of a chat names the versions of its dependencies itself. Only what it says about itself is missing.
own_manifest "$work/lists.toml" "$work/crates/occipital-chat-list"

rm -rf "$to" "$list"
mkdir -p "$(dirname "$to")"
mv "$work/crates/chat" "$to"
mv "$work/crates/occipital-chat-list" "$list"
formatted "$to"
formatted "$list"
rm -rf "$list/tests"
sealed "$to" "$commit"
sealed "$list" "$list_commit"
echo "$to is alfonso-chat at $commit, and $list is at $list_commit"
