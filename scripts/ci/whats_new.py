import re, subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
LIST = "scripts/ci/nightly_new.md"
GREETING = "crates/skald-net/src/door/greet.rs"
MOST = 20
NAMELESS = re.compile(r"^(?:main|branch|remote|pull request|commit|tag|(?:ci|full|try)-|[0-9a-f]{7,40}\b)", re.I)


def git(*args):
    run = subprocess.run(("git", *args), cwd=ROOT, capture_output=True, text=True, encoding="utf8")
    return run.stdout if run.returncode == 0 else None


def points(text):
    return [line.strip() for line in (text or "").splitlines() if line.startswith("- ")]


def merged(old, commit, git):
    subjects = (git("log", "--first-parent", "--merges", "--format=%s", f"{old}..{commit}") or "").splitlines()
    names = [s.removeprefix("Merge ").strip() for s in subjects if s.startswith("Merge ")]
    names = list(dict.fromkeys(n[0].upper() + n[1:] for n in names if n and not NAMELESS.match(n)))
    more = [f"- And {len(names) - MOST} more"] if len(names) > MOST else []
    return [f"- {name}" for name in names[:MOST]] + more


def section(old, commit, repo, git=git):
    if not old or old == commit or git("cat-file", "-e", f"{old}^{{commit}}") is None:
        return ""
    before = set(points(git("show", f"{old}:{LIST}")))
    new = [p for p in points(git("show", f"{commit}:{LIST}")) if p not in before]
    new = [p.replace("{repo}", repo).replace("{commit}", commit) for p in new] or merged(old, commit, git)
    return "\n".join(["**New since the last nightly**", "", *new, "", ""]) if new else ""


def number(commit, git):
    found = re.search(r"^pub const VERSION: u8 = (\d+);", git("show", f"{commit}:{GREETING}") or "", re.M)
    return found and int(found[1])


def protocol(old, commit, git=git):
    now, before = number(commit, git), number(old, git) if old else None
    if not now:
        return "everybody in a game needs the same version."
    same = {now: ", the same as in the last nightly"}.get(before, "")
    if before and before != now:
        same = f". The last nightly had {before}, so the two cannot play with each other"
    return f"the network protocol is {now}{same}. It is safest when everybody in a game has the same version."
