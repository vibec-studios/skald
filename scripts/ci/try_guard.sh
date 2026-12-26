set -eu
skald=$1 art=$2
top=target/try_guard
rm -rf "$top"
mkdir -p "$top"
for side in old new now; do
  mkdir "$top/$side"
  git archive HEAD | tar x -C "$top/$side" --exclude=docs --exclude=crates --exclude=website
done
for side in old new; do
  rm -rf "$top/$side/tests/lab"
  git archive 3d4670b28 tests/lab | tar x -C "$top/$side"
done
git archive 3d4670b28 crates/skald-core/lua | tar x -C "$top/old"
for side in old new now; do
  mkdir -p "$top/$side/tests/lab/models"
  for name in menhir0 menhir1 menhir2 menhir3 mountains terrain; do
    cp "$art/models/$name.skraw" "$top/$side/tests/lab/models/"
  done
done
export CI=1 PYTHONIOENCODING=utf8
same="fight ai heads_boss heads_companion heads_squad quadruped riding spell"
play() {
  python scripts/ci/lab_test.py $2 --skald "$skald" --root "$top/$1" --out "$top/$1.json" --jobs 2 > "$top/$1.txt" 2>&1 || true
}
SKALD_LUA="$PWD/$top/old/crates/skald-core/lua" play old "$same" &
play new "$same" &
play now "fight" &
wait
for side in old new now; do echo "== $side"; tail -n 30 "$top/$side.txt" | cut -c1-600; done
python - "$top" <<'PY'
import json, sys
from pathlib import Path
old, new = (json.loads(Path(f"{sys.argv[1]}/{k}.json").read_text("utf8")) for k in ("old", "new"))
bad = [n for n in old if {k: v for k, v in old[n].items() if k != "seconds"} != {k: v for k, v in new[n].items() if k != "seconds"}]
print("DIFFERENT: " + ", ".join(bad) if bad else f"The same with the old and the new rules: {', '.join(old)}")
now = json.loads(Path(f"{sys.argv[1]}/now.json").read_text("utf8"))
sys.exit(bool(bad) or not all(r.get("ok") for r in now.values()))
PY
