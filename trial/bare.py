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
env |= {"PATH": f"{windows / 'System32'};{windows}", "VK_DRIVER_FILES": str(icd), "VK_ICD_FILENAMES": str(icd)}
bad = []


def run(what, *call, at=temp, limit=900, any_code=False):
    begin = time.time()
    try:
        r = subprocess.run([str(c) for c in call], cwd=at, env=env, capture_output=True, timeout=limit, stdin=-3)
        code, text = r.returncode & 0xFFFFFFFF, (r.stdout + r.stderr).decode("utf8", "replace").strip()
    except subprocess.TimeoutExpired as e:
        code, text = "still running", ((e.stdout or b"") + (e.stderr or b"")).decode("utf8", "replace")
    good = code == 0 or any_code and code not in (0xC0000135, 0xC0000139, 0xC000007B)
    bad.extend([] if good else [what])
    print(f"{'GOOD' if good else 'WRONG'}: {what}: {code}, {time.time() - begin:.0f} s\n{text[-900:]}\n", flush=True)


def missing(program):
    return subprocess.run([str(program), "--version"], env=env, capture_output=True).returncode & 0xFFFFFFFF


if len(sys.argv) > 2:
    print("The old program ends with", hex(missing(sys.argv[2])))
work = temp / "my games"
work.mkdir(exist_ok=True)
skald = engine / "skald.exe"
if (engine / "player").is_dir():
    for p in sorted(engine.rglob("*.exe")):
        run(p.name, p, *([] if p.name == "skald-try.exe" else ["-v"] if p.name == "slangc.exe" else ["--version"]),
            any_code=p.name != "skald.exe", limit=120)
else:
    skald = engine / "target/fast/skald.exe"
    run("skald", skald, "--version")
    env["PATH"] += f";{temp / 'runtime'};" + os.environ["PATH"]
run("new", skald, "new", "meadow", "--kind", "topdown2d", at=work)
game = work / "meadow"
run("build", skald, "build", at=game, limit=3400)
(made,) = [p for p in (game / "dist").iterdir() if p.is_dir()]
check(made)
env["PATH"] = f"{windows / 'System32'};{windows}"
program = max(made.glob("*.exe"), key=lambda p: p.stat().st_size)
run("report of the finished game", program, "--report", at=made, any_code=True)
p = subprocess.Popen([str(program), "--window", "--mute"], cwd=made, env=env)
time.sleep(20)
print("The finished game after 20 s:", "runs" if p.poll() is None else hex(p.poll() & 0xFFFFFFFF))
bad.extend([] if p.poll() is None else ["game"])
p.kill()
sys.exit("wrong: " + ", ".join(bad) if bad else 0)
