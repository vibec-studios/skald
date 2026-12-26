#!/usr/bin/env bash
skald=$PWD/target/fast/skald out=$PWD/pictures failed=
mkdir -p "$out" "$RUNNER_TEMP/games"
base=$(echo 757866e07af0da602290cd3bd9839ed43929775b)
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
near=(--at 3 --cam 30,1.7,6 --target 30,1.2,-6 --eval "$smoke")
fall=(--cam 5,3.4,-5 --target 11.5,2,-13)
smokes() {
    cp -r duel duel-light && cd duel-light || return 1
    take smoke-low hd620 try --quality low "${near[@]}"
    take smoke-medium hd620 try --quality medium "${near[@]}"
    take smoke-high hd620 try "${near[@]}"
}
falls() {
    cd pond || return 1
    take fall-high hd620 start "${fall[@]}"
    take fall-medium hd620 start --quality medium "${fall[@]}"
    take fall-near hd620 start --cam 9.6,1.9,-9.6 --target 11.5,2,-12.5
}
(smokes; [ -z "$failed" ]) & one=$!
(falls; [ -z "$failed" ]) & two=$!
wait $one; a=$?
wait $two; b=$?
root=$(dirname "$skald")/../..
sed -i 's/pc.n == 0 ? 1e6/true ? 1e6/' "$root/shaders/effect_thin.slang"
sed -i 's/#define SIMPLE (pc.n > 0 .*/#define SIMPLE false/' "$root/shaders/effect_look.slang"
cd "$RUNNER_TEMP/games/duel" || exit 1
take smoke-low-before hd620 try --quality low "${near[@]}"
take smoke-high-before hd620 try "${near[@]}"
[ "$a$b$failed" = 00 ]
