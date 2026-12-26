use super::kinds::{is_word, word_start};
use crate::code::ink::{line_end, long, string_end};

const STOPS: [&str; 9] = ["function", "end", "then", "do", "local", "return", "else", "repeat", "until"];

pub struct Bare {
    pub text: String,
    quotes: Vec<(usize, usize)>,
    notes: Vec<(usize, usize)>,
}
impl Bare {
    pub fn new(t: &str) -> Self {
        let b = t.as_bytes();
        let (mut out, mut quotes, mut notes) = (b.to_vec(), vec![], vec![]);
        let mut i = 0;
        while i < b.len() {
            let (end, is_note) = match b[i] {
                b'-' if b[i..].starts_with(b"--") => (long(t, i + 2).unwrap_or_else(|| line_end(t, i)), true),
                b'"' | b'\'' | b'`' => (string_end(b, i), false),
                b'[' if let Some(end) = long(t, i) => (end, false),
                _ => {
                    i += 1;
                    continue;
                }
            };
            let fill = if is_note { b' ' } else { b'0' };
            out[i..end].iter_mut().filter(|b| **b != b'\n').for_each(|b| *b = fill);
            if is_note || matches!(b[i], b'`' | b'[') {
                notes.push((i, end));
            } else {
                quotes.push((i, end));
            }
            if !is_note {
                out[i] = b'\'';
            }
            i = end;
        }
        Self { text: String::from_utf8(out).unwrap_or_default(), quotes, notes }
    }
    pub fn is_note(&self, t: &str, at: usize) -> bool {
        let ends = |(from, end): (usize, usize)| at == end && t[from..].starts_with("--") && !t[..end].ends_with(']');
        self.notes.iter().any(|n| n.0 < at && at < n.1 || ends(*n))
    }
    pub fn quote_at(&self, t: &str, at: usize) -> Option<usize> {
        let b = t.as_bytes();
        let open = |(from, end): (usize, usize)| end == from + 1 || b[end - 1] != b[from];
        let holds = |q: &&(usize, usize)| q.0 < at && (at < q.1 || at == q.1 && open(**q));
        self.quotes.iter().find(holds).map(|q| q.0)
    }
    pub fn first_text<'a>(&self, t: &'a str, open: usize) -> Option<&'a str> {
        let from = open + 1 + self.text[open + 1..].bytes().position(|b| !b.is_ascii_whitespace())?;
        let (_, end) = *self.quotes.iter().find(|q| q.0 == from)?;
        t.get(from + 1..(end - 1).max(from + 1))
    }
    pub fn begins(&self, end: usize) -> Option<usize> {
        let b = self.text.as_bytes();
        let mut i = end;
        loop {
            while i > 0 && matches!(b[i - 1], b')' | b']') {
                i = self.opening(i - 1)?;
            }
            let from = word_start(&self.text, i);
            if from == i || b[from].is_ascii_digit() {
                return None;
            }
            i = from;
            if i == 0 || !matches!(b[i - 1], b'.' | b':') {
                return Some(i);
            }
            i -= 1;
        }
    }
    fn opening(&self, close: usize) -> Option<usize> {
        let mut depth = 0;
        for (i, b) in self.text.as_bytes()[..=close].iter().enumerate().rev() {
            match b {
                b')' | b'}' | b']' => depth += 1,
                b'(' | b'{' | b'[' => depth -= 1,
                _ => {}
            }
            if depth == 0 {
                return Some(i);
            }
        }
        None
    }
    pub fn call_at(&self, at: usize) -> Option<(usize, usize)> {
        let b = self.text.as_bytes();
        let (mut i, mut depth, mut nth) = (at, 0, 0);
        while i > 0 {
            i -= 1;
            match b[i] {
                b')' | b'}' | b']' => depth += 1,
                b'(' if depth == 0 => return Some((i, nth)),
                b'{' | b'[' if depth == 0 => nth = 0,
                b'(' | b'{' | b'[' => depth -= 1,
                b',' if depth == 0 => nth += 1,
                b';' if depth == 0 => return None,
                c if is_word(c) => {
                    let from = word_start(&self.text, i + 1);
                    if depth == 0 && STOPS.contains(&&self.text[from..=i]) {
                        return None;
                    }
                    i = from;
                }
                _ => {}
            }
        }
        None
    }
    pub fn names_new(&self, from: usize) -> bool {
        let word = |t: &str| word_start(t, t.len());
        let mut head = self.text[..from].trim_end();
        while let Some(h) = head.strip_suffix(',') {
            let h = h.trim_end();
            head = h[..word(h)].trim_end();
        }
        if let Some(h) = head.strip_suffix('(') {
            let h = h.trim_end_matches(|c: char| c.is_ascii_alphanumeric() || "_.:".contains(c));
            return h.trim_end().ends_with("function") || head[..head.len() - 1].trim_end().ends_with("function");
        }
        ["local", "function", "for"].contains(&&head[word(head)..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_end<T>(t: &str, f: impl FnOnce(&Bare, usize) -> T) -> T {
        f(&Bare::new(t), t.len())
    }

    #[test]
    fn texts_and_notes_keep_their_length() {
        let t = "f(\"hä)\") -- (ö\nx = [[ ]] y";
        let bare = Bare::new(t);
        assert_eq!(bare.text.len(), t.len());
        assert!(bare.text.starts_with("f('00000) ") && bare.text.ends_with(" y"));
        assert_eq!(bare.first_text(t, 1), Some("hä)"));
        assert!(bare.is_note(t, 14) && !bare.is_note(t, 3));
        assert_eq!((bare.quote_at(t, 4), bare.quote_at(t, 2), bare.quote_at(t, 9)), (Some(2), None, None));
        assert_eq!(at_end("on(\"hi", |b, n| b.quote_at("on(\"hi", n)), Some(3));
        assert!(at_end("a -- b", |b, n| b.is_note("a -- b", n)));
    }
    #[test]
    fn a_chain_is_followed_back_to_its_name() {
        let begins = |t: &str| at_end(t, |b, n| b.begins(n).map(|i| t[i..].to_string()));
        assert_eq!(begins("x = world:find(\"a)\").pos").as_deref(), Some("world:find(\"a)\").pos"));
        assert_eq!(begins("a + list[f(2)][1]").as_deref(), Some("list[f(2)][1]"));
        assert_eq!((begins("x = 3"), begins("(a)"), begins("a .. ")), (None, None, None));
    }
    #[test]
    fn a_call_is_known_while_it_is_typed() {
        let call = |t: &str| at_end(t, |b, n| b.call_at(n));
        assert_eq!(call("x = f(1, g(2, 3), "), Some((5, 2)));
        assert_eq!(call("f({ a = 1, "), Some((1, 0)));
        assert_eq!((call("f(1) "), call("on(1, function() ")), (None, None));
    }
    #[test]
    fn a_new_name_is_known_as_one() {
        let new = |t: &str| at_end(t, |b, n| b.names_new(n));
        for t in
            ["local ", "local a, ", "for i, ", "function ", "function A:b(a, ", "on(1, function(", "local function f("]
        {
            assert!(new(t), "{t}");
        }
        for t in ["", "x = ", "f(a, ", "local a = f(b, ", "local a, b = c, "] {
            assert!(!new(t), "{t}");
        }
    }
}
