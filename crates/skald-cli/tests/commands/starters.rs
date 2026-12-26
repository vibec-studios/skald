use super::{Project, without_a_card};
use serde_json::json;

fn played(kind: &str, plays: impl FnOnce(&Project)) {
    let place = Project::new(&format!("starter-{kind}"));
    place.works(&format!("new game --kind {kind}"));
    let game = Project(place.0.join("game"), place.1.clone());
    let mut dev = without_a_card(&game);
    let wrong = game.works("inspect");
    assert_eq!(wrong["findings"], json!([]), "{kind}: {wrong}");
    let total = game.works("object list")["total"].clone();
    let there = game.works("query")["counts"]["entities"].clone();
    assert!(there.is_u64(), "{kind}: {there}");
    if total["scattered_at_most"].is_null() {
        assert_eq!(total["things"], there, "{kind}: {total}");
    } else {
        assert!(total["things"].as_u64() <= there.as_u64(), "{kind}: {total}, {there}");
    }
    plays(&game);
    game.works("quit");
    dev.until("the end", || !game.0.join("cache/dev.json").exists());
}

#[test]
fn nothing_is_wrong_with_the_empty_starter() {
    played("empty", |game| {
        let said = game.works("press use --frames 2")["keys"]["use"].to_string();
        assert!(said.contains("nobody took it: no script of the game asks for it"), "{said}");
    });
}

#[test]
fn nothing_is_wrong_with_the_meadow_and_its_crystal_says_why_it_was_not_touched() {
    played("thirdperson", |game| {
        let said = game.works("press use --frames 2 --after 1")["keys"]["use"].to_string();
        assert!(said.contains("nobody took it: the nearest thing to use is 'crystal'"), "{said}");
        assert!(said.contains("from at most 2.4 m"), "{said}");
        game.works("eval world:find('hero').pos=v3(0,0.2,1.6)");
        game.works("step --seconds 0.5");
        let near = game.works("press use --frames 2 --after 1")["keys"]["use"].to_string();
        assert!(near.contains("'crystal'") && !near.contains("from at most"), "{near}");
    });
}

#[test]
fn nothing_is_wrong_with_the_2d_starter() {
    played("topdown2d", |_| ());
}
