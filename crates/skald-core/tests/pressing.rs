#[allow(dead_code)]
mod support;

use skald_core::{
    assets::Assets,
    script::{Game, Press, end_presses, watch_presses},
};
use support::{game, puppet, run};

const SCENE: &str = "[canvas]\ngravity = 0
[[entity]]\nname = \"hero\"\nsprite = \"person\"\nbody = { kind = \"mover\", size = [0.6, 0.4] }
[[entity]]\nname = \"lamp\"\nsprite = \"person\"\npos = [0, 1.4]\nparts.use = { text = \"Light\" }
[[entity]]\nname = \"bell\"\nsprite = \"person\"\npos = [6, 0]\nparts.use = { text = \"Ring\", hold = 0.5 }\n";
const PERSON: &str = "image = \"doll\"\ncell = [4, 4]\n[clip.idle]\nframes = \"0\"\n";
const SCRIPT: &str = "who = world:find('hero')
    local hero = require('skald/topdown').new(who)
    way, listens = v2(0, 0), false
    function tick(dt)
        local i = require('skald/topdown').input()
        i.x, i.y = way.x, way.y
        hero:step(dt, i)
        if listens and input:pressed('use') then
            heard = true
        end
    end";

struct Play(Game, Assets);
impl Play {
    fn new(name: &str, scene: &str) -> Self {
        let a = game(
            &format!("pressing_{name}"),
            &[("scenes/s.toml", scene), ("scripts/s.luau", SCRIPT), ("sprites/person.toml", PERSON)],
        );
        puppet::doll(&a);
        let mut g = Game::new(&a, "s", Default::default()).unwrap();
        run(&mut g, &a, 2);
        Self(g, a)
    }
    fn says(&mut self, code: &str) {
        self.0.eval(code).unwrap();
        run(&mut self.0, &self.1, 3);
    }
    fn press(&mut self, key: &str, frames: usize) -> Press {
        let bit = self.1.desk.settings.actions.bit(key).unwrap();
        watch_presses(bit);
        for _ in 0..frames {
            let mut i = support::frame();
            i.set(key);
            self.0.tick(&self.1, i, [1920, 1080]).unwrap();
        }
        run(&mut self.0, &self.1, 2);
        end_presses()[bit.trailing_zeros() as usize].clone()
    }
    fn refused(&mut self, key: &str, why: &str) {
        let p = self.press(key, 3);
        assert!(p.took.is_none() && p.refused.as_ref().is_some_and(|r| r.contains(why)), "{why}: {p:?}");
    }
}

#[test]
fn a_press_that_does_nothing_says_why_and_names_the_nearest_thing() {
    for (name, scene) in [("parts", SCENE.to_string()), ("components", SCENE.replace("parts.use", "components.use"))] {
        let mut p = Play::new(name, &scene);
        p.refused("use", "'lamp', 1.4 m away, but 'hero' does not look at it: a step towards it first");
        p.refused("use", "skald press --move \"0;1\" --frames 6");
        p.says("way = v2(0, 0.3)");
        p.says("way = v2(0, 0)");
        assert_eq!(p.press("use", 3).took.unwrap(), "'lamp' took it");
        p.says("world:find('hero').pos = v2(3, 0)");
        p.refused("use", "and it is used from at most 1.9 m");
        p.says("world:find('hero').pos = v2(5, 0) way = v2(0.3, 0)");
        p.says("way = v2(0, 0)");
        p.refused("use", "'bell' wants the key held for 0.5 s");
        assert_eq!(p.press("use", 40).took.unwrap(), "'bell' took it");
        p.says("require('skald/who').of(who).still = true");
        p.refused("use", "'hero' is held still");
        p.says("require('skald/who').of(who).dead = true");
        p.refused("use", "'hero' is dead");
        p.says("who:remove()");
        p.refused("use", "there is no player");
    }
}
#[test]
fn a_press_tells_which_script_heard_it() {
    let mut p = Play::new("heard", SCENE);
    assert_eq!(p.press("heal", 2), Press::default());
    p.says("listens = true");
    assert_eq!(p.press("use", 2).heard, ["scripts/s.luau:8"]);
    assert_eq!(p.press("dodge", 2).took.unwrap(), "the figure rolls");
    p.refused("dodge", "it is rolling already");
    run(&mut p.0, &p.1, 9);
    p.refused("dodge", "rolling rests for");
    p.says("on_tick(function() input:seize() end, -100)");
    let shut = p.press("use", 2);
    assert!(shut.closed && shut.heard.is_empty() && shut.took.is_none(), "{shut:?}");
}
#[test]
fn a_script_of_the_game_answers_for_its_own_keys() {
    let mut p = Play::new("own", SCENE);
    p.says("on_tick(function() if input:pressed('heal') then input:answer('heal', ok or false, says) end end)");
    p.says("says = 'the bottle is empty'");
    p.refused("heal", "the bottle is empty");
    p.says("ok, says = true, function() return 'a sip' end");
    assert_eq!(p.press("heal", 2).took.unwrap(), "a sip");
    p.says("says = nil");
    watch_presses(1);
    let asked = p.0.eval("return tostring(select(2, pcall(input.answer, input, 'fly', true, 'x')))").unwrap();
    end_presses();
    assert!(asked.contains("Unknown action 'fly'"), "{asked}");
}
