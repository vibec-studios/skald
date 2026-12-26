use super::kinds::{closing, fields, is_name, is_word, parts, plain};
use skald_core::{files, script};
use skald_packages::Packages;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Word {
    pub name: String,
    pub kind: String,
    pub help: String,
    pub is_call: bool,
    pub is_method: bool,
}
#[derive(Default)]
pub struct Lore {
    pub globals: Vec<Word>,
    pub modules: BTreeMap<String, Vec<Word>>,
    kinds: HashMap<String, Vec<Word>>,
    short: BTreeMap<String, (String, String)>,
    by: HashMap<String, String>,
}
impl Lore {
    pub fn gather(packs: &Packages, docs: &Path) -> Self {
        let types = script::types(packs).unwrap_or_else(|e| {
            log::warn!("The names of the engine cannot be completed, because {e:#}");
            String::new()
        });
        let mut lore = Self::read(&types, &script::plugin(packs));
        lore.library(script::library());
        let mut pages = files::list(docs);
        pages.sort();
        let pages: Vec<String> = pages.iter().filter_map(|f| files::read_to_string(f).ok()).collect();
        let pages: Vec<&str> = pages.iter().map(String::as_str).collect();
        for (file, text) in script::modules(&pages) {
            lore.module(&file, &text);
        }
        for p in packs.list.iter() {
            lore.scripts(&p.dir.join("scripts"), &format!("{}/", p.info.name));
        }
        lore.scripts(&packs.game.join("scripts"), "");
        lore
    }
    pub fn read(types: &str, plugin: &str) -> Self {
        let mut lore = Self::default();
        let (mut help, mut open) = (String::new(), None::<String>);
        for line in types.lines() {
            let t = line.trim();
            if let Some(h) = t.strip_prefix("--- ") {
                help = h.into();
                continue;
            }
            if t.is_empty() {
                continue;
            }
            let help = std::mem::take(&mut help);
            if let Some(kind) = &open {
                if ["end", "}"].contains(&line) {
                    open = None;
                } else if let Some(word) = member(t.trim_end_matches(','), help) {
                    add(lore.kinds.entry(kind.clone()).or_default(), word);
                }
            } else if let Some(rest) = t.strip_prefix("declare extern type ") {
                open = rest.split(' ').next().map(String::from);
            } else if let Some((name, kind)) = t.strip_prefix("export type ").and_then(|r| r.split_once(" = ")) {
                if kind == "{" {
                    open = Some(name.into());
                } else {
                    lore.short.insert(name.into(), (kind.into(), help));
                }
            } else if let Some(rest) = t.strip_prefix("declare function ") {
                let at = rest.find('(').unwrap_or(rest.len());
                let (name, kind) = (rest[..at].into(), rest[at..].into());
                lore.globals.push(Word { name, kind, help, is_call: true, is_method: false });
            } else if let Some((name, kind)) = t.strip_prefix("declare ").and_then(|r| r.split_once(": ")) {
                lore.globals.push(Word { name: name.into(), kind: kind.into(), help, ..Default::default() });
            }
        }
        for line in plugin.lines().filter(|l| l.starts_with("    [\"")) {
            let mut all = line.split('"').skip(1).step_by(2);
            if let (Some(word), Some(kind)) = (all.next(), all.next()) {
                lore.by.insert(word.into(), kind.into());
            }
        }
        lore
    }
    pub fn library(&mut self, all: BTreeMap<String, Vec<String>>) {
        for (name, inside) in all {
            let is_call = inside.is_empty();
            let kind = if is_call { String::new() } else { format!("library {name}") };
            if !is_call {
                let one = |name: String| Word { name, is_call: true, ..Default::default() };
                self.kinds.insert(kind.clone(), inside.into_iter().map(one).collect());
            }
            self.globals.push(Word { name, kind, is_call, ..Default::default() });
        }
    }
    pub fn module(&mut self, file: &str, text: &str) {
        let name = file.strip_suffix(".luau").unwrap_or(file);
        let name = name.strip_suffix("/init").unwrap_or(name);
        self.modules.insert(name.into(), exports(text));
    }
    fn scripts(&mut self, dir: &Path, before: &str) {
        for file in files::walk(dir) {
            let Some(rel) = file.strip_prefix(dir).ok().and_then(|f| f.to_str()) else { continue };
            let rel = rel.replace('\\', "/");
            if rel.ends_with(".luau") && !rel.starts_with("components/") {
                let text = files::read_to_string(&file).unwrap_or_default();
                self.module(&format!("{before}{rel}"), &text);
            }
        }
    }
    pub fn members(&self, kind: &str) -> Vec<Word> {
        let kind = plain(kind);
        if let Some(all) = self.kinds.get(kind) {
            return all.clone();
        }
        let one = |(name, kind): (&str, &str)| Word { name: name.into(), kind: kind.into(), ..Default::default() };
        if kind == "vector" {
            return ["x", "y", "z"].into_iter().map(|n| one((n, "number"))).collect();
        }
        let kind = self.short.get(kind).map_or(kind, |s| s.0.as_str());
        fields(kind).into_iter().map(one).collect()
    }
    pub fn named(&self, word: &str) -> Option<&str> {
        self.by.get(word).map(String::as_str)
    }
    pub fn events(&self) -> Vec<Word> {
        let one = |(name, kind): (&String, &String)| {
            let (kind, help) = self.short.get(kind)?.clone();
            Some(Word { name: name.clone(), kind, help, ..Default::default() })
        };
        let mut all: Vec<Word> = self.by.iter().filter(|b| b.1.ends_with("Event")).filter_map(one).collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }
}
fn add(all: &mut Vec<Word>, mut word: Word) {
    if word.help.is_empty()
        && let Some(last) = all.last().filter(|l| l.name == word.name)
    {
        word.help = last.help.clone();
    }
    all.push(word);
}
fn member(t: &str, help: String) -> Option<Word> {
    let word = |name: &str, kind, is_call| {
        is_name(name).then(|| Word { name: name.into(), kind, help, is_call, is_method: is_call })
    };
    if let Some(rest) = t.strip_prefix("function ") {
        let at = rest.find('(')?;
        return word(&rest[..at], method(&rest[at..])?, true);
    }
    let (name, kind) = t.strip_prefix("read ").unwrap_or(t).split_once(':')?;
    match method(kind.trim()) {
        Some(sign) => word(name, sign, true),
        None => word(name, kind.trim().into(), false),
    }
}
fn method(sign: &str) -> Option<String> {
    let end = sign.starts_with('(').then(|| closing(sign)).flatten()?;
    let all = parts(&sign[1..end]);
    let (first, rest) = all.split_first()?;
    let back = sign[end + 1..].trim_start();
    let back = back.strip_prefix("->").map_or(back.into(), |b| format!(":{b}"));
    (*first == "self" || first.starts_with("self:")).then(|| format!("({}){back}", rest.join(", ")))
}
pub fn exports(text: &str) -> Vec<Word> {
    let own = text.lines().rev().find_map(|l| l.strip_prefix("return ")).unwrap_or_default().trim();
    let mut all: Vec<Word> = vec![];
    let mut above = "";
    for line in text.lines().filter(|_| is_name(own)) {
        let before = std::mem::replace(&mut above, line);
        if let Some(mut word) = export(own, line).filter(|w| !all.iter().any(|a| a.name == w.name)) {
            word.help = said(before);
            all.push(word);
        }
    }
    all
}
fn said(line: &str) -> String {
    let help = line.split_once("--- ").map(|l| l.1).or_else(|| line.trim().strip_prefix("--"));
    help.unwrap_or_default().trim_start_matches(['-', ' ']).into()
}
fn export(own: &str, line: &str) -> Option<Word> {
    let called = line.strip_prefix("function ");
    let rest = called.unwrap_or(line).strip_prefix(own)?;
    let is_method = rest.starts_with(':');
    let rest = rest.strip_prefix(['.', ':'])?;
    let end = rest.bytes().position(|b| !is_word(b))?;
    let (name, rest) = rest.split_at(end);
    let sign = match called {
        Some(_) => Some(rest),
        None => rest.trim_start().strip_prefix('=')?.trim_start().strip_prefix("function"),
    };
    let sign = match sign {
        Some(s) if !s.starts_with('(') => return None,
        Some(s) => closing(s).map_or("()".into(), |end| {
            let back = s[end + 1..].split(" ---").next().unwrap_or_default().trim_end();
            s[..=end].to_string() + if back.starts_with(':') { back } else { "" }
        }),
        None => String::new(),
    };
    let is_call = !sign.is_empty();
    let word = Word { name: name.into(), kind: sign, is_call, is_method, ..Default::default() };
    (is_name(name) && !name.starts_with('_')).then_some(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TYPES: &str = "--- Its place\nexport type HitEvent = { who: Object, key: number }\n\n\
        --- An object\ndeclare extern type Object with\n\n    --- Where it is\n    pos: vector\n    read name: string\n    \
        --- Finds a component\n    function get(self, name: \"light\"): Light\n    \
        function get(self, name: string): any\n    [string]: any\nend\n\n\
        export type Lamp = {\n    --- The object\n    object: Object,\n    \
        listen: (self: Lamp, name: EventName, f: (event: any) -> ()) -> () -> (),\n    [string]: any,\n}\n\n\
        --- The world\ndeclare world: World\n--- A vector\ndeclare function v3(x: number?): vector\n";

    #[test]
    fn the_names_for_other_editors_are_read() {
        let lore = Lore::read(TYPES, "local EVENTS = {\n    [\"hit\"] = \"HitEvent\",\n}\nlocal x = {}\n");
        let object = lore.members("Object?");
        let names: Vec<&str> = object.iter().map(|w| w.name.as_str()).collect();
        assert_eq!(names, ["pos", "name", "get", "get"]);
        assert_eq!((object[0].help.as_str(), object[0].kind.as_str()), ("Where it is", "vector"));
        assert_eq!((object[3].help.as_str(), object[3].kind.as_str()), ("Finds a component", "(name: string): any"));
        let lamp = lore.members("Lamp");
        assert_eq!(lamp[1].kind, "(name: EventName, f: (event: any) -> ()): () -> ()");
        assert!(lamp[1].is_method && !lamp[0].is_method);
        assert_eq!(lore.members("HitEvent")[1].name, "key");
        assert_eq!((lore.events()[0].name.as_str(), lore.named("hit")), ("hit", Some("HitEvent")));
        assert_eq!(
            (lore.globals[0].help.as_str(), lore.globals[1].kind.as_str()),
            ("The world", "(x: number?): vector")
        );
    }
    #[test]
    fn a_module_says_what_it_gives() {
        let text = "local M = { a = 1 } --- Heals\nfunction M.heal(e, hp)\nend\n-- how much\nM.most = 3\n\
            M.kill = function(e): number\nend\nfunction M._own() end\nfunction M:all() end\nreturn M\n";
        let all = exports(text);
        let told: Vec<_> = all.iter().map(|w| (w.name.as_str(), w.kind.as_str(), w.help.as_str())).collect();
        let kill = ("kill", "(e): number", "");
        assert_eq!(told, [("heal", "(e, hp)", "Heals"), ("most", "", "how much"), kill, ("all", "()", "")]);
        assert!(all[3].is_method);
        assert!(exports("return { a = 1 }\n").is_empty());
    }
}
