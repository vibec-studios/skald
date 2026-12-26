HERE=$PWD
skald=$PWD/target/fast/skald out=$PWD/pictures
mkdir -p "$out" "$RUNNER_TEMP/games"
cd "$RUNNER_TEMP/games"
"$skald" new pond --kind empty > /dev/null
cd pond
scene() {
  { printf '%s\n' "$3"; sed '/^\[\[object\]\]/,$d' scenes/start.toml; printf '%s\n' "$2"; } > "scenes/$1.toml"
  echo "function tick() end" > "scripts/$1.luau"
}
plain=$'[[object]]\nname = "plain"\nmodel = "plain"\npos = [0, -1, 0]\n'
scene still "$plain[[water]]
name = \"w\"
pos = [0, 0, 0]
size = [20, 20]
waves = 0.3"
scene sim "$plain[[water]]
name = \"w\"
pos = [0, 0, 0]
size = [20, 20]
bottom = -1
waves = 0.3
sim = { cell = 0.5 }"
scene swell "$plain[[water]]
name = \"w\"
pos = [0, 0, 0]
size = [400, 400]
waves = 1
swell = { height = 1, length = 30 }"
scene sea "[[water]]
name = \"w\"
waves = 1
sea = { wind = 9 }" 'height = "none"'
scene under "$plain[[water]]
name = \"lake\"
pos = [0, 1, -11]
size = [27, 25]
waves = 0.4
clear = 3
color = [0.030, 0.105, 0.095]"
one() {
  local name=$1 skip=$2 start=$SECONDS
  shift 2
  SKALD_SKIP=$skip timeout 600 "$skald" "$@" > "$out/$name.log" 2>&1
  local code=$?
  echo "RESULT $name skip=[$skip] code $code $((SECONDS - start)) s"
  [ $code = 0 ] || tail -n 3 "$out/$name.log" | cut -c1-400
  return $code
}
shot() {
  local view=
  [ "$1" = under ] && view="--cam=0,0.6,-8 --target=6,1.2,-14"
  one "$1${2:+_no_${2//,/_}}" "$2" shot --scene "$1" $view --size 320x180 --quality low --frames 4 -o "$out/$1${2:+_no_${2//,/_}}.png"
}
bad=
for s in still under sim swell sea; do shot $s "" || bad="$bad $s"; done
echo "BAD:$bad"
grep -h "^Error" "$out"/{still,under,sim,swell,sea}.log && exit 1
LP_NUM_THREADS=1 one threads "" shot --scene under --cam=0,0.6,-8 --target=6,1.2,-14 --size 320x180 --quality low --frames 4 -o "$out/threads.png"
for s in $bad; do
  python3 "$HERE/scripts/ci/water_parts.py" "$skald" "$out" "$s" "$HERE/shaders"
done
true
