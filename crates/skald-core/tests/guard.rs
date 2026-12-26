#[allow(dead_code)]
#[path = "steps/support.rs"]
mod body;
#[allow(dead_code)]
mod support;

use skald_asset::MeshInfo;
use skald_core::{assets::Assets, script::Game};
use std::sync::Arc;
use support::{game, run};

const SCENE: &str = r#"
[[entity]]
pos = [0, -0.5, 0]
collider = { shape = "box", size = [20, 0.5, 20] }
[[entity]]
name = "hero"
character = "man"
pos = [0, 0, 0]
[[entity]]
name = "foe"
character = "man"
pos = [0, 0, -1.2]
"#;
const SCRIPT: &str = r#"
combat = require("skald/combat")
hero = combat.fighter(world:find("hero"), { hp = 100, poise = 20, poise_regen = 0, team = "a", guard = GUARD })
foe = combat.fighter(world:find("foe"), { hp = 100, poise = 50, poise_regen = 0, team = "b" })
BLOW = { clip = "swing", damage = 12, bone = "hand_r", radius = 1.4 }
foe.e.yaw = 180
told, begun, press, landed = {}, 0, nil, 0
for _, name in { "damage", "guarded", "parried", "stagger", "death" } do
    on(name, function(ev)
        table.insert(told, `{name} {ev.f.e.name}`)
        if name ~= "stagger" and ev.f == hero then landed = time.now - begun end
        if name == "stagger" then ev.f:action("stagger", "reel") end
    end)
end
function strike(by, more, at)
    local act = table.clone(BLOW)
    for k, v in more or {} do
        act[k] = v
    end
    begun, press = time.now, at
    by:attack(act)
end
function all()
    local out = table.concat(told, ", ")
    told = {}
    return out
end
function tick(dt)
    hero:update(dt)
    foe:update(dt)
    if press and time.now - begun >= press then
        press = nil
        hero:guard(true)
    end
end
"#;
const CLIPS: &str = r#"
[stands]
loop = true
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 2 }]
[swing]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.8 }]
event = [{ t = 0.4, name = "on" }, { t = 0.5, name = "off" }, { t = 0.6, name = "free" }]
[reel]
key = [{ t = 0, hips = [0, -0.02, 0] }, { t = 0.3 }]
[ward]
mask = "upper"
key = [{ t = 0, hand_r = [0.2, -0.1, -0.4] }]
"#;
const FRAME: f32 = 1.0 / 60.0;

fn yard(name: &str, guard: &str) -> (Assets, Game) {
    let who = "model = \"man\"\nanims = \"a\"\nidle = \"stands\"\nradius = 0.3\nheight = 1.8\n\
               hurt = [[\"hips\", \"chest\", 0.25]]\n";
    let script = SCRIPT.replace("GUARD", guard);
    let files =
        [("scenes/s.toml", SCENE), ("scripts/s.luau", &script), ("characters/man.toml", who), ("anims/a.toml", CLIPS)];
    let mut a = game(name, &files);
    let mut m = MeshInfo::default();
    m.bones = body::bones();
    a.models.insert("man".into(), Arc::new(m));
    let mut g = Game::new(&a, "s", Default::default()).unwrap();
    run(&mut g, &a, 30);
    (a, g)
}
fn say(g: &mut Game, code: &str) -> String {
    g.eval(code).unwrap_or_else(|e| panic!("{code}: {e:#}"))
}
fn number(g: &mut Game, code: &str) -> f32 {
    let r = say(g, &format!("return {code}"));
    r.parse().unwrap_or_else(|_| panic!("{code}: {r}"))
}
fn blow(a: &Assets, g: &mut Game, call: &str) -> String {
    say(g, call);
    run(g, a, 90);
    say(g, "return all()")
}
fn lands(name: &str) -> f32 {
    let (a, mut g) = yard(name, "{}");
    assert_eq!(blow(&a, &mut g, "strike(foe)"), "damage hero");
    assert_eq!(say(&mut g, "return hero.hp, hero.poise, foe.state"), "88 8 free");
    number(&mut g, "landed")
}

#[test]
fn a_raised_guard_lets_a_share_through() {
    let (a, mut g) = yard("guard_held", "{ clip = \"ward\", hit = \"ward\" }");
    say(&mut g, "hero:guard(true)");
    assert_eq!(say(&mut g, "return hero.guarding, hero:ready()"), "true true");
    assert_eq!(blow(&a, &mut g, "strike(foe)"), "guarded hero");
    assert_eq!(say(&mut g, "return hero.hp, hero.poise"), "97 8");
    say(&mut g, "hero.e.yaw = 180");
    assert_eq!(blow(&a, &mut g, "strike(foe, { poise = 0 })"), "damage hero", "from behind it helps nothing");
    assert_eq!(say(&mut g, "return hero.hp"), "85");
}

#[test]
fn the_last_moment_turns_a_blow_away() {
    let at = lands("guard_when");
    let (a, mut g) = yard("guard_inside", "{ parry = 0.2, open = 2 }");
    let inside = at - 0.2 + 0.5 * FRAME;
    assert_eq!(blow(&a, &mut g, &format!("strike(foe, nil, {inside})")), "parried hero, stagger foe");
    assert_eq!(say(&mut g, "return hero.hp, hero.poise"), "100 20");
    assert_eq!(blow(&a, &mut g, "strike(hero, { damage = 10 })"), "damage foe");
    assert_eq!(number(&mut g, "foe.hp"), 85.0, "an open enemy takes half as much again");
    run(&mut g, &a, 60);
    assert_eq!(blow(&a, &mut g, "strike(hero, { damage = 10 })"), "damage foe");
    assert_eq!(number(&mut g, "foe.hp"), 75.0, "it is over");

    let (a, mut g) = yard("guard_outside", "{ parry = 0.2 }");
    let outside = at - 0.2 - 1.5 * FRAME;
    assert_eq!(blow(&a, &mut g, &format!("strike(foe, nil, {outside})")), "guarded hero");
    say(&mut g, "hero:guard(false)");
    run(&mut g, &a, 5);
    assert_eq!(blow(&a, &mut g, &format!("strike(foe, {{ poise = 0 }}, {inside})")), "parried hero, stagger foe");
}

#[test]
fn tapping_the_button_is_no_parry() {
    let at = lands("guard_tapped_when");
    let (a, mut g) = yard("guard_tapped", "{ parry = 0.2 }");
    say(&mut g, "strike(foe)");
    run(&mut g, &a, ((at - 0.1) / FRAME) as usize);
    say(&mut g, "hero:guard(true) hero:guard(false) hero:guard(true)");
    run(&mut g, &a, 60);
    assert_eq!(say(&mut g, "return all()"), "guarded hero");
}

#[test]
fn a_guard_breaks_and_needs_a_moment() {
    let (a, mut g) = yard("guard_breaks", "{}");
    say(&mut g, "hero:guard(true) strike(foe, { poise = 25 })");
    for _ in 0..90 {
        if number(&mut g, "#told") == 0.0 {
            run(&mut g, &a, 1);
        }
    }
    assert_eq!(say(&mut g, "return all()"), "guarded hero, stagger hero");
    run(&mut g, &a, 30);
    assert_eq!(say(&mut g, "return hero.block.held, hero.state, hero.guarding"), "true free false");
    run(&mut g, &a, 40);
    assert_eq!(say(&mut g, "return hero.guarding, hero.poise"), "true 20");
}

#[test]
fn an_own_blow_lowers_the_guard() {
    let (a, mut g) = yard("guard_own", "{ clip = \"ward\" }");
    say(&mut g, "hero:guard(true) strike(hero)");
    run(&mut g, &a, 5);
    assert_eq!(say(&mut g, "return hero.guarding"), "false");
    run(&mut g, &a, 60);
    assert_eq!(say(&mut g, "return hero.guarding, all()"), "true damage foe");
}

#[test]
fn some_blows_ask_for_another_answer() {
    let at = lands("guard_kinds_when") - 0.1;
    let (a, mut g) = yard("guard_kinds", "{}");
    assert_eq!(blow(&a, &mut g, &format!("strike(foe, {{ parry = false }}, {at})")), "guarded hero");
    assert_eq!(blow(&a, &mut g, "strike(foe, { guard = false, poise = 0 })"), "damage hero");
    say(&mut g, "hero:guard(false)");
    run(&mut g, &a, 20);
    assert_eq!(blow(&a, &mut g, &format!("strike(foe, {{ guard = false }}, {at})")), "parried hero, stagger foe");
}

#[test]
fn what_is_missing_is_named() {
    let (a, mut g) = yard("guard_missing", "{ clip = \"ward\", hit = \"nowhere\" }");
    let told = say(&mut g, "return table.concat(require('skald/ai/blows').told(), '; ')");
    assert!(told.starts_with("hero: the guard names the clip hit = \"nowhere\", and there is none."), "{told}");
    say(&mut g, "hero:guard(true)");
    assert_eq!(blow(&a, &mut g, "strike(foe)"), "guarded hero", "it guards all the same");
    let e = g.eval("foe:guard(true)").unwrap_err();
    assert!(format!("{e:#}").contains("this fighter has no guard. Give it one"), "{e:#}");
    let e = g.eval("combat.fighter(world:find('foe'), { hp = 1, guard = { parrry = 1 } })").unwrap_err();
    assert!(format!("{e:#}").contains("the guard of foe has no key 'parrry'"), "{e:#}");
    let e = g.eval("combat.fighter(world:find('foe'), { hp = 1, guard = { through = 25 } })").unwrap_err();
    assert!(format!("{e:#}").contains("through is a share from 0 to 1"), "{e:#}");
}
