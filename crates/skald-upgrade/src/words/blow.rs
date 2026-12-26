use super::{
    list::{PACK, is_blow},
    place::{Place, Script},
};
use crate::{plan::Files, text::Page, words::is_sound};
use std::collections::BTreeMap;
use toml::Value;

const SILENT: &str = "this blow plays the sound 'swing' since Skald 0.3.0, before it was 'hieb', and sounds/ has \
    neither of them. If a program brings the sounds or they lie elsewhere, call hieb.wav swing.wav there and \
    hieb_1.wav swing_1.wav, otherwise nobody hears the blow";

pub fn silent(pages: &mut BTreeMap<String, Page>, files: &Files) {
    let named = |page: &Page| {
        let table = page.text.parse::<toml::Table>().unwrap_or_default();
        table.get("sound").and_then(Value::as_table).is_some_and(|all| all.keys().any(|name| is_blow(name)))
    };
    if files.keys().any(|f| is_sound(f)) || pages.get("sound.toml").is_some_and(named) {
        return;
    }
    let first = |(file, page): (&String, &mut Page)| {
        let at = if file.ends_with(".luau") {
            script(&page.text)
        } else if file.starts_with("minds/") {
            mind(&page.text)
        } else {
            None
        };
        at.map(|at| page.note(at, SILENT)).is_some()
    };
    pages.iter_mut().any(first);
}
fn script(text: &str) -> Option<usize> {
    let script = Script::read(text);
    let code = &script.code;
    let blow = |i: usize| {
        let parts = code.parts(i);
        let part = |key: &str| parts.iter().find(|(from, _)| code.word(*from) == key && code.word(from + 1) == "=");
        let struck = matches!(script.place(i), Place::Called(_, "attack" | "action" | "choose", _));
        let quiet =
            part("swing").is_none_or(|(from, to)| *to == from + 3 && code.string(from + 2).is_some_and(is_blow));
        part("damage").is_some() && (struck || part("clip").is_some()) && quiet
    };
    let found = |i: &usize| code.string(*i) == Some(PACK) || code.word(*i) == "{" && code.all[*i].pair > *i && blow(*i);
    (0..code.len()).find(found).map(|i| code.all[i].at.start)
}
fn mind(text: &str) -> Option<usize> {
    fn blow(value: &Value) -> bool {
        match value {
            Value::Table(t) => {
                let quiet = t.get("swing").is_none_or(|s| s.as_str().is_some_and(is_blow));
                t.contains_key("clip") && t.contains_key("damage") && quiet || t.values().any(blow)
            }
            Value::Array(all) => all.iter().any(blow),
            _ => false,
        }
    }
    let table = text.parse::<toml::Table>().ok()?;
    table.values().any(blow).then(|| text.find("damage")).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(file: &str, text: &str, more: &[&str]) -> Vec<u32> {
        let mut pages = BTreeMap::from([(file.to_string(), Page::new(text))]);
        let files = more.iter().map(|f| (f.to_string(), vec![])).collect();
        silent(&mut pages, &files);
        pages[file].told().map(|(line, _)| line).collect()
    }
    #[test]
    fn a_blow_without_a_sound_is_named_once() {
        let two = "local a = {\n { clip = \"x\", swing = \"z\", damage = 1 },\n { clip = \"x\", damage = 2 },\n { clip = \
                   \"x\", damage = 3 } }";
        assert_eq!(told("scripts/a.luau", two, &[]), [3]);
        assert_eq!(told("scripts/a.luau", two, &["sounds/hieb_1.wav"]), [0; 0]);
        assert_eq!(told("scripts/a.luau", two, &["sounds/swing.ogg"]), [0; 0]);
        assert_eq!(told("scripts/a.luau", "f:action(\"attack\", \"x\", { damage = 2 })", &[]), [1]);
        assert_eq!(told("scripts/a.luau", "f:attack({ clip = \"x\", damage = 2, swing = \"hieb\" })", &[]), [1]);
        assert_eq!(told("scripts/a.luau", "\nlocal pack = require(\"skald/pack\")", &[]), [2]);
        assert_eq!(told("scripts/a.luau", "combat.damage(f, nil, { damage = 26 })", &[]), [0; 0]);
        assert_eq!(told("minds/a.toml", "[mind]\nattacks = [{ clip = \"x\", damage = 2 }]", &[]), [2]);
        assert_eq!(told("minds/a.toml", "attacks = [{ clip = \"x\", damage = 2, swing = \"y\" }]", &[]), [0; 0]);
    }
    #[test]
    fn a_sound_with_files_of_its_own_counts() {
        let text = "x = { clip = \"x\", damage = 2 }";
        let mut pages: BTreeMap<_, _> = [("scripts/a.luau", text), ("sound.toml", "[sound.hieb]\nfiles = [\"a\"]\n")]
            .map(|(f, t)| (f.to_string(), Page::new(t)))
            .into();
        silent(&mut pages, &Files::new());
        assert_eq!(pages["scripts/a.luau"].told().count(), 0);
        assert!(is_blow("hieb") && is_blow("swing_12") && !is_blow("hieb_schwer") && !is_blow("swing_"));
    }
}
