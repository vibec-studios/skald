import json, math, os, re, shutil, struct, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, "scripts/ci")
import lab_test

HERE = Path.cwd()
OUT = HERE / "out"
WORDS = json.loads(Path("scripts/ci/words.json").read_text("utf8"))
NEW, OLD = HERE / "tests/lab", HERE / "old/games/labor"
SK = {"new": (HERE, NEW, HERE / "target/fast/skald"), "old": (HERE / "old", OLD, HERE / "old-skald/skald")}
was = lambda n: WORDS.get(n, n)


def renamed(path, to):
    b = path.read_bytes()
    n = struct.unpack("<I", b[4:8])[0]
    head = json.loads(b[8:8 + n])
    head["materials"] = [was(m) for m in head["materials"]]
    text = json.dumps(head).encode()
    text += b" " * (-len(text) % 4)
    to.write_bytes(b"SKRW" + struct.pack("<I", len(text)) + text + b[8 + n:])


def carry():
    (OLD / "models").mkdir(exist_ok=True)
    (OLD / "textures").mkdir(exist_ok=True)
    for place in (NEW, HERE / "cache/art"):
        for f in place.glob("models/*.skraw"):
            for name in {f.stem, was(f.stem)}:
                renamed(f, OLD / f"models/{name}.skraw")
    for f in NEW.glob("*.hgt"):
        for name in {f.stem, was(f.stem)}:
            shutil.copy(f, OLD / f"{name}.hgt")
    texts = {p: p.read_text("utf8") for k in ("**/*.toml", "**/*.slang", "**/*.luau") for p in OLD.glob(k)}
    names = {n for t in texts.values() for n in lab_test.SET.findall(t)}
    for name in names:
        for kind in ("base", "norm", "orm", "height"):
            if not (p := OLD / f"textures/{name}_{kind}.png").exists():
                lab_test.picture(p)
    asked = {n for t in texts.values() for n in re.findall(r'model = "([a-z_0-9]+)"', t)}
    lost = [n for n in sorted(asked) if not (OLD / f"models/{n}.skraw").exists()]
    print("LOST", lost)
    for n in lost:
        lab_test.model(OLD / f"models/{n}.skraw", {"min": [-0.2, 0, -0.2], "max": [0.2, 0.4, 0.2], "materials": ["stone"]})
    lab_test.lone(OLD, [was(n) for n in ("animation_hero", "motion_hero", "motion_pick")])
    lab_test.plain(OLD, ["pvp_soldat"])
    (OLD / "budget.toml").unlink(missing_ok=True)


def play(job):
    kind, bot = job
    root, game, skald = SK[kind]
    try:
        run = subprocess.run([str(skald), "--game", str(game), "test", bot, "--jobs", "1"], cwd=root, timeout=1200,
            env=os.environ | {"SKALD_HOME": str(root)}, capture_output=True, text=True, encoding="utf8", errors="replace")
        text = run.stdout + run.stderr
    except subprocess.TimeoutExpired:
        text = "TOO SLOW"
    (OUT / f"{kind}-{bot}.txt").write_text(text, "utf8")
    return kind, bot, text


TELL = '''
local born = {}
on("match:kill", function(ev)
    local g, s = match.now, match.now.s.ring
    print(string.format("DEAD %.1f ring %d %s out %s weapon %s dist %s by %s at %s", since, s.i, tostring(s.closing), tostring(ring.past(g, ev.p.e.pos)), tostring(ev.weapon), tostring(ev.dist), if ev.by then ev.by.name else "-", tostring(ev.p.e.pos)))
end)
'''


def bots(folder, name):
    text = (folder / f"{name}.luau").read_text("utf8")
    text = text.replace("        g.cfg.ring[1].close, g.s.ring.close = 10, 10\n", "")
    text = text.replace("-- What has to be true", TELL + "-- What has to be true", 1)
    phase = '''    if beat % 120 == 0 then
        local n, guns, near = 0, 0, 0
        for _, p in g.players do
            if p.alive then
                n += 1
                if #p.s.arms.list > 1 then guns += 1 end
                for _, q in g.players do if q ~= p and q.alive and (q.e.pos - p.e.pos).length < 30 then near += 1 end end
            end
        end
        print("PHASE", since, g.phase, g.s.clock, n, "guns", guns, "near", near)
    end
    if g.phase == "live" and beat % 30 == 0'''
    assert '    if g.phase == "live" and beat % 30 == 0' in text
    text = text.replace('    if g.phase == "live" and beat % 30 == 0', phase, 1)
    for k in range(4):
        t = text.replace("beat % 45 == 0", f"beat % 45 == {k * 5}")
        if k:
            t = t.replace("    local c = hands(g, beat, dt)", f"    if beat % {40 + k * 7} < {k} then return {{}} end\n    local c = hands(g, beat, dt)")
        (folder / f"zl{k}.luau").write_text(t, "utf8")


def main():
    OUT.mkdir(exist_ok=True)
    r = subprocess.run(["python3", "scripts/ci/lab_test.py", "pvp_last", "--skald", str(SK["new"][2]), "--out", str(OUT / "bots.json")], capture_output=True, text=True)
    print(r.stdout[-900:], r.stderr[-300:], flush=True)
    carry()
    bots(NEW / "bots", "pvp_last")
    bots(OLD / "bots", "pvp_letzte")
    print(play(("old", "zl0"))[2][-3000:], flush=True)
    jobs = [("old", "zl1"), ("new", "zl0"), ("old", "zl2"), ("new", "zl1"), ("old", "zl3"), ("new", "zl2"), ("new", "zl3")]
    with ThreadPoolExecutor(3) as pool:
        for kind, bot, text in pool.map(play, jobs):
            print("PLAY", kind, bot, *[t.strip()[-300:] for t in text.splitlines() if re.search(r"^\W*(OK|FAILED) ", t)] or [text[-600:]], flush=True)
    for kind in SK:
        for k in range(4):
            print("====", kind, k)
            print(*[t[:260] for t in (OUT / f"{kind}-zl{k}.txt").read_text("utf8").splitlines() if "DEAD" in t or "PHASE" in t], sep="\n", flush=True)


main()
