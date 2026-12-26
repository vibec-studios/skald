use super::{Told, list::*};
use crate::plan::{Files, Look};

pub fn is_sound(file: &str) -> bool {
    file.strip_prefix("sounds/").and_then(|f| f.rsplit_once('.')).is_some_and(|(name, _)| is_blow(name))
}
pub fn moved(file: &str, told: &Told) -> Option<String> {
    let (folder, name) = file.split_once('/')?;
    let (name, end) = name.rsplit_once('.')?;
    let new = match folder {
        "effects" if end == "toml" => new(EFFECTS, name)?.into(),
        "sounds" if told.fights => blow(name)?,
        _ => return None,
    };
    Some(format!("{folder}/{new}.{end}"))
}
pub fn programs(files: &Files, fights: bool) -> Vec<Look> {
    let side = format!("--side {}", SIDE.0);
    let mut all = vec![];
    for (file, bytes) in files.iter().filter(|(f, _)| !f.ends_with(".toml") && !is_sound(f)) {
        for (nr, line) in String::from_utf8_lossy(bytes).lines().enumerate() {
            let mut look = |why: String| all.push(Look { file: file.clone(), line: nr as u32 + 1, why });
            if line.contains(&side) {
                look(format!("the view '{}' is called '{}' since Skald 0.3.0", SIDE.0, SIDE.1));
            }
            if line.contains(SAVE.0) {
                look(format!("the saved game of a player is called {} since Skald 0.3.0", SAVE.1));
            }
            if let Some((old, new)) = sound(line).filter(|_| fights && !file.ends_with(".luau")) {
                look(format!("if {old} is the sound of a blow, call it {new}: that is its name since Skald 0.3.0"));
            }
        }
    }
    all
}
fn sound(line: &str) -> Option<(&str, String)> {
    let mut words = line.split(|c: char| !(c.is_alphanumeric() || matches!(c, '_' | '-' | '.')));
    words.find_map(|word| {
        let (name, end) = word.trim_end_matches('.').rsplit_once('.')?;
        let new = blow(name).filter(|_| SOUNDS.contains(&end))?;
        Some((word, format!("{new}.{end}")))
    })
}
