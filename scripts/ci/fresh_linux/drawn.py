import re
import subprocess
import time

from box import quiet
from tell import OUT

SHOW = {"DISPLAY": ":7"}
DRAWN = 200
ENV = {"DISPLAY": ":7", "PATH": "/usr/bin:/bin"}


def seen():
    tree = subprocess.run(["xwininfo", "-root", "-tree"], env=ENV, capture_output=True, text=True).stdout
    found = re.findall(r'^\s+0x[0-9a-f]+ "([^"]+)".*?(\d+)x(\d+)\+', tree, re.M)
    return [f"{name} {w}x{h}" for name, w, h in found if int(w) > 100 and int(h) > 60]


def picture(name):
    to = OUT / f"{name}.png"
    subprocess.run(["import", "-window", "root", str(to)], env=ENV, check=False)
    colours = subprocess.run(["identify", "-format", "%k", str(to)], capture_output=True, text=True).stdout
    return int(colours or 0)


def watch(t, name, line, at, patience):
    start = time.monotonic()
    process = t.box.begin(line, at=at, more=SHOW, limit=patience + 120)
    first, colours = None, 0
    while time.monotonic() - start < patience and process.poll() is None:
        time.sleep(5)
        if first is None and seen():
            first = time.monotonic() - start
        if first is not None:
            colours = picture(name)
            if colours > 2000:
                time.sleep(15)
                colours = picture(name)
                break
    alive, windows = process.poll() is None, seen()
    if not first:
        picture(name)
    t.box.end("skald", "Meadow", "meadow", "zenity")
    if alive:
        t.box.root("pkill -KILL -u ada || true")
    said = quiet(process.communicate(timeout=60)[0].decode("utf8", "replace"))
    (OUT / f"{name}.txt").write_text(said, "utf8")
    print(said[-3000:])
    last = " / ".join(x.strip() for x in said.splitlines()[-3:])[:500]
    told = f"window after {first and round(first)} s, {colours} colours, {', '.join(windows)}. {last}"
    t.r.check(alive and colours > DRAWN, f"{name}: `{line[-60:]}` shows a picture in a window and stays", told)
    t.r.find(name, told)


def windows(t):
    if not seen():
        print("The screen is empty, as it should be")
    games = f"{t.home}/games"
    said = t.box.ada("LD_DEBUG=libs LD_DEBUG_OUTPUT=/tmp/libs timeout 40 skald play; "
                     "for l in $(sed -n 's/.*find library=\\([^ ]*\\) .*/\\1/p' /tmp/libs.* | sort -u); do "
                     "/sbin/ldconfig -p | grep -q \"$l \" || echo \"$l\"; done",
                     at=f"{games}/meadow", more=SHOW, limit=90)
    t.r.find("Libraries that a window looks for and does not find", said.out[-900:] or "none")
    watch(t, "play_2d", "skald play", f"{games}/meadow", 240)
    watch(t, "edit_2d", "skald edit", f"{games}/meadow", 240)
    watch(t, "edit_first", "skald edit", t.home, 240)
    watch(t, "play_3d", "skald play", f"{games}/mygame", 420)
    if t.finished:
        watch(t, "finished_game", f"{t.finished} --window --mute", t.home, 240)
