pub fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}
pub fn is_name(t: &str) -> bool {
    t.bytes().all(is_word) && t.bytes().next().is_some_and(|b| !b.is_ascii_digit())
}
pub fn word_end(t: &str, from: usize) -> usize {
    t.as_bytes()[from..].iter().position(|b| !is_word(*b)).map_or(t.len(), |n| from + n)
}
pub fn word_start(t: &str, to: usize) -> usize {
    t.as_bytes()[..to].iter().rposition(|b| !is_word(*b)).map_or(0, |n| n + 1)
}
pub fn parts(t: &str) -> Vec<&str> {
    let (mut all, mut depth, mut from, mut text) = (vec![], 0, 0, false);
    for (at, c) in t.char_indices() {
        match c {
            '"' => text = !text,
            _ if text => {}
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                all.push(t[from..at].trim());
                from = at + 1;
            }
            _ => {}
        }
    }
    all.push(t[from..].trim());
    all.retain(|p| !p.is_empty());
    all
}
pub fn closing(t: &str) -> Option<usize> {
    let (mut depth, mut text) = (0, false);
    for (at, c) in t.char_indices() {
        match c {
            '"' => text = !text,
            _ if text => {}
            '(' | '{' | '[' => depth += 1,
            ')' | '}' | ']' => {
                depth -= 1;
                if depth <= 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
    }
    None
}
pub fn plain(kind: &str) -> &str {
    let mut kind = kind.trim();
    loop {
        let mut next = kind.strip_suffix('?').map_or(kind, str::trim);
        if next.starts_with('(') && closing(next) == Some(next.len() - 1) {
            next = parts(&next[1..next.len() - 1]).first().copied().unwrap_or_default();
        }
        if next == kind {
            return kind;
        }
        kind = next;
    }
}
pub fn given(sign: &str) -> Vec<&str> {
    let all = sign.starts_with('(').then(|| closing(sign)).flatten().map(|end| parts(&sign[1..end]));
    all.unwrap_or_default()
}
pub fn result(sign: &str) -> Option<&str> {
    let rest = sign.get(closing(sign)? + 1..)?;
    rest.trim_start().strip_prefix(':').map(str::trim)
}
pub fn kind_of(part: &str) -> &str {
    match part.split_once(':') {
        Some((name, kind)) if is_name(name.trim()) || name.trim() == "..." => kind.trim(),
        _ => part,
    }
}
fn inside(kind: &str) -> Option<&str> {
    plain(kind).strip_prefix('{')?.strip_suffix('}').map(str::trim)
}
pub fn fields(kind: &str) -> Vec<(&str, &str)> {
    let one = |part| {
        let (name, kind) = str::split_once(part, ':')?;
        is_name(name.trim()).then(|| (name.trim(), kind.trim()))
    };
    inside(kind).map(|inner| parts(inner).into_iter().filter_map(one).collect()).unwrap_or_default()
}
pub fn element(kind: &str) -> Option<&str> {
    let inner = inside(kind)?;
    if inner.starts_with('[') {
        return inner.split_once("]:").map(|r| r.1.trim());
    }
    (!inner.is_empty() && fields(kind).is_empty()).then_some(inner)
}
pub fn literals(kind: &str) -> impl Iterator<Item = &str> {
    kind.split('"').skip(1).step_by(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_taken_apart() {
        assert_eq!(plain("(Object, number)?"), "Object");
        assert_eq!(plain("((...any) -> ...any)?"), "(...any) -> ...any");
        assert_eq!(element("{ Object }?"), Some("Object"));
        assert_eq!(element("{ [string]: number }"), Some("number"));
        assert_eq!(element("{ who: Object? }"), None);
        assert_eq!(fields("{ who: Object?, at: { x: number } }"), [("who", "Object?"), ("at", "{ x: number }")]);
        let sign = "(name: string, f: (e: Object) -> ()): { Object }";
        assert_eq!(given(sign), ["name: string", "f: (e: Object) -> ()"]);
        assert_eq!((kind_of(given(sign)[1]), result(sign)), ("(e: Object) -> ()", Some("{ Object }")));
        assert_eq!((given("()").len(), result("()")), (0, None));
        assert_eq!(literals("\"a\" | \"b\"").collect::<Vec<_>>(), ["a", "b"]);
    }
}
