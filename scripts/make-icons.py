#!/usr/bin/env python3
"""The app's icon in all its colors, as Android wants it.

    scripts/make-icons.py            write the files below settings/src/main/res, and the sign of the notifications in push/
    scripts/make-icons.py --check    are the files there what this would write?

It reads scripts/icons, which holds unchanged copies from the brand's folder: colors.json, the head for light and for dark
grounds, and the head in one color for people who tint their icons. Everything becomes a drawing out of lines, never a
picture out of points, so one small file is sharp on every phone.

Three things follow the same list and aren't written here: the names in AndroidManifest.xml, those in AppIcon.kt, and
app/allowed-in-apk.txt. scripts/tests/test_make_icons.py compares them.
"""
import json
import re
import sys
import xml.etree.ElementTree as ElementTree
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCES = ROOT / "scripts/icons"
# Where a person chooses the color. The app has the names of the icons in its manifest and takes the drawings from there.
RESOURCES = ROOT / "settings/src/main/res"
ALERT_SIGN = ROOT / "push/src/main/res/drawable/alert_sign.xml"

SVG = "{http://www.w3.org/2000/svg}"
SIDE = 1024
HEADS = {"dark": "foreground.svg", "light": "foreground-light.svg"}
FIRST_LINE = '<?xml version="1.0" encoding="utf-8"?>\n'
MADE = "Made by scripts/make-icons.py, so change it there."
ANDROID = 'xmlns:android="http://schemas.android.com/apk/res/android"'

# What stands in the brand's drawings, and what Android calls it.
ATTRIBUTES = {
    "fill": "fillColor",
    "fill-rule": "fillType",
    "d": "pathData",
    "stroke": "strokeColor",
    "stroke-linecap": "strokeLineCap",
    "stroke-width": "strokeWidth",
}

# An icon on Android is 108 dp wide with its margin, of which each home screen cuts away as much as it likes.
SIZE = f"""    android:width="108dp"
    android:height="108dp"
    android:viewportWidth="{SIDE}"
    android:viewportHeight="{SIDE}\""""


class IconsError(Exception):
    pass


def colors_of(sources):
    """The colors in the order in which a person sees them. The file's "automatic" is for the iPhone: many home screens on
    Android never ask for a dark icon."""
    colors = json.loads((sources / "colors.json").read_text())["colors"]
    for color in colors:
        if not re.fullmatch(r"[a-z]+", color["id"]):
            raise IconsError(f"{color['id']}: the name becomes part of file names, so it may have only small letters")
        if color["head"] not in HEADS:
            raise IconsError(f"{color['id']}: there is no head called {color['head']}")
        if ("ground" in color) == ("gradient" in color):
            raise IconsError(f"{color['id']}: it needs either a ground or a gradient")
    return colors


# A sign in a notification is 24 dp wide and has no margin to cut away, so it's only the middle of the drawing.
SIGN_SIDE = 540
SIGN_FROM = (SIDE - SIGN_SIDE) // 2
SIGN_SIZE = f"""    android:width="24dp"
    android:height="24dp"
    android:viewportWidth="{SIGN_SIDE}"
    android:viewportHeight="{SIGN_SIDE}\""""


def head(file, comment, sign=False):
    """One of the brand's drawings as a drawing for Android, or its middle as the sign of a notification."""
    svg = ElementTree.parse(file).getroot()
    if svg.get("viewBox") != f"0 0 {SIDE} {SIDE}":
        raise IconsError(f"{file.name}: it isn't {SIDE} by {SIDE}")
    paths = []
    for path in svg:
        said = dict(path.attrib)
        # Android has no word for "no filling". It leaves the attribute out instead.
        if said.get("fill") == "none":
            del said["fill"]
        if said.get("fill-rule") == "evenodd":
            said["fill-rule"] = "evenOdd"
        # A part that isn't understood would be missing in the icon, and nobody would hear of it.
        if path.tag != f"{SVG}path" or len(path) or not set(said) <= set(ATTRIBUTES):
            raise IconsError(f"{file.name}: this can't be turned into a drawing for Android yet: {path.tag.replace(SVG, '')} {sorted(set(said) - set(ATTRIBUTES))}")
        lines = sorted(f'android:{ATTRIBUTES[name]}="{value}"' for name, value in said.items())
        paths.append("    <path\n        " + "\n        ".join(lines) + " />\n")
    drawing, size = "".join(paths), SIZE
    if sign:
        drawing = f'    <group\n        android:translateX="-{SIGN_FROM}"\n        android:translateY="-{SIGN_FROM}">\n{re.sub("(?m)^", "    ", drawing).rstrip(" ")}    </group>\n'
        size = SIGN_SIZE
    return (
        f"{FIRST_LINE}<!-- {comment} {MADE} Android draws it once and keeps the picture, so the long outline that lint warns about costs nothing. -->\n"
        f'<vector {ANDROID}\n    xmlns:tools="http://schemas.android.com/tools"\n'
        f'{size}\n    tools:ignore="VectorPath">\n{drawing}</vector>\n'
    )


def ground(color):
    if "ground" in color:
        return f'{FIRST_LINE}<!-- {MADE} -->\n<shape {ANDROID}>\n    <solid android:color="{color["ground"]}" />\n</shape>\n'
    # Not a <shape>: its gradients know only angles in steps of 45 degrees, and the brand's are steeper.
    gradient = color["gradient"]
    (start_x, start_y), (end_x, end_y) = ([round(part * SIDE) for part in gradient[end]] for end in ("start", "end"))
    return f"""{FIRST_LINE}<!-- {MADE} -->
<vector {ANDROID}
    xmlns:aapt="http://schemas.android.com/aapt"
{SIZE}>
    <path android:pathData="M0 0H{SIDE}V{SIDE}H0Z">
        <aapt:attr name="android:fillColor">
            <gradient
                android:endColor="{gradient["to"]}"
                android:endX="{end_x}"
                android:endY="{end_y}"
                android:startColor="{gradient["from"]}"
                android:startX="{start_x}"
                android:startY="{start_y}"
                android:type="linear" />
        </aapt:attr>
    </path>
</vector>
"""


def icon(color):
    return f"""{FIRST_LINE}<!-- {MADE} -->
<adaptive-icon {ANDROID}>
    <background android:drawable="@drawable/ic_launcher_background_{color["id"]}" />
    <foreground android:drawable="@drawable/ic_launcher_foreground_{color["head"]}" />
    <monochrome android:drawable="@drawable/ic_launcher_monochrome" />
</adaptive-icon>
"""


def alert_sign(sources):
    return head(sources / "monochrome.svg", "The head in one color, for notifications. Android colors it itself. The eyes are holes.", sign=True)


def files_of(sources):
    """Every file with its content, by its place below the resources."""
    files = {
        "drawable/ic_launcher_foreground_dark.xml": head(sources / HEADS["dark"], "Alfonso's head for light grounds."),
        "drawable/ic_launcher_foreground_light.xml": head(sources / HEADS["light"], "Alfonso's head for dark grounds."),
        "drawable/ic_launcher_monochrome.xml": head(sources / "monochrome.svg", "The head in one color, for people who tint their icons. The eyes are holes."),
    }
    for color in colors_of(sources):
        files[f"drawable/ic_launcher_background_{color['id']}.xml"] = ground(color)
        files[f"mipmap-anydpi/ic_launcher_{color['id']}.xml"] = icon(color)
    return files


def there(resources):
    """Every file of an icon that is there, in any folder: one for another density or version of Android would win over ours."""
    return {file.relative_to(resources).as_posix() for file in resources.glob("*/ic_launcher*")}


def problems(sources, resources):
    files = files_of(sources)
    found = [f"it's missing: {name}" for name in sorted(set(files) - there(resources))]
    found += [f"nobody has asked for it: {name}" for name in sorted(there(resources) - set(files))]
    found += [f"it has another content: {name}" for name in sorted(set(files) & there(resources)) if (resources / name).read_bytes() != files[name].encode()]
    return found


def write(sources, resources):
    files = files_of(sources)
    for name in there(resources) - set(files):
        (resources / name).unlink()
    for name, content in files.items():
        (resources / name).parent.mkdir(parents=True, exist_ok=True)
        (resources / name).write_bytes(content.encode())
    return len(files)


def main():
    if sys.argv[1:] not in ([], ["--check"]):
        sys.exit(__doc__)
    if not sys.argv[1:]:
        print(f"{write(SOURCES, RESOURCES)} files of the icon are written")
        ALERT_SIGN.write_bytes(alert_sign(SOURCES).encode())
        return
    found = problems(SOURCES, RESOURCES)
    if not ALERT_SIGN.is_file() or ALERT_SIGN.read_bytes() != alert_sign(SOURCES).encode():
        found.append(f"it's missing or has another content: {ALERT_SIGN.relative_to(ROOT)}")
    if found:
        sys.exit("the icon isn't what scripts/make-icons.py writes. Run it, or take back what was changed by hand:\n" + "\n".join(f"  {problem}" for problem in found))
    print(f"the icon: {len(files_of(SOURCES))} files are what scripts/make-icons.py writes")


if __name__ == "__main__":
    try:
        main()
    except IconsError as error:
        sys.exit(str(error))
