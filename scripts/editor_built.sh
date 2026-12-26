#!/usr/bin/env bash
set -eu
[ $# -ge 5 ] || { echo "usage: scripts/editor_built.sh SKALD FOLDER OUT SIZE SCALE"; exit 2; }
skald=$(realpath "$1") here=$(realpath "$(dirname "$0")")
folder=$(mkdir -p "$2" && realpath "$2") out=$(mkdir -p "$3" && realpath "$3") size=$4 scale=$5
native() { cygpath -m "$1" 2> /dev/null || echo "$1"; }
steps=$(native "$(realpath "$here/../crates/skald-cli/tests/elements")") here=$(native "$here")
cd "$folder"
rm -rf first && mkdir first && cd first
"$skald" edit --mute --projects --script "$steps/first_game.json" --size "$size" --scale "$scale"
cd court
bad=
CARGO_INCREMENTAL=0 "$skald" edit --mute --script "$steps/first_built.json" --size "$size" --scale "$scale" || bad=1
for picture in cache/editor/test/built_*.png; do
  [ -e "$picture" ] && mv "$picture" "$out/"
done
"$skald" pack check dist/*
cd dist/*
for game in *.exe *; do
  [ -f "$game" ] && [ -x "$game" ] && break
done
"./$game" --report --out report.html --pictures 3
n=0
grep -o 'data:image/jpeg;base64,[^"]*' report.html | cut -d, -f2 | while read -r picture; do
  n=$((n + 1))
  echo "$picture" | base64 -d > "$out/game_$n.jpg"
done
python "$here/hidden.py" python -u "$here/stays.py" "$(native "$PWD")/$game" --window --mute
[ -z "$bad" ]
