#!/usr/bin/env python3
"""The files of the icon: `--check` finds each kind of change, and everything that names the colors names the same ones."""
import re
import shutil
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ElementTree
from pathlib import Path

sys.dont_write_bytecode = True

from support import script

icons = script("make-icons")

ANDROID = "{http://schemas.android.com/apk/res/android}"
APP = icons.ROOT / "app"
IDS = [color["id"] for color in icons.colors_of(icons.SOURCES)]


class Files(unittest.TestCase):
    def setUp(self):
        self.folder = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.folder)
        self.sources, self.resources = self.folder / "icons", self.folder / "res"
        shutil.copytree(icons.SOURCES, self.sources)
        icons.write(self.sources, self.resources)

    def found(self):
        return icons.problems(self.sources, self.resources)

    def read(self, name):
        return ElementTree.parse(self.resources / name).getroot()

    def test_what_was_written_is_right(self):
        self.assertEqual(self.found(), [])
        self.assertEqual(len(icons.there(self.resources)), 2 * 18 + 3)

    def test_each_change_is_found_and_the_next_writing_mends_it(self):
        butter = self.resources / "drawable/ic_launcher_background_butter.xml"
        butter.write_text(butter.read_text().replace("#ffe08a", "#ffe08b"))
        (self.resources / "mipmap-anydpi/ic_launcher_plum.xml").unlink()
        (self.resources / "mipmap-xxhdpi").mkdir()
        (self.resources / "mipmap-xxhdpi/ic_launcher_plum.png").write_bytes(b"points")
        self.assertEqual(self.found(), [
            "it's missing: mipmap-anydpi/ic_launcher_plum.xml",
            "nobody has asked for it: mipmap-xxhdpi/ic_launcher_plum.png",
            "it has another content: drawable/ic_launcher_background_butter.xml",
        ])
        icons.write(self.sources, self.resources)
        self.assertEqual(self.found(), [])

    def test_each_color_has_its_ground_and_the_right_head(self):
        def layers(color):
            return [layer.get(f"{ANDROID}drawable") for layer in self.read(f"mipmap-anydpi/ic_launcher_{color}.xml")]

        self.assertEqual(layers("butter"), ["@drawable/ic_launcher_background_butter", "@drawable/ic_launcher_foreground_dark", "@drawable/ic_launcher_monochrome"])
        self.assertEqual(layers("night"), ["@drawable/ic_launcher_background_night", "@drawable/ic_launcher_foreground_light", "@drawable/ic_launcher_monochrome"])
        self.assertEqual(self.read("drawable/ic_launcher_background_plum.xml")[0].get(f"{ANDROID}color"), "#3a1450")

    def test_a_gradient_runs_as_in_the_drawing(self):
        gradient = next(self.read("drawable/ic_launcher_background_sunrise.xml").iter("gradient"))
        self.assertEqual({name.replace(ANDROID, ""): value for name, value in gradient.attrib.items()}, {
            "type": "linear", "startColor": "#ffe9a8", "endColor": "#ff9c8f", "startX": "205", "startY": "0", "endX": "819", "endY": "1024"})

    def test_the_sign_of_a_notification_is_the_middle_of_the_same_drawing(self):
        sign = ElementTree.fromstring(icons.alert_sign(self.sources).split("?>", 1)[1])
        group = sign[0]
        whole = self.read("drawable/ic_launcher_monochrome.xml")
        self.assertEqual([path.attrib for path in group], [path.attrib for path in whole])
        side, moved = int(sign.get(f"{ANDROID}viewportWidth")), -int(group.get(f"{ANDROID}translateX"))
        points = [float(number) for path in group for number in re.findall(r"[\d.]+", path.get(f"{ANDROID}pathData"))]
        self.assertTrue(moved <= min(points) and max(points) <= moved + side, (min(points), max(points)))
        # Nearly all of the 24 dp is used.
        self.assertGreater(max(points) - min(points), 0.9 * side)

    def test_a_drawing_with_something_new_in_it_is_refused(self):
        drawing = self.sources / "foreground.svg"
        whole = drawing.read_text()
        for old, new in (("<path ", '<path opacity="0.5" '), ("</svg>", '<circle r="5"/></svg>'), ('viewBox="0 0 1024 1024"', 'viewBox="0 0 512 512"')):
            drawing.write_text(whole.replace(old, new, 1))
            with self.assertRaises(icons.IconsError):
                self.found()


class Names(unittest.TestCase):
    """Android remembers the choice by the name of the alias. A color that is only in some of these places would lose its icon."""

    def test_the_manifest_has_an_alias_with_its_icon_for_each_color(self):
        aliases = list(ElementTree.parse(APP / "src/main/AndroidManifest.xml").getroot().iter("activity-alias"))
        self.assertEqual([(alias.get(f"{ANDROID}name"), alias.get(f"{ANDROID}icon")) for alias in aliases], [(f".icon.{id}", f"@mipmap/ic_launcher_{id}") for id in IDS])
        self.assertEqual([alias.get(f"{ANDROID}name") for alias in aliases if alias.get(f"{ANDROID}enabled") != "false"], [".icon.butter"])

    def test_the_app_knows_the_colors_in_their_order(self):
        said = (APP / "src/main/kotlin/io/cortexkit/alfonso/AppIcon.kt").read_text()
        self.assertEqual(re.findall(r'^    \w+\("(\w+)"\)[,;]$', said, re.M), IDS)

    def test_the_list_for_the_finished_app_names_each(self):
        self.assertEqual(re.findall(r"^exported io\.cortexkit\.alfonso\.icon\.(\w+)$", (APP / "allowed-in-apk.txt").read_text(), re.M), IDS)


if __name__ == "__main__":
    unittest.main()
