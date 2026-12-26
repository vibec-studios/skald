#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_menus.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
skald=$(realpath "$1") steps=$(realpath "$(dirname "$0")/../crates/skald-cli/tests/elements/menus.json")
folder=$(mkdir -p "$(dirname "$2")" && realpath -m "$2") out=$(mkdir -p "$3" && realpath "$3")
shift 3
while [ $# -ge 2 ]; do
  game=$folder$1
  rm -rf "$game"
  (cd "$(dirname "$game")" && "$skald" new "$(basename "$game")" --kind topdown2d > /dev/null)
  cd "$game"
  bad=
  "$skald" edit --mute --script "$steps" --size "$1" --scale "$2" || bad=1
  for picture in cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  cd - > /dev/null
  [ -z "$bad" ] || exit 1
  shift 2
done
