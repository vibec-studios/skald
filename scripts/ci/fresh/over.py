import subprocess
import threading
import time

from hub import entries, load, look_at_window, user_path, wizard
from tell import files


def state(t):
    have = sorted(v["id"] for v in t.hub("list").json().get("installed", []))
    games = {p.name: files(p, without=()) for p in t.games.iterdir() if p.is_dir()}
    return have, sorted((p["title"], p["version"]) for p in t.projects()), games


def newer_hub(t):
    r = t.r
    if not t.plan.get("over"):
        return r.find("Not asked for, the input `before` names an older Hub")
    before, was = state(t), t.hub("--version").last
    wizard(r, subprocess.Popen([load(t, t.plan["over"])]), "over")
    look_at_window(t)
    now = t.hub("--version").last
    r.check(now != was, f"{was} became {now}", now)
    after = state(t)
    r.check(after[0] == before[0], "The installed versions of Skald are still there", str(after[0]))
    r.check(after[1] == before[1], "The list of projects is the same", str(after[1]))
    r.check(after[2] == before[2], "No file of a game changed")
    r.check(len(entries()) == 1, "Windows lists the Hub only once", str(entries()))
    count = user_path().split(";").count(str(t.app))
    r.check(count == 1, "The PATH names it only once", str(count))


def nobody_waits(t, game):
    start = time.monotonic()
    how = {"stdin": subprocess.DEVNULL, "stdout": subprocess.PIPE, "stderr": subprocess.STDOUT}
    process = subprocess.Popen([t.command, "open", game], creationflags=0x08000000, **how)
    said = []
    reader = threading.Thread(target=lambda: said.append(process.stdout.read()), daemon=True)
    reader.start()
    reader.join(240)
    done, took = not reader.is_alive(), time.monotonic() - start
    lives = subprocess.run(["tasklist", "/FI", "IMAGENAME eq skald.exe"], capture_output=True, text=True).stdout
    r = t.r
    r.check(done and "skald.exe" in lives, "Whoever reads the answer of `skald-hub open` waits only for the window",
            f"after {took:.0f} s, answer {'there' if done else 'open'}, editor: {lives.strip()[-80:]}")
    r.find("Time until the answer", f"{took:.0f} s")
    subprocess.run(["taskkill", "/IM", "skald.exe", "/F"], capture_output=True)
    reader.join(20)
