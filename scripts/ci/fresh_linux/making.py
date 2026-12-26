import json
import time

KINDS = (("mygame", "thirdperson"), ("meadow", "topdown2d"), ("jumper", "platformer2d"))
CLICKS = [
    {"settle": 60}, {"see": "Hierarchy"},
    {"click": {"element": "hero", "kind": "row", "inside": "Hierarchy"}}, {"wait": 5},
    {"key": "Ctrl+D"}, {"wait": 10}, {"key": "Ctrl+S"}, {"wait": 10},
    {"check": {"element": "start", "kind": "tab", "inside": "Scene", "value": "saved"}},
    {"key": "Ctrl+Z"}, {"wait": 10}, {"key": "Ctrl+S"}, {"wait": 10},
    {"key": "F5"}, {"wait": 60}, {"see": "Playing"}, {"key": "Shift+F5"}, {"wait": 10}, {"miss": "Playing"},
]
PLACE = "$HOME/Desktop/Fertig für dich"


def games(t):
    for name, kind in KINDS:
        said = t.box.ada(f"skald new {name} --kind {kind}", at=f"{t.home}/games")
        t.r.check(said.good, f"`skald new {name} --kind {kind}`", said.last)
        t.plays(name, name)


def without_a_card(t):
    r, at = t.r, f"{t.home}/games/mygame"
    dev = t.box.begin("skald dev --headless --no-gpu", at=at)
    try:
        said = t.box.ada("for i in $(seq 60); do skald state > /dev/null 2>&1 && break; sleep 1; done; skald describe",
                         at=at, limit=120)
        r.check(said.good, "`skald dev --headless --no-gpu` and `skald describe`", said.last)
        said = t.box.ada("sed -i 's/^fog = .*/fog = 0.02/' scenes/start.toml && skald change", at=at, limit=120)
        r.find("`skald change` after a changed file", f"{said.code}: {said.last}")
        said = t.box.ada("skald look", at=at, limit=120)
        r.find("`skald look` without a card says", f"{said.code}: {said.last}")
        said = t.box.ada("skald quit", at=at, limit=60)
        r.check(said.good, "`skald quit`", said.last)
        time.sleep(2)
        r.check(dev.poll() == 0, "The dev mode ends by itself", str(dev.poll()))
    finally:
        t.box.end("skald")
        print(dev.communicate(timeout=60)[0].decode("utf8", "replace")[-3000:])
    clicks = json.dumps(CLICKS).replace("'", "'\\''")
    t.box.ada(f"mkdir -p cache && printf '%s' '{clicks}' > cache/clicks.json", at=f"{t.home}/games/meadow")
    said = t.box.ada("skald edit --no-gpu --script cache/clicks.json", at=f"{t.home}/games/meadow")
    r.check(said.good, "Editor: a figure copied, saved, taken back, played and stopped", said.last)


def finished(t):
    r, at = t.r, f"{t.home}/games/meadow"
    said = t.box.ada("skald build", at=at, limit=1500)
    if not r.check(said.good, "`skald build` makes a finished game", said.last):
        return
    said = t.box.ada("ls dist && skald pack check dist/*/", at=at)
    r.check(said.good, "`skald pack check`", said.last)
    said = t.box.ada(f'mkdir -p "$(dirname "{PLACE}")" && cp -r dist/*/ "{PLACE}" && ls -l "{PLACE}"', at=at)
    r.find("The finished game", said.out[:900])
    said = t.box.ada(f'cd "{PLACE}" && find . -maxdepth 1 -type f -perm -u+x')
    names = said.out.split("\n")[0].strip()
    if not r.check(bool(names), "The finished game has a program", said.last):
        return
    t.finished = f'cd "{PLACE}" && "{names}"'
    said = t.box.ada(f"{t.finished} --mute", limit=60)
    r.check("no desktop" in said.last, "Without a screen the game says why it does not begin", said.last)
    r.find("It says", f"{said.code}: {said.last}")
    said = t.box.ada(f"{t.finished} --report", limit=600)
    r.find("`--report` of the finished game", f"{said.code}: {said.last}")
