import struct, sys
from pathlib import Path

WINDOWS = set("""
advapi32 bcrypt bcryptprimitives combase crypt32 dbghelp dwmapi gdi32 imm32 kernel32 mmdevapi ntdll ole32 oleaut32
opengl32 setupapi shell32 shlwapi uiautomationcore user32 userenv uxtheme version winmm ws2_32
""".split())


def text(b, at):
    return b[at : b.index(b"\0", at)].decode("ascii", "replace")


def imports(b):
    pe = struct.unpack_from("<I", b, 60)[0]
    count, size = struct.unpack_from("<H", b, pe + 6)[0], struct.unpack_from("<H", b, pe + 20)[0]
    begin = pe + 24
    tables = begin + (112 if struct.unpack_from("<H", b, begin)[0] == 0x20B else 96)
    parts = [struct.unpack_from("<IIII", b, begin + size + 40 * i + 8) for i in range(count)]

    def place(address):
        return next(address - at + raw for long, at, stored, raw in parts if at <= address < at + max(long, stored))

    names = set()
    for table, step, name in ((1, 20, 12), (13, 32, 4)):
        address = struct.unpack_from("<I", b, tables + 8 * table)[0]
        at = place(address) if address else None
        while at is not None and any(b[at : at + step]):
            names.add(text(b, place(struct.unpack_from("<I", b, at + name)[0])).lower())
            at += step
    return names


def foreign(folder):
    files = [folder] if folder.is_file() else [f for f in folder.rglob("*") if f.suffix.lower() in (".exe", ".dll")]
    for f in files:
        beside = {n.name.lower() for n in f.parent.iterdir()} if folder.is_dir() else set()
        for name in sorted(imports(f.read_bytes()) - beside):
            if not name.startswith("api-ms-win-") and name.removesuffix(".dll") not in WINDOWS:
                yield f"{f.name} needs {name}"


def check(folder):
    if bad := list(foreign(Path(folder))):
        sys.exit(
            "A fresh Windows cannot start these files:\n" + "\n".join(bad)
            + "\nBuild with '-C target-feature=+crt-static'. If the missing file is part of every Windows, "
            f"add it to the list in {Path(__file__).name}"
        )
    print(f"{folder}: needs nothing that a fresh Windows lacks")


if __name__ == "__main__":
    [check(a) for a in sys.argv[1:]]
