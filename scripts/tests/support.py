"""What the tests of the release scripts share."""
import importlib.util
import struct
import sys
import zipfile
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SCRIPTS))
# A folder of compiled files beside the scripts would count as a change that isn't committed.
sys.dont_write_bytecode = True


def script(name):
    """A script of the folder above as a module, also one with a hyphen in its name."""
    spec = importlib.util.spec_from_file_location(name.replace("-", "_"), SCRIPTS / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def library(machine=183, step=16384, **sections):
    """A native library for 64 bits with these sections, and one part to load. It can't run."""
    names, table, body = b"\0", [], b""
    start = 64 + 56
    for name, content in [*sections.items(), ("shstrtab", b"")]:
        name = f".{name}".encode()
        if name == b".shstrtab":
            content = names + name + b"\0"
        table.append((len(names), 3 if name == b".shstrtab" else 1, start + len(body), len(content)))
        names += name + b"\0"
        body += content
    head = b"\x7fELF" + bytes([2, 1, 1]) + bytes(9)
    head += struct.pack("<HHIQQQIHHHHHH", 3, machine, 1, 0, 64, start + len(body), 0, 64, 56, 1, 64, len(table) + 1, len(table))
    part = struct.pack("<IIQQQQQQ", 1, 5, 0, 0, 0, start + len(body), start + len(body), step)
    rows = bytes(64) + b"".join(struct.pack("<IIQQQQIIQQ", name, kind, 0, 0, at, size, 0, 0, 1, 0) for name, kind, at, size in table)
    return head + part + body + rows


def zip_of(path, files, time=(1981, 1, 1, 1, 1, 0), pack=zipfile.ZIP_DEFLATED):
    with zipfile.ZipFile(path, "w") as zipped:
        for name, content in files.items():
            entry = zipfile.ZipInfo(name, time)
            entry.compress_type = pack
            zipped.writestr(entry, content)
    return path
