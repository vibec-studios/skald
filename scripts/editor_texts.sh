#!/usr/bin/env bash
set -eu
[ $# -ge 3 ] || { echo "usage: scripts/editor_texts.sh SKALD FOLDER OUT"; exit 2; }
home=$(realpath "$(dirname "$0")/..")
skald=$(realpath "$1") folder=$2 out=$(mkdir -p "$3" "$2" && realpath "$3")
before=$(dirname "$out")/lines-3-before
[ "$(basename "$out")" = lines-3-before ] && first=1 || first=
[ -n "$first" ] || ls "$before"/*.png > /dev/null || { echo "take lines-3-before first"; exit 1; }
cd "$folder"
page() {
  printf '[[picture]]\nname = "%s"\nscene = "start"\nat = %s\neval = """%s"""\nui = true\n\n' "$1" "$3" "$2" >> "$game/pictures.toml"
}
settings() {
  for tab in access controls keys display graphics picture sound; do
    page "$1settings_$tab" "$2require('skald/menu').settings({ tab = '$tab' })" 1
  done
}
talks() {
  for file in "$game"/dialogue/*.talk; do
    talk=$(basename "$file" .talk)
    page "$1talk_$talk" "$2require('skald/dialogue').start('$talk')" 4
  done
}
journal() {
  for tab in quests bag codex history; do
    page "$1journal_$tab" "$2$3require('skald/journal').open('$tab')" 2
  done
}
see() {
  mkdir -p "$game/pictures"
  [ -n "$first" ] || cp "$before/${game}__"*.png "$game/pictures/" 2> /dev/null || true
  for f in "$game"/pictures/*__*.png; do [ -e "$f" ] && mv "$f" "$game/pictures/${f##*__}"; done
  echo "== $game"
  (cd "$game" && "$skald" compare 2>&1 | grep -v "^\[ ") || true
  from=$game/cache/compare
  [ -z "$first" ] || from=$game/pictures
  for f in "$from"/*.png; do [ -e "$f" ] && cp "$f" "$out/${game}__$(basename "$f")"; done
  rm -rf "$game"
}
start() {
  game=$1
  "$skald" new "$game" --kind "$2" > /dev/null
  rm -rf "$game/pictures"
  : > "$game/pictures.toml"
}
start story story
talks "" ""
journal "" "" "require('skald/quests').begin('stone') "
settings "" ""
see
start rpg2d rpg2d
talks "" ""
journal "" "" "for _, q in { 'goose', 'light', 'spoons' } do require('skald/quests').begin(q) end "
page shop "require('skald/shop').open('odo')" 2
see
start lab empty
for part in dialogue quests codex texts facts.toml items.toml ui.toml; do
  rm -rf "${game:?}/$part"
  cp -r "$home/tests/lab/$part" "$game/$part"
done
for tongue in en de ar zh; do
  talks "${tongue}_" "language:set('$tongue') "
  journal "${tongue}_" "language:set('$tongue') " "require('skald/quests').begin('beacon') "
done
settings de_ "language:set('de') "
see
