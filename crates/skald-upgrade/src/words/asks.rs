use super::{
    list::{MARKS, new},
    place::{Place, Script},
};
use std::collections::{BTreeMap, BTreeSet};
use toml::Value;

pub fn renamed_mark(old: &str) -> Option<&'static str> {
    new(MARKS, old)
}
pub fn marks_of(text: &str) -> BTreeSet<String> {
    fn texts(value: &Value, all: &mut BTreeSet<String>) {
        match value {
            Value::String(said) => all.extend([said.clone()]),
            Value::Array(list) => list.iter().for_each(|v| texts(v, all)),
            Value::Table(table) => table.values().for_each(|v| texts(v, all)),
            _ => {}
        }
    }
    fn find(value: &Value, all: &mut BTreeSet<String>) {
        match value {
            Value::Table(table) => {
                for (key, inside) in table {
                    if key == "events" {
                        texts(inside, all);
                    }
                    if let Some(events) = inside.as_array().filter(|_| key == "event") {
                        all.extend(events.iter().filter_map(|e| e.get("name")?.as_str()).map(String::from));
                    }
                    find(inside, all);
                }
            }
            Value::Array(list) => list.iter().for_each(|v| find(v, all)),
            _ => {}
        }
    }
    let mut all = BTreeSet::new();
    if let Ok(table) = text.parse::<toml::Table>().map(Value::Table) {
        find(&table, &mut all);
    }
    all
}

pub fn marks_asked(text: &str, known: &BTreeSet<String>) -> Vec<(u32, String)> {
    let script = Script::read(text);
    let code = &script.code;
    let mut all: BTreeMap<usize, &str> = BTreeMap::new();
    for i in 0..code.len() {
        let Some(said) = code.string(i) else { continue };
        let heard = matches!(script.place(i), Place::Called(_, "on", 0));
        if said == "anim" && heard {
            handler(&script, i, &mut all);
        } else if let Some(mark) = said.strip_prefix("clip:").filter(|m| heard && !m.is_empty()) {
            all.insert(i, mark);
        } else if script.place(i) == Place::Given("until") {
            all.insert(i, said);
        }
    }
    for chain in chains(&script) {
        if chain.iter().filter(|(_, said)| known.contains(**said)).count() > 1 {
            all.extend(chain.into_iter().filter(|(_, said)| renamed_mark(said).is_some()));
        }
    }
    let line = |i: usize| 1 + text[..code.all[i].at.start].matches('\n').count() as u32;
    all.into_iter().filter(|(_, said)| !known.contains(*said)).map(|(i, said)| (line(i), said.into())).collect()
}
fn handler<'t>(script: &Script<'t>, i: usize, all: &mut BTreeMap<usize, &'t str>) {
    let code = &script.code;
    let Some(event) = code.name(i + 4).filter(|_| code.is(i + 1, &[",", "function", "("])) else { return };
    let end = code.all[i + 2].pair;
    let asks = |k: usize| code.is(k - 4, &[event, ".", "name"]) && !matches!(code.word(k - 5), "." | ":");
    for k in i + 9..end {
        let Some(said) = code.string(k).filter(|_| matches!(code.word(k - 1), "==" | "~=")) else { continue };
        if asks(k) || script.compares(k, "name") {
            all.insert(k, said);
        }
    }
}
fn chains<'t>(script: &Script<'t>) -> Vec<BTreeMap<usize, &'t str>> {
    let code = &script.code;
    let mut all: BTreeMap<(usize, &str), BTreeMap<usize, &str>> = BTreeMap::new();
    let mut inside = vec![];
    for i in 2..code.len() {
        inside.retain(|f: &usize| code.all[*f].pair > i);
        if code.word(i) == "function" && code.all[i].pair > i {
            inside.push(i);
        }
        let Some(said) = code.string(i).filter(|_| code.word(i - 1) == "==") else { continue };
        let plain = i < 3 || !matches!(code.word(i - 3), "." | ":");
        if let Some(name) = code.name(i - 2).filter(|_| plain) {
            all.entry((inside.last().copied().unwrap_or(0), name)).or_default().insert(i, said);
        }
    }
    all.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_that_waits_for_a_marker_no_clip_has_is_found() {
        let clips = "[a]\nevent = [{ t = 1, name = \"on\" }, { t = 2, name = \"knee\" }]\n[[b.event]]\nname = \"roll\"";
        let known = marks_of(clips);
        assert_eq!(known.iter().cloned().collect::<Vec<_>>(), ["knee", "on", "roll"]);
        let asked = |text: &str| {
            let all = marks_asked(text, &known);
            all.into_iter().map(|(line, said)| format!("{line} {said}")).collect::<Vec<_>>().join(", ")
        };
        let flat = marks_of("[clip.run]\nevents = { 2 = \"step\" }\n[anim.hit]\nevents = [[0.1, \"swish\"]]");
        assert_eq!(flat.into_iter().collect::<Vec<_>>(), ["step", "swish"]);
        let hears = "on(\"anim\", function(ev)\n";
        assert_eq!(asked(&format!("{hears}if ev.name == \"an\" or ev.name == \"on\" then end end)")), "2 an");
        assert_eq!(asked(&format!("{hears}local n = ev.name\nif n ~= \"aus\" then end end)")), "3 aus");
        assert_eq!(
            asked(&format!("{hears}if ev.who.name == \"hero\" then end end)\nif ev.name == \"x\" then end")),
            ""
        );
        assert_eq!(
            asked("on(\"clip:roll\", f)\non(\"clip:rol\", f) e:act(\"a\", { [\"until\"] = \"of\" })"),
            "2 rol, 2 of"
        );
        let chain =
            "function F:sign(n)\nif n == \"knee\" then\nelseif n == \"roll\" then\nelseif n == \"an\" then end end";
        assert_eq!(asked(chain), "4 an");
        assert_eq!(asked(&chain.replace("roll", "x")), "");
        assert_eq!(asked(&chain.replace("an\"", "auto\"")), "");
        assert_eq!(
            asked("function f(n) return n == \"on\" end function g(n) return n == \"knee\" or n == \"x\" end"),
            ""
        );
    }
}
