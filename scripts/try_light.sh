#!/usr/bin/env bash
skald=$PWD/target/fast/skald out=$PWD/pictures failed=
mkdir -p "$out" "$RUNNER_TEMP/games"
base=$(echo 1b90d7863e0e738fae32087dfd585c81c0967aea)
git fetch -q --depth 1 origin "$base"
python3 scripts/compare_shaders.py "$base" > "$out/shaders.txt" 2>&1
tail -n 1 "$out/shaders.txt" | tee -a "$GITHUB_STEP_SUMMARY"
scene=$PWD/scripts/try_effects.toml surfaces=$PWD/scripts/try_effects_materials.toml
pond=$PWD/scripts/try_pond.toml spots=$PWD/scripts/try_spots.py
cd "$RUNNER_TEMP/games" || exit 1
"$skald" new duel --kind cards > /dev/null
cd duel || exit 1
cp "$scene" scenes/try.toml
echo 'function tick(dt) end' > scripts/try.luau
cat "$surfaces" >> materials.toml
cd ..
"$skald" new pond --kind empty > /dev/null
mkdir -p pond/scenes/start && cp "$pond" pond/scenes/start/pond.toml
take() {
    local name=$1 card=$2 scene=$3 start=$SECONDS result=ok check=
    shift 3
    [ -n "$card" ] && check=--validate
    SKALD_PLAIN=$([ -n "$card" ] && echo 1 || echo 0) SKALD_AS=$card timeout 1500 "$skald" $check shot --scene "$scene" --size 960x540 -o "$out/$name.png" "$@" \
        || { result=FAILED; failed=1; }
    echo "- $name: $result, $((SECONDS - start)) s" | tee -a "$GITHUB_STEP_SUMMARY"
}
smoke='for i = -3, 3 do fx:play("smoke_grenade", { pos = v3(30 + i * 0.7, 0.3, 2 + (i % 2)) }) end'
blast='fx:play("explosion", { pos = v3(-20, 0.4, 0) })'
bolt='fx:bolt({ from = v3(13.2, 3.4, -1), to = v3(15, 0.2, 0.6), life = 1.5 })'
light() {
    cp -r duel duel-light && cd duel-light || return 1
    local at=(--at 3 --cam 30,1.7,6 --target 30,1.2,-6 --eval "$smoke")
    take smoke-low hd620 try --quality low "${at[@]}"
    take smoke-medium hd620 try --quality medium "${at[@]}"
    take smoke-high hd620 try "${at[@]}"
    take fires-low hd620 try --quality low --at 2 --cam 14,1.6,5 --target 14,0.9,-1
    take fires-high hd620 try --at 2 --cam 14,1.6,5 --target 14,0.9,-1
    take bolt-high hd620 try --frames 20 --cam 14,1.6,5 --target 14,0.9,-1 --eval "$bolt"
    take blast-high hd620 try --frames 14 --cam=-20,1.7,9 --target=-20,1.5,0 --eval "$blast"
    take blast-low hd620 try --quality low --frames 14 --cam=-20,1.7,9 --target=-20,1.5,0 --eval "$blast"
    cd "$RUNNER_TEMP/games/pond" || return 1
    take fall-high hd620 start --cam 5,3.4,-5 --target 11.5,2,-13
    take fall-low hd620 start --quality low --cam 5,3.4,-5 --target 11.5,2,-13
}
rays() {
    cp -r duel duel-rays && cp -r pond pond-rays && cd duel-rays || return 1
    take fires-rays "" try --at 2 --cam 14,1.6,5 --target 14,0.9,-1
    take blast-rays "" try --frames 14 --cam=-20,1.7,9 --target=-20,1.5,0 --eval "$blast"
    cd ../pond-rays || return 1
    take fall-rays "" start --cam 5,3.4,-5 --target 11.5,2,-13
}
(light; [ -z "$failed" ]) & one=$!
(rays; [ -z "$failed" ]) & two=$!
wait $one; a=$?
wait $two; b=$?
root=$(dirname "$skald")/../..
sed -i 's/if (pc.n == 0) return 1;/return 1;/' "$root/shaders/effect_thin.slang"
sed -i 's/#define SIMPLE (pc.n > 0 .*/#define SIMPLE false/' "$root/shaders/effect_look.slang"
cd "$RUNNER_TEMP/games/duel" || exit 1
take smoke-low-before hd620 try --quality low --at 3 --cam 30,1.7,6 --target 30,1.2,-6 --eval "$smoke"
[ "$a$b$failed" = 00 ]
