use super::{
    bare::Bare,
    kinds::{closing, element, given, is_name, is_word, kind_of, literals, parts, plain, result, word_end, word_start},
    lore::{Lore, Word},
    names::{How, Name, names},
};
use crate::code::ink::WORDS;

const DEEP: u8 = 12;

enum Seen {
    Kind(String),
    Own,
    Module(Vec<Word>),
    Calls(Vec<Word>),
    Require,
}
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    pub from: usize,
    pub typed: String,
    pub all: Vec<Word>,
}
pub struct Ask<'a> {
    lore: &'a Lore,
    own: &'a [Word],
    text: &'a str,
    at: usize,
    bare: Bare,
}
impl<'a> Ask<'a> {
    pub fn new(lore: &'a Lore, own: &'a [Word], text: &'a str, at: usize) -> Self {
        Self { lore, own, text, at, bare: Bare::new(text) }
    }
    pub fn found(&self, asked: bool) -> Option<Found> {
        if self.bare.is_note(self.text, self.at) {
            return None;
        }
        if let Some(quote) = self.bare.quote_at(self.text, self.at) {
            return self.sorted(quote + 1, self.texts(quote)?);
        }
        let from = word_start(self.text, self.at);
        let typed = &self.text[from..self.at];
        if self.text[..from].ends_with(['.', ':']) {
            return self.sorted(from, self.members(from)?);
        }
        let wants = asked || typed.len() > 1 && !WORDS.contains(&typed);
        if !wants || typed.starts_with(|c: char| c.is_ascii_digit()) || self.bare.names_new(from) {
            return None;
        }
        let one = |n: Name| {
            let kind = match n.how {
                How::Function(sign) => Word { is_call: true, kind: sign, ..Default::default() },
                How::Kind(kind) => Word { kind, ..Default::default() },
                _ => Word::default(),
            };
            Word { name: n.name, ..kind }
        };
        let mut all: Vec<Word> = names(&self.bare.text, from).into_iter().map(one).collect();
        all.extend(self.lore.globals.iter().cloned());
        self.sorted(from, all)
    }
    pub fn call(&self) -> Option<(Word, usize)> {
        let at = self.bare.quote_at(self.text, self.at).unwrap_or(self.at);
        let (open, nth) = self.bare.call_at(at)?;
        let word = self.fitting(&self.callee(open)?, open)?.clone();
        (!word.kind.is_empty()).then_some((word, nth))
    }
    fn sorted(&self, from: usize, all: Vec<Word>) -> Option<Found> {
        let typed = self.text[from..self.at].to_string();
        let low = typed.to_lowercase();
        let rank = |name: &str| {
            let name_low = name.to_lowercase();
            let is_part = || name_low.split(['_', '/']).skip(1).any(|p| p.starts_with(&low));
            if name == typed {
                Some(0)
            } else if name_low.starts_with(&low) {
                Some(1)
            } else {
                is_part().then_some(2)
            }
        };
        let mut ranked: Vec<(i32, Word)> = vec![];
        for word in all {
            if let Some(rank) = rank(&word.name).filter(|_| !ranked.iter().any(|r| r.1.name == word.name)) {
                ranked.push((rank, word));
            }
        }
        ranked.sort_by_key(|r| r.0);
        let all: Vec<Word> = ranked.into_iter().map(|r| r.1).collect();
        all.iter().any(|w| w.name != typed).then_some(Found { from, typed, all })
    }
    fn members(&self, from: usize) -> Option<Vec<Word>> {
        let start = self.bare.begins(from - 1)?;
        let is_method = self.text[..from].ends_with(':');
        let seen = self.value(start, from - 1, DEEP);
        let mut all = seen.as_ref().map(|s| self.words(s)).unwrap_or_default();
        if all.is_empty() || matches!(seen, Some(Seen::Own)) {
            all.extend(self.used(start, from));
        }
        all.retain(|w| w.is_method == is_method);
        Some(all)
    }
    fn used(&self, start: usize, from: usize) -> Vec<Word> {
        let (t, base) = (&self.bare.text, &self.bare.text[start..from - 1]);
        let mut all: Vec<Word> = vec![];
        for (at, _) in t.match_indices(base).filter(|m| m.0 != start) {
            let end = at + base.len();
            let inside = at > 0 && (is_word(t.as_bytes()[at - 1]) || matches!(t.as_bytes()[at - 1], b'.' | b':'));
            let is_method = t[end..].starts_with(':');
            if inside || !is_method && !t[end..].starts_with('.') {
                continue;
            }
            let to = word_end(t, end + 1);
            let name = &t[end + 1..to];
            if !is_name(name) {
                continue;
            }
            let is_made = t[..at].ends_with("function ") && t[to..].starts_with('(');
            let sign = is_made.then(|| closing(&t[to..])).flatten().map_or("", |end| &t[to..=to + end]);
            let word = Word { name: name.into(), kind: sign.into(), is_method, ..Default::default() };
            let word = Word { is_call: t[to..].starts_with('('), ..word };
            match all.iter_mut().find(|w| w.name == name) {
                Some(known) if !word.kind.is_empty() => *known = word,
                Some(_) => {}
                None => all.push(word),
            }
        }
        if base == "self" {
            all.extend(self.own_calls(start));
        }
        all
    }
    fn own_calls(&self, at: usize) -> Vec<Word> {
        let made = |line: &str| Some(line.strip_prefix("function ")?.split_once(':')?.0.to_string());
        let Some(kind) = self.bare.text[..at].lines().rev().find_map(made) else { return vec![] };
        let one = |line: &str| {
            let rest = line.strip_prefix("function ")?.strip_prefix(kind.as_str())?.strip_prefix(':')?;
            let (name, _) = rest.split_once('(')?;
            let sign = closing(&rest[name.len()..]).map(|end| &rest[name.len()..=name.len() + end])?;
            Some(Word { name: name.into(), kind: sign.into(), is_call: true, is_method: true, ..Default::default() })
        };
        self.bare.text.lines().filter_map(one).collect()
    }
    fn texts(&self, quote: usize) -> Option<Vec<Word>> {
        let head = self.bare.text[..quote].trim_end();
        let head = head.strip_suffix('(').unwrap_or(head).trim_end();
        let named = |name: &String| Word { name: name.clone(), ..Default::default() };
        if &head[word_start(head, head.len())..] == "require" {
            let typed = &self.text[quote + 1..self.at];
            let near = |name: &&String| name.match_indices('/').nth(1).is_none_or(|m| typed.starts_with(&name[..=m.0]));
            let (engine, own): (Vec<_>, Vec<_>) = self.lore.modules.keys().partition(|n| n.starts_with("skald/"));
            return Some(own.into_iter().chain(engine.into_iter().filter(near)).map(named).collect());
        }
        let (open, nth) = self.bare.call_at(quote)?;
        let mut all = vec![];
        for word in self.callee(open)? {
            let kinds = given(&word.kind);
            let Some(kind) = kinds.get(nth).map(|k| kind_of(k)) else { continue };
            if kind == "EventName" {
                return Some(self.lore.events());
            }
            let one = |name: &str| Word { name: name.into(), help: word.help.clone(), ..Default::default() };
            all.extend(literals(kind).map(one));
        }
        Some(all)
    }
    fn callee(&self, open: usize) -> Option<Vec<Word>> {
        let start = self.bare.begins(open)?;
        let is_new = self.bare.text[..start].trim_end().ends_with("function");
        match self.value(start, open, DEEP).filter(|_| !is_new)? {
            Seen::Calls(all) => Some(all),
            _ => None,
        }
    }
    fn fitting<'w>(&self, all: &'w [Word], open: usize) -> Option<&'w Word> {
        let text = self.bare.first_text(self.text, open);
        let fits = |w: &&Word| given(&w.kind).first().is_some_and(|k| literals(k).any(|l| Some(l) == text));
        all.iter().find(fits).or(all.last())
    }
    fn words(&self, seen: &Seen) -> Vec<Word> {
        match seen {
            Seen::Kind(kind) => self.lore.members(kind),
            Seen::Own => self.own.to_vec(),
            Seen::Module(all) => all.clone(),
            Seen::Calls(_) | Seen::Require => vec![],
        }
    }
    fn value(&self, from: usize, until: usize, deep: u8) -> Option<Seen> {
        let t = self.bare.text.as_str();
        let mut i = word_end(t, from);
        let mut now = self.first(&t[from..i], from, deep.checked_sub(1)?)?;
        while i < until {
            match t.as_bytes()[i] {
                b'.' | b':' => {
                    let to = word_end(t, i + 1);
                    if to == i + 1 {
                        break;
                    }
                    now = self.step(&now, &t[i + 1..to])?;
                    i = to;
                }
                b'(' => {
                    now = self.back(&now, i)?;
                    i += closing(&t[i..])? + 1;
                }
                b'[' => {
                    let Seen::Kind(kind) = &now else { return None };
                    now = Seen::Kind(element(kind)?.into());
                    i += closing(&t[i..])? + 1;
                }
                _ => break,
            }
        }
        Some(now)
    }
    fn first(&self, word: &str, at: usize, deep: u8) -> Option<Seen> {
        if word == "require" {
            return Some(Seen::Require);
        }
        if let Some(name) = names(&self.bare.text, at).into_iter().find(|n| n.name == word) {
            let all = self.bare.text.len();
            return match name.how {
                How::Value(from) => self.value(from, all, deep),
                How::Each(from, 1) => match self.value(from, all, deep)? {
                    Seen::Kind(kind) => Some(Seen::Kind(element(&kind)?.into())),
                    _ => None,
                },
                How::Given(from, nth) => self.given(from, nth),
                How::Kind(kind) => Some(Seen::Kind(kind)),
                How::Function(kind) => {
                    Some(Seen::Calls(vec![Word { name: name.name, kind, is_call: true, ..Default::default() }]))
                }
                How::Own => Some(Seen::Own),
                How::Each(..) | How::Nothing => None,
            };
        }
        let one = self.lore.globals.iter().find(|w| w.name == word)?;
        Some(if one.is_call { Seen::Calls(vec![one.clone()]) } else { Seen::Kind(one.kind.clone()) })
    }
    fn step(&self, now: &Seen, name: &str) -> Option<Seen> {
        let all: Vec<Word> = self.words(now).into_iter().filter(|w| w.name == name).collect();
        let first = all.first()?;
        Some(if first.is_call { Seen::Calls(all) } else { Seen::Kind(first.kind.clone()) })
    }
    fn back(&self, now: &Seen, open: usize) -> Option<Seen> {
        match now {
            Seen::Require => {
                let name = self.bare.first_text(self.text, open)?;
                let name = name.strip_prefix('@').unwrap_or(name);
                let all = self.lore.modules.get(name).or_else(|| self.lore.modules.get(&format!("{name}/init")))?;
                Some(Seen::Module(all.clone()))
            }
            Seen::Calls(all) => Some(Seen::Kind(result(&self.fitting(all, open)?.kind)?.into())),
            _ => None,
        }
    }
    fn given(&self, function: usize, nth: usize) -> Option<Seen> {
        let (open, place) = self.bare.call_at(function)?;
        let all = self.callee(open)?;
        let word = self.fitting(&all, open)?;
        let kinds = given(&word.kind);
        if nth == 0 && kinds.first().is_some_and(|k| kind_of(k) == "EventName") {
            let name = self.bare.first_text(self.text, open)?;
            return Some(Seen::Kind(self.lore.named(name)?.into()));
        }
        let kind = plain(kind_of(kinds.get(place)?));
        let inner = kind.strip_prefix('(').and(closing(kind)).map(|end| parts(&kind[1..end]))?;
        Some(Seen::Kind(kind_of(inner.get(nth)?).into()))
    }
}

#[cfg(test)]
mod tests;
