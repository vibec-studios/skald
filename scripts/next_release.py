import re, subprocess, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LIST = next((Path(a).resolve() for a in sys.argv[1:] if a.endswith(".toml")), ROOT / "scripts/next_release.toml")
WHERE = ["*.md", "*.py", "*.yml", "site", "examples.toml", "Cargo.toml"]


def read(p):
    with open(p, encoding="utf8", newline="") as f:
        t = f.read()
    return t.replace("\r\n", "\n"), "\r\n" if "\r\n" in t else "\n"


def write(p, t, end):
    with open(p, "w", encoding="utf8", newline="") as f:
        f.write(t.replace("\n", end))


def around(old, line):
    m = old.search(line)
    return line[max(m.start() - 50, 0) : m.end() + 50].strip()


def speaks_old(old, new):
    known = subprocess.run(["git", "ls-files", *WHERE], cwd=ROOT, check=True, capture_output=True, encoding="utf8")
    for f in known.stdout.splitlines():
        p = ROOT / f
        if f.startswith(("games/", "examples/", "tests/", "art/")) or p == LIST or not p.is_file():
            continue
        try:
            text = new[p][0] if p in new else read(p)[0]
        except UnicodeDecodeError:
            continue
        for n, line in enumerate(text.splitlines(), 1):
            if old.search(line):
                yield f, n, line


def main():
    raw, end = read(LIST)
    o = tomllib.loads(raw)
    given = dict(a.split("=", 1) for a in sys.argv[1:] if "=" in a)
    if unknown := given.keys() - o.get("words", {}).keys():
        sys.exit(f"{LIST.name} has no such word under [words]: {', '.join(sorted(unknown))}")
    words = {"VERSION": o.get("version", ""), **o.get("words", {}), **given}
    files, wrong, old = {}, [], re.compile(o["old"], re.I)
    check = "--check" in sys.argv
    if not check and (empty := [w for w in o.get("words", {}) if not words[w]]):
        sys.exit(f"Fill in first, under [words] in {LIST.name}: {', '.join(empty)}")

    def fill(t):
        for w, by in words.items():
            if by == "-":
                t = re.sub(rf"\[([^\]]+)\]\({w}\)", r"\1", t)
                by = "Its repository is not published yet."
            t = t.replace(w, by)
        return t

    for e in o.get("page", []):
        files[ROOT / e["file"]] = fill(read(LIST.parent / e["by"])[0]), read(ROOT / e["file"])[1]
    for e in o.get("text", []):
        p = ROOT / e["file"]
        text, ending = files.get(p) or read(p)
        n = text.count(e["now"])
        if n != 1:
            wrong.append(f"{e['file']}: found {n} times instead of once: {e['now'].strip().splitlines()[0][:90]}")
        files[p] = text.replace(e["now"], fill(e["then"])), ending
    if wrong:
        sys.exit(f"Change {LIST.name} together with these texts:\n  " + "\n  ".join(wrong))
    if check:
        stays = [(s["file"], s["has"]) for s in o.get("stays", [])]
        left = [(f, n, t) for f, n, t in speaks_old(old, files) if not any(f == a and b in t for a, b in stays)]
        if left:
            lines = "\n  ".join(f"{f}:{n}: {around(old, t)}" for f, n, t in left)
            sys.exit(f"These lines are wrong after {o['what']} and nothing in {LIST.name} changes them. Give each a "
                     f"[[text]] there, or a [[stays]] if it stays true:\n  {lines}")
        print(f"{len(o.get('text', []) + o.get('page', []))} texts are ready for {o['what']}")
        return
    for p, (text, ending) in files.items():
        write(p, text, ending)
        print("changed", p.relative_to(ROOT).as_posix())
    write(LIST, re.split(r"\[\[(?:text|page)\]\]", raw)[0].rstrip() + "\n", end)
    print("\nThese lines may still speak of what was before. Look at each of them:")
    for f, n, line in speaks_old(old, {}):
        print(f"  {f}:{n}: {around(old, line)}")


main()
