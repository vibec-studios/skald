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
  for b in bots/*.luau; do b=$(basename $b .luau); (timeout 900 "$skald" test $b > $out/$d-bot-$b.txt 2>&1; echo "bot $b $?") & while [ $(jobs -r | wc -l) -ge 3 ]; do wait -n; done; done; wait
  cd ..
  # the same with the sounds in the folder
  git clone -q https://github.com/skaldengine/$d $d-full
  for k in models textures sounds skies motions; do [ -d $d/$k ] && mv $d/$k $d-full/; done; mv $d/*.hgt $d-full/ 2>/dev/null
  cd $d-full; echo "full at $(git rev-parse --short HEAD)"; ls sounds > $out/$d-full-sounds-before.txt
  timeout 600 "$skald" upgrade > $out/$d-full.json 2>&1; echo "with files $?"
  ls sounds > $out/$d-full-sounds-after.txt; diff $out/$d-full-sounds-before.txt $out/$d-full-sounds-after.txt
  timeout 900 "$skald" check --all 2>&1 | grep -v "Model \|Texture " > $out/$d-full-check.txt; echo "full check ${PIPESTATUS[0]}"
  if [ $d = winterwacht ]; then
    mkdir ../shelf; for k in models sounds; do mv $k ../shelf/; ln -s $PWD/../shelf/$k $k; done
    timeout 900 "$skald" check --all > $out/linked-check.txt 2>&1; echo "linked check $?"
    timeout 900 "$skald" test steher > $out/linked-bot.txt 2>&1; echo "linked bot $?"
    timeout 300 "$skald" build > $out/linked-build.txt 2>&1; echo "linked build $? (1 is right)"; tail -2 $out/linked-build.txt
    mv scripts ../shelf/; ln -s $PWD/../shelf/scripts scripts
    timeout 300 "$skald" check --all > $out/linked-scripts.txt 2>&1; echo "linked scripts $? (1 is right)"; grep -v "Model \|Texture " $out/linked-scripts.txt | tail -2
  fi
  cd ..; rm -rf $d $d-full
}
for d in winterwacht weltenflug klamm; do (one $d) > $out/$d.txt 2>&1; echo "== $d"; cat $out/$d.txt; done
exit 0
