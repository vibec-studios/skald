#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_look.sh SKALD FOLDER OUT"; exit 2; }
skald=$(realpath "$1") folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
cd "$folder"
[ -d looked ] || "$skald" new looked --kind thirdperson > /dev/null
cd looked
"$skald" edit --mute > editor.txt 2>&1 &
editor=$!
trap 'kill $editor 2> /dev/null || true; sed "s/^/editor: /" editor.txt' EXIT
for _ in $(seq 120); do
  "$skald" editor state > state.txt 2> /dev/null && break
  kill -0 $editor
  sleep 1
done
look() {
  "$skald" editor look > "$1.txt"
  cat "$1.txt"
  cp cache/dev/editor.png "$out/$1.png"
}
sleep 5
look opened
export SKALD_AGENT=Claude
"$skald" object shape cube pos="0;1;-3" scale="2;2;2" name=block
"$skald" editor show block
"$skald" build && exit 1 || echo "a build waits: $?"
sleep 1
look asked
"$skald" editor windows > windows.txt
cp windows.txt "$out/windows.txt"
grep -c "" windows.txt
