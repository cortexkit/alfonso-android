#!/usr/bin/env python3
"""The receipt of a release build: its number, its commit, and the digest of all that went in and came out.

scripts/build-release.sh calls this. scripts/compare-builds.py reads the receipts of two builds.

    receipt.py paths <metadata.json> <repository>    refuse a library that lies outside of the repository
    receipt.py order <from.zip> <to.zip>             the same files, sorted by their names
    receipt.py write <folder> --number ...           write receipt.json beside the results
"""
import argparse
import json
import platform
import struct
import sys
import uuid
from datetime import datetime, timezone
from pathlib import Path

# A folder of compiled files beside the scripts would count as a change that isn't committed.
sys.dont_write_bytecode = True

from package_parts import digest

# Each of them pins something that goes into the app.
LOCKS = (
    "rust/Cargo.lock",
    "rust/rust-toolchain.toml",
    "diagram/rust/Cargo.lock",
    "diagram/rust/rust-toolchain.toml",
    "app/gradle.lockfile",
    "gradle/verification-metadata.xml",
    "gradle/wrapper/gradle-wrapper.properties",
    "gradle/wrapper/gradle-wrapper.jar",
)


def outside(metadata, repository):
    """The crates that lie on this computer and not in the repository. Cargo.lock says nothing of what is in them."""
    root = Path(repository).resolve()
    local = [package for package in metadata["packages"] if package["source"] is None]
    if not local:
        raise SystemExit("receipt: Cargo names no crate of this repository, so nothing was checked")
    return [
        f"{package['name']} in {Path(package['manifest_path']).parent}"
        for package in local
        if root not in Path(package["manifest_path"]).resolve().parents
    ]


def copied_parts(source):
    """The digest of each part in rust/vendor, over the names and the contents of all its files."""
    parts = {}
    for folder in sorted((source / "rust/vendor").iterdir()):
        if not folder.is_dir():
            raise SystemExit(f"receipt: {folder.name} in rust/vendor isn't a folder")
        files = sorted(path for path in folder.rglob("*") if path.is_file())
        lines = "".join(f"{digest(path.read_bytes())}  {path.relative_to(folder).as_posix()}\n" for path in files)
        origin = folder / "COMMIT"
        parts[folder.name] = {"sha256": digest(lines.encode()), "files": len(files), "commit": origin.read_text().strip() if origin.exists() else None}
    return parts


def in_order(packed):
    """A ZIP with its files sorted by name. Nothing is packed anew, so another version of the packer can't change a byte.

    The Android plugin takes the symbols of the native library into the bundle in the order in which several threads have
    written them to the storage. So two builds of the same sources differ now and then.
    """
    end = len(packed) - 22
    if packed[end:end + 4] != b"PK\5\6":
        raise SystemExit("receipt: this ZIP has a comment or is damaged")
    count, _, start = struct.unpack_from("<HII", packed, end + 10)
    if count == 0xFFFF or start == 0xFFFFFFFF:
        raise SystemExit("receipt: this ZIP is larger than this program knows")
    entries, at = [], start
    for _ in range(count):
        if packed[at:at + 4] != b"PK\1\2":
            raise SystemExit("receipt: the list of files in this ZIP is damaged")
        length = 46 + sum(struct.unpack_from("<HHH", packed, at + 28))
        name = packed[at + 46:at + 46 + struct.unpack_from("<H", packed, at + 28)[0]]
        entries.append((struct.unpack_from("<I", packed, at + 42)[0], name, packed[at:at + length]))
        at += length
    # Each file goes along with its own header and whatever stands behind it, up to the next one.
    entries.sort()
    if at != end or not entries or entries[0][0] != 0 or len({name for _, name, _ in entries}) != count:
        raise SystemExit("receipt: this ZIP has bytes that belong to no file, or a file twice")
    borders = [place for place, _, _ in entries] + [start]
    parts = sorted((name, packed[place:after], listed) for (place, name, listed), after in zip(entries, borders[1:]))
    files, listing = b"", b""
    for _, content, listed in parts:
        listing += listed[:42] + struct.pack("<I", len(files)) + listed[46:]
        files += content
    return files + listing + packed[end:end + 16] + struct.pack("<I", len(files)) + packed[end + 20:]


def write(options):
    folder, source = Path(options.folder_of_results), Path(options.source)
    results = {path.name: path.read_bytes() for path in sorted(folder.iterdir())}
    if not results:
        raise SystemExit("receipt: there are no results")
    said = json.loads(Path(options.said).read_text())["elements"]
    if [element["versionCode"] for element in said] != [options.number]:
        raise SystemExit(f"receipt: the package says number {[element['versionCode'] for element in said]} and not {options.number}")
    receipt = {
        "number": options.number,
        "version": said[0]["versionName"],
        "commit": options.commit,
        "files": {name: {"sha256": digest(content), "bytes": len(content)} for name, content in results.items()},
        "vendor": copied_parts(source),
        "locks": {name: digest((source / name).read_bytes()) for name in LOCKS},
        "tools": dict(tool.split("=", 1) for tool in options.tool),
        "build": {
            # Tells two builds apart from one that is compared with itself.
            "id": str(uuid.uuid4()),
            "machine": platform.node(),
            "folder": options.folder,
            "began": options.began,
            "ended": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        },
    }
    empty = [name for name, value in receipt["tools"].items() if not value]
    if empty:
        raise SystemExit(f"receipt: no version found for {', '.join(empty)}")
    text = json.dumps(receipt, indent=2, sort_keys=True) + "\n"
    (folder / "receipt.json").write_text(text)
    print(text, end="")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    paths = commands.add_parser("paths")
    paths.add_argument("metadata")
    paths.add_argument("repository")
    ordering = commands.add_parser("order")
    ordering.add_argument("source")
    ordering.add_argument("result")
    writing = commands.add_parser("write")
    writing.add_argument("folder_of_results")
    writing.add_argument("--number", type=int, required=True)
    for name in ("commit", "source", "began", "folder", "said"):
        writing.add_argument(f"--{name}", required=True)
    writing.add_argument("--tool", action="append", default=[], metavar="NAME=VERSION")
    options = parser.parse_args()
    if options.command == "write":
        return write(options)
    if options.command == "order":
        Path(options.result).write_bytes(in_order(Path(options.source).read_bytes()))
        return None
    found = outside(json.loads(Path(options.metadata).read_text()), options.repository)
    if found:
        raise SystemExit("receipt: these crates lie outside of the repository, and no lock file pins them:\n  " + "\n  ".join(found))


if __name__ == "__main__":
    sys.exit(main())
