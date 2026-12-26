#!/usr/bin/env bash
skald=$PWD/target/fast/skald out=$PWD/pictures failed=
mkdir -p "$out" "$RUNNER_TEMP/games"
base=f2dfaeffc38c79020d0740617ba17f304f06925b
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
cp scenes/try.toml scenes/walk.toml
cat > scripts/walk.luau <<'LUA'
local t = 0
function tick(dt)
    t += dt
    cam.pos = v3(28.5 + t * 0.8, 1.7, 7 - t * 0.5)
    cam.target = v3(30, 1.2, -6)
end
LUA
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
away=(--at 3 --cam 33,2.2,15 --target 30,1.5,0 --eval "$smoke")
film() {
    SKALD_PLAIN=1 SKALD_AS=hd620 timeout 1200 "$skald" film --scene walk --from 2.5 --to 4.2 --fps 30 --size 480x270 \
        --passes 1 --quality low --mute --eval "$smoke" -o "$RUNNER_TEMP/$1" > "$out/$1.txt" 2>&1 || failed=1
    mkdir -p "$out/$1" && cp "$RUNNER_TEMP/$1"/*.png "$out/$1/"
}
smokes() {
    cp -r duel duel-light && cd duel-light || return 1
    take smoke-low hd620 try --quality low "${near[@]}"
    take smoke-medium hd620 try --quality medium "${near[@]}"
    take smoke-high hd620 try "${near[@]}"
    take away-low hd620 try --quality low "${away[@]}"
    film film-now
    [ -z "$failed" ]
}
falls() {
    cd pond || return 1
    take fall-high hd620 start "${fall[@]}"
    take fall-near hd620 start --cam 9.6,1.9,-9.6 --target 11.5,2,-12.5
    take fall-side hd620 start --cam 3,2.6,-14 --target 10,1.2,-10
    take rapids hd620 start --cam=-10,9,-40 --target=-28,5,-105
}
smokes & one=$!
(falls; [ -z "$failed" ]) & two=$!
wait $one; a=$?
wait $two; b=$?
root=$(dirname "$skald")/../..
sed -i 's/pc.n > 0 \&\& weight_of/false \&\& weight_of/' "$root/shaders/effect_show.slang"
sed -i 's/#define SIMPLE (pc.n > 0 .*/#define SIMPLE false/' "$root/shaders/effect_look.slang"
cd "$RUNNER_TEMP/games/duel" || exit 1
take away-low-before hd620 try --quality low "${away[@]}"
film film-before
[ "$a$b$failed" = 00 ]
