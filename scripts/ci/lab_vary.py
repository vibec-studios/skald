import hashlib, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parents[2]
GAME, OUT, SKALD = HERE / "tests/lab", HERE / "out", str(HERE / "target/fast/skald")


def play(job):
    kind, bot = job
    env = os.environ | {"SKALD_HOME": str(HERE)} | ({"SKALD_OLD": "1"} if kind == "old" else {})
    run = subprocess.run([SKALD, "--game", str(GAME), "test", bot, "--jobs", "1"], cwd=HERE, timeout=900,
        env=env, capture_output=True, text=True, encoding="utf8", errors="replace")
    text = run.stdout + run.stderr
    (OUT / f"{kind}-{bot}.txt").write_text(text, "utf8")
    told = [t.strip()[-260:] for t in text.splitlines() if re.search(r"OK  |FAILED  ", t)]
    print("PLAY", kind, bot, *(told or [text[-300:]]), flush=True)
    return text


def main():
    OUT.mkdir(exist_ok=True)
    print("CPU", next(t for t in Path("/proc/cpuinfo").read_text().splitlines() if "model name" in t))
    names = sorted((GAME / "models").glob("climbing_*.skraw"))
    print("MARKS", hashlib.md5(repr({p.stem: hashlib.md5(p.read_bytes()).hexdigest()[:8] for p in names}).encode()).hexdigest(), flush=True)
    r = subprocess.run(["python3", "scripts/ci/lab_test.py", "sound", "pvp_last", "climbing", "--skald", SKALD, "--out", str(OUT / "bots.json")], cwd=HERE, capture_output=True, text=True)
    print(r.stdout[-1800:], r.stderr[-300:], flush=True)
    bots = GAME / "bots"
    last = (bots / "pvp_last.luau").read_text("utf8")
    tell = '''on("match:kill", function(ev)
    local g, s = match.now, match.now.s.ring
    local _, r = ring.now(s)
    print(string.format("DEAD %.1f ring %d %s left %.1f r %.0f out %s weapon %s dist %s by %s at %s hp0", since, s.i, tostring(s.closing), s.left, r, tostring(ring.past(g, ev.p.e.pos)), tostring(ev.weapon), tostring(ev.dist), if ev.by then ev.by.name else "-", tostring(ev.p.e.pos)))
end)
'''
    last = last.replace("-- What has to be true", tell + "-- What has to be true", 1)
    last = last.replace("if g.phase == \"live\" and beat % 30 == 0", 'if beat % 120 == 0 then local n = 0 for _, p in g.players do if p.alive then n += 1 end end print("PHASE", since, g.phase, g.s.clock, n) end\n    if g.phase == "live" and beat % 30 == 0', 1)
    for name, wait, close in (("zl0", "0.25", "0.4"), ("zl1", "0.45", "0.6"), ("zl2", "1", "1")):
        text = last.replace("x.wait * 0.25, x.close * 0.4", f"x.wait * {wait}, x.close * {close}").replace("left *= 0.25", f"left *= {wait}")
        (bots / f"{name}.luau").write_text(text, "utf8")
    crack = (bots / "climbing.luau").read_text("utf8")
    crack = crack.replace("if bad[k] > 3 and not EACH then", "if false then")
    crack = crack.replace('if not squeezed then oops("the hero walked through the crack without squeezing") end', 'pass(`squeezed {squeezed}, deep {worst.deep} {where.deep}`)')
    crack = crack.replace('part("crack", v3(11, 2.6, -5.6), function()', 'part("crack", v3(11, 2.6, -5.6), function() worst.deep = 0')
    names = []
    for k in range(60):
        (bots / f"zc{k:02}.luau").write_text(crack.replace("walk(10.8, -3.0)", f"walk({10.680 + k * 0.004:.3f}, -3.0)"), "utf8")
        names.append(f"zc{k:02}")
    with ThreadPoolExecutor(3) as pool:
        for text in pool.map(play, [("new", n) for n in ("zl0", "zl1", "zl2")]):
            print(*[t[:260] for t in text.splitlines() if "DEAD" in t or "PHASE" in t], sep="\n", flush=True)
    with ThreadPoolExecutor(4) as pool:
        all = list(pool.map(play, [(k, n) for k in ("old", "new") for n in names]))
    for k, part in (("old", all[:60]), ("new", all[60:])):
        deep = [float(m[1]) if (m := re.search(r"squeezed true, deep ([\d.e-]+)", t)) else 9.0 for t in part]
        print("SUM", k, "over 3 cm:", sum(d > 0.03 for d in deep), "worst", max(deep), "not through:", deep.count(9.0), flush=True)


main()
