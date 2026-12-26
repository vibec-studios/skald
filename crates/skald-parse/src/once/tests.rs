use super::*;
use std::collections::BTreeMap;

#[derive(Deserialize, Debug, PartialEq, Default)]
#[serde(default, deny_unknown_fields)]
struct Lamp {
    name: String,
    power: f32,
    color: Option<[f32; 3]>,
    kind: Kind,
    size: Size,
    tags: Vec<String>,
    more: BTreeMap<String, toml::Value>,
}
#[derive(Deserialize, Debug, PartialEq, Default)]
#[serde(rename_all = "snake_case")]
enum Kind {
    #[default]
    Point,
    Spot {
        angle: f32,
    },
}
#[derive(Deserialize, Debug, PartialEq)]
#[serde(untagged)]
enum Size {
    One(f32),
    Two([f32; 2]),
}
impl Default for Size {
    fn default() -> Self {
        Self::One(1.0)
    }
}
#[derive(Deserialize)]
struct Placed {
    name: Spanned<String>,
}

const LAMP: &str = "name = 'a'\npower = 3\ncolor = [1, 0.5, 0]\nkind = { spot = { angle = 30 } }\nsize = [1, 2]\n\
                    tags = ['x', 'y']\nmore = { far = inf, day = 2026-12-26, deep = { a = [1, { b = true }] } }";

#[test]
fn both_ways_read_the_same() {
    let (one, all): (Lamp, Lamp) = (toml(LAMP).unwrap(), toml::from_str(LAMP).unwrap());
    assert_eq!(one, all);
    assert_eq!(one.kind, Kind::Spot { angle: 30.0 });
    assert_eq!(one.size, Size::Two([1.0, 2.0]));
    let json = serde_json::json!({ "name": "b", "power": 2, "size": 4 });
    let (one, all): (Lamp, Lamp) = (read(json.clone()).unwrap(), serde_json::from_value(json).unwrap());
    assert_eq!(one, all);
}
#[test]
fn a_place_in_the_text_stays_known() {
    let p: Placed = toml("name = 'a'").unwrap();
    assert_eq!((p.name.span(), p.name.get_ref().as_str()), (7..10, "a"));
}
#[test]
fn a_mistake_says_what_is_wrong_and_names_no_wrong_line() {
    for text in ["name = 'a'\npowr = 3", "name = 'a'\npower = 'much'", "kind = { spot = { angel = 3 } }"] {
        let e = toml::<Lamp>(text).unwrap_err().to_string();
        let all = toml::from_str::<Lamp>(text).unwrap_err();
        assert!(e.contains(all.message()) && !e.contains("line"), "{e}");
    }
    let e = toml::<Lamp>("name = 'a'\npower = ").unwrap_err().to_string();
    assert!(e.contains("line 2"), "{e}");
}
