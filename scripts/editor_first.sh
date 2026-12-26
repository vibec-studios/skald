#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_first.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/elements/first_game.json")
folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
shift 3
cd "$folder"
bad=
while [ $# -ge 2 ]; do
  rm -rf first && mkdir first
  (cd first && "$skald" edit --mute --projects --script "$steps" --size "$1" --scale "$2") || bad=1
  for picture in first/cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  shift 2
done
[ -z "$bad" ]
