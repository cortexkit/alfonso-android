"""What is checked on a finished package, one function for each row. scripts/check-app.py calls them.

Each function gets a `Package` and gives back its problems as sentences. None of them reads the sources of the app: a
library or a wrong setting can bring in what no source shows. They read the lists in app/, which say what is meant to be.

A check that can't look raises `CouldNotLook`. It never passes instead.
"""
import json
import re
import struct
import zipfile
import zlib
from pathlib import Path

from package_parts import Dex, Library, NameMap, Unreadable, digest, java_name

ROOT = Path(__file__).resolve().parent.parent
LISTS = ROOT / "app"
SWITCHES = LISTS / "test-switches.txt"
ADDRESSES = LISTS / "allowed-addresses.txt"
SIZES = LISTS / "size-limits.txt"
LAST_FORMATS = LISTS / "last-release-formats.txt"
PAGE = LISTS / "src/main/assets/licenses.json"
GOOGLE = LISTS / "google-services.json"

NAME = "io.cortexkit.alfonso"
# The native library with the core of the app. It alone knows the formats of the files on the phone.
OURS = "libphone_jni.so"
# All that Rust has built. The others come from Android's libraries.
FROM_RUST = (OURS, "libalfonso_diagram.so")
PAGE_IN_PACKAGE = "assets/licenses.json"
# Android 15 and newer can work with memory pages of this size, and then loads no 64-bit library that is laid out for
# smaller ones. Phones that run 32 bits never have them.
PAGE_OF_MEMORY = 16 * 1024


class CouldNotLook(Exception):
    pass


def lines_of(file):
    """The lines of one of the lists, without what is said about them."""
    if not file.is_file():
        raise CouldNotLook(f"the list {file.name} is missing")
    lines = [re.split(r"(?:^|\s)#", line, maxsplit=1)[0].strip() for line in file.read_text().splitlines()]
    return [line for line in lines if line]


class Package:
    """A finished APK, and the name map of the shrinker that belongs to it."""

    def __init__(self, path, name_map=None):
        self.path = Path(path)
        self.map_file = name_map
        with zipfile.ZipFile(self.path) as zipped:
            self.entries = sorted(zipped.infolist(), key=lambda entry: entry.header_offset)
            self.contents = {entry.filename: zipped.read(entry) for entry in self.entries}
        if len(self.contents) != len(self.entries):
            raise CouldNotLook("two files in the package have the same name, and only one of them would be looked at")

    def start_of(self, entry):
        """Where the content of a file begins, behind its own header."""
        with self.path.open("rb") as file:
            file.seek(entry.header_offset + 26)
            lengths = file.read(4)
        return entry.header_offset + 30 + int.from_bytes(lengths[:2], "little") + int.from_bytes(lengths[2:], "little")

    def libraries(self):
        """(processor, file, entry) of each native library."""
        for entry in self.entries:
            inside = re.fullmatch(r"lib/([^/]+)/([^/]+)", entry.filename)
            if inside:
                yield inside.group(1), inside.group(2), entry

    def names(self):
        """The real names of all code that is in the package. The shrinker has replaced most of them by short ones."""
        code = b"".join(content for name, content in self.contents.items() if name.endswith(".dex"))
        if not code:
            raise CouldNotLook("there is no code for Java in the package")
        if self.map_file is None:
            raise CouldNotLook("without the name map (mapping.txt) nobody can say which classes the short names in the code stand for")
        try:
            names = NameMap(Path(self.map_file).read_text())
        except (OSError, Unreadable) as error:
            raise CouldNotLook(f"the name map can't be read: {error}") from error
        # The shrinker writes the number of the map into the code it belongs to.
        if f'"pg-map-id":"{names.id}"'.encode() not in code:
            raise CouldNotLook("the name map belongs to another package")
        return names.text


# ---- What kind of build it is ----


def kind_of_build(manifest, number):
    """`manifest` is the first element of the manifest, as check-app.py reads it."""
    problems = []
    said = manifest.attributes
    if said.get("package") != NAME:
        problems.append(f"its name is {said.get('package')} and not {NAME}")
    if said.get("versionCode") != str(number):
        problems.append(f"its number is {said.get('versionCode')} and not {number}")
    application = next(manifest.all("application")).attributes
    if application.get("testOnly", "false") != "false":
        problems.append("it's made only for tests, and Google refuses it")
    if any(element.attributes.get("shell", "false") != "false" for element in manifest.all("profileable")):
        problems.append("it's made for measuring: the shell of adb may look at how it works")
    return problems


def page_without_network(manifest):
    """Whether Android keeps the page of a Fonso without network away from it.

    Its process has to be denied the network by an entry in `<processes>` of the app's own manifest. When that entry stands in the manifest of a
    module, the build tools drop it without a word, and the page would have the network.
    """
    screen = next((one for one in manifest.all("activity") if one.attributes.get("name", "").endswith(".PageWithoutNetworkActivity")), None)
    if screen is None:
        return ["the screen for a web page without network isn't in the manifest"]
    for process in manifest.all("process"):
        if process.attributes.get("process") == screen.attributes.get("process", "the app's own"):
            if any(denied.attributes.get("name") == "android.permission.INTERNET" for denied in process.all("deny-permission")):
                return []
    return ["a web page of a Fonso without network could reach it: its process isn't denied the network"]


# ---- Alerts ----


def alerts(package):
    """Whether the app knows its project at Google.

    Without that no alert ever comes, and nothing else fails. Only Settings has a sentence about it, and that one blames the phone.
    """
    try:
        said = json.loads(GOOGLE.read_text())
        client = next(client for client in said["client"] if client["client_info"]["android_client_info"]["package_name"] == NAME)
        values = {
            "number": said["project_info"]["project_number"],
            "name": said["project_info"]["project_id"],
            "id for this app": client["client_info"]["mobilesdk_app_id"],
            "key": client["api_key"][0]["current_key"],
        }
    except (OSError, ValueError, LookupError, StopIteration) as error:
        raise CouldNotLook(f"{GOOGLE.name} doesn't say which project at Google the app belongs to") from error
    code = [content for name, content in package.contents.items() if name.endswith(".dex")]
    return [
        f"no alert can come: the {what} of its project at Google isn't in the code" for what, value in values.items()
        if not any(value.encode() in content for content in code)
    ]


# ---- Test switches ----


def test_switches(package):
    switches = lines_of(SWITCHES)
    if not switches:
        raise CouldNotLook(f"{SWITCHES.name} names nothing")
    places = {"the names of the code": package.names().encode(), "the names of the files": "\n".join(package.contents).encode()}
    places.update((name, content) for name, content in package.contents.items() if name != PAGE_IN_PACKAGE)
    problems = []
    for switch in switches:
        # The name of a class has points in the name map and strokes in the code.
        words = {switch, switch.replace(".", "/")}
        forms = [word.encode(way) for word in words for way in ("utf-8", "utf-16-le")]
        problems += [f"a test switch: \"{switch}\" is in {place}" for place, content in places.items() if any(form in content for form in forms)]
    return problems


# ---- Addresses ----

_URL = re.compile(r"([a-zA-Z][a-zA-Z0-9+.-]*)://([a-zA-Z0-9_\[\].:%@-]*)")
_NUMBERS = re.compile(r"(?<![\w.])(\d{1,3}(?:\.\d{1,3}){3})(?![\w.])")
_NEAR = re.compile(r"(?<![\w.$/-])((?:[\w-]+\.)*(?:localhost|[\w-]+\.(?:local|internal|lan|localdomain)))(?![\w.$/-])")
_OF_CORTEXKIT = re.compile(r"(?<![\w.-])((?:[a-z0-9-]+\.)+cortexkit\.(?:io|dev|com|net|org))")

# Rust puts its texts side by side without anything between them: "ws" and "://" and "Deadlock" look like an address there,
# and so does "on it." in front of "internal error". So in a native library only this counts: a name with a dot, a name or
# number with a port, and localhost.
_NATIVE_URL = re.compile(r"(https?|wss?|[a-zA-Z][a-zA-Z0-9+-]*?)://(?:[\w%.-]+@)?(\[[0-9a-fA-F:.]+\](?::\d+)?|localhost(?::\d+)?|[\w-]+(?:\.[\w-]+)+(?::\d+)?|[\w-]+:\d+)")
_NATIVE_NUMBERS = re.compile(r"(?<![\d.])(\d{1,3}(?:\.\d{1,3}){3})(?![\d.])")
_NATIVE_NEAR = re.compile(r"(localhost|(?:[\w-]+\.)+(?:local|internal|lan|localdomain):\d+)")


# One text in the native library is full of addresses, and nothing opens them: the public list of internet domain endings
# (https://publicsuffix.org), whose comments name the home page of nearly every registry. `aft-secret-rules` has the whole
# file in it, to know which part of a name belongs to somebody. So the check takes this one text out before it looks, and
# only if it's exactly the text whose SHA-256 stands in app/allowed-addresses.txt behind the word "domain-endings".
#
# When the check says that the list is another one, a new version of that library has brought a newer list. Compare the
# library's file `src/scope/public_suffix_list.dat` with the one of the version before: only domain endings and comments
# may be new. `shasum -a 256` of the new file has to give the number that the check names. Then write it down there.
_ENDINGS = re.compile(
    rb"// This Source Code Form is subject to the terms of the Mozilla Public\n"
    rb"(?:(?!// This Source Code Form is).)*?// ===BEGIN ICANN DOMAINS===\n.*?// ===END PRIVATE DOMAINS===\n",
    re.DOTALL,
)
ENDINGS = "domain-endings"


def without_domain_endings(content):
    """The file without the lists of domain endings in it, and the SHA-256 of each."""
    sums = [digest(found) for found in _ENDINGS.findall(content)]
    # The empty byte keeps the texts before and after it apart.
    return _ENDINGS.sub(b"\0", content), sums


def is_no_host(scheme, host):
    """Whether something of the form "a://b" in a native library is no address, but texts that happen to lie side by side.

    Rust puts nothing between two texts. So a text that ends in "no", then "://", then "too_large" and "review.list" look like
    one address, and in the next build others lie there. A computer's name has no underscore, and no part of it ends with a
    hyphen, as in "arpa://https-._". So one of these before the first dot says that this is none. With a scheme that opens a
    connection it's looked at all the same.
    """
    first = host.partition(".")[0]
    return scheme not in ("https", "http", "wss", "ws") and ("_" in first or first.endswith("-"))


# The compiler cuts short texts into pieces of 16 bytes, and in the native library anything can lie right behind one. So of
# "http://www.w3.org/2000/svg", the name of the words in a drawing, "http://www.w3.or" can be left with "selector" behind it.
# Letters behind that one piece are let through, and only if the text ends with them: a dot, a digit, a colon, a slash or an
# "@" would make an address of it. No other address gets this, because its piece could hide a real one: the first 16
# characters of "https://github.com" and an "n" are "https://github.cn".
DRAWINGS = "http://www.w3.org"
# In code for the processor other bytes than letters can follow, too. A name has only ASCII, so nothing of a name comes behind one that isn't.
_PIECE_OF_DRAWINGS = re.compile(r"http://www\.w3\.or(?:(?=[^\x00-\x7f])|(?!g)[a-zA-Z_]+(?=[^\x00-\x7f]|[^\w.:/@-]|$))")


def scheme_in(letters):
    """The scheme at the end of these letters. Other ones may stand in front of it: in a native library those of the text before, and in Android's
    code the length of the text, which is an "A" for 65 signs and a "z" for 122."""
    return next((known for known in ("https", "http", "wss", "ws") if letters.endswith(known)), letters)


def addresses_in(text, is_native):
    """Everything in a text that names a computer."""
    if is_native:
        for letters, host in _NATIVE_URL.findall(text):
            scheme = scheme_in(letters)
            if not is_no_host(scheme, host):
                yield f"{scheme}://{host}"
    else:
        for letters, host in _URL.findall(text):
            yield f"{scheme_in(letters.lower())}://{host.rpartition('@')[2].rstrip('.-')}"
    for number in (_NATIVE_NUMBERS if is_native else _NUMBERS).findall(text):
        if all(int(part) < 256 for part in number.split(".")):
            yield number
    yield from (_NATIVE_NEAR if is_native else _NEAR).findall(text)
    yield from _OF_CORTEXKIT.findall(text)


# In signs, by the rules of the internet's names.
LONGEST_NAME = 253


def allowed_as(address, allowed, is_native):
    """The line of the list that allows an address, or None."""
    if address in allowed:
        return address
    for known in allowed:
        host = known.rpartition("://")[2]
        if "." not in host:
            continue
        if address == host:
            return known
        if not is_native:
            continue
        # The next text follows at once: "https://rdv.cortexkit.iofailed". Only letters may: a dot, a colon or a hyphen
        # there would make another computer of it.
        if address.startswith(known) and re.fullmatch(r"[a-zA-Z_][\w]*", address[len(known):]):
            return known
        # Many texts with dots in them can follow, such as the names of operations. No computer's name is that long, so then
        # it isn't another computer.
        if address.startswith(known) and address[len(known)].isalpha() and len(address.rpartition("://")[2]) > LONGEST_NAME:
            return known
        # And in front of a name without "https://" stands the end of the text before it.
        if address.endswith(host) and "://" not in address and re.fullmatch(r"[\w-]*\w", address[:-len(host)]):
            return known
        # The compiler cuts short texts into pieces of 16 bytes: "http://www.w3.or".
        if len(address) == 16 and known.startswith(address):
            return known
    return None


def addresses(package):
    lines = lines_of(ADDRESSES)
    if not lines:
        raise CouldNotLook(f"{ADDRESSES.name} names nothing")
    endings = {line.split()[-1] for line in lines if line.split()[0] == ENDINGS}
    allowed = {line for line in lines if line.split()[0] != ENDINGS}
    found, used, other_endings = {}, set(), {}
    for name, content in package.contents.items():
        if name == PAGE_IN_PACKAGE:
            # The texts of the licenses are full of addresses. `licenses` compares this file byte by byte instead.
            continue
        is_native = content[:4] == b"\x7fELF"
        if is_native:
            content, sums = without_domain_endings(content)
            for one in set(sums) - endings:
                other_endings.setdefault(one, []).append(name)
        texts = [content.decode("latin-1")]
        if not is_native:
            # Android's own files hold text in both ways, and a typeface has the bytes in the other order.
            texts += [content[skip:].decode(way, "replace") for way in ("utf-16-le", "utf-16-be") for skip in (0, 1)]
        if is_native and DRAWINGS in allowed:
            texts = [_PIECE_OF_DRAWINGS.sub("\0", text) for text in texts]
        for text in texts:
            for address in addresses_in(text, is_native):
                line = allowed_as(address, allowed, is_native)
                if line is None:
                    found.setdefault(address, set()).add(name)
                else:
                    used.add(line)
    # Read one byte too late, a text with two bytes for each letter lacks its beginning. That isn't a second address.
    for address in list(found):
        if any(other != address and other.endswith(address) and files >= found[address] for other, files in found.items()):
            del found[address]
    if allowed - used:
        print(f"  {ADDRESSES.name} also allows what isn't in this package: {', '.join(sorted(allowed - used))}")
    problems = [
        f"the list of domain endings in {', '.join(sorted(files))} isn't the one that {ADDRESSES.name} names. How to compare them stands "
        f"above `_ENDINGS` in scripts/release_checks.py. Its line would be: {ENDINGS} {one}"
        for one, files in sorted(other_endings.items())
    ]
    return problems + [f"an address that isn't on the list: {address} in {', '.join(sorted(files)[:3])}" for address, files in sorted(found.items())]


# ---- Native libraries ----


def native_libraries(package, processors):
    problems = []
    seen = {}
    for processor, name, entry in package.libraries():
        seen.setdefault(processor, set()).add(name)
        place = entry.filename
        try:
            library = Library(package.contents[place])
        except Unreadable as error:
            problems.append(f"{place}: {error}")
            continue
        if library.processor != processor:
            problems.append(f"{place} is made for {library.processor}")
        if library.left_over():
            problems.append(f"{place} isn't stripped: {', '.join(library.left_over())}")
        if library.is_64_bit and any(step % PAGE_OF_MEMORY for step in library.steps):
            problems.append(f"{place} is laid out for memory pages of {min(library.steps)} bytes and not of {PAGE_OF_MEMORY}")
        if entry.compress_type != zipfile.ZIP_STORED:
            problems.append(f"{place} is compressed, so Android has to unpack a second copy of it")
        elif library.is_64_bit and package.start_of(entry) % PAGE_OF_MEMORY:
            problems.append(f"{place} doesn't begin at a page of {PAGE_OF_MEMORY} bytes in the package")
    problems += [f"no native library for {processor}" for processor in processors if processor not in seen]
    return problems


# WebRTC's native code asks for these classes by their names, in both ways of writing them. The shrinker sees nobody who uses such
# a class, and takes it away or gives it another name unless a rule forbids that (call/keep-webrtc.pro). The app is built
# and starts all the same, and crashes as soon as the library is loaded.
_LOOKED_FOR = re.compile(rb"(?<![\w./])org[./](?:webrtc|jni_zero)[./]\w[\w$./]*")


def classes_for_native_code(package):
    looked_for = {}
    for _, name, entry in package.libraries():
        for found in _LOOKED_FOR.findall(package.contents[entry.filename]):
            looked_for.setdefault(found.decode().replace("/", "."), set()).add(name)
    if not looked_for:
        return []
    try:
        classes = {java_name(found) for name, content in package.contents.items() if name.endswith(".dex") for found in Dex(content).classes}
    except Unreadable as error:
        raise CouldNotLook(f"the code for Java can't be read: {error}") from error
    print(f"  native code looks for {len(looked_for)} classes by name")
    return [f"{', '.join(sorted(files))} looks for {name}, and the package has no such class" for name, files in sorted(looked_for.items()) if name not in classes]


# ---- Sizes ----


def sizes(package, processors):
    """How many bytes each part takes, as it is packed. The empty bytes between the files aren't counted: they change with the
    place of a file, and a small library would seem to grow because another one did."""
    parts = {"code": 0, "resources": 0, "licenses": 0, "other": 0}
    of_processor = {}
    for entry in package.entries:
        name, size = entry.filename, entry.compress_size
        library = re.fullmatch(r"lib/([^/]+)/(.+)", name)
        if library:
            parts[f"library {library.group(1)} {library.group(2)}"] = size
            of_processor[library.group(1)] = of_processor.get(library.group(1), 0) + size
        elif name.endswith(".dex"):
            parts["code"] += size
        elif name.startswith("res/") or name == "resources.arsc":
            parts["resources"] += size
        elif name == PAGE_IN_PACKAGE:
            parts["licenses"] += size
        else:
            parts["other"] += size
    # What one phone gets: everything but the libraries of the other processors.
    shared = sum(parts[name] for name in ("code", "resources", "licenses", "other"))
    for processor in processors:
        parts[f"phone {processor}"] = shared + of_processor.get(processor, 0)
    return parts


def with_a_tenth(size):
    return size + (size + 9) // 10


def size_limits(package, processors):
    limits = {}
    for line in lines_of(SIZES):
        part, _, limit = line.rpartition(" ")
        if not part.strip() or not limit.isdigit():
            raise CouldNotLook(f"{SIZES.name}: \"{line}\" isn't a part and a number of bytes")
        limits[part.strip()] = int(limit)
    problems = []
    for part, size in sizes(package, processors).items():
        limit = limits.get(part)
        print(f"  {part:<60} {size:>10,} bytes" + (f", at most {limit:,}" if limit is not None else ""))
        if limit is None:
            problems.append(f"the size of \"{part}\" has no limit. If the part is meant to be there: {part} {with_a_tenth(size)}")
        elif size > limit:
            problems.append(f"\"{part}\" has {size:,} bytes, and its limit is {limit:,}. If that is meant: {part} {with_a_tenth(size)}")
    return problems


# ---- The files on the phone ----

_FORMATS = re.compile(rb"alfonso-files: ((?:[a-z]+\.db=\d{3} ?)+);")


def file_formats(package, is_release):
    """An app with an older format than the last release couldn't open the files on people's phones."""
    last = {}
    for line in lines_of(LAST_FORMATS):
        file, _, version = line.partition(" ")
        if not version.strip().isdigit():
            raise CouldNotLook(f"{LAST_FORMATS.name}: \"{line}\" isn't a file and its format")
        last[file] = int(version)
    if not last:
        raise CouldNotLook(f"{LAST_FORMATS.name} names no file")
    ours = [(processor, package.contents[entry.filename]) for processor, name, entry in package.libraries() if name == OURS]
    if not ours:
        if is_release:
            raise CouldNotLook(f"{OURS} isn't in this package, and only it knows the formats of the files on the phone")
        print(f"  the formats of the files on the phone: NOT CHECKED, because {OURS} isn't in this package")
        return []
    problems = []
    for processor, content in ours:
        found = set(_FORMATS.findall(content))
        if len(found) != 1:
            raise CouldNotLook(f"{OURS} for {processor} doesn't say the formats of its files (phone_store::FORMATS)")
        formats = {name: int(version) for name, version in (part.split("=") for part in found.pop().decode().split())}
        for file, version in last.items():
            if file not in formats:
                problems.append(f"{OURS} for {processor} says nothing about {file}")
            elif formats[file] < version:
                problems.append(f"{OURS} for {processor} knows {file} up to format {formats[file]}, and the last release has written {version}")
    return problems


# ---- What Android compiles ahead ----

def compiled_ahead(package):
    """The methods that Android compiles while it installs the app, by the names that the shrinker has given them."""
    listed = package.contents.get("assets/dexopt/baseline.prof", b"")
    if listed[:8] != b"pro\x00010\x00":
        return
    parts, _, packed = struct.unpack_from("<BII", listed, 8)
    content, at, files = zlib.decompress(listed[17 : 17 + packed]), 0, []
    for _ in range(parts):
        name, types, hot, _, methods = struct.unpack_from("<HHIII", content, at)
        at += 16 + name
        files.append((content[at - name : at].decode(), types, hot, methods))
    for name, types, hot, methods in files:
        dex, number = Dex(package.contents[name]), 0
        for entry in range(at, at + hot, 4):
            step, more = struct.unpack_from("<HH", content, entry)
            if more:
                raise CouldNotLook("a method in the list of what Android compiles ahead has more than its number")
            number += step
            yield dex.method(number)
        # The types follow, and then two bits for each method: whether it's used at the start or later.
        at += hot + 2 * types + (2 * methods + 7) // 8


def start_profile(package):
    """Is app/src/main/baseline-prof.txt in the package, and does Android compile what it names?

    Nothing else says so when it's missing: the build is green, and the first pages only stutter on a cheap phone. The libraries bring
    lists of their own, so only a method of ours is a proof. The classes that the manifest names keep their names.
    """
    methods = list(compiled_ahead(package))
    ours = [method for method in methods if method.startswith("Lio/cortexkit/alfonso/")]
    if ours:
        print(f"  Android compiles {len(methods):,} methods ahead")
        return []
    return ["nothing of our own is on the list of what Android compiles ahead (app/src/main/baseline-prof.txt)"]


# ---- Licenses ----


def licenses(package, bundle=None):
    """Is the page made for the libraries that are really in the package? licenses.py compares it with the lock files."""
    if not PAGE.is_file():
        raise CouldNotLook("the page with the licenses is missing: scripts/licenses.py write")
    if package.contents.get(PAGE_IN_PACKAGE) != PAGE.read_bytes():
        return [f"the page with the licenses in the package isn't {PAGE.relative_to(ROOT)}"]
    page = json.loads(PAGE.read_text())
    listed = {entry["name"]: set() for entry in page["libraries"]}
    for entry in page["libraries"]:
        listed[entry["name"]].add(entry["version"])

    found = set()
    for name, content in package.contents.items():
        # Many of Android's libraries leave a file with their version behind.
        said = re.fullmatch(r"META-INF/([a-z][\w.-]*\.[\w.-]+)_([\w.-]+)\.version", name)
        if said:
            version = content.decode("utf-8", "replace").strip()
            found.add((":".join(said.groups()), version if re.fullmatch(r"\d[\w.+-]*", version) else None))
        if name.rpartition("/")[2] in FROM_RUST:
            # A panic says where in which crate it happened.
            crates = re.findall(rb"registry/src/[\w.-]+/([a-zA-Z0-9_-]+?)-(\d+\.\d+\.\d+[\w.+-]*)/", content)
            if not crates:
                raise CouldNotLook(f"{name} names none of its crates")
            found |= {(crate.decode(), version.decode()) for crate, version in crates}
    if bundle is not None:
        found |= libraries_of_bundle(bundle)
    if not found:
        raise CouldNotLook("the package names none of its libraries")
    print(f"  {len(found)} libraries name themselves in it, and the page has {len(page['libraries'])}")
    return [
        f"{name} {version or ''}".strip() + " is in the package and not on the page with the licenses"
        for name, version in sorted(found, key=str)
        if name not in listed or (version is not None and version not in listed[name])
    ]


def libraries_of_bundle(bundle):
    """The Android plugin writes a complete list into the bundle, for Google. It's a message in the form of protobuf."""
    inside = "BUNDLE-METADATA/com.android.tools.build.libraries/dependencies.pb"
    if inside not in bundle:
        raise CouldNotLook("the bundle doesn't say which libraries are in it")
    found = set()
    for field, library in fields_of(bundle[inside]):
        if field != 1:
            continue
        for kind, maven in fields_of(library):
            if kind == 1:
                said = {number: value.decode() for number, value in fields_of(maven) if isinstance(value, bytes)}
                found.add((f"{said[1]}:{said[2]}", said[5]))
    if not found:
        raise CouldNotLook("the bundle's list of libraries is empty or has another form")
    return found


def fields_of(message):
    at = 0

    def number():
        nonlocal at
        value = shift = 0
        while True:
            byte = message[at]
            at += 1
            value |= (byte & 0x7F) << shift
            shift += 7
            if byte < 0x80:
                return value

    while at < len(message):
        key = number()
        if key & 7 == 0:
            yield key >> 3, number()
        elif key & 7 == 2:
            length = number()
            yield key >> 3, message[at:at + length]
            at += length
        else:
            raise CouldNotLook("a list of libraries in a form that is new to this check")


# ---- The bundle for Google ----


def read_bundle(path):
    with zipfile.ZipFile(path) as zipped:
        return {name: zipped.read(name) for name in zipped.namelist()}


def bundle_is_the_same(package, bundle):
    """Google makes what people get out of the bundle. So its code has to be that of the package that was looked at."""
    places = {"base/dex/": "", "base/lib/": "lib/", "base/assets/": "assets/", "base/root/": ""}
    # These are made when an APK is packed, and Google does that itself.
    only_in_package = re.compile(r"res/.*|resources\.arsc|AndroidManifest\.xml|assets/dexopt/baseline\.profm?|META-INF/[^/]+\.(?:SF|RSA|EC|MF)")
    # The manifest and the resources have another form in a bundle. Other tools than aapt2 are needed to read them.
    only_in_bundle = re.compile(r"BUNDLE-METADATA/.*|BundleConfig\.pb|base/(?:manifest/AndroidManifest\.xml|resources\.pb|native\.pb|assets\.pb|res/.*)|META-INF/[^/]+\.(?:SF|RSA|EC|MF)")
    problems, seen = [], set()
    for name, content in bundle.items():
        prefix = next((prefix for prefix in places if name.startswith(prefix)), None)
        if prefix is None:
            if not only_in_bundle.fullmatch(name):
                problems.append(f"only the bundle has {name}")
            continue
        inside = places[prefix] + name[len(prefix):]
        seen.add(inside)
        if inside not in package.contents:
            problems.append(f"only the bundle has {name}")
        elif digest(package.contents[inside]) != digest(content):
            problems.append(f"{name} in the bundle isn't the {inside} of the package")
    problems += [f"only the package has {name}" for name in package.contents if name not in seen and not only_in_package.fullmatch(name)]
    if not any(name.startswith("base/dex/") for name in bundle):
        raise CouldNotLook("the bundle has no code")
    return problems
