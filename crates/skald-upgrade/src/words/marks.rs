use super::{
    Pages,
    code::elsewhere,
    list::*,
    place::{Place, Script},
    tables::{known, texts},
};
use crate::text::{Edits, Entry, Page, each, elements, items};

pub const BOTH: &str = "scripts of this game read the markers of clips themselves, here at a place where it is not \
    clear which marker is meant. So every clip has the old names and the new ones now, an and on, aus and off, frei \
    and free, drehen_aus and turn_off, and the game goes on as before. To tidy up, use the new names in the scripts, \
    then delete the old markers";

pub fn doubt(pages: &Pages) -> Option<(String, usize)> {
    let own = |(file, page): (&String, &Page)| file.ends_with(".luau") && reads(&Script::read(&page.text));
    if !pages.iter().any(own) {
        return None;
    }
    pages.iter().find_map(|(file, page)| {
        let at = if file.ends_with(".luau") { script(&Script::read(&page.text)) } else { table(page) };
        at.map(|at| (file.clone(), at))
    })
}
fn reads(script: &Script) -> bool {
    let code = &script.code;
    (0..code.len()).any(|i| match code.string(i) {
        Some("anim") => matches!(script.place(i), Place::Called(_, "on", 0)),
        Some("until") => code.is(i + 1, &["]", "="]) && code.string(i + 3).is_none(),
        Some(said) => said == "clip:",
        None => code.word(i).starts_with("`clip:") || code.is(i, &[":", "events", "("]),
    })
}
fn script(script: &Script) -> Option<usize> {
    let code = &script.code;
    let unclear = |i: &usize| {
        let i = *i;
        let Some(said) = code.string(i) else { return is_key(script, i) };
        new(MARKS, said).is_some() && !sure(script, i)
    };
    (0..code.len()).find(unclear).map(|i| code.all[i].at.start)
}
fn sure(script: &Script, i: usize) -> bool {
    let place = script.place(i);
    let fighter = script.beside(i, "state") || matches!(place, Place::Called(_, "action" | "choose", 0));
    is_mark(script, i) || fighter || elsewhere(place)
}
pub fn is_mark(script: &Script, i: usize) -> bool {
    matches!(script.place(i), Place::Given("until") | Place::Compared("name")) || script.compares(i, "name")
}
fn is_key(script: &Script, i: usize) -> bool {
    let code = &script.code;
    let mark = code.name(i).is_some_and(|name| new(MARKS, name).is_some()) && i > 0;
    mark && match (code.word(i - 1), code.word(i + 1)) {
        ("{" | "," | ";", "=") => true,
        ("." | ":", "(") => script.defines(i),
        _ => false,
    }
}
fn table(page: &Page) -> Option<usize> {
    let mut found = None;
    for table in page.tables() {
        let head: Vec<String> = table.head.iter().map(|k| k.name.clone()).collect();
        let named = table.head.iter().find(|k| new(MARKS, &k.name).is_some());
        found = found.or(named.map(|k| k.at.start));
        for e in &table.entries {
            each(&page.text, e, &head, &mut |way: &[String], e: &Entry| {
                let key = way.last().map_or("", String::as_str);
                let above = way.len().checked_sub(2).map_or("", |k| way[k].as_str());
                let other = (above, key) == ("event", "name") || known(key, above);
                let said = texts(&page.text, &e.value).into_iter().find(|(_, said)| new(MARKS, said).is_some());
                let key = e.keys.iter().find(|k| new(MARKS, &k.name).is_some()).map(|k| k.at.start);
                found = found.or(key).or(said.filter(|_| !other).map(|(at, _)| at.start));
            });
        }
    }
    found
}

pub fn doubled(page: &Page, edits: &mut Edits) {
    let text = &page.text;
    let twin = |from: usize, to: usize, inside: &[Entry]| {
        let name = inside.iter().find(|e| e.names().eq(["name"]))?;
        let (at, said) = texts(text, &name.value).pop()?;
        Some(format!("{}{}{}", &text[from..at.start], new(MARKS, &said)?, &text[at.end..to]))
    };
    for table in page.tables() {
        let head: Vec<String> = table.head.iter().map(|k| k.name.clone()).collect();
        if table.list && head.last().is_some_and(|k| k == "event") {
            let more = twin(table.line.start, table.end(), &table.entries);
            more.into_iter().for_each(|more| edits.add_lines(text, table.end(), &more));
        }
        for e in &table.entries {
            each(text, e, &head, &mut |way: &[String], e: &Entry| {
                if way.last().is_none_or(|k| k != "event") || !text[e.value.clone()].starts_with('[') {
                    return;
                }
                for one in elements(text, &e.value).into_iter().filter(|s| text[s.clone()].starts_with('{')) {
                    let more = twin(one.start, one.end, &items(text, &one));
                    more.into_iter().for_each(|more| edits.add(one.end, format!(", {more}")));
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(files: &[(&str, &str)]) -> Option<String> {
        let pages = files.iter().map(|(f, text)| (f.to_string(), Page::new(text))).collect();
        doubt(&pages).map(|(file, at)| format!("{file}:{}", pages[&file].line(at)))
    }
    #[test]
    fn a_marker_that_the_game_reads_at_an_unclear_place_is_found() {
        let hears = "on(\"anim\", function(ev)\n";
        let one = |rest: &str| at(&[("scripts/a.luau", format!("{hears}{rest}").as_str())]);
        for sure in [
            "if ev.name == \"an\" then end end)",
            "local n = ev.name if n == \"an\" then end end)",
            "if ev.f.state == \"frei\" then end end)",
            "e:act(\"x\", { [\"until\"] = \"an\" }) end)",
            "on(\"clip:an\", f) end)",
        ] {
            assert_eq!(one(sure), None, "{sure}");
        }
        for unclear in [
            "f:sign(ev.name) end)\nfunction F:sign(n) if n == \"an\" then end end",
            "f:sign(ev.name) end)\nf.waits = \"frei\"",
            "act[ev.name]() end)\nact = {\n frei = function() end }",
            "act[ev.name]() end)\nfunction act.aus() end",
        ] {
            assert!(one(unclear).is_some(), "{unclear}");
        }
        let apart = [("scripts/a.luau", "on(\"anim\", hear)"), ("values/a.toml", "x = 1\nwait = \"frei\"\n")];
        assert_eq!(at(&apart).unwrap(), "values/a.toml:2");
        let keys = [("scripts/a.luau", "local all = e:events()"), ("values/a.toml", "[aus]\nx = 1\n")];
        assert_eq!(at(&keys).unwrap(), "values/a.toml:1");
        assert_eq!(at(&[("scripts/a.luau", "if n == \"an\" then end")]), None);
    }
    #[test]
    fn a_clip_gets_the_new_marker_beside_the_old_one() {
        let text = "[a]\nevent = [{ t = 0.1, name = \"an\" }, # now\n  { t = 0.2, name = \"x\" }]\n\n[[b.event]]\n\
                    t = 1\nname = \"frei\"\n\n[c]\nevent = [{ name = 'aus', t = 2 }]";
        let mut page = Page::new(text);
        let mut edits = Edits::default();
        doubled(&page, &mut edits);
        page.apply(edits).unwrap();
        let want = "[a]\nevent = [{ t = 0.1, name = \"an\" }, { t = 0.1, name = \"on\" }, # now\n  { t = 0.2, name = \
                    \"x\" }]\n\n[[b.event]]\nt = 1\nname = \"frei\"\n[[b.event]]\nt = 1\nname = \"free\"\n\n[c]\n\
                    event = [{ name = 'aus', t = 2 }, { name = 'off', t = 2 }]";
        assert_eq!(page.text, want);
        page.text.parse::<toml::Table>().unwrap();
    }
}
