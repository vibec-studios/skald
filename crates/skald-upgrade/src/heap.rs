use crate::Look;
use serde::Serialize;
use std::collections::BTreeMap;

const CALM: [&str; 9] = [
    "Skald still finds it",
    "It keeps working",
    "the game goes on as before",
    "got lost, take it from the old file",
    "a program writes this file",
    "if this program writes scenes",
    "the view '",
    "the saved game of a player",
    ", call it swing",
];
const MAYBE: [&str; 3] = ["if ", "this blow plays the sound", "this file had this mistake before"];

#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Heap {
    pub file: String,
    pub line: u32,
    pub why: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
}

pub fn heaps(all: &[Look]) -> Vec<Heap> {
    let mut kinds: BTreeMap<(u8, &str), Vec<&Look>> = BTreeMap::new();
    all.iter().for_each(|l| kinds.entry((rank(&l.why), l.why.as_str())).or_default().push(l));
    let mut heaps: Vec<_> = kinds.into_iter().map(|((rank, why), places)| (rank, heap(why, &places))).collect();
    heaps.sort_by(|(a, x), (b, y)| (a, &x.file, x.line).cmp(&(b, &y.file, y.line)));
    heaps.into_iter().map(|(_, heap)| heap).collect()
}
fn rank(why: &str) -> u8 {
    if CALM.iter().any(|c| why.contains(c)) { 2 } else { u8::from(MAYBE.iter().any(|m| why.starts_with(m))) }
}
fn heap(why: &str, places: &[&Look]) -> Heap {
    let mut files: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    places.iter().for_each(|l| files.entry(&l.file).or_default().push(l.line));
    files.values_mut().for_each(|lines| lines.sort_unstable());
    let (file, line) = files.iter().next().map_or(("", 1), |(file, lines)| (*file, lines[0]));
    let also = files.iter().enumerate().filter_map(|(nr, (file, lines))| {
        let more: Vec<String> = lines.iter().skip(usize::from(nr == 0)).map(u32::to_string).collect();
        (!more.is_empty()).then(|| format!("{file}:{}", more.join(", ")))
    });
    let count = if places.len() > 1 { format!("{} places: ", places.len()) } else { String::new() };
    Heap { file: file.into(), line, why: format!("{count}{why}"), also: also.collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_breaks_the_game_comes_first_and_equal_notes_are_one() {
        let look = |file: &str, line, why: &str| Look { file: file.into(), line, why: why.into() };
        let told = heaps(&[
            look("a.py", 1, "if this program writes scenes, it has to write the new form"),
            look("b.luau", 9, "if 'frei' is the state"),
            look("a.luau", 7, "if 'frei' is the state"),
            look("b.luau", 3, "if 'frei' is the state"),
            look("a.luau", 2, "if 'frei' is the state"),
            look("z.luau", 1, "write it anew as a component"),
        ]);
        let short: Vec<_> = told.iter().map(|h| (h.file.as_str(), h.line, h.also.join("; "))).collect();
        let also = "a.luau:7; b.luau:3, 9".to_string();
        assert_eq!(short, [("z.luau", 1, String::new()), ("a.luau", 2, also), ("a.py", 1, String::new())]);
        assert!(told[1].why.starts_with("4 places: if 'frei'"), "{}", told[1].why);
    }
}
