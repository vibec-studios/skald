#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_compare.sh SKALD FOLDER OUT"; exit 2; }
kinds=$(realpath "$(dirname "$0")/../crates/skald-start/games")
skald=$(realpath "$1") folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
before=$out/../lines-1-before
cd "$folder"
for toml in "$kinds"/*/pictures.toml; do
  kind=$(basename "$(dirname "$toml")")
  "$skald" new "$kind" --kind "$kind" > /dev/null
  name=$(sed -n 's/^name = "\(.*\)".*/\1/p' "$kind/pictures.toml" | head -1)
  grep -q "^ui = true" "$kind/pictures.toml" || sed -i '0,/^at = .*/s//&\nui = true/' "$kind/pictures.toml"
  mkdir -p "$kind/pictures"
  rm -f "$kind/pictures/$name.png"
  [ "$(basename "$out")" = lines-1-before ] || cp "$before/$kind.png" "$kind/pictures/$name.png" || true
  echo "== $kind"
  (cd "$kind" && "$skald" compare "$name" 2>&1 | grep -v "^\[ ") || true
  if [ -e "$kind/cache/compare/$name.png" ]; then
    cp "$kind/cache/compare/$name.png" "$out/$kind.png"
  elif [ "$(basename "$out")" = lines-1-before ]; then
    cp "$kind/pictures/$name.png" "$out/$kind.png"
  fi
  rm -rf "$kind"
done
