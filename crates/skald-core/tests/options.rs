#[allow(dead_code)]
mod support;

use skald_core::{assets::Assets, script::Game, settings::Machine};
use support::{game, run};

const TABS: &str = "function tabs(o)
    require('skald/menu')
    local p, out = require('skald/menu/page').open(o or {}), {}
    for _, t in p.tabs do table.insert(out, t.name) end
    return table.concat(out, ' ')
end
function has(k)
    for _, o in settings:list() do if o.key == k then return true end end
    return false
end";

fn assets(name: &str, scene: &str, browser: bool) -> Assets {
    let mut a = game(name, &[("scenes/s.toml", scene), ("scripts/s.luau", TABS)]);
    if browser {
        a.desk.machine = Machine::browser().into();
    }
    a
}
fn said(a: &Assets, code: &str) -> String {
    let mut g = Game::new(a, "s", Default::default()).unwrap();
    run(&mut g, a, 3);
    let said = g.eval(&format!("return {code}")).unwrap();
    run(&mut g, a, 3);
    said
}

#[test]
fn a_game_in_2d_shows_no_options_of_3d() {
    let whole = "graphics picture display controls keys sound access";
    let some = "has('picture.bloom'), has('picture.fov'), has('picture.hdr'), has('display.vsync')";
    let deep = assets("options_deep", "", false);
    assert_eq!(said(&deep, "tabs()"), whole);
    assert_eq!(said(&deep, some), "true true true true");
    let flat = assets("options_flat", "[canvas]\n", false);
    assert_eq!(said(&flat, "tabs()"), whole.replace("graphics ", ""));
    assert_eq!(said(&flat, some), "true false true true");
    assert_eq!(said(&flat, "tabs({ tabs = { 'graphics' } })"), whole.replace("graphics ", ""));
}
#[test]
fn a_browser_shows_only_what_acts_there() {
    let a = assets("options_browser", "[canvas]\n", true);
    assert_eq!(said(&a, "tabs()"), "picture keys sound access");
    assert_eq!(said(&a, "tabs({ tab = 'keys' })"), "picture keys sound access");
    let all = "local n = {} for _, o in settings:list() do table.insert(n, o.key) end return table.concat(n, ' ')";
    let shown = said(&a, &format!("(function() {all} end)()"));
    let gone = ["graphics.", "display.", "controls.", "picture.hdr", "sound.device", "sound.background"];
    assert!(gone.iter().all(|k| !shown.contains(k)), "{shown}");
    let kept = ["picture.brightness", "picture.bloom", "sound.master", "access.colour_vision", "access.camera_shake"];
    assert!(kept.iter().all(|k| shown.contains(k)), "{shown}");
    assert_eq!(said(&a, "settings.pads, settings:get('graphics.preset')"), "false high");
}
