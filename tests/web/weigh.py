import os, re, sys, zlib
from collections import defaultdict
from pathlib import Path

SHOWN, SMALLEST = 45, 40_000
STD = {"core", "alloc", "std", "hashbrown", "compiler_builtins"}
CRATE = re.compile(r"C(?:s[0-9a-zA-Z]*_)?(\d+)_?([a-z][a-z0-9_]*)")
WORD = re.compile(r"(?:s[0-9a-zA-Z]*_)?(\d+)_?([a-zA-Z_][a-zA-Z0-9_]*)")
PLAIN = re.compile(r"\b([a-z][a-z0-9_]+)(?:\[[0-9a-f]+\])?::([a-zA-Z_][a-zA-Z0-9_]*)")


def number(data, at):
    all_, shift = 0, 0
    while True:
        byte = data[at]
        all_ |= (byte & 127) << shift
        at, shift = at + 1, shift + 7
        if byte < 128:
            return all_, at


def text(data, at):
    size, at = number(data, at)
    return data[at:at + size].decode("utf8", "replace"), at + size


def sections(data):
    at = 8
    while at < len(data):
        kind = data[at]
        size, at = number(data, at + 1)
        yield kind, at, at + size
        at += size


def imported(data, at):
    count, at = number(data, at)
    found = 0
    for _ in range(count):
        for _ in range(2):
            _, at = text(data, at)
        kind, at = data[at], at + 1
        if kind == 0:
            found += 1
            _, at = number(data, at)
        elif kind == 3:
            at += 2
        elif kind == 4:
            _, at = number(data, at + 1)
        else:
            at += kind == 1
            flags, at = number(data, at)
            for _ in range(1 + (flags & 1)):
                _, at = number(data, at)
    return found


def names(data, at, end):
    while at < end:
        kind = data[at]
        size, at = number(data, at + 1)
        if kind != 1:
            at += size
            continue
        count, at = number(data, at)
        for _ in range(count):
            index, at = number(data, at)
            name, at = text(data, at)
            yield index, name
        return


def owner(name):
    found = []
    if name.startswith("_R"):
        for m in CRATE.finditer(name):
            crate = m[2][:int(m[1])]
            rest = WORD.match(name, m.start(2) + int(m[1]))
            found.append((crate, rest[2][:int(rest[1])] if rest else ""))
    else:
        found = PLAIN.findall(name)
    if not found:
        return ("Luau and C", "") if not name.startswith("_R") else ("unknown", "")
    return next((f for f in found if f[0] not in STD), found[0])


def main():
    data = Path(sys.argv[1]).read_bytes()
    before, bodies, called, other = 0, [], {}, defaultdict(int)
    for kind, at, end in sections(data):
        if kind == 0 and text(data, at)[0] == "name":
            called = dict(names(data, text(data, at)[1], end))
            continue
        if kind == 2:
            before = imported(data, at)
        if kind != 10:
            other[kind] += end - at
            continue
        count, at = number(data, at)
        for _ in range(count):
            size, at = number(data, at)
            bodies.append(data[at:at + size])
            at += size
    groups = [defaultdict(list), defaultdict(list)]
    for k, body in enumerate(bodies):
        crate, module = owner(called.get(before + k, ""))
        groups[0][crate].append(body)
        if crate.startswith("skald_"):
            groups[1][f"{crate}::{module}"].append(body)
    out = [f"{len(bodies)} functions, {sum(map(len, bodies))} bytes, {len(called)} names, others {dict(other)}", ""]
    for group in groups:
        out += ["| Part | Functions | Bytes | gzip |", "|---|---|---|---|"]
        rows = sorted(group.items(), key=lambda g: -sum(map(len, g[1])))
        for name, all_ in rows[:SHOWN]:
            raw = b"".join(all_)
            if len(raw) > SMALLEST:
                out.append(f"| {name} | {len(all_)} | {len(raw)} | {len(zlib.compress(raw, 9))} |")
        out.append("")
    if len(sys.argv) > 2:
        rows = sorted(((len(b), called.get(before + k, "")) for k, b in enumerate(bodies)), reverse=True)
        Path(sys.argv[2]).write_text("\n".join(f"{size} {name}" for size, name in rows), "utf8")
    print("\n".join(out))
    if to := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(to, "a", encoding="utf8") as f:
            f.write("\n".join(["### What the program is made of", "", *out]))


main()
