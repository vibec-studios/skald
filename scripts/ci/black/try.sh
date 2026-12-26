#!/usr/bin/env bash
sudo apt-get update -qq; sudo apt-get install -y -qq xvfb x11-utils x11-apps imagemagick openbox xdotool mesa-vulkan-drivers libvulkan1 vulkan-tools libxkbcommon-x11-0 > /dev/null
out="$RUNNER_TEMP/out"; mkdir -p "$out" "$RUNNER_TEMP/e"; cd "$RUNNER_TEMP/e"
gh run download 51958568669 --repo skaldengine/skald --name skald-linux-x86_64 --dir .
tar -xzf *.tar.gz; S="$(ls -d "$PWD"/skald-*/)/skald"
"$S" new meadow --kind topdown2d > /dev/null; cd meadow
"$S" shot --scene start -o "$out/shot.png" --size 1280x720 2>&1 | tail -3; identify -format 'shot %wx%h %k colours\n' "$out/shot.png"
n=10
one() {
    name=$1; wm=$2; shift 2; n=$((n + 1)); export DISPLAY=":$n"
    Xvfb ":$n" -screen 0 1600x900x24 -ac > /dev/null 2>&1 & x=$!; sleep 1
    [ "$wm" = yes ] && { openbox > /dev/null 2>&1 & sleep 1; }
    timeout 40 "$@" > "$out/$name.txt" 2>&1 & p=$!
    echo "== $name: $*"
    for t in 2 4 6 10 14 20; do
        sleep $((t - ${last:-0})); last=$t
        import -window root "$out/$name-$t.png" 2> /dev/null
        id=$(xwininfo -root -tree | grep -E '"(Meadow|.*Skald.*|vkcube|VkCube)"' | awk '{print $1}' | head -1)
        state=$(xwininfo -id "$id" 2> /dev/null | grep -E "Map State|Depth|Width|Height" | tr -s ' ' | tr '\n' ' ')
        inside=$(xwd -id "$id" -silent 2> /dev/null | convert xwd:- -format %k info: 2> /dev/null)
        echo "$t s: root $(identify -format %k "$out/$name-$t.png"), window $inside, $state"
    done
    last=0
    kill "$p" 2> /dev/null; sleep 1; kill -9 "$p" 2> /dev/null; tail -12 "$out/$name.txt"; kill "$x"; sleep 1
}
one cube no vkcube
one plain no "$S" play --mute --size 1280x720
one manager yes "$S" play --mute --size 1280x720
one unsynced no "$S" play --mute --size 1280x720 --no-vsync
one bench no "$S" play --mute --size 1280x720 --bench 12
one slow no "$S" play --mute --size 1280x720 --set display.low_latency=false
one dev no "$S" dev --mute --size 1280x720
one again yes "$S" play --mute
exit 0
