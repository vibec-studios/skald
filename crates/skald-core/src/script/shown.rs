use super::R;
use crate::assets::Assets;
use mlua::{Function, Lua, Table};
use std::collections::BTreeSet;

fn starts(text: &str) -> bool {
    let read = || text.parse::<toml::Table>().ok()?.get("screen")?.get("start")?.as_bool();
    text.contains("start") && read() == Some(true)
}
pub(super) fn screens(a: &Assets) -> Vec<String> {
    let short = |file: String| Some(file.strip_prefix("screens/")?.strip_suffix(".toml")?.to_string());
    let below = a.below("screens", "toml").into_iter().filter_map(short);
    let all: BTreeSet<String> = a.list("screens", "toml").into_iter().chain(below).collect();
    let on = |name: &String| a.text(&format!("screens/{name}.toml")).is_ok_and(|text| starts(&text));
    all.into_iter().filter(on).collect()
}
pub(super) fn show(lua: &Lua, names: &[String]) -> R<()> {
    if names.is_empty() {
        return Ok(());
    }
    let require: Function = lua.globals().get("require")?;
    let start: Function = require.call::<Table>("skald/ui/screen")?.get("start")?;
    names.iter().try_for_each(|name| start.call::<()>(name.as_str()))
}

#[test]
fn only_a_screen_that_says_so_is_there_from_the_start() {
    assert!(starts("[screen]\nstart = true\n"));
    assert!(!starts("[screen]\nstart = false\n") && !starts("start = true\n") && !starts("[screen]\nstart ="));
}
