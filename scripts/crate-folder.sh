#!/usr/bin/env bash
# Says where Cargo has the sources of a crate of rust/. For one from the repository of the shared rules that's another folder on each
# computer.
#
# scripts/crate-folder.sh phone-signed
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../rust"
cargo metadata --locked --format-version 1 | python3 -c '
import json, os, sys

folders = [os.path.dirname(its["manifest_path"]) for its in json.load(sys.stdin)["packages"] if its["name"] == sys.argv[1]]
if len(folders) != 1:
    sys.exit(f"Cargo knows {len(folders)} crates with the name {sys.argv[1]}")
print(folders[0])
' "$1"
