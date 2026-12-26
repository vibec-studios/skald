use super::{
    Hand,
    objects::{Place, panel, street},
};
use skald_editor::egui::PointerButton;
use std::time::{Duration, Instant};

const SCENE: (&str, &str) = ("scenes/street.toml", "[[object]]\nname = \"one\"\n");
const COIN: &str = "scripts/components/coin.luau";

fn script(name: &str, file: &str, text: &str, line: u32) -> (Place, Hand) {
    let (place, mut h) = street(name, &[SCENE, ("scripts/street.luau", "\n"), (file, text)]);
    assert!(h.shell.ed.open_script(file, Some(line)));
    h.frames(6);
    (place, h)
}
fn text(h: &Hand) -> String {
    h.shell.ed.docs.p.text(&h.shell.ed.code.file).unwrap()
}
fn listed(h: &Hand) -> Vec<String> {
    panel(h, "Words").all("", Some("row")).iter().map(|e| e.name.clone()).collect()
}
fn wait(h: &mut Hand) {
    let since = Instant::now();
    while listed(h).is_empty() {
        assert!(since.elapsed() < Duration::from_secs(60), "no list of words opens");
        std::thread::sleep(Duration::from_millis(20));
        h.frames(1);
    }
    h.frames(2);
}

#[test]
fn words_of_the_engine_are_offered_and_taken() {
    let (_place, mut h) = script("words", "scripts/street.luau", "\n", 1);
    h.write("local hero = world:fi");
    wait(&mut h);
    assert_eq!(listed(&h)[0], "find");
    assert!(h.sees("(path: string): Object") && h.sees("The object with this name or path, nil if there is none"));
    h.picture("words");
    h.key("Enter");
    assert_eq!(text(&h), "local hero = world:find\n");
    assert!(listed(&h).is_empty());
    h.write("(");
    assert!(!panel(&h, "Call").all("path: string", None).is_empty());
    h.picture("words_call");
    h.write("\"one\")\nhero.local_");
    assert_eq!(listed(&h), ["local_pos", "local_yaw"]);
    h.key("ArrowDown");
    h.key("Tab");
    assert_eq!(text(&h), "local hero = world:find(\"one\")\nhero.local_yaw\n");
    h.write(" = 1\nhe");
    assert_eq!(listed(&h)[0], "hero");
    h.click_at(h.at("hero"), PointerButton::Primary);
    h.write(":");
    assert!(listed(&h).len() >= 8, "one types on after a click");
}
#[test]
fn a_list_goes_away_and_leaves_the_keys_alone() {
    let (_place, mut h) = script("words-away", "scripts/street.luau", "\n", 1);
    h.write("world:");
    wait(&mut h);
    h.key("Escape");
    assert!(listed(&h).is_empty());
    h.key("Enter");
    h.write("wait");
    assert_eq!(listed(&h)[0], "wait");
    h.key("Enter");
    h.write("x = 1 -- wai");
    assert!(listed(&h).is_empty());
    h.key("Enter");
    h.key("Ctrl+Space");
    assert!(listed(&h).len() >= 8);
    h.key("ArrowLeft");
    assert!(listed(&h).is_empty());
    assert_eq!(text(&h), "world:\nwait\nx = 1 -- wai\n\n");
}
#[test]
fn a_component_offers_its_fields_and_modules_their_functions() {
    let coin = "local health = require(\"skald/health\")\nlocal Coin = component({\n    worth = 1, -- how much it brings\n    \
                reach = 2,\n})\n\nfunction Coin:start()\n\nend\n\nreturn Coin\n";
    let (_place, mut h) = script("words-own", COIN, coin, 8);
    h.write("    self.");
    wait(&mut h);
    let own = listed(&h);
    assert!(["object", "active", "worth"].iter().all(|n| own.iter().any(|o| o == n)), "{own:?}");
    h.write("wo");
    assert!(listed(&h) == ["worth"] && h.sees("how much it brings"));
    h.picture("words_own");
    h.key("Tab");
    h.write(" += 1\n    health.he");
    wait(&mut h);
    assert_eq!(listed(&h), ["heal"]);
    h.key("Enter");
    h.write("(self.object, 2)\n    require(\"skald/hea");
    assert_eq!(listed(&h), ["skald/health"]);
    h.key("Escape");
    assert!(text(&h).contains("    self.worth += 1\n    health.heal(self.object, 2)\n    require(\"skald/hea\nend\n"));
}
