#!/usr/bin/env bash
# Builds phone-probe, the app without its screens, as one file for Ubuntu 24.04 on x64, with its SHA-256 beside it. What the program
# does stands in rust/phone-probe/README.md.
#
# To be run on a build server, which gives back these two files:
#
#   target/probe/phone-probe
#   target/probe/phone-probe.sha256
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

# The C library of Ubuntu 24.04. A program that was linked with a newer one starts there only when it uses nothing newer.
newest=2.39

if [ "$(uname -sm)" != "Linux x86_64" ]; then
  echo "scripts/build-probe.sh needs a build server: x64 Linux" >&2
  exit 1
fi

# Only the program itself is built, without the fakes of its tests.
(cd rust && cargo build --locked --release -p phone-probe --bin phone-probe)
# A build server puts Cargo's folder somewhere else than a laptop does.
built="$(cd rust && cargo metadata --locked --no-deps --format-version 1 | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')"
mkdir -p target/probe
# The profile for releases keeps the names of all functions for the app's crash reports. Here they would only make the file several times
# as large.
strip --strip-all -o target/probe/phone-probe "$built/release/phone-probe"
chmod 755 target/probe/phone-probe
cd target/probe

used="$(objdump -T phone-probe | grep -oE 'GLIBC_[0-9.]+' | cut -d_ -f2 | sort -Vu | tail -n 1)"
if [ "$(printf '%s\n' "$used" "$newest" | sort -V | tail -n 1)" != "$newest" ]; then
  echo "the program needs glibc $used, and Ubuntu 24.04 has $newest" >&2
  exit 1
fi
loader="$(readelf -l phone-probe | sed -n 's/.*interpreter: \(.*\)]/\1/p')"
if [ "$loader" != /lib64/ld-linux-x86-64.so.2 ]; then
  echo "the program wants to be started by $loader, which Ubuntu doesn't have" >&2
  exit 1
fi
libraries="$(objdump -p phone-probe | awk '$1 == "NEEDED" { print $2 }' | LC_ALL=C sort)"
if others="$(grep -vE '^(ld-linux-x86-64|libc|libdl|libgcc_s|libm|libpthread|librt)\.so\.[0-9]+$' <<<"$libraries")"; then
  echo "the program needs libraries that an empty Ubuntu may not have: $others" >&2
  exit 1
fi

# It starts, and says how it's used.
status=0
./phone-probe --help 2>/dev/null || status=$?
if [ "$status" != 2 ]; then
  echo "the program doesn't start here" >&2
  exit 1
fi

sha256sum phone-probe >phone-probe.sha256
echo "glibc $used, $(wc -c <phone-probe) bytes, sha256 $(cut -d' ' -f1 phone-probe.sha256)"
