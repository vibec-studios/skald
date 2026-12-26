set -eu
skald=$1 out=$2
"$skald" new free --kind empty > /dev/null
cd free
"$skald" assets add brown_mud --size 2k
"$skald" assets add abandoned_bakery --size 2k
cat materials/brown_mud.toml assets.toml
sed -i 's/^model = "plain"/&\npaint = { ground = "brown_mud" }/; s/^sun_angle/sky_image = "abandoned_bakery"\n&/' scenes/start.toml
sed -i 's/^clouds = .*/clouds = 0.0/; s/^fog = .*/fog = 0.0/; s/^sun_strength = .*/sun_strength = 1.0/' scenes/start.toml
"$skald" object shape sphere "pos=-1.6;0.6;-0.4" --name mud
"$skald" object shape sphere "pos=1.7;0.6;-0.4" --name mirror
sed -i 's/^name = "mud"/&\npaint = { block = "brown_mud" }/; s/^name = "mirror"/&\npaint = { block = "shiny" }/' scenes/start.toml
tail -20 scenes/start.toml
printf '\n[shiny]\na = { set = "steel", size = 1.0, rough = 0.3 }\n' >> materials.toml
"$skald" check
"$skald" shot --size 1366x768 -o "$out/free_view.png"
"$skald" shot --size 1366x768 --cam 0,0.7,2.4 --target -0.4,0,0.6 -o "$out/free_mud.png"
"$skald" shot --size 1366x768 --cam 0,1.6,0 --target 6,2.0,-6 -o "$out/free_sky.png"
