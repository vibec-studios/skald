use crate::script::{Code, Sort};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place<'t> {
    Compared(&'t str),
    Given(&'t str),
    Called(&'t str, &'t str, usize),
    Listed(&'t str),
    Other,
}

pub struct Script<'t> {
    pub code: Code<'t>,
    opener: Vec<usize>,
}
impl<'t> Script<'t> {
    pub fn read(text: &'t str) -> Self {
        let code = Code::read(text);
        let mut opener = vec![usize::MAX; code.len()];
        for (i, token) in code.all.iter().enumerate().filter(|(i, t)| t.pair > *i) {
            opener[token.pair] = i;
        }
        Self { code, opener }
    }
    pub fn place(&self, i: usize) -> Place<'t> {
        let code = &self.code;
        if i > 1 && matches!(code.word(i - 1), "==" | "~=") {
            return Place::Compared(self.key(i - 2));
        }
        if matches!(code.word(i + 1), "==" | "~=") {
            return Place::Compared(self.last(i + 2));
        }
        let (mut at, mut commas) = (i, 0);
        while at > 0 {
            at -= 1;
            if self.opener[at] != usize::MAX {
                at = self.opener[at];
                continue;
            }
            match code.word(at) {
                "," | ";" => commas += 1,
                "=" if commas == 0 && at > 0 => return Place::Given(self.key(at - 1)),
                "(" if at > 0 && self.calls(at - 1) => {
                    let object = if at > 2 && matches!(code.word(at - 2), ":" | ".") { code.word(at - 3) } else { "" };
                    return Place::Called(object, code.word(at - 1), commas);
                }
                "{" => {
                    return match self.place(at) {
                        Place::Given(key) => Place::Listed(key),
                        _ => Place::Other,
                    };
                }
                "[" | "local" | "return" | "function" | "do" | "for" | "while" | "repeat" => return Place::Other,
                _ => {}
            }
        }
        Place::Other
    }
    fn calls(&self, i: usize) -> bool {
        let word = self.code.word(i);
        let joins =
            matches!(word, "and" | "or" | "not" | "if" | "then" | "else" | "elseif" | "return" | "in" | "until");
        self.code.all[i].sort == Sort::Name && !joins
    }
    fn key(&self, i: usize) -> &'t str {
        let code = &self.code;
        if code.word(i) == "]" && i > 1 { code.string(i - 1).unwrap_or("") } else { code.name(i).unwrap_or("") }
    }
    fn last(&self, mut i: usize) -> &'t str {
        while matches!(self.code.word(i + 1), "." | ":") {
            i += 2;
        }
        self.code.name(i).unwrap_or("")
    }
    pub fn beside(&self, i: usize, word: &str) -> bool {
        let code = &self.code;
        let start = code.text[..code.all[i].at.start].rfind('\n').map_or(0, |n| n + 1);
        (0..i).rev().take_while(|k| code.all[*k].at.start >= start).any(|k| code.word(k) == word)
    }
    pub fn compares(&self, i: usize, field: &str) -> bool {
        let code = &self.code;
        let plain = |i: usize| i == 0 || !matches!(code.word(i - 1), "." | ":");
        let Some(name) = i.checked_sub(2).filter(|at| plain(*at)).and_then(|at| code.name(at)) else { return false };
        let sign = matches!(code.word(i - 1), "==" | "~=");
        let mut all = (0..code.len()).filter(|k| code.name(*k) == Some(name) && plain(*k));
        let given = |k: usize| code.word(k + 1) == "=" && !self.is_field(k);
        let taken = |k: usize| {
            code.name(k + 2).is_some()
                && code.is(k + 3, &[".", field])
                && !matches!(code.word(k + 5), "." | ":" | "(" | "..")
        };
        sign && all.clone().any(given) && all.all(|k| !self.is_new(k) && (!given(k) || taken(k)))
    }
    fn is_field(&self, i: usize) -> bool {
        (0..i).rev().find(|k| self.code.all[*k].pair > i).is_some_and(|k| self.code.word(k) == "{")
    }
    fn is_new(&self, i: usize) -> bool {
        let code = &self.code;
        let open = (0..i).rev().find(|k| code.all[*k].pair > i && code.word(*k) == "(");
        let listed = code.word(i + 1) == "," || i > 0 && code.word(i - 1) == "," || code.word(i + 1) == "in";
        let head = |open: usize| open > 0 && (code.word(open - 1) == "function" || self.defines(open - 1));
        open.is_some_and(head) || listed && self.begins(i)
    }
    fn begins(&self, i: usize) -> bool {
        let code = &self.code;
        let way =
            |k: &usize| code.name(*k).is_some() && !matches!(code.word(*k), "local" | "for") || code.word(*k) == ",";
        (0..i).rev().find(|k| !way(k)).is_some_and(|k| matches!(code.word(k), "local" | "for"))
    }
    pub fn defines(&self, mut i: usize) -> bool {
        let code = &self.code;
        while i > 1 && matches!(code.word(i - 1), "." | ":") {
            i -= 2;
        }
        i > 0 && code.word(i - 1) == "function"
    }
    pub fn required(&self, module: &str) -> Vec<&'t str> {
        let code = &self.code;
        let loads = |i: usize| code.string(i) == Some(module) && i > 0;
        (0..code.len()).filter(|i| loads(*i)).filter_map(|i| self.receives(i)).collect()
    }
    fn receives(&self, i: usize) -> Option<&'t str> {
        let code = &self.code;
        let mut at = if code.word(i - 1) == "(" { i.checked_sub(2)? } else { i - 1 };
        if code.word(at) != "require" {
            return None;
        }
        let mut nr = 0;
        while code.word(at) != "=" {
            at = at.checked_sub(1)?;
            match code.word(at) {
                "," => nr += 1,
                "local" | "return" | "{" | "(" => return None,
                _ if self.opener[at] != usize::MAX => at = self.opener[at],
                _ => {}
            }
        }
        let mut names = vec![];
        while let Some(name) = at.checked_sub(1).and_then(|k| code.name(k)) {
            names.push(name);
            at -= 1;
            if at == 0 || code.word(at - 1) != "," {
                break;
            }
            at -= 1;
        }
        names.iter().rev().nth(nr).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_knows_what_it_is_for() {
        let place = |text: &str| {
            let script = Script::read(text);
            let i = (0..script.code.len()).find(|i| script.code.string(*i) == Some("x")).unwrap();
            format!("{:?}", script.place(i))
        };
        for (text, is) in [
            ("f.state = \"x\"", "Given(\"state\")"),
            ("a(1) b.c = if f(1, 2) then \"y\" else \"x\"", "Given(\"c\")"),
            ("t = { a = 1, [\"until\"] = \"x\" }", "Given(\"until\")"),
            ("if ev.name == \"x\" then end", "Compared(\"name\")"),
            ("if \"x\" ~= f.state then end", "Compared(\"state\")"),
            ("fx:burst(\"x\", 1)", "Called(\"fx\", \"burst\", 0)"),
            ("a.b:action({ 1 }, \"x\")", "Called(\"b\", \"action\", 1)"),
            ("play((a or \"x\"))", "Called(\"\", \"play\", 0)"),
            ("t = { fx = { \"y\", \"x\" } }", "Listed(\"fx\")"),
            ("local a, b = 1, \"x\"", "Other"),
            ("return \"x\"", "Other"),
            ("t[\"x\"] = 1", "Other"),
        ] {
            assert_eq!(place(text), is, "{text}");
        }
    }
    #[test]
    fn a_variable_that_only_holds_a_name_is_known() {
        let held = |text: &str| {
            let script = Script::read(text);
            let i = (0..script.code.len()).find(|i| script.code.string(*i) == Some("x")).unwrap();
            script.compares(i, "name")
        };
        assert!(held("local n = ev.name if n == \"x\" then end"));
        assert!(held("n = ev.name f({ n = 1 }) return n ~= \"x\""));
        for no in [
            "local n = ev.name n = 1 if n == \"x\" then end",
            "function f(n) if n == \"x\" then end end n = ev.name",
            "function A.f(a, n) n = ev.name if n == \"x\" then end end",
            "local n, v = ev.name, ev.value if n == \"x\" then end",
            "for n in all do n = ev.name if n == \"x\" then end end",
            "n = ev.name() if n == \"x\" then end",
            "n = ev.name if a.n == \"x\" then end",
            "if n == \"x\" then end",
        ] {
            assert!(!held(no), "{no}");
        }
    }
    #[test]
    fn the_name_of_a_module_is_found() {
        let names = |text: &str| Script::read(text).required("m").join(" ");
        assert_eq!(names("local c = require(\"m\")"), "c");
        assert_eq!(names("local a, b, c = require(\"a\"), require \"m\", f(1, 2)"), "b");
        assert_eq!(names("print(\"m\") f(require(\"m\"))"), "");
    }
}
