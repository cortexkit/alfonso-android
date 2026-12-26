#!/usr/bin/env python3
"""Compares two builds of the same commit byte by byte, and names what differs.

Everything that is signed with the app's key counts as genuine, for good. So a release is built on two machines that have
nothing in common, and only what both have made the same way is signed.

    scripts/compare-builds.py <folder> <folder>    two results of scripts/build-release.sh
    scripts/compare-builds.py <file> <file>        two packages, libraries or other files

Inside a ZIP, an APK or a bundle, the order of the files, their times and the way they are packed count as differences
too. For a native library the section is named, for a DEX file the class.

Exit 0: equal. 1: different. 2: it couldn't be compared, which is never the same as equal.
"""
import io
import json
import sys
import zipfile
from pathlib import Path

# A folder of compiled files beside the scripts would count as a change that isn't committed.
sys.dont_write_bytecode = True

from package_parts import Dex, Library, NameMap, Unreadable, digest, java_name

RECEIPT = "receipt.json"
# What a receipt says about the machine and not about the result. It may differ, and is said.
ABOUT_THE_MACHINE = ("build", "tools")
# How many classes or methods are named before the rest is only counted.
MOST_NAMES = 40


class CannotCompare(Exception):
    pass


def first_difference(a, b):
    """Where two contents part, and what stands there."""
    at = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
    def shown(data):
        piece = data[max(0, at - 24):at + 40]
        return "".join(chr(byte) if 32 <= byte < 127 else "." for byte in piece)
    return f"from byte {at} on ({len(a)} and {len(b)} bytes): \"{shown(a)}\" and \"{shown(b)}\""


def in_library(a, b):
    one, two = Library(a), Library(b)
    found = []
    first, second = ({name: content for name, _, content in library.sections} for library in (one, two))
    for name in [*first, *(name for name in second if name not in first)]:
        if name not in second or name not in first:
            found.append(f"section {name} is only in the {'first' if name in first else 'second'}")
        elif first[name] != second[name]:
            found.append(f"section {name} differs {first_difference(first[name], second[name])}")
    return found


def in_dex(a, b, names):
    one, two = Dex(a), Dex(b)

    def said(name):
        short = java_name(name)
        full = names.get(short)
        return f"{short} ({full})" if full and full != short else short

    found = []
    for name in sorted({*one.classes, *two.classes}):
        if name not in one.classes or name not in two.classes:
            found.append(f"class {said(name)} is only in the {'first' if name in one.classes else 'second'}")
        elif one.classes[name][0] != two.classes[name][0]:
            first, second = one.classes[name][1], two.classes[name][1]
            methods = sorted(method for method in {*first, *second} if first.get(method) != second.get(method))
            where = ", in " + ", ".join(methods[:3]) + (f" and {len(methods) - 3} more" if len(methods) > 3 else "") if methods else ""
            found.append(f"class {said(name)} differs{where}")
    if list(one.classes) != list(two.classes) and set(one.classes) == set(two.classes):
        found.append("the classes stand in another order")
    texts = sorted({*one.strings} ^ {*two.strings})
    if texts:
        found.append(f"texts that only one of them has: {', '.join(repr(text)[:160] for text in texts[:4])}" + (f" and {len(texts) - 4} more" if len(texts) > 4 else ""))
    if not found:
        # What belongs to no class: the part of the file in which the first different byte lies.
        at = next((i for i, (x, y) in enumerate(zip(a[32:], b[32:]), 32) if x != y), 0)
        part = max((part for part in one.parts if part[1] <= at), key=lambda part: part[1])[0]
        found.append(f"no class differs, but the part \"{part}\" does")
    return found


def in_zip(a, b, names):
    first, second = (zipfile.ZipFile(io.BytesIO(data)) for data in (a, b))
    names = {**names, **names_in(first)}
    found = []
    lists = [[entry.filename for entry in zipped.infolist()] for zipped in (first, second)]
    for zipped, listed in zip((first, second), lists):
        twice = sorted({name for name in listed if listed.count(name) > 1})
        if twice:
            # Android and other programs may each take another one of the two.
            raise CannotCompare(f"a ZIP has two files with the same name: {', '.join(twice)}")
    for name in sorted({*lists[0]} ^ {*lists[1]}):
        found.append(f"{name}: only in the {'first' if name in lists[0] else 'second'}")
    both = [name for name in lists[0] if name in set(lists[1])]
    for what, key in (("the files", lambda entry: entry.header_offset), ("the list of the files", None)):
        orders = []
        for zipped in (first, second):
            entries = sorted(zipped.infolist(), key=key) if key else zipped.infolist()
            orders.append([entry.filename for entry in entries if entry.filename in set(both)])
        if orders[0] != orders[1]:
            one, two = next(pair for pair in zip(*orders) if pair[0] != pair[1])
            found.append(f"{what}: in another order, first {one} and {two}")
    for name in both:
        one, two = first.getinfo(name), second.getinfo(name)
        contents = first.read(one), second.read(two)
        found += [f"{name}: {line}" for line in differences(name, *contents, names)]
        packed = [raw(data, entry) for data, entry in ((a, one), (b, two))]
        if contents[0] == contents[1] and packed[0] != packed[1] and one.compress_type == two.compress_type:
            found.append(f"{name}: the same content, but packed in another way")
        for attribute, word in (("date_time", "time"), ("compress_type", "way of packing"), ("extra", "extra bytes"), ("comment", "comment"),
                                ("external_attr", "rights"), ("flag_bits", "flags"), ("create_version", "version"), ("create_system", "system")):
            values = getattr(one, attribute), getattr(two, attribute)
            if values[0] != values[1]:
                found.append(f"{name}: another {word}: {values[0]} and {values[1]}")
    return found


def raw(data, entry):
    """The bytes of a file as they lie in the ZIP."""
    start = entry.header_offset + 30
    start += int.from_bytes(data[start - 4:start - 2], "little") + int.from_bytes(data[start - 2:start], "little")
    return data[start:start + entry.compress_size]


def names_in(zipped):
    """The real names of the classes, if a bundle brings the map of the shrinker along."""
    inside = "BUNDLE-METADATA/com.android.tools.build.obfuscation/proguard.map"
    return NameMap(zipped.read(inside).decode()).classes if inside in zipped.namelist() else {}


def differences(name, a, b, names):
    """One line for each thing that differs. It's never empty when the bytes differ."""
    if a == b:
        return []
    found = []
    try:
        if a[:4] == b[:4] == b"PK\x03\x04":
            found = in_zip(a, b, names)
        elif a[:4] == b[:4] == b"\x7fELF":
            found = in_library(a, b)
        elif a[:4] == b[:4] == b"dex\n":
            found = in_dex(a, b, names)
            if len(found) > MOST_NAMES:
                found = [*found[:MOST_NAMES], f"and {len(found) - MOST_NAMES} more in this file"]
    except (Unreadable, zipfile.BadZipFile) as error:
        found = [f"one of them can't be taken apart: {error}"]
    return found or [f"differs {first_difference(a, b)}"]


def build_of(folder):
    """The files of one build, after they were compared with its own receipt."""
    try:
        receipt = json.loads((folder / RECEIPT).read_text())
        files = receipt["files"]
        receipt["build"]["id"]
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise CannotCompare(f"{folder} has no receipt of a build: {type(error).__name__} {error}") from error
    there = {path.relative_to(folder).as_posix(): path for path in sorted(folder.rglob("*")) if path.is_file()}
    there.pop(RECEIPT)
    if not files:
        raise CannotCompare(f"the receipt in {folder} names no file")
    if set(files) != set(there):
        raise CannotCompare(f"{folder} doesn't hold what its receipt names: {', '.join(sorted(set(files) ^ set(there)))}")
    for name, path in there.items():
        if digest(path.read_bytes()) != files[name]["sha256"]:
            raise CannotCompare(f"{path} isn't the file that the receipt names")
    return receipt, there


def compare_receipts(one, two):
    found = []
    for key in sorted({*one, *two} - {"files", *ABOUT_THE_MACHINE}):
        if one.get(key) == two.get(key):
            continue
        if isinstance(one.get(key), dict) and isinstance(two.get(key), dict):
            parts = [part for part in sorted({*one[key], *two[key]}) if one[key].get(part) != two[key].get(part)]
            found += [f"{RECEIPT}: {key}, {part}: {one[key].get(part)} and {two[key].get(part)}" for part in parts]
        else:
            found.append(f"{RECEIPT}: {key}: {one.get(key)} and {two.get(key)}")
    for name in sorted({*one["tools"], *two["tools"]}):
        if one["tools"].get(name) != two["tools"].get(name):
            print(f"  other tools, which is allowed: {name} {one['tools'].get(name)} and {two['tools'].get(name)}")
    return found


def compare(a, b):
    if not a.exists() or not b.exists():
        raise CannotCompare(f"{a if not a.exists() else b} doesn't exist")
    if a.resolve() == b.resolve():
        raise CannotCompare("that is one build and not two")
    if a.is_dir() != b.is_dir():
        raise CannotCompare("a folder can't be compared with a file")
    if not a.is_dir():
        contents = a.read_bytes(), b.read_bytes()
        if not contents[0] or not contents[1]:
            raise CannotCompare("one of them is empty")
        return differences(a.name, *contents, {}), {a.name: digest(contents[0])}

    (one, first), (two, second) = build_of(a), build_of(b)
    if one["build"]["id"] == two["build"]["id"]:
        raise CannotCompare("both folders come from the same run of build-release.sh")
    for receipt in (one, two):
        build = receipt["build"]
        print(f"  number {receipt.get('number')} of {str(receipt.get('commit'))[:12]}, built on {build.get('machine')} in {build.get('folder')}")
    found = compare_receipts(one, two)
    found += [f"{name}: only in the {'first' if name in first else 'second'}" for name in sorted({*first} ^ {*second})]
    names = {}
    if "mapping.txt" in first:
        try:
            names = NameMap(first["mapping.txt"].read_text()).classes
        except Unreadable:
            print("  mapping.txt can't be read, so classes are named as they are in the code")
    for name in sorted({*first} & {*second}):
        found += [f"{name}: {line}" for line in differences(name, first[name].read_bytes(), second[name].read_bytes(), names)]
    return found, {name: entry["sha256"] for name, entry in sorted(one["files"].items())}


def main():
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        found, digests = compare(Path(sys.argv[1]), Path(sys.argv[2]))
    except (CannotCompare, Unreadable, OSError) as error:
        print(f"couldn't compare: {error}", file=sys.stderr)
        return 2
    for line in found:
        print(f"  {line}", file=sys.stderr)
    if found:
        print(f"different in {len(found)} things", file=sys.stderr)
        return 1
    for name, value in digests.items():
        print(f"  {value}  {name}")
    print(f"equal, byte by byte: {len(digests)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
