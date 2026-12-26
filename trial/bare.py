import json, os, subprocess, sys, time
from pathlib import Path

sys.path.insert(0, "scripts")
from imports import check

engine = Path(sys.argv[1]).resolve()
temp = Path(os.environ["RUNNER_TEMP"])
windows = Path(os.environ["SYSTEMROOT"])
icd = temp / "mesa/lvp_icd.x86_64.json"
told = json.loads(icd.read_text("utf8"))
told["ICD"]["library_path"] = str(temp / "mesa/vulkan_lvp.dll")
icd.write_text(json.dumps(told), "utf8")
env = {k: v for k, v in os.environ.items() if k.upper() != "PATH" and not k.startswith(("SKALD", "CARGO", "RUST"))}
env["PATH"] = f"{windows / 'System32'};{windows}"
MISSING = {0xC0000135, 0xC0000139, 0xC000007B, 0xC0000142}
bad, said = [], temp / "said"
said.mkdir(exist_ok=True)


def run(what, *call, at=temp, limit=240, code_counts=True, may_run=False):
    begin, log = time.time(), said / f"{what}.txt"
    with log.open("wb") as out:
        p = subprocess.Popen([str(c) for c in call], cwd=at, env=env, stdout=out, stderr=out, stdin=-3)
        try:
            code = p.wait(limit) & 0xFFFFFFFF
        except subprocess.TimeoutExpired:
            code = None
    subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True)
    good = may_run if code is None else code == 0 if code_counts else code not in MISSING
    bad.extend([] if good else [what])
    end = "still running" if code is None else hex(code)
    text = log.read_text("utf8", "replace").strip()[-700:]
    print(f"{'GOOD' if good else 'WRONG'}: {what}: {end}, {time.time() - begin:.0f} s\n{text}\n", flush=True)


check(engine)
work = temp / "my games"
work.mkdir(exist_ok=True)
skald, game = engine / "skald.exe", work / "meadow"
run("skald", skald, "--version")
run("skald-player", engine / "player/skald-player.exe", "--version", code_counts=False)
run("skald-server", next((engine / "player").glob("skald-server*.exe")), "--version")
run("slangc", next(engine.rglob("slangc.exe")), "-v")
run("skald new", skald, "new", "meadow", "--kind", "topdown2d", at=work)
run("skald build", skald, "build", at=game, limit=900)
(made,) = [p for p in (game / "dist").iterdir() if p.is_dir()]
check(made)
program = max(made.glob("*.exe"), key=lambda p: p.stat().st_size)
run("finished game", program, "--window", "--mute", at=made, limit=20, may_run=True)
run("finished game report", program, "--report", "--pictures", 1, at=made, code_counts=False, may_run=True)
run("skald-try", engine / "skald-try.exe", "quiet", limit=120, code_counts=False, may_run=True)
for name in list(made.glob("*report*")) + list(engine.glob("skald-try.txt")):
    print(name.name, name.stat().st_size)
print("WRONG: " + ", ".join(bad) if bad else "Everything starts without the runtime")
sys.exit(bool(bad))
