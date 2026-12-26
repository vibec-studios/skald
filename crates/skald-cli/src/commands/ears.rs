use crate::session::Session;
use anyhow::Result;
use serde_json::{Map, Value};
use skald_core::{
    assets::Assets,
    input::{Actions, Bits},
    script::{Press, end_presses, watch_presses},
};

pub struct Ears {
    names: Vec<String>,
    held: Bits,
}
impl Ears {
    pub fn open(s: &Session, names: Vec<String>, acts: &Actions) -> Result<Self> {
        let mut all = 0;
        for name in &names {
            all |= acts.bit(name)?;
        }
        watch_presses(all);
        Ok(Self { names, held: s.e.game.world.borrow().input.down })
    }
    pub fn close(self, s: &Session, acts: &Actions) -> Option<Value> {
        let all = end_presses();
        let stands = s.e.game.world.borrow().time_scale == 0.0;
        let mut out = Map::new();
        for name in &self.names {
            let Ok(bit) = acts.bit(name) else { continue };
            let press = all.get(bit.trailing_zeros() as usize).cloned().unwrap_or_default();
            let asks = || asks(&s.e.a, name);
            out.insert(name.clone(), became(&press, self.held & bit != 0, stands, asks).into());
        }
        (!out.is_empty()).then(|| out.into())
    }
}
impl Drop for Ears {
    fn drop(&mut self) {
        end_presses();
    }
}

fn became(p: &Press, held: bool, stands: bool, asks: impl FnOnce() -> Option<String>) -> String {
    if let Some(took) = &p.took {
        return took.clone();
    }
    let own: Vec<_> = p.heard.iter().copied().filter(|at| !at.starts_with("skald/")).collect();
    if !own.is_empty() {
        let but = p.refused.as_ref().map(|why| format!(", but {why}")).unwrap_or_default();
        return format!("heard by {}{but}", own.join(" and "));
    }
    if held && p.heard.is_empty() {
        return "nobody took it: the key was still down from the press before and did not go down again. End that one \
                with --after 1"
            .into();
    }
    if let Some(why) = &p.refused {
        return format!("nobody took it: {why}");
    }
    if !p.heard.is_empty() {
        return format!("heard by {}", p.heard.join(" and "));
    }
    if p.closed {
        return "nobody took it: a menu or a dialogue keeps all other keys to itself at the moment".into();
    }
    let still = if stands { ", and its time stands still" } else { "" };
    match asks() {
        Some(at) => format!("nobody took it: {at} asks for it, but not in the state the game is in now{still}"),
        None => format!("nobody took it: no script of the game asks for it{still}"),
    }
}
fn asks(a: &Assets, name: &str) -> Option<String> {
    let words = [format!("\"{name}\""), format!("'{name}'")];
    let line = |text: &str| text.lines().position(|l| l.contains("input") && words.iter().any(|w| l.contains(w)));
    let files = a.below("scripts", "luau");
    files.iter().find_map(|f| Some(format!("{f}:{}", line(&a.text(f).ok()?)? + 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(p: Press, held: bool) -> String {
        became(&p, held, false, || Some("scripts/start.luau:153".into()))
    }
    #[test]
    fn who_took_a_key_counts_more_than_who_refused_it() {
        let (took, refused) = (Some("'lamp' took it".into()), Some("'lamp' is too far away".into()));
        let mut p = Press { took, refused, heard: vec!["skald/player.luau:100"], closed: true };
        assert_eq!(told(p.clone(), false), "'lamp' took it");
        p.took = None;
        assert_eq!(told(p.clone(), false), "nobody took it: 'lamp' is too far away");
        p.heard.push("scripts/start.luau:9");
        assert_eq!(told(p.clone(), false), "heard by scripts/start.luau:9, but 'lamp' is too far away");
        p.refused = None;
        assert_eq!(told(p, true), "heard by scripts/start.luau:9");
    }
    #[test]
    fn a_key_nobody_heard_gets_a_reason() {
        let none = Press::default;
        assert!(told(none(), true).contains("still down from the press before"));
        assert!(told(Press { closed: true, ..none() }, false).contains("a menu or a dialogue"));
        assert!(told(none(), false).contains("scripts/start.luau:153 asks for it, but not in the state"));
        let nobody = became(&none(), false, true, || None);
        assert_eq!(nobody, "nobody took it: no script of the game asks for it, and its time stands still");
    }
}
