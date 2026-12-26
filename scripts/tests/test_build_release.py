#!/usr/bin/env python3
"""What build-release.sh refuses before it builds anything, in a small repository made for each test."""
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.dont_write_bytecode = True

from support import SCRIPTS, script, zip_of

receipt = script("receipt")


class BuildRelease(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp()).resolve()
        self.addCleanup(shutil.rmtree, self.folder)
        self.root = self.folder / "repository"
        (self.root / "scripts").mkdir(parents=True)
        shutil.copy(SCRIPTS / "build-release.sh", self.root / "scripts")
        # The first thing after the checks of the commit. It ends the script there.
        (self.root / "scripts/android-env.sh").write_text("echo everything was right so far; exit 9\n")
        self.git("init", "--quiet")
        self.commit()

    def git(self, *arguments):
        subprocess.run(["git", "-c", "user.name=Test", "-c", "user.email=test@example.test", "-c", "commit.gpgsign=false", *arguments], cwd=self.root, check=True, stdout=subprocess.PIPE)

    def commit(self):
        self.git("add", ".")
        self.git("commit", "--quiet", "--allow-empty", "--message", "one")

    def build(self, *arguments):
        done = subprocess.run(["bash", "scripts/build-release.sh", *arguments], cwd=self.root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        return done.returncode, done.stdout

    def refused(self, expected, *arguments):
        code, said = self.build(*arguments)
        self.assertEqual(code, 1, said)
        self.assertIn(expected, said)

    def goes_on(self, *arguments):
        code, said = self.build(*arguments)
        self.assertEqual(code, 9, said)
        return said

    def test_a_number_that_is_none_is_refused(self):
        self.refused("the only argument")
        for number in ("0", "012", "1.2", "-3", "", "12a"):
            self.refused("is no number for a release", number)
        self.refused("releases begin with 2", "1")

    def test_changes_that_are_not_committed_are_refused(self):
        (self.root / "new.txt").write_text("new")
        self.refused("aren't committed", "2")
        self.commit()
        self.goes_on("2")
        (self.root / "new.txt").write_text("newer")
        self.refused("aren't committed", "2")

    def test_only_the_next_number_goes_on(self):
        self.assertIn("NOBODY HAS CHECKED", self.goes_on("12"))
        self.git("tag", "play-12")
        self.commit()
        self.refused("the last release was 12, so the next one is 13 and not 20", "20")
        self.refused("the next one is 13 and not 11", "11")
        self.assertNotIn("NOBODY", self.goes_on("13"))

    def test_the_tag_of_a_number_names_this_commit(self):
        self.git("tag", "play-12")
        self.git("tag", "play-13")
        self.goes_on("13")
        self.commit()
        self.refused("play-13 is already another commit", "13")

    def test_a_crate_outside_of_the_repository_is_refused(self):
        outside = self.folder / "elsewhere"
        for folder, more in ((outside, ""), (self.root / "inside", ""), (self.root / "ours", '\n[dependencies]\nelsewhere = { path = "../../elsewhere" }\ninside = { path = "../inside" }\n')):
            (folder / "src").mkdir(parents=True)
            (folder / "src/lib.rs").write_text("")
            (folder / "Cargo.toml").write_text(f'[package]\nname = "{folder.name}"\nversion = "0.1.0"\nedition = "2024"\n[workspace]\n{more}')
        metadata = {"packages": [{"name": folder.name, "source": None, "manifest_path": str(folder / "Cargo.toml")} for folder in (outside, self.root / "inside", self.root / "ours")]}
        if shutil.which("cargo"):
            said = subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1"], cwd=self.root / "ours", check=True, stdout=subprocess.PIPE, text=True).stdout
            metadata = json.loads(said)
        self.assertEqual(receipt.outside(metadata, self.root), [f"elsewhere in {outside}"])
        with self.assertRaises(SystemExit):
            receipt.outside({"packages": [{"name": "serde", "source": "registry"}]}, self.root)

    def test_the_same_files_in_another_order_give_the_same_zip(self):
        files = {"b/x86_64.dbg": b"three" * 50, "a.txt": b"", "b/arm64.dbg": b"one" * 50}
        one = zip_of(self.folder / "one.zip", files).read_bytes()
        two = zip_of(self.folder / "two.zip", dict(reversed(files.items()))).read_bytes()
        self.assertNotEqual(one, two)
        self.assertEqual(receipt.in_order(one), receipt.in_order(two))
        (self.folder / "sorted.zip").write_bytes(receipt.in_order(one))
        with zipfile.ZipFile(self.folder / "sorted.zip") as zipped:
            self.assertIsNone(zipped.testzip())
            self.assertEqual(zipped.namelist(), sorted(files))
            self.assertEqual({name: zipped.read(name) for name in files}, files)
        for damaged in (one[:-1], one + b"x", b"x" + one, b""):
            with self.assertRaises(SystemExit):
                receipt.in_order(damaged)


if __name__ == "__main__":
    unittest.main()
