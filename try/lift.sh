#!/bin/bash
skald=$PWD/target/fast/skald; here=$PWD; out=$PWD/target/lifted; mkdir -p $out; work=$(mktemp -d); cd $work
one() {
  d=$1; log=$out/$d.txt
  git clone -q https://github.com/skaldengine/$d $d || return
  git -C $d fetch -q origin skald-0-3
  cd $d
  echo "main $(git rev-parse --short HEAD), by hand $(git rev-parse --short FETCH_HEAD)"
  git branch hand FETCH_HEAD
  timeout 300 "$skald" upgrade > $out/$d-1-words.json 2> $out/$d-1-words.err; echo "words $?"
  git add -A; git -c user.name=t -c user.email=t@t commit -qm words
  timeout 300 "$skald" upgrade --objects > $out/$d-2-objects.json 2> $out/$d-2-objects.err; echo "objects $?"
  git add -A; git -c user.name=t -c user.email=t@t commit -qm objects
  timeout 300 "$skald" upgrade --dry > $out/$d-3-again.json 2>&1; echo "again $?"
  git diff --stat HEAD hand > $out/$d-stat.txt; git diff HEAD hand -- . ':!art/hoehle_ring' > $out/$d-rest.patch
  python3 art/assets.py > $out/$d-assets.txt 2>&1; echo "assets $?"; rm -rf dist/assets
  mkdir -p bots; [ $d = weltenflug ] && cp $here/try/flug.luau bots/
  timeout 900 "$skald" check --all > $out/$d-check.txt 2>&1; echo "check $?"
  for b in bots/*.luau; do b=$(basename $b .luau); timeout 900 "$skald" test $b > $out/$d-bot-$b.txt 2>&1; echo "bot $b $?"; done
  cd ..
  # the same with the sounds in the folder
  git clone -q -b main $d $d-full 2>/dev/null || git clone -q https://github.com/skaldengine/$d $d-full
  git -C $d-full checkout -q origin/main 2>/dev/null
  for k in models textures sounds skies motions; do [ -d $d/$k ] && mv $d/$k $d-full/; done; mv $d/*.hgt $d-full/ 2>/dev/null
  cd $d-full; (cd sounds 2>/dev/null && ls | grep -i "hieb\|swing") > $out/$d-full-sounds-before.txt
  timeout 300 "$skald" upgrade > $out/$d-full.json 2>&1; echo "with files $?"
  (cd sounds 2>/dev/null && ls | grep -i "hieb\|swing") > $out/$d-full-sounds-after.txt
  cd ..; rm -rf $d $d-full
}
for d in winterwacht weltenflug klamm; do (one $d) > $out/$d.txt 2>&1; echo "== $d"; cat $out/$d.txt; done
exit 0
