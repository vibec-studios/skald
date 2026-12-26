#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_first_flat.sh SKALD FOLDER OUT [SIZE SCALE]..."; exit 2; }
root=$(realpath "$(dirname "$0")/..") skald=$(realpath "$1") folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
steps=$root/crates/skald-cli/tests/elements/first_flat_game.json web=$root/cache/web/player
main=$(cd "$root" && realpath "$(git rev-parse --git-common-dir)/..")
if [ ! -e "$web" ] && [ -e "$main/cache/web/player" ]; then
  mkdir -p "$(dirname "$web")"
  trap 'rm -rf "$web"' EXIT
  cp -r "$main/cache/web/player" "$web"
fi
shift 3
cd "$folder"
bad=
while [ $# -ge 2 ]; do
  rm -rf flat && mkdir flat
  (cd flat && "$skald" edit --mute --projects --script "$steps" --size "$1" --scale "$2") || bad=1
  for picture in flat/cache/editor/test/*.png; do
    [ -e "$picture" ] && mv "$picture" "$out/$(basename "$picture" .png)_$1_$2.png"
  done
  shift 2
done
[ -z "$bad" ]
