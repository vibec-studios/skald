#!/usr/bin/env bash
set -euo pipefail
skald=$(realpath "$1") made=$(realpath -m "$2") games=$(realpath -m "$3")
here=$(cd "$(dirname "$0")" && pwd)
engine=$(cd "$here/../.." && pwd)
mkdir -p "$games" "$made"

begin() {
    cd "$games"
    if [ -d "$engine/crates/skald-start/games/$2" ]; then
        "$skald" new "$1" --kind "$2"
        cp "$engine/crates/skald-start/games/$2/kind.jpg" "$1/cover.jpg"
    else
        "$skald" new "$1" --example "$2"
        cp "$engine/examples/$2/picture.jpg" "$1/cover.jpg"
    fi
    cd "$1"
}
finish() {
    sed -i "s|^title = .*|title = \"$2\"|; s|^id = .*|id = \"$1-online\"|" game.toml
    printf '\n[build.web]\nabout = "%s"\n' "$3" >> game.toml
    grep -c "^id = \"$1-online\"" game.toml
    "$skald" build --web --out "$made/$1"
}
lamps() {
    local own=$here/lamps at name
    "$skald" object delete king shrine
    cp "$own/wick.luau" scripts/components
    cp "$own/lamp.toml" prefabs
    for at in "gate=28.4;9.6" "west=10.5;21.2" "south=27;30.6" "east=44;21.2" "middle=27;20.4"; do
        name=lamp_${at%=*}
        "$skald" object add --prefab lamp --name "$name" "pos=${at#*=}"
    done
    cp "$own/start.luau" scripts
    rm bots/finish.luau
    cp "$own/watch.luau" bots
    cp "$own/cover.jpg" .
    "$skald" test
}

begin meadow topdown2d
finish meadow Meadow "Bring three crystals to the stone circle"
begin jumper platformer2d
finish jumper Jumper "Run, swim and dash through a glowing forest and open the gate"
begin lamps topdown2d
lamps
finish lamps Lamps "Keep five lamps burning at once before the night is over"
