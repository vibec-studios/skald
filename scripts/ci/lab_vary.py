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
    r = subprocess.run(["python3", "scripts/ci/lab_test.py", "pvp_last", "--skald", SKALD, "--out", str(OUT / "bots.json")], cwd=HERE, capture_output=True, text=True)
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
    for k in range(8):
        (bots / f"zl{k}.luau").write_text(last.replace("beat % 45 == 0", f"beat % 45 == {k * 5}").replace("beat % 900 < 2", f"beat % 900 < {2 + k}"), "utf8")
    for k in range(1, 8):
        p = bots / f"zl{k}.luau"
        p.write_text(p.read_text("utf8").replace("    local c = hands(g, beat, dt)", f"    if beat % {40 + k * 7} < {k} then return {{}} end\n    local c = hands(g, beat, dt)"), "utf8")
    with ThreadPoolExecutor(3) as pool:
        for text in pool.map(play, [("new", n) for n in ("zl0", "zl1", "zl2", "zl3", "zl4", "zl5", "zl6", "zl7")]):
            print(*[t[:260] for t in text.splitlines() if "DEAD" in t or "PHASE" in t], sep="\n", flush=True)


main()
