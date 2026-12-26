import json
import shutil
import zipfile
from pathlib import Path

from runtime import starts
from tell import differences, files

LIFT = [
    {"settle": 60}, {"await": "Bring the game up to date"}, {"click": "Bring the game up to date"},
    {"await": "The game is up to date"}, {"settle": 120}, {"miss": "The game could not be loaded"},
]


def beside(t):
    r, old, new = t.r, t.plan["old"], t.plan["new"]
    said = t.hub("install", new)
    r.check(said.good, f"`skald-hub install {new}`", said.last)
    starts(t, t.data / "versions" / new / "skald.exe", f"Skald {new}")
    have = [v["id"] for v in t.hub("list").json().get("installed", [])]
    r.check(sorted(have) == sorted([old, new]), "Both versions are there", str(have))
    r.find(f"What {new} is", t.skald(new, "--version").last)
    t.plays(old, t.games / "quest", f"quest, with {new} beside it")
    same = all(files(t.games / name) == before for name, before in t.kept.items())
    r.check(same, f"Installing {new} changes no game")
    who = {p["title"]: p["version"] for p in t.projects()}
    r.check(set(who.values()) == {old}, f"The old games still belong to {old}", str(who))


def in_the_editor(t):
    r, new = t.r, t.plan["new"]
    for name in t.kept:
        copy = t.games / f"{name} Kopie ä"
        shutil.copytree(t.games / name, copy)
        steps = copy / "cache/lift.json"
        steps.parent.mkdir(exist_ok=True)
        steps.write_text(json.dumps(LIFT), "utf8")
        said = t.skald(new, "edit", "--no-gpu", "--script", steps, at=copy)
        r.check(said.good, f"{name}: the editor of {new} offers to bring it up to date, one click does it", said.last)
        t.plays(new, copy, f"{name}, lifted in the editor")
        while t.skald(new, "upgrade", "--undo", at=copy).good:
            pass
        left = differences(t.kept[name], files(copy))
        r.check(not left, f"{name}: `skald upgrade --undo` brings every file back", str(left))
        t.plays(t.plan["old"], copy, f"{name}, taken back")


def through_the_hub(t):
    r, old, new = t.r, t.plan["old"], t.plan["new"]
    for name, before in t.kept.items():
        game = t.games / name
        said = t.hub("use", name, new)
        told = said.json().get("changed", {})
        r.check(said.good and told.get("converted") is True, f"`skald-hub use {name} {new}` converts it", said.last)
        backup = Path(told.get("backup") or "nothing")
        if r.check(backup.is_file(), "It made a copy first", str(told)):
            original = t.games / f"{name} von früher"
            with zipfile.ZipFile(backup) as z:
                z.extractall(original)
            left = differences(before, files(original))
            r.check(not left, f"The copy {backup.name} is the whole game as it was", str(left))
            r.check(t.hub("add", original).good, "The copy is a project of its own")
            who = t.hub("use", original, old)
            r.check(who.good, f"and belongs to {old}", who.last)
            t.plays(old, original, f"{name}, the original")
        t.plays(new, game, f"{name}, lifted by the Hub")
        mine = (game / "scenes/start.toml").read_text("utf8").count("My own line, it has to stay")
        r.check(mine == 1, "What the user wrote is still in the scene")
        said = t.hub("use", name, old)
        r.check(said.good, f"`skald-hub use {name} {old}` goes back", said.last)
        left = differences(before, files(game))
        r.check(not left, "Every file is as before after going back", str(left)[:400])
        t.plays(old, game, f"{name}, gone back")
