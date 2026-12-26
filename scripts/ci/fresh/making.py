import json
import shutil
import subprocess
import time

import screen
from runtime import starts
from tell import files, run

MINE = "\n# My own line, it has to stay\n"
CLICKS = [
    {"settle": 60}, {"see": "Hierarchy"},
    {"click": {"element": "hero", "kind": "row", "inside": "Hierarchy"}}, {"wait": 5},
    {"key": "Ctrl+D"}, {"wait": 10}, {"key": "Ctrl+S"}, {"wait": 10},
    {"check": {"element": "start", "kind": "tab", "inside": "Scene", "value": "saved"}},
    {"key": "Ctrl+Z"}, {"wait": 10}, {"key": "Ctrl+S"}, {"wait": 10},
    {"key": "F5"}, {"wait": 60}, {"see": "Playing"}, {"key": "Shift+F5"}, {"wait": 10}, {"miss": "Playing"},
]


def message(t, name, start, patience=40):
    old = {w.at for w in screen.windows()}
    process = subprocess.Popen(start[0], cwd=start[1], creationflags=0x08000000)
    new = screen.wait(lambda: [w for w in screen.windows() if w.at not in old], patience)
    time.sleep(6)
    screen.picture(name)
    new = [w for w in screen.windows() if w.at not in old]
    words = " / ".join(w.words()[:700] for w in new)
    alive = process.poll() is None
    for w in new:
        w.close()
    try:
        process.wait(10)
    except subprocess.TimeoutExpired:
        process.kill()
    return new, words, alive


def old_games(t):
    r, old = t.r, t.plan["old"]
    said = t.hub("install", old)
    if not r.check(said.good, f"`skald-hub install {old}`", said.last):
        return
    starts(t, t.data / "versions" / old / "skald.exe", f"Skald {old}", old=True)
    kinds = t.hub("kinds").json().get("kinds", [])
    r.check(len(kinds) > 10, f"The Hub knows the templates of {old}", str(kinds)[:200])
    for name, kind in (("quest", "thirdperson"), ("jumper", "platformer2d")):
        said = t.hub("new", name, "--kind", kind)
        game = t.games / name
        if r.check(said.good and (game / "game.toml").is_file(), f"`skald-hub new {name} --kind {kind}`", said.last):
            scene = game / "scenes/start.toml"
            scene.write_bytes(scene.read_bytes() + MINE.encode())
            t.plays(old, game, name)
            t.kept[name] = files(game)
    opens(t, "quest", f"editor_{old}")


def opens(t, game, name):
    said = t.hub("open", game, limit=240)
    time.sleep(5)
    screen.picture(name)
    new = screen.windows(lambda w: f"{game} – Skald" in w.text or w.text.startswith("Skald "))
    boxes = [w for w in new if w.kind == "#32770"]
    words = " / ".join(w.words()[:700] for w in boxes) or said.last
    if boxes or not said.good:
        t.r.needs_card(f"`skald-hub open {game}` opens no editor here. It says", words)
    else:
        t.r.check(bool(new), f"`skald-hub open {game}` opens the editor", said.last)
    for w in new:
        w.close()
    screen.wait(lambda: not [w for w in screen.windows() if w.at in {n.at for n in new}], 15)
    subprocess.run(["taskkill", "/IM", "skald.exe", "/F"], capture_output=True)
    return bool(new) and not boxes


def new_game(t):
    r, new = t.r, t.plan["new"]
    for name, kind in (("meadow", "topdown2d"), ("walk", "thirdperson")):
        said = t.hub("new", name, "--kind", kind, "--version", new)
        r.check(said.good, f"`skald-hub new {name} --kind {kind} --version {new}`", said.last)
        t.plays(new, t.games / name, name)
    game = t.games / "meadow"
    steps = game / "cache/clicks.json"
    steps.parent.mkdir(exist_ok=True)
    steps.write_text(json.dumps(CLICKS), "utf8")
    said = t.skald(new, "edit", "--no-gpu", "--script", steps, at=game)
    r.check(said.good, "Editor: a figure copied, saved, taken back, played and stopped", said.last)
    said = t.skald(new, "build", at=game)
    if not said.good:
        r.needs_card("`skald build` stops without a driver, the next part builds with a drawn card", said.last)


def finished(t):
    r, new, game = t.r, t.plan["new"], t.games / "meadow"
    said = t.skald(new, "build", at=game, limit=1500)
    if not r.check(said.good, "`skald build` makes a finished game", said.last):
        return
    (made,) = [p for p in (game / "dist").iterdir() if p.is_dir()]
    t.finished = t.home / "Desktop" / f"Fertig für dich {made.name}"
    shutil.copytree(made, t.finished)
    names = sorted(p.name for p in t.finished.iterdir())
    r.find("The finished game", f"{len(names)} files: {', '.join(names)[:300]}")
    t.program = max(t.finished.glob("*.exe"), key=lambda p: p.stat().st_size)
    said = run(t.program, "--report", at=t.finished)
    r.find("`--report` of the finished game", said.last)
    shown, words, alive = message(t, "finished_game", ([str(t.program), "--window", "--mute"], t.finished))
    told = any(w.kind == "#32770" for w in shown)
    r.check(bool(shown) and alive and not told, "The finished game runs outside the project", words or "no window")
