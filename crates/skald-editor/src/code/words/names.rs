use super::kinds::{closing, is_name, is_word, parts, word_end};

#[derive(Clone, Debug, PartialEq)]
pub enum How {
    Value(usize),
    Each(usize, usize),
    Given(usize, usize),
    Kind(String),
    Function(String),
    Own,
    Nothing,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    pub name: String,
    pub how: How,
    pub at: usize,
}
#[derive(Default)]
struct Scope {
    names: Vec<Name>,
    of_if: bool,
}
struct Walk<'a> {
    t: &'a str,
    i: usize,
    to: usize,
    scopes: Vec<Scope>,
    later: Vec<Name>,
    ifs: Vec<bool>,
    goes_on: bool,
}

pub fn names(t: &str, to: usize) -> Vec<Name> {
    let scopes = vec![Scope::default()];
    let mut walk = Walk { t, i: 0, to, scopes, later: vec![], ifs: vec![], goes_on: false };
    walk.run();
    let mut all: Vec<Name> = walk.scopes.into_iter().flat_map(|s| s.names).filter(|n| n.at <= to).collect();
    all.reverse();
    let mut out: Vec<Name> = vec![];
    for one in all {
        if !out.iter().any(|n| n.name == one.name) {
            out.push(one);
        }
    }
    out
}

impl<'a> Walk<'a> {
    fn run(&mut self) {
        while self.i < self.to {
            let b = self.t.as_bytes()[self.i];
            if is_word(b) {
                let word = self.word();
                self.goes_on = self.take(word);
            } else {
                if !b.is_ascii_whitespace() {
                    self.goes_on = b"=(,{[+-*/%^#<>~".contains(&b);
                }
                self.i += 1;
            }
        }
    }
    fn word(&mut self) -> &'a str {
        let from = self.i;
        self.i = word_end(self.t, from);
        &self.t[from..self.i]
    }
    fn space(&mut self) {
        let rest = &self.t.as_bytes()[self.i..];
        self.i += rest.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(rest.len());
    }
    fn push(&mut self, names: Vec<Name>, of_if: bool) {
        self.scopes.push(Scope { names, of_if });
    }
    fn pop(&mut self) -> bool {
        self.scopes.len() > 1 && self.scopes.pop().is_some_and(|s| s.of_if)
    }
    fn name(&mut self, name: Name) {
        if let Some(s) = self.scopes.last_mut() {
            s.names.push(name);
        }
    }
    fn take(&mut self, word: &str) -> bool {
        let begins = !self.goes_on;
        match word {
            "local" => {
                self.space();
                let at = self.i;
                if self.t[at..].starts_with("function") && word_end(self.t, at) == at + 8 {
                    self.i += 8;
                    self.function(true);
                } else {
                    self.locals();
                }
            }
            "function" => self.function(false),
            "for" => self.each(),
            "do" => {
                let names = std::mem::take(&mut self.later);
                self.push(names, false);
            }
            "repeat" => self.push(vec![], false),
            "until" => {
                self.pop();
            }
            "end" => {
                if self.pop() {
                    self.ifs.pop();
                }
            }
            "if" => self.ifs.push(!begins),
            "then" | "else" | "elseif" => return self.branch(word),
            "return" | "and" | "or" | "not" | "in" => return true,
            _ => {}
        }
        false
    }
    fn branch(&mut self, word: &str) -> bool {
        if self.ifs.last() == Some(&true) {
            if word == "else" {
                self.ifs.pop();
            }
            return true;
        }
        if word != "then" {
            self.pop();
        }
        if word != "elseif" {
            self.push(vec![], true);
        }
        word == "elseif"
    }
    fn listed(&mut self) -> Vec<(String, Option<String>)> {
        let mut all = vec![];
        loop {
            self.space();
            let name = self.word().to_string();
            if !is_name(&name) {
                return all;
            }
            let rest = &self.t[self.i..];
            let kind = rest.strip_prefix(':').map(|rest| {
                let ends = [rest.find(['=', '\n', ',']), rest.find(" in ")];
                let end = ends.into_iter().flatten().min().unwrap_or(rest.len());
                self.i += end + 1;
                rest[..end].trim().to_string()
            });
            all.push((name, kind));
            self.space();
            if !self.t[self.i..].starts_with(',') {
                return all;
            }
            self.i += 1;
        }
    }
    fn locals(&mut self) {
        let (from, all) = (self.i, self.listed());
        let is_set = self.t[self.i..].starts_with('=');
        if is_set {
            self.i += 1;
            self.space();
        }
        for (nth, (name, kind)) in all.into_iter().enumerate() {
            let how = match kind {
                Some(kind) => How::Kind(kind),
                None if nth == 0 && is_set => How::Value(self.i),
                None => How::Nothing,
            };
            self.name(Name { name, how, at: if is_set { self.i + 1 } else { from } });
        }
        if is_set {
            self.value();
        }
    }
    fn value(&mut self) {
        if self.i < self.to && self.t[self.i..].starts_with("if") && word_end(self.t, self.i) == self.i + 2 {
            self.i += 2;
            self.ifs.push(true);
        } else if self.t[self.i..].starts_with("function") && word_end(self.t, self.i) == self.i + 8 {
            let from = self.i;
            self.i += 8;
            let sign = self.sign();
            if let Some(n) = self.scopes.last_mut().and_then(|s| s.names.last_mut()).filter(|n| n.at == from + 1) {
                n.how = How::Function(sign);
            }
            self.function(false);
        }
    }
    fn sign(&self) -> String {
        let rest = &self.t[self.i..];
        let Some(open) = rest.find('(') else { return "()".into() };
        closing(&rest[open..]).map_or("()", |end| &rest[open..=open + end]).into()
    }
    fn function(&mut self, is_local: bool) {
        let from = self.i.saturating_sub(8);
        self.space();
        let (name, at) = (self.word().to_string(), self.i);
        let is_own = self.path();
        if is_name(&name) && self.i == at {
            let one = Name { name, how: How::Function(self.sign()), at: self.i };
            match self.scopes.first_mut().filter(|_| !is_local) {
                Some(outside) => outside.names.push(one),
                None => self.name(one),
            }
        }
        let mut names = vec![];
        if is_own {
            names.push(Name { name: "self".into(), how: How::Own, at: self.i });
        }
        self.space();
        if self.t[self.i..].starts_with('(') {
            let end = closing(&self.t[self.i..]).map_or(self.t.len(), |n| self.i + n);
            for (nth, part) in parts(&self.t[self.i + 1..end.max(self.i + 1)]).into_iter().enumerate() {
                let (name, kind) = part.split_once(':').map_or((part, None), |(n, k)| (n.trim(), Some(k.trim())));
                if is_name(name) {
                    let how = kind.map_or(How::Given(from, nth), |k| How::Kind(k.into()));
                    names.push(Name { name: name.into(), how, at: end });
                }
            }
            self.i = (end + 1).min(self.t.len());
        }
        self.push(names, false);
    }
    fn path(&mut self) -> bool {
        let mut is_own = false;
        while self.t[self.i..].starts_with(['.', ':']) {
            is_own = self.t[self.i..].starts_with(':');
            self.i += 1;
            self.word();
        }
        is_own
    }
    fn each(&mut self) {
        let all = self.listed();
        let is_each = self.t[self.i..].starts_with("in") && word_end(self.t, self.i) == self.i + 2;
        if is_each {
            self.i += 2;
            self.space();
        }
        let at = self.i;
        let how = |nth| if is_each { How::Each(at, nth) } else { How::Kind("number".into()) };
        self.later = all.into_iter().enumerate().map(|(nth, one)| Name { name: one.0, how: how(nth), at }).collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(t: &str) -> Vec<String> {
        names(t, t.len()).into_iter().map(|n| n.name).collect()
    }

    #[test]
    fn only_names_that_count_here_are_seen() {
        assert_eq!(seen("local a = 1\nlocal function f(b, c)\n  local d\nend\n"), ["f", "a"]);
        assert_eq!(seen("local function f(b, c)\n  local d = 2\n  "), ["d", "c", "b", "f"]);
        assert_eq!(seen("for i, e in all do\n  if e then local x = 1 else\n"), ["e", "i"]);
        assert_eq!(seen("for i = 1, 3 do end\n"), Vec::<String>::new());
        assert_eq!(seen("function A.b:c(dt)\n"), ["dt", "self"]);
        assert_eq!(seen("local x = if a then 1 elseif b then 2 else 3\nif x then local y = 1 end\n"), ["x"]);
        assert_eq!(seen("local x = f(if a then 1 else if b then 2 else 3)\n"), ["x"]);
        assert_eq!(seen("while a do local b = 1 end repeat local c = 1 until c\n"), Vec::<String>::new());
    }
    #[test]
    fn one_knows_where_a_name_comes_from() {
        let how = |t: &str| names(t, t.len()).remove(0).how;
        assert_eq!(how("local a = b.c\n"), How::Value(10));
        assert_eq!(how("local a: Object = b\n"), How::Kind("Object".into()));
        assert_eq!(how("local a = function(x, y)\nend\n"), How::Function("(x, y)".into()));
        assert_eq!(how("local function a(x) end\n"), How::Function("(x)".into()));
        assert_eq!(how("on(1, function(e)\n"), How::Given(6, 0));
        assert_eq!(how("for _, e in all do\n"), How::Each(12, 1));
        assert_eq!(how("local a, b = 1\n"), How::Nothing);
    }
    #[test]
    fn a_value_does_not_see_its_own_name() {
        let t = "local a = 1\nlocal b = a\n";
        assert_eq!(names(t, 22).into_iter().map(|n| n.name).collect::<Vec<_>>(), ["a"]);
    }
}
