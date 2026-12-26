#!/usr/bin/env bash
# Builds a release from the commit that is checked out: the bundle for Google and the package for all processors, both
# unsigned, with what is needed to read a crash report, and a receipt of everything that went in.
#
#   scripts/build-release.sh <number>        the result lies in target/release/<number>/
#
# Nothing from an earlier build is used: the sources are cloned into a new folder below $TMPDIR, and Gradle and Cargo begin
# with empty stores there, so all libraries are downloaded and compared with their checksums again. That is the point. Only
# a result that a second machine has made just the same may be signed (scripts/compare-builds.py), and a mistake that both
# took from an old cache would look right.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

fail() {
  echo "build-release: $*" >&2
  exit 1
}

[ $# = 1 ] || fail "the only argument is the number of the release"
number="$1"
[[ "$number" =~ ^[1-9][0-9]{0,8}$ ]] || fail "\"$number\" is no number for a release"
# Every build without a number has 1, so that one could never be told from a release.
[ "$number" -ge 2 ] || fail "releases begin with 2, because every ordinary build has the number 1"

if [ -n "$(git status --porcelain)" ]; then
  git status --short >&2
  fail "these changes aren't committed, so no commit would name what is built"
fi
commit="$(git rev-parse HEAD)"

# Android and Google refuse every number below one that was used, for good. So a slip like 200 for 20 must not get out.
last="$(git tag --list 'play-*' | sed -n 's/^play-\([1-9][0-9]*\)$/\1/p' | grep -vx "$number" | sort -n | tail -n 1 || true)"
if [ -z "$last" ]; then
  echo "no tag of another release (play-<number>) is here, so NOBODY HAS CHECKED that $number is the next one"
elif [ "$number" != $((last + 1)) ]; then
  fail "the last release was $last, so the next one is $((last + 1)) and not $number"
fi
if tagged="$(git rev-parse --verify --quiet "refs/tags/play-$number^{commit}")" && [ "$tagged" != "$commit" ]; then
  fail "play-$number is already another commit: $tagged"
fi

result="$PWD/target/release/$number"
[ ! -e "$result" ] || fail "$result is there already"

source scripts/android-env.sh
sdk="$(cd "$ANDROID_HOME" && pwd -P)"
ndk="$sdk/ndk/$ANDROID_NDK_VERSION"
[ -d "$ndk" ] || fail "the NDK $ANDROID_NDK_VERSION isn't in $sdk"
compilers=("$ndk"/toolchains/llvm/prebuilt/*)
[ ${#compilers[@]} = 1 ] || fail "expected one compiler in the NDK, found: ${compilers[*]}"
[ -n "${JAVA_HOME:-}" ] || fail "JAVA_HOME isn't set"
cargo="$(command -v cargo)" || fail "there is no cargo"

umask 022
work="$(mktemp -d "${TMPDIR:-/tmp}/alfonso-release.XXXXXX")"
work="$(cd "$work" && pwd -P)"
trap 'chmod -R u+w "$work" 2>/dev/null || true; rm -rf "$work"' EXIT
mkdir "$work/home" "$work/tmp" "$work/cargo-home" "$work/result"
began="$(date -u +%Y-%m-%dT%H:%M:%SZ)"

# Another account may own the folder of a build server's checkout, and git then refuses to clone it.
GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0='*' git clone --quiet --no-local --no-checkout . "$work/alfonso"
git -C "$work/alfonso" -c advice.detachedHead=false checkout --quiet "$commit"

c_paths="-ffile-prefix-map=$work=/build -ffile-prefix-map=$ndk=/ndk -ffile-prefix-map=${compilers[0]}=/ndk/llvm"

# Only these variables reach the tools. A flag, a wrapper or a cache from somebody's shell would change the result or feed
# it with old parts.
clean=(env -i
  "PATH=$(dirname "$cargo"):$JAVA_HOME/bin:/usr/bin:/bin:/usr/sbin:/sbin"
  "HOME=$work/home" "TMPDIR=$work/tmp" LANG=C.UTF-8 TZ=UTC
  "JAVA_HOME=$JAVA_HOME" "ANDROID_HOME=$sdk" "ANDROID_NDK_HOME=$ndk"
  "RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}" RUSTUP_AUTO_INSTALL=0
  "GRADLE_USER_HOME=$work/gradle-home" "CARGO_HOME=$work/cargo-home"
  "CARGO_TARGET_DIR=$work/cargo-target" "CARGO_BUILD_BUILD_DIR=$work/cargo-target" CARGO_INCREMENTAL=0
  RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER=
  # The C compiler writes the names of its files into the code and into what debuggers read. The folder of the compiler has
  # the name of the system it runs on. The last rule that fits counts.
  "TARGET_CFLAGS=$c_paths" "TARGET_CXXFLAGS=$c_paths")

in_rust() { (cd "$work/alfonso/rust" && "${clean[@]}" "$@"); }

# Rust writes the names of its files into the code, too: a panic says where it happened. `target.<cfg>` is joined with the
# flags that Gradle gives for each processor. RUSTFLAGS would replace them.
sysroot="$(in_rust rustc --print sysroot)" || fail "the Rust of rust/rust-toolchain.toml isn't installed here"
hash="$(in_rust rustc --version --verbose | sed -n 's/^commit-hash: //p')"
cat >"$work/cargo-home/config.toml" <<CONFIG
[target.'cfg(target_os = "android")']
rustflags = [
  "--remap-path-prefix=$work=/build",
  "--remap-path-prefix=$sysroot/lib/rustlib/src/rust=/rustc/$hash",
]
CONFIG

for workspace in rust diagram/rust; do
  (cd "$work/alfonso/$workspace" && "${clean[@]}" cargo metadata --locked --format-version 1) >"$work/metadata.json" ||
    fail "Cargo can't read the workspace as $workspace/Cargo.lock pins it"
  python3 scripts/receipt.py paths "$work/metadata.json" "$work/alfonso"
done

(cd "$work/alfonso" && "${clean[@]}" ./gradlew --no-daemon --no-build-cache --no-configuration-cache --console=plain \
  "-Palfonso.number=$number" :app:bundleRelease :app:assembleRelease)

outputs="$work/alfonso/target/gradle/app/outputs"
only() { # the one file that fits a pattern
  local files=("$@")
  [ ${#files[@]} = 1 ] && [ -f "${files[0]}" ] || fail "expected one file, found: ${files[*]}"
  echo "${files[0]}"
}
package="$(only "$outputs"/apk/release/*.apk)"
bundle="$(only "$outputs"/bundle/release/*.aab)"
cp "$package" "$work/result/alfonso-$number.apk"
# The threads of the Android plugin decide in which order the symbols get into these two.
python3 scripts/receipt.py order "$bundle" "$work/result/alfonso-$number.aab"
cp "$outputs/mapping/release/mapping.txt" "$work/result/mapping.txt"
symbols="$outputs/native-debug-symbols/release/native-debug-symbols.zip"
if [ -f "$symbols" ]; then
  python3 scripts/receipt.py order "$symbols" "$work/result/symbols.zip"
elif [ -d rust/phone-jni ]; then
  fail "the symbols of the native library are missing, so nobody could read a crash report"
else
  echo "no symbols: this app has only native libraries of others, and those come without any"
fi

python3 scripts/receipt.py write "$work/result" \
  --number "$number" --commit "$commit" --source "$work/alfonso" --began "$began" --folder "$work" \
  --said "$outputs/apk/release/output-metadata.json" \
  --tool "rust=$(in_rust rustc --version)" \
  --tool "java=$("$JAVA_HOME/bin/java" -version 2>&1 | sed -n 2p)" \
  --tool "ndk=$(sed -n 's/^Pkg.Revision *= *//p' "$ndk/source.properties")" \
  --tool "system=$(uname -srm)"

mkdir -p "$(dirname "$result")"
mv "$work/result" "$result"
echo "release $number of $commit lies in target/release/$number"
