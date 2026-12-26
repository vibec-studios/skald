use egui::{
    TextEdit, Ui,
    text::{CCursor, CCursorRange},
};

const STEP: &str = "    ";

pub fn put_cursor(ui: &Ui, id: egui::Id, to: usize) {
    let mut s = TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    s.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(to))));
    s.store(ui.ctx(), id);
}
pub fn help(before: &str, text: &str, at: usize, slang: bool) -> Option<(String, usize)> {
    if text.chars().count() != before.chars().count() + 1 {
        return None;
    }
    let end = text.char_indices().nth(at).map_or(text.len(), |c| c.0);
    let (head, tail) = text.split_at(end);
    if let Some(h) = head.strip_suffix('\t').filter(|_| !before.contains('\t')) {
        return Some((format!("{h}{STEP}{tail}"), at - 1 + STEP.len()));
    }
    if slang && let Some(h) = head.strip_suffix('}').and_then(|h| h.strip_suffix(STEP)) {
        let alone = h.rsplit('\n').next().is_some_and(|l| l.trim().is_empty());
        return alone.then(|| (format!("{h}}}{tail}"), at - STEP.len()));
    }
    let line = head.strip_suffix('\n')?.rsplit('\n').next()?;
    let lead = &line[..line.len() - line.trim_start().len()];
    let code = line.split(if slang { "//" } else { "--" }).next().unwrap_or_default().trim();
    let word = code.rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or_default();
    let block = matches!(word, "then" | "do" | "else" | "repeat")
        || code.ends_with(['{', '('])
        || code.contains("function") && code.ends_with(')');
    let more = if !block {
        ""
    } else if lead.contains('\t') {
        "\t"
    } else {
        STEP
    };
    if lead.is_empty() && more.is_empty() {
        return None;
    }
    let to = at + lead.chars().count() + more.len();
    Some((format!("{head}{lead}{more}{tail}"), to))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_lines_go_on_where_the_last_began() {
        let any = |a: &str, c: char, b: &str, slang| {
            help(&format!("{a}{b}"), &format!("{a}{c}{b}"), a.chars().count() + 1, slang)
        };
        let typed = |a: &str, c: char, b: &str| any(a, c, b, false);
        assert_eq!(typed("if a then", '\n', "\nend"), Some(("if a then\n    \nend".into(), 14)));
        assert_eq!(typed("  local ä = 1", '\n', ""), Some(("  local ä = 1\n  ".into(), 16)));
        assert_eq!(typed("a = 1", '\n', ""), None);
        assert_eq!(typed("local undo", '\n', ""), None);
        assert_eq!(typed("on(function(a)", '\n', ""), Some(("on(function(a)\n    ".into(), 19)));
        assert_eq!(typed("x", '\t', "y"), Some(("x    y".into(), 5)));
        assert_eq!(typed("\tx", '\t', ""), None);
        assert_eq!(typed("\tx", 'y', ""), None);
        assert_eq!(help("a", "a\n\n", 3, false), None);
        let slang = |a: &str, c: char| any(a, c, "", true);
        assert_eq!(slang("  for (;;i--) { // so", '\n'), Some(("  for (;;i--) { // so\n      ".into(), 28)));
        assert_eq!(slang("{\n    ", '}'), Some(("{\n}".into(), 3)));
        assert_eq!(slang("a    ", '}'), None);
    }
}
