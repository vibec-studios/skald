use super::{R, access::attempt, error::bad, search::caller};
use crate::input::Bits;
use mlua::{Lua, Value};
use std::cell::{Cell, RefCell};

const MOST: usize = 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Press {
    pub heard: Vec<&'static str>,
    pub took: Option<String>,
    pub refused: Option<String>,
    pub closed: bool,
}
thread_local! {
    static WATCHED: Cell<Bits> = const { Cell::new(0) };
    static NOTES: RefCell<Vec<Press>> = const { RefCell::new(vec![]) };
}

pub fn watch_presses(which: Bits) {
    WATCHED.set(which);
    NOTES.set(vec![Press::default(); Bits::BITS as usize]);
}
pub fn end_presses() -> Vec<Press> {
    WATCHED.set(0);
    NOTES.take()
}
fn note(bit: Bits, f: impl FnOnce(&mut Press)) {
    NOTES.with_borrow_mut(|all| all.get_mut(bit.trailing_zeros() as usize).map(f));
}
pub(super) fn hear(lua: &Lua, bit: Bits, hit: bool, closed: bool) {
    if WATCHED.get() & bit == 0 || !hit && !closed {
        return;
    }
    let at = hit.then(|| caller(lua));
    note(bit, |p| {
        p.closed |= closed && !hit;
        p.heard.extend(at.filter(|at| p.heard.len() < MOST && !p.heard.contains(at)));
    });
}
pub(super) fn answer(lua: &Lua, name: &str, took: bool, why: Value) -> R<()> {
    if WATCHED.get() == 0 {
        return Ok(());
    }
    let bit = attempt(lua, |w| w.desk.settings.actions.bit(name).or_else(|e| bad(e.to_string())))?;
    if WATCHED.get() & bit == 0 {
        return Ok(());
    }
    let known = |p: &Press| p.took.is_some() || !took && p.refused.is_some();
    if NOTES.with_borrow(|all| all.get(bit.trailing_zeros() as usize).is_none_or(known)) {
        return Ok(());
    }
    let text = match why {
        Value::Function(f) => f.call::<String>(())?,
        Value::String(s) => s.to_string_lossy(),
        _ => return bad("input:answer(action, took, why) needs a sentence as why, or a function that returns one"),
    };
    note(bit, |p| if took { p.took = Some(text) } else { p.refused = Some(text) });
    Ok(())
}
