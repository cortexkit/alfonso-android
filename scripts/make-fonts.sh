#!/usr/bin/env bash
# Cuts the app's two bundled typefaces out of their full versions.
#
# The full files hold every weight, width and script and weigh 5 MB. The app
# needs one optical size, a few weights and the Latin, Greek and Cyrillic
# letters. Other scripts fall back to the phone's own typeface. Google Sans Flex
# itself has no Greek and no Cyrillic, so small labels in those fall back too.
#
# Needs curl and uv. Run it from the repository's root.
set -euo pipefail

GOOGLE_FONTS=ba5b6e57f9ba58c967fbe54dafb5eaa12fcc77c9
BASE=https://raw.githubusercontent.com/google/fonts/$GOOGLE_FONTS/ofl
OUT=design/src/main/res/font
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

LETTERS=U+0020-024F,U+0259,U+02B0-02FF,U+0300-036F,U+0370-03FF,U+0400-04FF,U+1E00-1EFF,U+2000-206F,U+20A0-20BF,U+2100-2122,U+2190-2193,U+2212
FEATURES=kern,liga,mark,mkmk,ccmp,locl,lnum,tnum

fonttools() { uv run --quiet --with fonttools==4.60.1 "$@"; }

cut_font() { # source path, sha256, output name, axis limits...
  local source=$1 sum=$2 name=$3
  shift 3
  curl -fsSL -g -o "$WORK/full.ttf" "$BASE/$source"
  echo "$sum  $WORK/full.ttf" | shasum -a 256 -c - >/dev/null || {
    echo "unexpected content of $source: $(shasum -a 256 "$WORK/full.ttf")" >&2
    exit 1
  }
  # Both steps keep the old timestamp, so that two runs give the same bytes.
  fonttools fonttools varLib.instancer -q --no-recalc-timestamp "$WORK/full.ttf" "$@" -o "$WORK/axes.ttf"
  fonttools pyftsubset "$WORK/axes.ttf" --unicodes="$LETTERS" --layout-features="$FEATURES" \
    --no-recalc-timestamp --output-file="$OUT/$name"
  echo "$name $(wc -c <"$OUT/$name") bytes"
}

# A Fonso's own words: 17 to 22 sp, regular to semibold.
cut_font 'sourceserif4/SourceSerif4%5Bopsz,wght%5D.ttf' 97b2d4da6e3cb494b5a1e66ae176914d852ccabef49e0c02c0df25f3e39aca0b source_serif.ttf \
  opsz=20 wght=400:600
# Small labels: fully rounded, medium to bold.
cut_font 'googlesansflex/GoogleSansFlex%5BROND,opsz,slnt,wdth,wght%5D.ttf' a9ac770798857d5e8ac593ced42b22e40a7c08cec98319f92b0eccc2783a77ba google_sans_flex_rounded.ttf \
  ROND=100 slnt=0 wdth=100 opsz=14 wght=500:700

curl -fsSL -o design/licenses/SourceSerif4-OFL.txt "$BASE/sourceserif4/OFL.txt"
curl -fsSL -o design/licenses/GoogleSansFlex-OFL.txt "$BASE/googlesansflex/OFL.txt"
