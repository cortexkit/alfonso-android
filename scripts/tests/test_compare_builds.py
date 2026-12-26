#!/usr/bin/env python3
"""compare-builds.py finds one different byte, and says where. The naming of a class is tested in android_checks.py."""
import contextlib
import io
import json
import shutil
import struct
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True

from support import library, script, zip_of

compare_builds = script("compare-builds")
FILES = {"classes.txt": b"one two three" * 20, "lib/arm64-v8a/libours.so": library(text=b"\1\2\3\4", rodata=b"said here"), "z.txt": b"last"}


class CompareBuilds(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)

    def build(self, name, files=None, id=None, **said):
        """A result as build-release.sh leaves it."""
        folder = self.folder / name
        folder.mkdir()
        zip_of(folder / "app.apk", files or FILES, **said)
        package = (folder / "app.apk").read_bytes()
        self.receipt(folder, id or name, package)
        return folder

    def receipt(self, folder, id, package, **more):
        text = {"number": 7, "commit": "c" * 40, "tools": {"java": "21"}, "build": {"id": id, "machine": "a", "folder": "/b"},
                "files": {"app.apk": {"sha256": compare_builds.digest(package)}}, **more}
        (folder / "receipt.json").write_text(json.dumps(text))

    def compare(self, a, b):
        out, err = io.StringIO(), io.StringIO()
        with mock.patch("sys.argv", ["compare-builds.py", str(a), str(b)]), contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = compare_builds.main()
        return code, out.getvalue() + err.getvalue()

    def differs(self, changed, expected, **said):
        code, text = self.compare(self.build("a"), self.build("b", changed, **said))
        self.assertEqual(code, 1, text)
        self.assertIn(expected, text)
        return text

    def test_two_equal_builds_are_equal(self):
        code, text = self.compare(self.build("a"), self.build("b"))
        self.assertEqual(code, 0, text)
        self.assertIn("equal, byte by byte: 1 files", text)

    def test_one_different_byte_is_found_in_its_file(self):
        text = self.differs({**FILES, "z.txt": b"lasT"}, "app.apk: z.txt: differs from byte 3 on")
        self.assertIn("different in 1 things", text)

    def test_one_different_byte_of_a_library_is_found_in_its_section(self):
        changed = {**FILES, "lib/arm64-v8a/libours.so": library(text=b"\1\2\3\4", rodata=b"said hers")}
        text = self.differs(changed, "app.apk: lib/arm64-v8a/libours.so: section .rodata differs from byte 8 on")
        self.assertNotIn("section .text", text)

    def test_a_section_that_only_one_has_is_named(self):
        changed = {**FILES, "lib/arm64-v8a/libours.so": library(text=b"\1\2\3\4", rodata=b"said here", comment=b"more")}
        self.differs(changed, "section .comment is only in the second")

    def test_the_order_of_the_files_is_a_difference(self):
        self.differs(dict(reversed(FILES.items())), "app.apk: the files: in another order, first classes.txt and z.txt")

    def test_a_time_is_a_difference(self):
        self.differs(FILES, "app.apk: z.txt: another time: (1981, 1, 1, 1, 1, 0) and (1981, 1, 1, 1, 2, 0)", time=(1981, 1, 1, 1, 2, 0))

    def test_another_way_of_packing_is_a_difference(self):
        self.differs(FILES, "app.apk: z.txt: another way of packing: 8 and 0", pack=0)

    def test_a_file_that_only_one_has_is_named(self):
        self.differs({**FILES, "more.txt": b""}, "app.apk: more.txt: only in the second")

    def test_bytes_outside_of_every_file_are_a_difference(self):
        a, b = self.build("a"), self.build("b")
        package = (b / "app.apk").read_bytes()
        # A comment at the end of the ZIP. No file in it has changed.
        package = package[:-2] + struct.pack("<H", 2) + b"hi"
        (b / "app.apk").write_bytes(package)
        self.receipt(b, "b", package)
        code, text = self.compare(a, b)
        self.assertEqual(code, 1, text)
        self.assertIn("app.apk: differs from byte", text)

    def test_other_tools_are_said_and_other_sources_are_a_difference(self):
        a, b = self.build("a"), self.build("b")
        self.receipt(b, "b", (b / "app.apk").read_bytes(), tools={"java": "21.1"})
        code, text = self.compare(a, b)
        self.assertEqual(code, 0, text)
        self.assertIn("other tools, which is allowed: java 21 and 21.1", text)
        self.receipt(b, "b", (b / "app.apk").read_bytes(), commit="d" * 40)
        code, text = self.compare(a, b)
        self.assertEqual(code, 1, text)
        self.assertIn("receipt.json: commit", text)

    def test_what_cannot_be_compared_is_never_equal(self):
        a = self.build("a")
        empty = self.folder / "empty"
        empty.mkdir()
        same = self.build("same", id="a")
        changed = self.build("changed")
        with (changed / "app.apk").open("ab") as package:
            package.write(b"x")
        for other, expected in ((a, "one build and not two"), (same, "the same run"), (empty, "no receipt"), (changed, "isn't the file"), (self.folder / "nothing", "doesn't exist")):
            code, text = self.compare(a, other)
            self.assertEqual(code, 2, text)
            self.assertIn(expected, text)


if __name__ == "__main__":
    unittest.main()
