import subprocess
import time
from pathlib import Path

import screen
from hub import entries, user_path
from tell import files


def size(place):
    if not Path(place).is_dir():
        return ""
    whole = sum(f.stat().st_size for f in Path(place).rglob("*") if f.is_file())
    return f" ({whole / 1e6:.1f} MB)"


def leave(t):
    r, new = t.r, t.plan["new"]
    games = {p.name: files(p, without=()) for p in t.games.iterdir() if p.is_dir()}
    said = t.hub("remove", new)
    r.check(said.good and not (t.data / "versions" / new).exists(), f"`skald-hub remove {new}`", said.last)
    waits = [p["title"] for p in t.projects() if not p["ready"]]
    r.check(len(waits) == 2, f"The games of {new} stay on the list and wait for a version", str(waits))
    process = subprocess.Popen([t.app / "unins000.exe"])
    asked, last, end = [], "", time.monotonic() + 120
    while time.monotonic() < end:
        boxes = screen.windows(lambda w: "Skald Hub" in w.text or "ninstall" in w.text)
        for w in boxes:
            button = w.button("Yes", "OK")
            if button and w.words() != last:
                last = w.words()
                asked.append(last)
                screen.picture(f"removing_{len(asked)}")
                button.click()
        if len(asked) >= 3 and not boxes and not t.command.exists():
            break
        time.sleep(0.5)
    r.find("What the uninstaller asks", " // ".join(asked))
    r.check(process.poll() is not None and not t.command.exists(), "The Hub is gone")
    r.check(not entries(), "Windows lists it no more", str(entries()))
    r.check(user_path().strip(";") == t.path_before.strip(";"), "The PATH is as before", user_path())
    now = {p.name: files(p, without=()) for p in t.games.iterdir() if p.is_dir()}
    r.check(now == games, "Every project of the user is still there, file by file")
    left = sorted(f"{p}{size(p)}" for p in t.everything() - t.before)
    r.find("New in the folders of the user", ", ".join(left))
    if t.data.is_dir():
        inside = sorted(p.name + ("/" if p.is_dir() else "") for p in t.data.iterdir())
        r.find("Left in Skald Hub", ", ".join(inside))
        r.check(not (t.data / "versions").exists(), "No version of Skald is left behind", str(inside))
        r.check((t.data / "backups").is_dir(), "The backups are left")
