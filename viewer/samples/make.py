#!/usr/bin/env python3
"""Makes the PDFs and videos in files/, for the tests on a phone and for the debug app.

    viewer/samples/make.py           all of them; the videos need ffmpeg
    viewer/samples/make.py pdf       only the PDFs

Everything in them is invented. The broken ones are broken on purpose, each in its own way: with them, whoever sends a
PDF could try to stop the app or to fill its memory.
"""
import hashlib
import struct
import subprocess
import sys
import zlib
from pathlib import Path

FILES = Path(__file__).resolve().parent / "files"
A4 = (595, 842)


class Pdf:
    """Collects objects and writes them. The number of the first one is 1."""

    def __init__(self):
        self.objects = []

    def add(self, content):
        self.objects.append(content if isinstance(content, bytes) else content.encode())
        return len(self.objects)

    def stream(self, content, more="/Filter /FlateDecode", packed=True):
        content = content if isinstance(content, bytes) else content.encode()
        data = zlib.compress(content, 9) if packed else content
        return self.add(b"<< /Length %d %s >>\nstream\n" % (len(data), more.encode()) + data + b"\nendstream")

    def simple(self, root, trailer=""):
        """One object after the other, and a table with the place of each at the end."""
        out = bytearray(b"%PDF-1.6\n%\xe2\xe3\xcf\xd3\n")
        places = []
        for number, content in enumerate(self.objects, 1):
            places.append(len(out))
            out += b"%d 0 obj\n" % number + content + b"\nendobj\n"
        start = len(out)
        out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(places) + 1)
        for place in places:
            out += b"%010d 00000 n \n" % place
        out += f"trailer\n<< /Size {len(places) + 1} /Root {root} 0 R {trailer} >>\nstartxref\n{start}\n%%EOF\n".encode()
        return bytes(out)

    def small(self, root):
        """All objects that aren't streams are packed together. 10,000 pages take 40 KB instead of 1 MB."""
        out = bytearray(b"%PDF-1.6\n%\xe2\xe3\xcf\xd3\n")
        rows = {0: (0, 0, 65535)}
        inside = [(n, c) for n, c in enumerate(self.objects, 1) if b"stream\n" not in c]
        for number, content in enumerate(self.objects, 1):
            if b"stream\n" in content:
                rows[number] = (1, len(out), 0)
                out += b"%d 0 obj\n" % number + content + b"\nendobj\n"
        next_number = len(self.objects) + 1
        for first in range(0, len(inside), 1000):
            pack = inside[first:first + 1000]
            head, body = "", b""
            for index, (number, content) in enumerate(pack):
                head += f"{number} {len(body)} "
                body += content + b"\n"
                rows[number] = (2, next_number, index)
            data = zlib.compress(head.encode() + body, 9)
            rows[next_number] = (1, len(out), 0)
            out += f"{next_number} 0 obj\n<< /Type /ObjStm /N {len(pack)} /First {len(head)} /Length {len(data)} /Filter /FlateDecode >>\nstream\n".encode()
            out += data + b"\nendstream\nendobj\n"
            next_number += 1
        start = len(out)
        rows[next_number] = (1, start, 0)
        table = zlib.compress(b"".join(struct.pack(">BIH", *rows[n]) for n in range(next_number + 1)), 9)
        out += f"{next_number} 0 obj\n<< /Type /XRef /Size {next_number + 1} /W [1 4 2] /Root {root} 0 R /Length {len(table)} /Filter /FlateDecode >>\nstream\n".encode()
        out += table + f"\nendstream\nendobj\nstartxref\n{start}\n%%EOF\n".encode()
        return bytes(out)


def document(pages):
    """A PDF of pages, each (width, height, what is drawn on it). Returns it with the number of its root."""
    pdf = Pdf()
    root = pdf.add("<< /Type /Catalog /Pages 2 0 R >>")
    first = 4
    kids = " ".join(f"{first + 2 * index} 0 R" for index in range(len(pages)))
    pdf.add(f"<< /Type /Pages /Count {len(pages)} /Kids [{kids}] >>")
    pdf.add("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>")
    for width, height, drawn in pages:
        number = len(pdf.objects) + 1
        pdf.add(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Resources << /Font << /F 3 0 R >> >> /Contents {number + 1} 0 R >>")
        pdf.stream(drawn)
    return pdf, root


def mark(number, width, height):
    """The number of the page as ten squares at its upper edge, black for 1 and grey for 0. A test can read it from a picture."""
    return "".join(
        f"{0 if number >> bit & 1 else 0.7} g {40 + bit * 50} {height - 90} 40 40 re f\n" for bit in range(10)
    )


def text(number, height):
    lines = [f"Page {number + 1}"] + [f"{line}. An invented line of text, so that there is something to read." for line in range(1, (height - 160) // 18)]
    return "BT 0 g /F 13 Tf 40 %d Td 18 TL\n" % (height - 120) + "".join(f"({line}) '\n" for line in lines) + "ET\n"


def pages_300():
    pages = []
    for number in range(300):
        width, height = A4 if number % 50 != 49 else A4[::-1]
        pages.append((width, height, mark(number, width, height) + text(number, height)))
    pdf, root = document(pages)
    return pdf.small(root)


def pages_10000():
    pdf = Pdf()
    root = pdf.add("<< /Type /Catalog /Pages 2 0 R >>")
    # As the programs that write long PDFs do it: a tree, and not one list.
    groups = 100
    first_group = 4
    first_page = first_group + groups
    pdf.add(f"<< /Type /Pages /Count {groups * 100} /MediaBox [0 0 595 842] /Kids [{' '.join(f'{first_group + g} 0 R' for g in range(groups))}] >>")
    pdf.stream("0 g 100 100 395 642 re f\n")
    for group in range(groups):
        kids = " ".join(f"{first_page + group * 100 + page} 0 R" for page in range(100))
        pdf.add(f"<< /Type /Pages /Parent 2 0 R /Count 100 /Kids [{kids}] >>")
    for group in range(groups):
        for _ in range(100):
            pdf.add(f"<< /Type /Page /Parent {first_group + group} 0 R /Contents 3 0 R >>")
    return pdf.small(root)


def cut():
    pages = [(*A4, mark(number, *A4) + text(number, 842)) for number in range(20)]
    pdf, root = document(pages)
    whole = pdf.simple(root)
    return whole[:len(whole) // 2]


def loop():
    """The list of pages contains itself, between two real pages."""
    pdf = Pdf()
    root = pdf.add("<< /Type /Catalog /Pages 2 0 R >>")
    pdf.add("<< /Type /Pages /Parent 2 0 R /Count 5 /Kids [3 0 R 2 0 R 4 0 R] >>")
    for _ in range(2):
        pdf.add("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R >>")
    pdf.stream("0 g 100 100 395 642 re f\n")
    return pdf.simple(root)


def metres_200():
    """One page as long as a street, one that is as wide as well, and one that is only wide."""
    long = 566929
    bars = "0 g\n" + "".join(f"50 {y} 495 100 re f\n" for y in range(200, long, 2000))
    pdf, root = document([(595, long, bars), (long, long, f"0 g 0 0 {long // 2} {long // 2} re f\n"), (long, 595, "0 g 0 0 200000 595 re f\n")])
    return pdf.simple(root)


def picture_bomb():
    """A picture of 30,000 by 30,000 points. The colors would take 2.7 GB. Packed twice they are a few KB."""
    side = 30000
    packer = zlib.compressobj(9)
    row = bytes(3 * side)
    packed = b"".join(packer.compress(row) for _ in range(side)) + packer.flush()
    pdf = Pdf()
    root = pdf.add("<< /Type /Catalog /Pages 2 0 R >>")
    pdf.add("<< /Type /Pages /Count 1 /Kids [3 0 R] >>")
    pdf.add("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /XObject << /I 5 0 R >> >> /Contents 4 0 R >>")
    pdf.stream("q 595 0 0 842 0 0 cm /I Do Q\n")
    pdf.stream(packed, f"/Type /XObject /Subtype /Image /Width {side} /Height {side} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter [/FlateDecode /FlateDecode]")
    return pdf.simple(root)


def endless():
    """The first page is fine. The second one draws a form that draws the next one ten times, and so on, ten levels deep."""
    pdf = Pdf()
    root = pdf.add("<< /Type /Catalog /Pages 2 0 R >>")
    pdf.add("<< /Type /Pages /Count 2 /Kids [3 0 R 4 0 R] >>")
    pdf.add("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R >>")
    pdf.add("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /XObject << /N 6 0 R >> >> /Contents 7 0 R >>")
    pdf.stream("0 g 100 100 395 642 re f\n")
    levels = 10
    numbers = [6] + [8 + level for level in range(levels - 1)]

    def form(level):
        inner = "0 g 10 10 20 20 re f\n" if level == levels - 1 else "/N Do\n" * 10
        next_form = "" if level == levels - 1 else f"/Resources << /XObject << /N {numbers[level + 1]} 0 R >> >>"
        pdf.stream(inner, f"/Type /XObject /Subtype /Form /BBox [0 0 595 842] {next_form} /Filter /FlateDecode")

    form(0)
    pdf.stream("/N Do\n" * 10)
    for level in range(1, levels):
        form(level)
    return pdf.simple(root)


def rc4(key, data):
    box = list(range(256))
    j = 0
    for i in range(256):
        j = (j + box[i] + key[i % len(key)]) % 256
        box[i], box[j] = box[j], box[i]
    out, i, j = bytearray(), 0, 0
    for byte in data:
        i = (i + 1) % 256
        j = (j + box[i]) % 256
        box[i], box[j] = box[j], box[i]
        out.append(byte ^ box[(box[i] + box[j]) % 256])
    return bytes(out)


def password():
    """Locked with "invented", in the oldest of the ways that PDF knows, which is the shortest to write."""
    padding = bytes.fromhex("28bf4e5e4e758a4164004e56fffa01082e2e00b6d0683e802f0ca9fe6453697a")
    word = (b"invented" + padding)[:32]
    identity = hashlib.md5(b"an invented file").digest()
    owner = rc4(hashlib.md5(word).digest()[:5], word)
    allowed = -4
    key = hashlib.md5(word + owner + struct.pack("<i", allowed) + identity).digest()[:5]
    user = rc4(key, padding)
    pdf = Pdf()
    root = pdf.add("<< /Type /Catalog /Pages 2 0 R >>")
    pdf.add("<< /Type /Pages /Count 1 /Kids [3 0 R] >>")
    pdf.add("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 4 0 R >>")
    own_key = hashlib.md5(key + (4).to_bytes(3, "little") + bytes(2)).digest()[:10]
    pdf.stream(rc4(own_key, b"0 g 100 100 395 642 re f\n"), more="", packed=False)
    lock = pdf.add(f"<< /Filter /Standard /V 1 /R 2 /O <{owner.hex()}> /U <{user.hex()}> /P {allowed} >>")
    return pdf.simple(root, f"/Encrypt {lock} 0 R /ID [<{identity.hex()}> <{identity.hex()}>]")


def no_pages():
    pdf = Pdf()
    root = pdf.add("<< /Type /Catalog /Pages 2 0 R >>")
    pdf.add("<< /Type /Pages /Count 0 /Kids [] >>")
    return pdf.simple(root)


PDFS = {
    "300-pages.pdf": pages_300,
    "10000-pages.pdf": pages_10000,
    "cut.pdf": cut,
    "loop.pdf": loop,
    "200-metres.pdf": metres_200,
    "picture-bomb.pdf": picture_bomb,
    "endless.pdf": endless,
    "password.pdf": password,
    "no-pages.pdf": no_pages,
}


def ffmpeg(name, *arguments):
    # Without the version of ffmpeg in the file, two computers make more nearly the same one.
    subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *arguments, "-fflags", "+bitexact", "-flags:v", "+bitexact", "-flags:a", "+bitexact", FILES / name], check=True)


def color(name, seconds, size="160x90"):
    return ["-f", "lavfi", "-i", f"color={name}:size={size}:rate=10:duration={seconds}"]


def videos():
    # Red for ten seconds, then blue: the color says where the player is. A whole picture every second, to jump to.
    # The grain makes them larger, because Android's player looks through the first 128 KB of every file before it plays.
    sound = ["-f", "lavfi", "-i", "sine=frequency=330:sample_rate=22050:duration=20"]
    picture = ["-c:v", "libx264", "-profile:v", "baseline", "-pix_fmt", "yuv420p", "-g", "10"]
    grain = ["-b:v", "100k", "-maxrate", "120k", "-bufsize", "120k"]
    both = [*color("red", 10), *color("blue", 10), *sound, "-filter_complex", "[0][1]concat=n=2,noise=alls=12:all_seed=1:allf=t[v]", "-map", "[v]", "-map", "2", *picture, *grain, "-c:a", "aac", "-b:a", "24k"]
    ffmpeg("table-at-end.mp4", *both)
    ffmpeg("table-at-start.mp4", *both, "-movflags", "+faststart")
    whole = (FILES / "table-at-end.mp4").read_bytes()
    (FILES / "cut.mp4").write_bytes(whole[:len(whole) // 2])
    # Lies on its side in the file and says that it wants to be turned, as phones write them.
    ffmpeg("lying.mp4", *color("green", 2), *picture)
    turned = FILES / "turned.mp4"
    subprocess.run(["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", "-display_rotation", "90", "-i", FILES / "lying.mp4", "-c", "copy", "-fflags", "+bitexact", turned], check=True)
    (FILES / "lying.mp4").unlink()
    ffmpeg("unknown-picture.mov", *color("red", 1, "64x64"), "-f", "lavfi", "-i", "sine=duration=1", "-c:v", "prores_ks", "-c:a", "aac", "-b:a", "24k")
    ffmpeg("only-sound.mp4", "-f", "lavfi", "-i", "sine=duration=2", "-c:a", "aac", "-b:a", "24k")
    # A photo by the name of a PDF.
    ffmpeg("photo.jpg", *color("orange", 1, "320x200"), "-frames:v", "1", "-update", "1")
    (FILES / "photo.jpg").rename(FILES / "photo.pdf")


if __name__ == "__main__":
    FILES.mkdir(exist_ok=True)
    for name, make in PDFS.items():
        (FILES / name).write_bytes(make())
    if sys.argv[1:] != ["pdf"]:
        videos()
    for file in sorted(FILES.iterdir()):
        print(f"{file.stat().st_size:>9,}  {file.name}")
