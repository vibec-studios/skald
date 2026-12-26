S=$1; OUT=$2
cd "$RUNNER_TEMP"
$S new shown --kind empty > /dev/null; $S new meadow > /dev/null
T=$SKALD_HOME/trial
cd shown
for s in displays snow night; do cp scenes/start.toml scenes/$s.toml; done
cp $T/displays.luau scripts/displays.luau
for s in snow night; do cp $T/play.luau scripts/$s.luau; done
sed -i 's/^snow_cover.*/snow_cover = 1.0/; s/^horizon.*/horizon = [0.8, 0.85, 0.9]/; s/^exposure.*/exposure = 1.5/' scenes/snow.toml
sed -i 's/^sun_strength.*/sun_strength = 0.05/; s/^sky = .*/sky = 0.02/; s/^exposure.*/exposure = 0.3/' scenes/night.toml
$S check
shot() { name=$1; shift; timeout 500 $S shot --size 1920x1080 "$@" -o $OUT/$name.png 2>&1 | tail -4; echo "$name $?"; }
shot displays --scene displays --at 1
shot displays_before --scene displays --at 1 --eval "require('skald/board').style.outline=0"
export SKALD_AS=hd620; shot displays_hd620 --scene displays --at 1; unset SKALD_AS
shot snow --scene snow --at 2
shot night --scene night --at 2
cd ../meadow
shot seam_above --at 0.5 --cam 80,24,60 --target 66,5,112
shot seam_low --at 0.5 --cam 58,9,90 --target 72,6,126
shot seam_start --at 0.5
ls -la $OUT
