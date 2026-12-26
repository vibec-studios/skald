import re, shutil, subprocess, sys, tomllib
from pathlib import Path

root, skald, out = Path.cwd(), sys.argv[1], Path(sys.argv[2]).resolve()
lab = root / "tests/lab"
subprocess.run([skald, "new", out.name, "--kind", "thirdperson"], cwd=out.parent, check=True)
SETS = {"water_gravel": "earth", "water_rock": "rock", "water_granite": "stone", "water_slabs": "stone", "water_cliff": "rock", "water_block": "rock"}
for name in ("sea", "water", "water_coast"):
    shutil.copy(lab / f"scenes/{name}.toml", out / "scenes")
    shutil.copy(lab / f"scripts/{name}.luau", out / "scripts")
shutil.copy(lab / "characters/wanderer.toml", out / "characters/lab_wanderer.toml")
for f in (*lab.glob("models/water_*.skraw"), *lab.glob("water*.hgt"), *lab.glob("textures/water_*")):
    shutil.copy(f, out / f.relative_to(lab))
    print(f.name, f.stat().st_size)
if not (out / "models/water_block.skraw").exists():
    shutil.copy(out / "models/rock1.skraw", out / "models/water_block.skraw")
text = (lab / "materials/water.toml").read_text("utf8")
for a, b in SETS.items():
    text = text.replace(f'set = "{a}"', f'set = "{b}"')
own = tomllib.loads((out / "materials.toml").read_text("utf8"))
parts = re.split(r"(?m)^(?=\[)", text)
(out / "materials").mkdir(exist_ok=True)
(out / "materials/water.toml").write_text("".join(p for p in parts if (re.match(r"\[([\w]+)", p) or [0, ""])[1] not in own), "utf8")
shutil.rmtree(out / "bots")
r = subprocess.run([skald, "check"], cwd=out, capture_output=True, text=True)
print((r.stdout + r.stderr)[-6000:])
