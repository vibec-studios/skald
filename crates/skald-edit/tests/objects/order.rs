use crate::{act, example, game, paths, project, street, trip, value};
use serde_json::{Value, json};
use skald_core::scene::object::read;

#[test]
fn the_list_shows_what_the_engine_reads() {
    let (_place, mut p) = street("list");
    for scene in ["street", "village"] {
        let file = format!("scenes/{scene}.toml");
        let read = read(&[&file], &|f: &str| Some(example(&format!("game/{f}"))), &p.components).unwrap();
        let list = act(&mut p, "object.list", json!({"scene": scene, "full": true})).more["objects"].clone();
        let list = list.as_array().unwrap();
        assert_eq!(list.len(), read.len());
        for (row, object) in list.iter().zip(&read) {
            assert_eq!(row["path"], json!(object.path.text()));
            assert_eq!(row["components"], json!(object.components.keys().collect::<Vec<_>>()), "{}", object.path);
            assert_eq!(row.get("prefab").cloned().unwrap_or_default(), json!(object.prefab), "{}", object.path);
        }
    }
}

#[test]
fn addresses_mean_what_they_say() {
    let (_place, mut p) = street("addresses");
    p.open_scene("street").unwrap();
    let mut list = |what: &str| paths(&mut p, json!({"what": what}));
    assert_eq!(list("taxi/flag"), ["taxi/flag"]);
    assert_eq!(list("flag"), ["taxi/flag"]);
    assert_eq!(list("*"), ["taxi", "patrol", "crate#1", "crate#2"]);
    assert_eq!(list("taxi/*").len(), 8);
    assert_eq!(list("patrol/**").last().unwrap(), "patrol/siren");
    assert_eq!(list("model:flag"), ["taxi/flag"]);
    assert_eq!(list("has:driver"), ["taxi", "patrol"]);
    assert_eq!(list("street.toml:8"), ["taxi"]);
    assert_eq!(list("scenes/street.toml:1"), ["taxi/flag"]);
    assert_eq!(list("prefabs/car.toml:9"), ["wheel_fl"]);
    assert_eq!(paths(&mut p, json!({"depth": 1})), ["taxi", "patrol", "crate#1", "crate#2"]);
    assert_eq!(paths(&mut p, json!({"what": "taxi", "depth": 1})).len(), 9);
    let short = act(&mut p, "object.list", json!({"limit": 2}));
    assert_eq!((&short.more["more"], &short.more["objects"][0]["parts"]), (&json!(3), &json!(7)));
}

#[test]
fn the_list_counts_what_stands_in_rows() {
    let scene = "[[object]]\nname = \"a\"\nprefab = \"cart\"\n\n[[place]]\nmodel = \"stone\"\nrows = \"\"\"\n1 0 2 # one\n\n3 0 4\n\"\"\"\n\n\
                 [[place]]\nprefab = \"cart\"\nrows = \"\"\"\n5 0 5\n6 0 6\n\"\"\"\n\n[[scatter]]\nmodels = [\"fir\"]\ncount = 40\n";
    let more = "[[place]]\ncolumns = \"model x y z\"\nrows = \"\"\"\nfir 1 0 1\noak 2 0 2\nfir 3 0 3\n\"\"\"\n";
    let cart = "[root]\nmodel = \"cart\"\n\n[[object]]\nname = \"wheel\"\nmodel = \"wheel\"\n\n\
                [[place]]\nmodel = \"sack\"\nrows = \"\"\"\n0 1 0\n0 2 0\n0 3 0\n\"\"\"\n";
    let files = [("scenes/s.toml", scene), ("scenes/s/wood.toml", more), ("prefabs/cart.toml", cart)];
    let (_place, mut p) = game("rows", &files);
    let told = act(&mut p, "object.list", json!({"scene": "s"})).more;
    let places = json!([
        {"at": "scenes/s.toml:5", "model": "stone", "rows": 2}, {"at": "scenes/s.toml:13", "prefab": "cart", "rows": 2},
        {"at": "scenes/s/wood.toml:1", "models": ["fir", "oak"], "rows": 3},
    ]);
    assert_eq!(told["places"], places);
    assert_eq!(told["scatters"], json!([{"at": "scenes/s.toml:20", "count": 40, "models": ["fir"]}]));
    let placed = 3 + 2 + 2 * (2 + 3) + 3;
    assert_eq!(told["total"], json!({"objects": 2, "placed": placed, "things": 2 + placed, "scattered_at_most": 40}));
    assert!(!act(&mut p, "object.list", json!({"what": "a"})).more.contains_key("places"));
}

#[test]
fn new_objects_stand_behind_the_last_child() {
    let scene =
        "[env]\nfog = 1\n\n[[object]]\nname = \"a\"\n\n[[object]]\nname = \"a/x\"\n\n[[object]]\nname = \"b\"\n";
    let (place, mut p) = game("add", &[("scenes/s.toml", scene)]);
    trip(&place, &mut p, "object.add", json!({"name": "a/y", "with": {"model": "m", "light.power": 3}, "scene": "s"}));
    let one = "[[object]]\nname = \"a/y\"\nmodel = \"m\"\nlight = { power = 3 }\n\n";
    let front = "[[object]]\nname = \"a/x\"\n\n";
    assert_eq!(place.read("scenes/s.toml"), scene.replace(front, &format!("{front}{one}")));
    act(&mut p, "object.add", json!({"name": "c", "with": {"pos": [1, 2, 3], "rot": [0, 0, 0]}}));
    act(&mut p, "object.add", json!({"parent": "a", "with": {"model": "props/barrel"}}));
    act(&mut p, "object.add", json!({"parent": "a", "with": {"model": "props/barrel"}, "before": "a/x"}));
    assert_eq!(paths(&mut p, json!({})), ["a", "a/barrel_2", "a/x", "a/y", "a/barrel", "b", "c"]);
    p.save().unwrap();
    assert!(place.read("scenes/s.toml").ends_with("name = \"b\"\n\n[[object]]\nname = \"c\"\npos = [1, 2, 3]\n"));
}

#[test]
fn a_move_keeps_the_place_in_the_world() {
    let scene = concat!(
        "[[object]]\nname = \"car\"\npos = [4, 0, -12]\nrot = [90, 0, 0]\nscale = 2\n\n",
        "[[object]]\nname = \"flag\"\npos = [4, 2.8, -13]\nrot = [100, 5, 7]\n\n",
        "[[object]]\nname = \"flag/tip\"\npos = [0, 1, 0]\n",
    );
    let (place, mut p) = game("world", &[("scenes/s.toml", scene)]);
    let world = |p: &mut skald_edit::Project, what: &str| -> Value {
        act(p, "object.get", json!({"what": what})).more["objects"][0]["world"].clone()
    };
    p.open_scene("s").unwrap();
    let before = (world(&mut p, "flag"), world(&mut p, "tip"));
    trip(&place, &mut p, "object.move", json!({"what": "flag", "to": "car"}));
    assert_eq!((world(&mut p, "car/flag"), world(&mut p, "tip")), before);
    assert_eq!(value(&mut p, "car/flag", "pos"), json!([0.5, 1.4, 0]));
    trip(&place, &mut p, "object.move", json!({"what": "car/flag", "root": true}));
    assert_eq!(place.read("scenes/s.toml"), scene);
    trip(&place, &mut p, "object.move", json!({"what": "flag", "to": "car", "keep": "local"}));
    assert_eq!(value(&mut p, "car/flag", "pos"), json!([4, 2.8, -13]));
}

#[test]
fn what_names_an_object_moves_along() {
    let scene = concat!(
        "[[object]]\nname = \"hall\"\n\n[[object]]\nname = \"lamp\"\nlight = true\n\n[[object]]\nname = \"spare\"\nlight = true\n\n",
        "[[object]]\nname = \"bus\"\ndriver = { lamps = [\"lamp\", \"spare\"] }\n\n[[joint]]\na = \"lamp\"\nb = \"bus\"\n",
    );
    let files = [
        ("scenes/s.toml", scene),
        ("scripts/s.luau", "local l = world:find(\"lamp\")\n-- \"lamp\"\nlocal b = 'bus'\n"),
    ];
    let (place, _) = game("names", &files);
    let mut p = project(&place);
    let answer = trip(&place, &mut p, "object.move", json!({"what": "lamp", "to": "hall"}));
    assert_eq!(answer.more["references"].as_array().unwrap().len(), 2);
    assert_eq!(answer.more.get("scripts"), None);
    let text = place.read("scenes/s.toml");
    assert!(
        text.contains("lamps = [\"hall/lamp\", \"spare\"]") && text.contains("a = \"hall/lamp\"\nb = \"bus\""),
        "{text}"
    );
}

#[test]
fn a_change_in_a_prefab_follows_into_the_scenes() {
    let house =
        "[[object]]\nname = \"arm\"\n\n[[object]]\nname = \"hook\"\n\n[[object]]\nname = \"lamp\"\nlight = true\n";
    let scene = concat!(
        "[[object]]\nname = \"one\"\nprefab = \"house\"\nset.\"lamp\".light.power = 2 # dim\n\n",
        "[[object]]\nname = \"one/lamp/moth\"\n\n[[object]]\nname = \"two\"\nprefab = \"house\"\nwithout = [\"lamp\", \"hook\"]\n",
    );
    let (place, mut p) = game("follow", &[("prefabs/house.toml", house), ("scenes/s.toml", scene)]);
    trip(&place, &mut p, "object.move", json!({"what": "lamp", "to": "arm", "scene": "prefabs/house"}));
    let new = scene.replace("\"lamp\"", "\"arm/lamp\"").replace("one/lamp", "one/arm/lamp");
    assert_eq!(place.read("scenes/s.toml"), new);
    assert_eq!(value(&mut p, "scenes/s.toml:2", "active"), json!(true));
}
