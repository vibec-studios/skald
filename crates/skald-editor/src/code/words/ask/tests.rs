use super::*;

const TYPES: &str = "export type HitEvent = { who: Object, key: number }\nexport type EventName = \"hit\" | string\n\
    declare extern type Object with\n\n    pos: vector\n    \
    function get(self, name: \"light\"): Light\n    function get(self, name: string): any\n    \
    function play(self, clip: string, fade: number?): ()\nend\n\
    declare extern type Light with\n\n    power: number\nend\n\
    declare extern type World with\n\n    gravity: vector\n    function find(self, name: string): Object\n    \
    function all(self, tag: string?): { Object }\nend\n\
    declare world: World\ndeclare store: { [string]: any }\n\
    declare function wait(seconds: number?): number\ndeclare function wait_for(f: () -> any): any\n\
    declare function on(name: EventName, f: (event: any) -> ()): () -> ()\n\
    declare function on_tick(f: (dt: number, by: Object) -> ()): () -> ()\n";
const OWN: &str = "export type Own = {\n    object: Object,\n    power: number,\n}\n";

fn lore() -> Lore {
    let mut lore = Lore::read(TYPES, "    [\"hit\"] = \"HitEvent\",\n");
    lore.module("skald/health.luau", "local M = {}\n--- Heals\nfunction M.heal(e, hp)\nend\nreturn M\n");
    lore.module("skald/menu/init.luau", "");
    lore.module("skald/menu/base.luau", "");
    lore.module("mill/wheel.luau", "local W = {}\nfunction W.turn(by): Object\nend\nreturn W\n");
    lore
}
fn ask(t: &str) -> Option<Vec<String>> {
    let at = t.find('|').unwrap();
    let text = t.replacen('|', "", 1);
    let (lore, own) = (lore(), Lore::read(OWN, "").members("Own"));
    let found = Ask::new(&lore, &own, &text, at).found(false)?;
    Some(found.all.into_iter().map(|w| w.name).collect())
}
fn sees(t: &str, names: &[&str]) {
    assert_eq!(ask(t).unwrap_or_default(), names, "{t}");
}

#[test]
fn the_engine_is_offered_behind_a_dot() {
    sees("world:|", &["find", "all"]);
    sees("world:f|", &["find"]);
    sees("x = world.|", &["gravity"]);
    sees("world:find(\"a)\").|", &["pos"]);
    sees("world:find(\"a\").pos.|", &["x", "y", "z"]);
    sees("world:find(\"a\"):get(\"light\").|", &["power"]);
    sees("world:all()[1]:p|", &["play"]);
}
#[test]
fn names_of_the_script_keep_what_they_are() {
    sees("local hero = world:find(\"hero\")\nif hero then hero.|", &["pos"]);
    sees("for _, e in world:all(\"rock\") do\n    e:g|", &["get"]);
    sees("on(\"hit\", function(e)\n    e.|", &["who", "key"]);
    sees("on(\"hit\", function(e)\n    e.who.|\nend)", &["pos"]);
    sees("on_tick(function(dt, by)\n    by.|", &["pos"]);
    sees("local health = require(\"skald/health\")\nhealth.|", &["heal"]);
    sees("local wheel = require(\"mill/wheel\")\nwheel.turn(2).|", &["pos"]);
    sees("local function near(a: Object)\n    a.|", &["pos"]);
}
#[test]
fn a_component_knows_its_own_fields() {
    let t = "local Coin = component({ power = 3 })\nfunction Coin:start()\n    self.count = 0\nend\n\
             function Coin:tick(dt)\n    self";
    sees(&format!("{t}.|\nend\n"), &["object", "power", "count"]);
    sees(&format!("{t}:|\nend\n"), &["start", "tick"]);
    sees(&format!("{t}.object.|\nend\n"), &["pos"]);
}
#[test]
fn names_nobody_describes_come_from_the_script() {
    sees("store.coins = 1\nstore.gate = 2\nstore.|", &["coins", "gate"]);
    sees("local M = {}\nfunction M.open(a)\nend\nM.|", &["open"]);
    sees("local count = 1\nlocal function counted() end\nco|", &["counted", "count"]);
    sees("wa|", &["wait", "wait_for"]);
    sees("wait|", &["wait", "wait_for"]);
    sees("x = fo|", &["wait_for"]);
}
#[test]
fn texts_with_a_meaning_are_offered() {
    sees("require(\"|", &["mill/wheel", "skald/health", "skald/menu"]);
    sees("require(\"skald/menu/|", &["skald/menu/base"]);
    sees("on(\"|", &["hit"]);
    sees("world:find(\"a\"):get(\"|\")", &["light"]);
    assert_eq!(ask("world:find(\"wa|"), None);
}
#[test]
fn nothing_is_offered_where_it_would_disturb() {
    for t in [
        "w|",
        "-- wait|",
        "x = 1 -- world:|",
        "local wai|",
        "function wai|",
        "on_tick(function(wai|",
        "x = 3.|",
        "x = a ..|",
        "wait_for|",
        "if wait then|",
        "x = 3wai|",
        "|",
    ] {
        assert_eq!(ask(t), None, "{t}");
    }
}
#[test]
fn a_call_shows_what_it_takes() {
    let call = |t: &str| {
        let lore = lore();
        Ask::new(&lore, &[], t, t.len()).call().map(|(w, nth)| (w.name, w.kind, nth))
    };
    let play = ("play".to_string(), "(clip: string, fade: number?): ()".to_string(), 1);
    assert_eq!(call("world:find(\"a\"):play(\"run\", "), Some(play));
    let heal = ("heal".to_string(), "(e, hp)".to_string(), 0);
    assert_eq!(call("local h = require(\"skald/health\")\nh.heal("), Some(heal));
    assert_eq!((call("wait(1) "), call("function wait("), call("nobody(")), (None, None, None));
}
