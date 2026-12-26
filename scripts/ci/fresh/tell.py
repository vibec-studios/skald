import json
import os
import subprocess
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
OUT = Path(os.environ.get("FRESH_OUT", HERE / "out"))
QUIET = 0x08000000 if os.name == "nt" else 0


class Said:
    def __init__(self, code, out, err):
        self.code, self.out, self.err = code, out, err

    @property
    def good(self):
        return self.code == 0

    @property
    def last(self):
        lines = [x.strip() for x in (self.out + "\n" + self.err).splitlines() if x.strip()]
        return " / ".join(lines[-3:])[:500]

    def json(self):
        try:
            return json.loads(self.out)
        except ValueError:
            return {}


class Report:
    def __init__(self):
        self.rows, self.bad = [], 0

    def part(self, name):
        self.rows.append(("part", name, ""))
        print(f"\n=== {name}")

    def note(self, kind, what, more=""):
        self.rows.append((kind, what, more))
        print(f"{kind.upper()}: {what}{': ' + more if more else ''}")

    def check(self, good, what, more=""):
        self.bad += not good
        self.note("good" if good else "wrong", what, "" if good else more)
        return good

    def find(self, what, more=""):
        self.note("note", what, more)

    def needs_card(self, what, more=""):
        self.note("no card", what, more)

    def write(self):
        lines = ["# A new user with the published files", ""]
        for kind, what, more in self.rows:
            if kind == "part":
                lines += ["", f"## {what}", "", "| | | |", "|---|---|---|"]
            else:
                clean = more.replace("|", "\\|").replace("\n", " ")
                lines.append(f"| {kind} | {what} | {clean} |")
        (OUT / "report.md").write_text("\n".join(lines) + "\n", "utf8")


def run(*call, at=None, limit=900, more=None):
    start = time.monotonic()
    print("$ " + " ".join(str(c) for c in call))
    env = os.environ | (more or {})
    how = {"stdin": subprocess.DEVNULL, "capture_output": True, "timeout": limit, "creationflags": QUIET}
    try:
        done = subprocess.run([str(c) for c in call], cwd=at, env=env, **how)
        said = Said(done.returncode, done.stdout.decode("utf8", "replace"), done.stderr.decode("utf8", "replace"))
    except subprocess.TimeoutExpired:
        said = Said(-1, "", f"did not end in {limit} s")
    print((said.out[-3000:] + said.err[-3000:]).rstrip())
    print(f"-> {said.code}, {time.monotonic() - start:.0f} s")
    return said


def files(root, without=("cache", "dist", ".git")):
    all = {}
    for at, inside, names in os.walk(root):
        rel = Path(at).relative_to(root)
        if rel == Path("."):
            inside[:] = [d for d in inside if d not in without]
        for name in names:
            all[(rel / name).as_posix()] = (Path(at) / name).read_bytes()
    return all


def differences(a, b):
    return sorted(k for k in a.keys() | b.keys() if a.get(k) != b.get(k))
