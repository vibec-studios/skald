S=$1; OUT=$2
cd "$RUNNER_TEMP"
T=$SKALD_HOME/trial
$S new meadow > /dev/null; $S new shown --kind empty > /dev/null; $S new prints --kind thirdperson > /dev/null
shot() { name=$1; long=$2; shift 2; timeout $long $S shot --size 1920x1080 "$@" -o $OUT/$name.png 2>&1 | tail -4; echo "$name $?"; }
(
cd shown
cp scenes/start.toml scenes/words.toml; cp $T/words.luau scripts/words.luau
$S check
)
(
cd prints
for k in snow_fresh:snow snow_packed:snow_packed; do $S material new ${k%%:*} --like ${k##*:} || $S material new ${k%%:*} --like snow; done
python3 - <<'PY'
import re
s = open("materials.toml").read()
new = '''[ground]
special = "terrain"
sparkle = 1.0
a = { set = "snow_fresh", size = 2.0 }
b = { set = "snow_packed", size = 1.5 }
c = { set = "rock", size = 4.0 }
'''
s = re.sub(r"\[ground\]\n.*?(?=\[mountain\])", new, s, flags=re.S)
open("materials.toml", "w").write(s)
s = open("characters/wanderer.toml").read()
open("characters/wanderer.toml", "w").write(re.sub(r"(?m)^print = \[.*?\]", "print = [0.15, 0.06, 0.06]", s))
s = open("scenes/start.toml").read()
open("scenes/start.toml", "w").write(re.sub(r"(?m)^snow_cover = \S+", "snow_cover = 1.0", s))
PY
cp $T/walk.luau scripts/start.luau
$S check
)
cd meadow
cp $T/day.luau scripts/start.luau
shot day 1500 --at 1
cd ../shown
shot words 600 --scene words --at 1
cd ../prints
V="--at 5 --cam 1.7,0.95,18.5 --target 1.2,0,18 --fov 45"
shot prints_after 900 $V
git -C $SKALD_HOME show d60e62802:shaders/material_ground.slang > $SKALD_HOME/shaders/material_ground.slang
shot prints_before 900 $V
ls -la $OUT
