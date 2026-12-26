use super::{
    Hand,
    objects::{Place, panel, pick, street, street_with},
};
use skald_core::{scene::object::Owner, script::declared};
use skald_edit::json;
use skald_editor::egui::PointerButton;

const FILE: &str = "scenes/street.toml";
const SCENE: &str = "[[object]]\nname = \"gate\"\ndoor = { move = [0, 3, 0] }\n\n\
    [[object]]\nname = \"lever\"\nswitch = { by = \"shot\" }\n\n[[object]]\nname = \"rock\"\n";
const GIVES: (&str, &str) = ("scripts/street.luau", "signal(\"rain\", true)\n");
const PARTS: [(&str, &str); 2] = [
    ("door", include_str!("../../../skald-core/lua/components/door.luau")),
    ("switch", include_str!("../../../skald-core/lua/components/switch.luau")),
];

fn gated(name: &str) -> (Place, Hand) {
    let part = |(name, text)| declared(name, Owner::Engine, &format!("skald/components/{name}.luau"), text).unwrap();
    street_with(name, &[(FILE, SCENE), GIVES], PARTS.map(part).into())
}
fn press(h: &mut Hand, name: &str, kind: &str, nth: usize) {
    let all = h.shell.elements();
    let at = all.all(name, Some(kind)).get(nth).unwrap_or_else(|| panic!("no {kind} '{name}'")).rect.center();
    h.click_at(at, PointerButton::Primary);
    h.frames(3);
}
fn text(h: &Hand) -> String {
    h.shell.ed.docs.p.text(FILE).unwrap()
}

#[test]
fn tab_goes_from_field_to_field_and_not_to_the_arrows_between() {
    let (_place, mut h) = street("tab", &[(FILE, SCENE)]);
    let rock = pick(&mut h, "rock");
    press(&mut h, "Position", "number", 0);
    for (n, number) in ["1", "2", "3", "40", "50", "60"].into_iter().enumerate() {
        if n > 0 {
            h.key("Tab");
        }
        h.write(number);
    }
    h.key("Enter");
    let value = |h: &Hand, key: &str| h.shell.ed.docs.p.value(rock, key);
    assert_eq!(value(&h, "pos"), Some(json!([1, 2, 3])), "{}", text(&h));
    assert_eq!(value(&h, "rot"), Some(json!([40, 50, 60])), "{}", text(&h));
    let seen = panel(&h, "Inspector");
    assert!(!seen.all("Reset Position", Some("button")).is_empty());
    press(&mut h, "Rotation", "number", 2);
    h.key("Tab");
    h.write("2");
    h.key("Enter");
    assert_eq!(value(&h, "scale"), Some(json!(2)), "{}", text(&h));
}
#[test]
fn a_door_is_told_what_it_needs_from_a_list() {
    let (_place, mut h) = gated("needs");
    let gate = pick(&mut h, "gate");
    let needs = |h: &Hand| h.shell.ed.docs.p.value(gate, "door.needs");
    press(&mut h, "Switches and signals", "button", 0);
    let seen = h.shell.elements();
    let has = |name: &str| seen.0.iter().any(|e| e.kind == "checkbox" && e.name == name);
    assert_eq!(["lever", "rain", "rock", "gate"].map(has), [true, true, false, false]);
    press(&mut h, "lever", "checkbox", 0);
    assert_eq!(needs(&h), Some(json!(["lever"])), "{}", text(&h));
    press(&mut h, "Name of the new signal", "field", 0);
    h.write("paid");
    h.key("Enter");
    assert_eq!(needs(&h), Some(json!(["lever", "paid"])), "{}", text(&h));
    assert!(text(&h).starts_with("signals = [\"paid\"]\n"), "{}", text(&h));
    h.picture("needs");
    h.key("Escape");
    h.key("Ctrl+Z");
    assert!(!text(&h).contains("paid"), "{}", text(&h));
}
#[test]
fn a_name_that_nothing_has_becomes_a_signal_with_one_click() {
    let (_place, mut h) = gated("lost");
    pick(&mut h, "gate");
    press(&mut h, "Needs", "field", 0);
    h.write("rain, open");
    h.key("Enter");
    press(&mut h, "Make 'open' a signal", "button", 0);
    assert!(text(&h).starts_with("signals = [\"open\"]\n"), "{}", text(&h));
    assert!(h.shell.elements().all("Make 'open' a signal", None).is_empty());
}
#[test]
fn building_the_game_asks_first() {
    let (_place, mut h) = street("build", &[(FILE, SCENE)]);
    let ask = |h: &mut Hand| {
        h.shell.ed.run("project.build");
        h.frames(4);
    };
    ask(&mut h);
    assert!(h.sees("Build the game?") && h.sees("Only check") && h.sees("The first time takes a few minutes"));
    h.picture("build_question");
    h.click("Cancel");
    assert!(!h.sees("Build the game?") && h.shell.ed.projects.build.now.is_none());
    let name = h.shell.ed.game.clone();
    h.shell.ed.prefs.build_secs.insert(name, 150);
    pick(&mut h, "rock");
    h.shell.ed.run("edit.twice");
    h.frames(3);
    ask(&mut h);
    assert!(h.sees("Last time it took 3 minutes") && h.sees("Save and build") && h.sees("Not saved yet"));
    h.click("Cancel");
    assert!(h.shell.ed.docs.p.is_dirty());
}
