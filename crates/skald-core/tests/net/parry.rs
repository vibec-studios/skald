use super::{Assets, Party, SCENE, opts, run, say, world_of};

const NET: &str = r#"
model = "rollback"
players = 2
[thing.held]
match = "tag:player"
fields = { health = "0..999" }
[state]
parried = "0..999"
guarded = "0..999"
hurt = "0..999"
"#;
const SCRIPT: &str = r#"
net = require("skald/net")
combat = require("skald/combat")
local BLOW = { clip = "swing", damage = 4, poise = 0, bone = "hand_r", radius = 1.4 }
local fighters = {}
net.on("join", function(p)
    local e = world:spawn({ character = "blade", pos = v3(0, 0, -1.2 * (p.id - 1)), tags = { "player" } })
    e.yaw = if p.id == 1 then 0 else 180
    p.figure = e
    e.net.health = 900
    fighters[p.id] = combat.fighter(e, { hp = 900, team = `side {p.id}`, guard = { parry = 0.2 } })
end)
net.move(function(e, input, dt, p)
    local f = fighters[p.id]
    f:update(dt)
    f:guard(input:down("block"))
    if input:pressed("attack") and f:ready() then f:attack(BLOW) end
    e.net.health = math.floor(f.hp)
end)
on("parried", function() net.state.parried += 1 end)
on("guarded", function() net.state.guarded += 1 end)
on("damage", function() net.state.hurt += 1 end)
"#;
const BOT: &str = r#"
return function()
    local round, t = math.floor(time.now / 3) % 3, time.now % 3
    if not net.me or time.now < 3 then return {} end
    if net.me.id == 2 then return { attack = t > 1 and t < 1.1 } end
    if round == 0 then return { block = t > 1.3 and t < 1.7 } end
    return { block = round == 1 and t > 0.4 and t < 1.7 }
end
"#;
const CLIPS: &str = r#"
[stands]
loop = true
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]
[swing]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.8 }]
event = [{ t = 0.4, name = "on" }, { t = 0.5, name = "off" }, { t = 0.6, name = "free" }]
"#;
const STATE: &str = "local s = net.state return s.parried, s.guarded, s.hurt";

fn duel() -> Assets {
    let who = "model = \"man\"\nanims = \"b\"\nidle = \"stands\"\nradius = 0.3\nheight = 1.8\n\
               hurt = [[\"hips\", \"chest\", 0.25]]\n";
    let files = [
        ("net.toml", NET),
        ("scenes/s.toml", SCENE),
        ("scripts/s.luau", SCRIPT),
        ("bots/circle.luau", BOT),
        ("characters/blade.toml", who),
        ("anims/b.toml", CLIPS),
    ];
    world_of("net_parry", &files)
}

#[test]
fn a_parry_counts_on_the_own_screen_despite_the_delay() {
    let a = duel();
    let mut p = Party::new(&a, &opts(2, 0.02, 80, true)).unwrap();
    run(&mut p, &a, 27.0);
    assert!(p.ready(), "{:?}", p.lost());
    let r = p.report();
    for g in r["players"].as_array().unwrap() {
        assert_eq!(g["desyncs"], 0.0, "{g}");
        assert!(g["steps_computed_again"].as_f64().unwrap() > 0.0, "{g}");
    }
    p.guests.iter_mut().for_each(|g| g.game.set_bot(&a, None).unwrap());
    run(&mut p, &a, 1.0);
    let host = say(&mut p.host, STATE);
    let counts: Vec<u32> = host.split(' ').map(|n| n.parse().unwrap()).collect();
    assert!(counts.iter().all(|n| (2..=3).contains(n)), "parried, guarded, hurt: {host}");
    for g in &mut p.guests {
        assert_eq!(say(g, STATE), host);
    }
}
