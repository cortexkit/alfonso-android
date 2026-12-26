"""Reads what an Android package is made of: the files in a ZIP, the parts of a native library and the classes of a DEX.

compare-builds.py names a difference with it, and release_checks.py looks for what may not be in a release. Both formats
are read here by hand, because the tools of the SDK print them for people and leave parts out.

  https://source.android.com/docs/core/runtime/dex-format
  https://refspecs.linuxfoundation.org/elf/gabi4+/contents.html
"""
import hashlib
import struct


class Unreadable(Exception):
    """A file isn't what its name says, or has a form that this program doesn't know. Never the same as "nothing found"."""


def digest(data):
    return hashlib.sha256(data).hexdigest()


# ---- ELF, a native library ----


class Library:
    """What a native library says of itself. `sections` are (name, offset, bytes)."""

    PROCESSORS = {183: "arm64-v8a", 40: "armeabi-v7a", 62: "x86_64", 3: "x86"}

    def __init__(self, data):
        if data[:4] != b"\x7fELF" or len(data) < 52 or data[4] not in (1, 2) or data[5] != 1:
            raise Unreadable("no native library, or none in a form that Android loads")
        self.data = data
        self.is_64_bit = data[4] == 2
        try:
            self._read()
        except (struct.error, IndexError, ValueError) as error:
            raise Unreadable(f"a damaged native library: {error}") from error

    def _read(self):
        data = self.data
        machine, = struct.unpack_from("<H", data, 18)
        self.processor = self.PROCESSORS.get(machine, f"processor {machine}")
        if self.is_64_bit:
            segments_at, sections_at = struct.unpack_from("<QQ", data, 32)
            segment_size, segments, section_size, sections, names = struct.unpack_from("<HHHHH", data, 54)
        else:
            segments_at, sections_at = struct.unpack_from("<II", data, 28)
            segment_size, segments, section_size, sections, names = struct.unpack_from("<HHHHH", data, 42)

        # The parts that are loaded into memory each say at which steps they may begin.
        self.steps = []
        for number in range(segments):
            at = segments_at + segment_size * number
            kind, = struct.unpack_from("<I", data, at)
            step, = struct.unpack_from("<Q", data, at + 48) if self.is_64_bit else struct.unpack_from("<I", data, at + 28)
            if kind == 1:
                self.steps.append(step)
        if not self.steps:
            raise Unreadable("a native library without anything to load")

        found = []
        for number in range(sections):
            at = sections_at + section_size * number
            name, kind = struct.unpack_from("<II", data, at)
            offset, size = struct.unpack_from("<QQ", data, at + 24) if self.is_64_bit else struct.unpack_from("<II", data, at + 16)
            found.append((name, kind, offset, size))
        self.sections = []
        if found:
            _, _, start, size = found[names]
            texts = data[start:start + size]
            for name, kind, offset, size in found[1:]:
                word = texts[name:texts.index(b"\0", name)].decode("utf-8", "replace")
                # 8 is a section that only takes room in memory and has no bytes in the file.
                self.sections.append((word, offset, b"" if kind == 8 else data[offset:offset + size]))

    def left_over(self):
        """The names of sections that only debugging needs. A stripped library has none."""
        return [name for name, _, _ in self.sections if name in (".symtab", ".strtab") or name.startswith((".debug_", ".zdebug_"))]


# ---- DEX, the code for Java ----

# The length of each instruction in units of two bytes, from 0x00 on: how often, how long.
_LENGTHS = [
    length
    for count, length in (
        (2, 1), (1, 2), (1, 3), (1, 1), (1, 2), (1, 3), (1, 1), (1, 2), (1, 3), (9, 1), (1, 2), (1, 3), (1, 2), (1, 2),
        (1, 3), (1, 5), (1, 2), (1, 2), (1, 3), (1, 2), (2, 1), (2, 2), (1, 1), (2, 2), (3, 3), (2, 1), (1, 2), (3, 3),
        (17, 2), (6, 1), (42, 2), (5, 3), (1, 1), (5, 3), (2, 1), (21, 1), (32, 2), (32, 1), (19, 2), (23, 1), (2, 4),
        (2, 3), (2, 2),
    )
    for _ in range(count)
]
assert len(_LENGTHS) == 256

# Which instructions carry the number of a thing that stands in another table, in their second unit.
_NAMES = {}
for _codes, _table in (
    ((0x1A, 0x1B), "string"),
    ((0x1C, 0x1F, 0x20, 0x22, 0x23, 0x24, 0x25), "type"),
    (range(0x52, 0x6E), "field"),
    ((*range(0x6E, 0x73), *range(0x74, 0x79), 0xFA, 0xFB), "method"),
    ((0xFC, 0xFD), "call site"),
    ((0xFE,), "method handle"),
    ((0xFF,), "proto"),
):
    for _code in _codes:
        _NAMES[_code] = _table

# The parts of a DEX file as its own list of contents names them.
_PARTS = {
    0x0000: "header", 0x0001: "strings", 0x0002: "types", 0x0003: "protos", 0x0004: "fields", 0x0005: "methods",
    0x0006: "classes", 0x0007: "call sites", 0x0008: "method handles", 0x1000: "list of contents", 0x1001: "type lists",
    0x1002: "annotation set lists", 0x1003: "annotation sets", 0x2000: "class data", 0x2001: "code", 0x2002: "string data",
    0x2003: "debug info", 0x2004: "annotations", 0x2005: "static values", 0x2006: "annotation directories",
    0xF000: "hidden API",
}


class Dex:
    """The classes of a DEX file, each with a digest that doesn't depend on the other classes.

    In the file, code names a thing by its place in a sorted table. One new text moves all that follow, and nearly every
    class then has other bytes. So the names themselves go into the digest, and only what really differs is different.
    """

    def __init__(self, data):
        if data[:4] != b"dex\n" or len(data) < 112:
            raise Unreadable("no DEX file")
        self.version = data[4:7].decode("ascii", "replace")
        if self.version > "040":
            # Several files in one, with offsets that count from the first. R8 doesn't write it for the Android versions we support.
            raise Unreadable(f"a DEX file of version {self.version}, which this program can't read")
        self.data = data
        try:
            self._read()
        except (struct.error, IndexError, KeyError, ValueError) as error:
            raise Unreadable(f"a damaged DEX file: {type(error).__name__} {error}") from error

    def _read(self):
        head = struct.unpack_from("<20I", self.data, 32)
        contents = head[5]
        self._tables = dict(zip(("string", "type", "proto", "field", "method", "class"), zip(head[6:18:2], head[7:18:2])))
        self.parts = []
        for number in range(self._u32(contents)):
            kind, _, count, offset = struct.unpack_from("<HHII", self.data, contents + 4 + 12 * number)
            self.parts.append((_PARTS.get(kind, f"part {kind:#x}"), offset))
            if kind == 0x0007:
                self._tables["call site"] = (count, offset)
            if kind == 0x0008:
                self._tables["method handle"] = (count, offset)
        self.strings = [self._string(number) for number in range(self._tables["string"][0])]
        self.classes = {}
        count, start = self._tables["class"]
        for number in range(count):
            entry = struct.unpack_from("<8I", self.data, start + 32 * number)
            self.classes[self._name("type", entry[0])] = self._class(entry)

    def method(self, number):
        """The method with this place in the table, as "Lits/Class;.name:(types)type"."""
        return self._name("method", number)

    # The small numbers of the format.

    def _u16(self, at):
        return struct.unpack_from("<H", self.data, at)[0]

    def _u32(self, at):
        return struct.unpack_from("<I", self.data, at)[0]

    def _leb(self, at):
        """A number that takes as many bytes as it needs, and where the next thing begins."""
        value = shift = 0
        while True:
            byte = self.data[at]
            at += 1
            value |= (byte & 0x7F) << shift
            shift += 7
            if byte < 0x80:
                return value, at

    def _signed_leb(self, at):
        value, end = self._leb(at)
        bits = 7 * (end - at)
        return value - (1 << bits) if value >> (bits - 1) else value, end

    def _entry(self, table, number, size):
        count, start = self._tables[table]
        if number >= count:
            raise ValueError(f"{table} {number} of {count}")
        return start + size * number

    def _string(self, number):
        at = self._u32(self._entry("string", number, 4))
        _, at = self._leb(at)
        return self.data[at:self.data.index(b"\0", at)].decode("utf-8", "surrogateescape")

    def _types(self, at):
        return "" if at == 0 else " ".join(self._name("type", self._u16(at + 4 + 2 * i)) for i in range(self._u32(at)))

    def _name(self, table, number):
        """A thing of one of the tables, said with names only."""
        if table == "string":
            return self.strings[number]
        if table == "type":
            return self.strings[self._u32(self._entry(table, number, 4))]
        if table == "proto":
            at = self._entry(table, number, 12)
            return f"({self._types(self._u32(at + 8))}){self._name('type', self._u32(at + 4))}"
        if table in ("field", "method"):
            at = self._entry(table, number, 8)
            kind = self._name("type" if table == "field" else "proto", self._u16(at + 2))
            return f"{self._name('type', self._u16(at))}.{self._name('string', self._u32(at + 4))}:{kind}"
        if table == "method handle":
            at = self._entry(table, number, 8)
            kind = self._u16(at)
            return f"handle {kind} {self._name('field' if kind < 4 else 'method', self._u16(at + 4))}"
        if table == "call site":
            return repr(self._values(self._u32(self._entry(table, number, 4)))[0])
        raise KeyError(table)

    def _class(self, entry):
        """What makes up a class: its digest, and the digest of each method."""
        kind, flags, parent, interfaces, source, annotations, body, statics = entry
        none = 0xFFFFFFFF
        whole = [flags, "" if parent == none else self._name("type", parent), self._types(interfaces)]
        whole.append("" if source == none else self._name("string", source))
        whole.append(self._annotations(annotations))
        whole.append(self._values(statics)[0] if statics else [])
        methods = {}
        if body:
            counts, at = [], body
            for _ in range(4):
                count, at = self._leb(at)
                counts.append(count)
            for table, amount in zip(("field", "field", "method", "method"), counts):
                number = 0
                for _ in range(amount):
                    step, at = self._leb(at)
                    number += step
                    access, at = self._leb(at)
                    name = self._name(table, number)
                    if table == "field":
                        whole.append((name, access))
                    else:
                        code, at = self._leb(at)
                        short = name.split(".", 1)[1] if "." in name else name
                        methods[short] = digest(repr((name, access, self._code(code))).encode("utf-8", "surrogatepass"))
        whole.append(sorted(methods.items()))
        return digest(repr(whole).encode("utf-8", "surrogatepass")), methods

    def _code(self, at):
        if at == 0:
            return None
        registers, ins, outs, tries, debug, length = struct.unpack_from("<HHHHII", self.data, at)
        start = at + 16
        units = struct.unpack_from(f"<{length}H", self.data, start)
        said, position = [], 0
        while position < length:
            unit = units[position]
            code = unit & 0xFF
            if unit == 0x0100:
                size = 4 + 2 * units[position + 1]
            elif unit == 0x0200:
                size = 2 + 4 * units[position + 1]
            elif unit == 0x0300:
                width, count = units[position + 1], units[position + 2] | units[position + 3] << 16
                size = 4 + (width * count + 1) // 2
            else:
                size = _LENGTHS[code]
            words = list(units[position:position + size])
            if len(words) != size:
                raise ValueError("code ends inside an instruction")
            if unit not in (0x0100, 0x0200, 0x0300) and code in _NAMES:
                number = words[1]
                if code == 0x1B:
                    number |= words[2] << 16
                    words[2] = 0
                words[1] = self._name(_NAMES[code], number)
                if code in (0xFA, 0xFB):
                    words[3] = self._name("proto", words[3])
            said.append(words)
            position += size
        return registers, ins, outs, said, self._tries(start + 2 * (length + (length & 1 if tries else 0)), tries), self._debug(debug)

    def _tries(self, at, count):
        if not count:
            return []
        ranges = [struct.unpack_from("<IHH", self.data, at + 8 * number) for number in range(count)]
        lists = at + 8 * count
        said = []
        for start, length, offset in ranges:
            catches, place = self._signed_leb(lists + offset)
            handlers = []
            for _ in range(abs(catches)):
                kind, place = self._leb(place)
                address, place = self._leb(place)
                handlers.append((self._name("type", kind), address))
            if catches <= 0:
                address, place = self._leb(place)
                handlers.append(("", address))
            said.append((start, length, handlers))
        return said

    def _debug(self, at):
        """Which line of the source each step of the code comes from. A crash report shows it."""
        if at == 0:
            return None
        said = []

        def number(minus=0):
            nonlocal at
            value, at = self._leb(at)
            return value - minus

        def name(table):
            value = number(1)
            return None if value < 0 else self._name(table, value)

        said.append(number())
        said += [name("string") for _ in range(number())]
        while True:
            code = self.data[at]
            at += 1
            said.append(code)
            if code == 0:
                return said
            if code in (1, 5, 6):
                said.append(number())
            elif code == 2:
                value, at = self._signed_leb(at)
                said.append(value)
            elif code in (3, 4):
                said += [number(), name("string"), name("type")]
                if code == 4:
                    said.append(name("string"))
            elif code == 9:
                said.append(name("string"))

    def _annotations(self, at):
        if at == 0:
            return []
        whole, fields, methods, parameters = struct.unpack_from("<4I", self.data, at)
        said = [self._annotation_set(whole)]
        at += 16
        for table, count in (("field", fields), ("method", methods), ("method", parameters)):
            for _ in range(count):
                number, place = struct.unpack_from("<II", self.data, at)
                at += 8
                said.append((self._name(table, number), place and (
                    self._annotation_set(place) if len(said) <= fields + methods
                    else [self._annotation_set(self._u32(place + 4 + 4 * i)) for i in range(self._u32(place))]
                )))
        return said

    def _annotation_set(self, at):
        if at == 0:
            return []
        said = []
        for number in range(self._u32(at)):
            place = self._u32(at + 4 + 4 * number)
            said.append((self.data[place], self._annotation(place + 1)[0]))
        return said

    def _annotation(self, at):
        kind, at = self._leb(at)
        count, at = self._leb(at)
        said = [self._name("type", kind)]
        for _ in range(count):
            name, at = self._leb(at)
            value, at = self._value(at)
            said.append((self._name("string", name), value))
        return said, at

    def _values(self, at):
        count, at = self._leb(at)
        said = []
        for _ in range(count):
            value, at = self._value(at)
            said.append(value)
        return said, at

    def _value(self, at):
        head = self.data[at]
        at += 1
        kind, extra = head & 0x1F, head >> 5
        if kind == 0x1C:
            return self._values(at)
        if kind == 0x1D:
            return self._annotation(at)
        if kind in (0x1E, 0x1F):
            return (kind, extra), at
        size = extra + 1
        raw = self.data[at:at + size]
        tables = {0x15: "proto", 0x16: "method handle", 0x17: "string", 0x18: "type", 0x19: "field", 0x1A: "method", 0x1B: "field"}
        if kind in tables:
            return (kind, self._name(tables[kind], int.from_bytes(raw, "little"))), at + size
        return (kind, raw), at + size


def java_name(descriptor):
    """`La/b/C;` as people write it: a.b.C."""
    return descriptor[1:-1].replace("/", ".") if descriptor.startswith("L") and descriptor.endswith(";") else descriptor


class NameMap:
    """The list that the shrinker writes beside its result: which class, function and field has which short name."""

    def __init__(self, text):
        self.text = text
        self.id = None
        self.classes = {}
        for line in text.splitlines():
            if line.startswith("# pg_map_id: "):
                self.id = line.split(": ", 1)[1].strip()
            elif line and line[0] not in " #" and line.endswith(":") and " -> " in line:
                original, short = line[:-1].split(" -> ")
                self.classes[short] = original
        if not self.id or not self.classes:
            raise Unreadable("no name map of R8")
