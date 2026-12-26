use skald_core::{assets::Assets, files, files::Workspace, scene::object::closest};
use skald_upgrade::{marks_asked, marks_of, renamed_mark};
use std::{collections::BTreeSet, path::PathBuf};

pub fn hints(a: &Assets) -> Vec<String> {
    let ends = |p: &PathBuf, end: &str| p.extension().is_some_and(|x| x == end);
    let own: Vec<PathBuf> = files::walk(&a.game).into_iter().filter(|p| Workspace::is_source(&a.game, p)).collect();
    let far = a.packs.list.iter().flat_map(|p| p.walk("")).filter(|p| !p.starts_with(&a.game));
    let tables = own.iter().cloned().chain(far).filter(|p| ends(p, "toml"));
    let texts = tables.filter_map(|p| files::read_to_string(p).ok()).filter(|t| t.contains("event"));
    let known: BTreeSet<String> = texts.flat_map(|t| marks_of(&t)).collect();
    let mut all = vec![];
    for file in own.iter().filter(|p| ends(p, "luau")) {
        let name = file.strip_prefix(&a.game).unwrap_or(file).to_string_lossy().replace('\\', "/");
        let asked = marks_asked(&files::read_to_string(file).unwrap_or_default(), &known);
        all.extend(asked.into_iter().map(|(line, mark)| told(&name, line, &mark, &known)));
    }
    all
}
fn told(file: &str, line: u32, mark: &str, known: &BTreeSet<String>) -> String {
    let near = renamed_mark(mark).filter(|new| known.contains(*new));
    let near = near.or_else(|| closest(mark, known.iter().map(String::as_str)));
    let help = near.map_or(String::new(), |near| format!(". The nearest there is: '{near}'"));
    format!(
        "Hint: {file}:{line} waits for the marker '{mark}', but no clip of the game has it, so it never comes{help}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_marker_is_named() {
        let known = BTreeSet::from(["off".to_string(), "turn_off".into(), "knee".into()]);
        assert!(told("scripts/a.luau", 3, "aus", &known).ends_with("The nearest there is: 'off'"));
        assert!(told("scripts/a.luau", 3, "kne", &known).contains("scripts/a.luau:3 waits for the marker 'kne'"));
        assert!(told("scripts/a.luau", 3, "kne", &known).ends_with("'knee'"));
        assert!(told("scripts/a.luau", 3, "something", &known).ends_with("it never comes"));
    }
}
