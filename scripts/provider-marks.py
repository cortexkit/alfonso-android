#!/usr/bin/env python3
"""Makes the marks of the providers in ui/src/main/assets/marks from the iPhone's drawings.

    scripts/provider-marks.py <folder of the iPhone's repository>

Each provider is one small file with the name that the Model Catalog has for it. A mark is drawn in one color, so only its shapes are
taken. The first line is the size of the drawing's square. Each line after it is one shape: how it's drawn, and its lines in the letters
that SVG has for a path.

    f    filled, "e" behind it when the holes are where the lines cross an even number of times
    s4   a line, 4 wide
    @50  half transparent

A drawing that holds a photo, a pattern or text is left out, and the app shows the provider's first letter in its place.
"""
import math
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
TARGET = HERE / "ui/src/main/assets/marks"
SOURCE = "Alfonso/Resources/Assets.xcassets/ProviderLogos"

# Every mark lies in a square of this many units and has only whole numbers. On the largest tile a unit is a sixtieth of a dp.
SIDE = 1920

NUMBER = re.compile(r"[-+]?(?:\d+\.\d*|\.\d+|\d+)(?:[eE][-+]?\d+)?")


class CantDraw(Exception):
    pass


def name(element):
    return element.tag.rsplit("}", 1)[-1]


def numbers(text):
    return [float(one) for one in NUMBER.findall(text or "")]


def number(element, key, otherwise=0.0):
    found = numbers(element.get(key))
    return found[0] if found else otherwise


# ---- Where something lies: x' = a*x + c*y + e, y' = b*x + d*y + f ----

def times(one, two):
    a, b, c, d, e, f = one
    g, h, i, j, k, l = two
    return (a * g + c * h, b * g + d * h, a * i + c * j, b * i + d * j, a * k + c * l + e, b * k + d * l + f)


def moved(text):
    whole = (1, 0, 0, 1, 0, 0)
    for kind, inside in re.findall(r"(\w+)\s*\(([^)]*)\)", text or ""):
        n = numbers(inside)
        if kind == "matrix":
            one = tuple(n)
        elif kind == "translate":
            one = (1, 0, 0, 1, n[0], n[1] if len(n) > 1 else 0)
        elif kind == "scale":
            one = (n[0], 0, 0, n[1] if len(n) > 1 else n[0], 0, 0)
        elif kind == "rotate":
            turn = math.radians(n[0])
            one = (math.cos(turn), math.sin(turn), -math.sin(turn), math.cos(turn), 0, 0)
            if len(n) == 3:
                one = times(times((1, 0, 0, 1, n[1], n[2]), one), (1, 0, 0, 1, -n[1], -n[2]))
        else:
            raise CantDraw(kind)
        whole = times(whole, one)
    return whole


# ---- Lines: every shape becomes a list of ("M", x, y), ("L", x, y), ("C", ...) and ("Z",) ----

def arc(x1, y1, rx, ry, turn, large, sweep, x2, y2):
    """An arc of SVG as curves, by the formulas of its specification (B.2.4)."""
    if (x1, y1) == (x2, y2):
        return []
    if rx == 0 or ry == 0:
        return [("L", x2, y2)]
    rx, ry, phi = abs(rx), abs(ry), math.radians(turn)
    cos, sin = math.cos(phi), math.sin(phi)
    dx, dy = (x1 - x2) / 2, (y1 - y2) / 2
    x, y = cos * dx + sin * dy, -sin * dx + cos * dy
    grow = (x / rx) ** 2 + (y / ry) ** 2
    if grow > 1:
        rx, ry = rx * math.sqrt(grow), ry * math.sqrt(grow)
    below = (rx * y) ** 2 + (ry * x) ** 2
    root = math.sqrt(max(0, ((rx * ry) ** 2 - below) / below)) * (-1 if large == sweep else 1)
    cx, cy = root * rx * y / ry, -root * ry * x / rx
    mx, my = cos * cx - sin * cy + (x1 + x2) / 2, sin * cx + cos * cy + (y1 + y2) / 2
    start = math.atan2((y - cy) / ry, (x - cx) / rx)
    whole = math.atan2((-y - cy) / ry, (-x - cx) / rx) - start
    if sweep and whole < 0:
        whole += 2 * math.pi
    if not sweep and whole > 0:
        whole -= 2 * math.pi
    parts = max(1, math.ceil(abs(whole) / (math.pi / 2) - 1e-9))
    step = whole / parts
    k = 4 / 3 * math.tan(step / 4)

    def at(u, v):
        return cos * rx * u - sin * ry * v + mx, sin * rx * u + cos * ry * v + my

    found = []
    for part in range(parts):
        a, b = start + part * step, start + (part + 1) * step
        one = at(math.cos(a) - k * math.sin(a), math.sin(a) + k * math.cos(a))
        two = at(math.cos(b) + k * math.sin(b), math.sin(b) - k * math.cos(b))
        found.append(("C", *one, *two, *at(math.cos(b), math.sin(b))))
    return found


def path(text):
    found = []
    at = 0
    x = y = sx = sy = 0.0
    last = None
    corner = (0.0, 0.0)
    letter = None

    def skip():
        nonlocal at
        while at < len(text) and text[at] in " ,\t\r\n":
            at += 1

    def next_number():
        nonlocal at
        skip()
        match = NUMBER.match(text, at)
        if not match:
            raise CantDraw(f"a path at {at}")
        at = match.end()
        return float(match.group())

    def flag():
        nonlocal at
        skip()
        at += 1
        return text[at - 1] == "1"

    while True:
        skip()
        if at >= len(text):
            return found
        if text[at].isalpha():
            letter = text[at]
            at += 1
        elif letter in "Zz":
            raise CantDraw("a path")
        kind = letter.upper()
        ox, oy = (x, y) if letter.islower() else (0.0, 0.0)
        if kind == "Z":
            found.append(("Z",))
            x, y = sx, sy
        elif kind == "M":
            x, y = ox + next_number(), oy + next_number()
            sx, sy = x, y
            found.append(("M", x, y))
            letter = "l" if letter == "m" else "L"
        elif kind in "LHV":
            if kind == "L":
                x, y = ox + next_number(), oy + next_number()
            elif kind == "H":
                x = ox + next_number()
            else:
                y = oy + next_number()
            found.append(("L", x, y))
        elif kind in "CS":
            if kind == "C":
                one = (ox + next_number(), oy + next_number())
            else:
                one = (2 * x - corner[0], 2 * y - corner[1]) if last in ("C", "S") else (x, y)
            two = (ox + next_number(), oy + next_number())
            x, y = ox + next_number(), oy + next_number()
            corner = two
            found.append(("C", *one, *two, x, y))
        elif kind in "QT":
            if kind == "Q":
                one = (ox + next_number(), oy + next_number())
            else:
                one = (2 * x - corner[0], 2 * y - corner[1]) if last in ("Q", "T") else (x, y)
            nx, ny = ox + next_number(), oy + next_number()
            found.append((
                "C", x + 2 / 3 * (one[0] - x), y + 2 / 3 * (one[1] - y), nx + 2 / 3 * (one[0] - nx), ny + 2 / 3 * (one[1] - ny), nx, ny,
            ))
            corner = one
            x, y = nx, ny
        elif kind == "A":
            rx, ry, turn = next_number(), next_number(), next_number()
            large, sweep = flag(), flag()
            nx, ny = ox + next_number(), oy + next_number()
            found += arc(x, y, rx, ry, turn, large, sweep, nx, ny)
            x, y = nx, ny
        else:
            raise CantDraw(letter)
        last = kind


def shape(element):
    kind = name(element)
    if kind == "path":
        return path(element.get("d", ""))
    if kind in ("polygon", "polyline"):
        n = numbers(element.get("points"))
        lines = [("M" if i == 0 else "L", n[i], n[i + 1]) for i in range(0, len(n) - 1, 2)]
        return lines + ([("Z",)] if kind == "polygon" else [])
    if kind == "line":
        return [("M", number(element, "x1"), number(element, "y1")), ("L", number(element, "x2"), number(element, "y2"))]
    if kind in ("circle", "ellipse"):
        cx, cy = number(element, "cx"), number(element, "cy")
        rx = number(element, "r") if kind == "circle" else number(element, "rx")
        ry = number(element, "r") if kind == "circle" else number(element, "ry")
        return path(f"M{cx - rx} {cy}A{rx} {ry} 0 1 0 {cx + rx} {cy}A{rx} {ry} 0 1 0 {cx - rx} {cy}Z")
    if kind == "rect":
        x, y, w, h = (number(element, key) for key in ("x", "y", "width", "height"))
        rx = number(element, "rx", number(element, "ry"))
        ry = number(element, "ry", rx)
        rx, ry = min(rx, w / 2), min(ry, h / 2)
        if rx == 0:
            return path(f"M{x} {y}h{w}v{h}h{-w}z")
        corner = f"a{rx} {ry} 0 0 1"
        return path(
            f"M{x + rx} {y}h{w - 2 * rx}{corner} {rx} {ry}v{h - 2 * ry}{corner} {-rx} {ry}h{2 * rx - w}{corner} {-rx} {-ry}v{2 * ry - h}{corner} {rx} {-ry}z",
        )
    raise CantDraw(kind)


# ---- Writing ----

def written(lines, place):
    """Each point behind the letter as a step from the last one, because most steps are short numbers."""
    a, b, c, d, e, f = place
    out = []
    x = y = sx = sy = 0
    last = None
    for letter, *n in lines:
        if letter == "Z":
            out.append("z")
            x, y, last = sx, sy, None
            continue
        points = [(round(a * n[i] + c * n[i + 1] + e), round(b * n[i] + d * n[i + 1] + f)) for i in range(0, len(n), 2)]
        steps = " ".join(f"{px - x} {py - y}" for px, py in points).replace(" -", "-")
        if letter == "L" and points[0] == (x, y):
            continue
        x, y = points[-1]
        if letter == "M":
            sx, sy = x, y
        letter = letter.lower()
        out.append((" " if letter == last and not steps.startswith("-") else "" if letter == last else letter) + steps)
        # Numbers behind an "m" without another letter would be lines.
        last = letter if letter != "m" else None
    return "".join(out)


INHERITED = ("fill", "stroke", "stroke-width", "fill-rule", "fill-opacity", "stroke-opacity", "display")


def styles(element, style):
    own = dict(part.split(":", 1) for part in element.get("style", "").replace(" ", "").split(";") if ":" in part)
    new = dict(style)
    for key in INHERITED:
        value = own.get(key, element.get(key))
        if value is not None and value != "inherit":
            new[key] = value
    # That of a group counts for everything in it, and is multiplied with their own.
    opacity = own.get("opacity", element.get("opacity"))
    if opacity is not None:
        new["opacity"] = new["opacity"] * float(opacity)
    return new


def draws(element, style, place, out):
    kind = name(element)
    if kind in ("defs", "title", "desc", "metadata", "clipPath", "mask", "style", "namedview", "linearGradient", "radialGradient"):
        return
    if kind in ("image", "text", "pattern", "use", "foreignObject", "symbol"):
        raise CantDraw(kind)
    style = styles(element, style)
    if style.get("display") == "none":
        return
    place = times(place, moved(element.get("transform")))
    if kind in ("g", "svg", "a"):
        for child in element:
            draws(child, style, place, out)
        return
    lines = shape(element)
    if not lines:
        return

    def add(how, opacity):
        percent = round(100 * style["opacity"] * float(opacity))
        if percent > 0:
            out.append(f"{how}{'' if percent >= 100 else f'@{percent}'} {written(lines, place)}")

    fill, stroke = style["fill"], style["stroke"]
    if "url(" in fill + stroke and "url(" in (fill if fill != "none" else stroke) and element.get("fill", "").startswith("url(#pattern"):
        raise CantDraw("a pattern")
    if fill not in ("none", "transparent"):
        add("fe" if style["fill-rule"] == "evenodd" else "f", style["fill-opacity"])
    if stroke not in ("none", "transparent"):
        scale = math.sqrt(abs(place[0] * place[3] - place[1] * place[2]))
        width = round(numbers(style["stroke-width"])[0] * scale)
        if width > 0:
            add(f"s{width}", style["stroke-opacity"])


def mark(file):
    root = ET.parse(file).getroot()
    box = numbers(root.get("viewBox"))
    if len(box) != 4:
        box = [0, 0, number(root, "width"), number(root, "height")]
    left, top, width, height = box
    if width <= 0 or height <= 0:
        raise CantDraw("no size")
    # The whole drawing in the middle of the square.
    scale = SIDE / max(width, height)
    place = (scale, 0, 0, scale, (SIDE - width * scale) / 2 - left * scale, (SIDE - height * scale) / 2 - top * scale)
    style = {"fill": "black", "stroke": "none", "stroke-width": "1", "fill-rule": "nonzero", "fill-opacity": "1", "stroke-opacity": "1", "opacity": 1.0}
    out = []
    draws(root, style, place, out)
    if not out:
        raise CantDraw("nothing in it")
    return "\n".join([str(SIDE)] + out) + "\n"


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    folders = sorted((Path(sys.argv[1]) / SOURCE).glob("provider-*.imageset"))
    if not folders:
        sys.exit(f"no drawings in {sys.argv[1]}/{SOURCE}")
    TARGET.mkdir(parents=True, exist_ok=True)
    for old in TARGET.iterdir():
        old.unlink()
    whole = 0
    for folder in folders:
        its = folder.name.removeprefix("provider-").removesuffix(".imageset")
        try:
            text = mark(folder / "logo.svg")
        except (CantDraw, FileNotFoundError, ET.ParseError) as why:
            print(f"left out: {its} ({why})")
            continue
        (TARGET / its).write_text(text)
        whole += len(text)
    print(f"{len(list(TARGET.iterdir()))} marks, {whole} bytes")


if __name__ == "__main__":
    main()
