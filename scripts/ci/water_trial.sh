skald=$PWD/target/fast/skald out=$PWD/pictures
mkdir -p "$out" "$RUNNER_TEMP/games"
cd "$RUNNER_TEMP/games"
"$skald" new pond --kind empty > /dev/null
cd pond
scene() {
  { sed '/^\[\[object\]\]/,$d' scenes/start.toml; printf '%s\n' "$2"; } > "scenes/$1.toml"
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
scene sea "$plain[[water]]
name = \"w\"
waves = 1
sea = { wind = 9 }"
one() {
  local name=$1 skip=$2 start=$SECONDS
  shift 2
  SKALD_SKIP=$skip timeout 600 "$skald" "$@" > "$out/$name.log" 2>&1
  local code=$?
  echo "RESULT $name skip=[$skip] code $code $((SECONDS - start)) s"
  [ $code = 0 ] || tail -n 3 "$out/$name.log" | cut -c1-400
  return $code
}
shot() { one "$1${2:+_no_${2//,/_}}" "$2" shot --scene "$1" --size 320x180 --quality low --frames 4 -o "$out/$1${2:+_no_${2//,/_}}.png"; }
bad=
for s in still sim swell sea; do shot $s "" || bad="$bad $s"; done
echo "BAD:$bad"
first=${bad# }; first=${first%% *}
for s in $bad; do
  SKALD_SKIP= gdb -q -batch -ex run -ex 'info registers' -ex 'x/6i $pc' -ex bt -ex 'info threads' -ex 'thread apply all bt 12' --args "$skald" shot --scene $s --size 320x180 --quality low --frames 4 -o "$out/x.png" > "$out/gdb_$s.log" 2>&1
  echo "GDB $s"; grep -A60 "SIGSEGV" "$out/gdb_$s.log" | head -70
done
for k in level foam map lace sea shade ocean level,foam,map,lace,sea,shade,ocean; do
  for s in $bad; do shot $s $k; done
done
if [ -n "$first" ] && [ -n "$VK_LAYER_PATH" ]; then
  printf 'khronos_validation.gpuav_enable = true\nkhronos_validation.gpuav_safe_mode = true\nkhronos_validation.gpuav_buffer_address_oob = true\n' > vk_layer_settings.txt
  export VK_LAYER_SETTINGS_PATH=$PWD LD_LIBRARY_PATH=$VALIDATION_LIB
  one "valid_$first" "" --validate shot --scene $first --size 320x180 --quality low --frames 2 -o "$out/valid.png"
  grep -iE "VUID|out of bounds|OOB|error" "$out/valid_$first.log" | sort | uniq -c | sort -rn | cut -c1-700 | head -20
fi
true
