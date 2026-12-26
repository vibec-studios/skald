mod code;
mod store;
mod trace;

use super::{
    cmd::layout,
    state::{State, raw},
};
use code::Code;
use skald_gpu::vk;
use std::{
    collections::HashMap,
    fmt::{Display, Formatter},
    sync::{Arc, LazyLock, Mutex, PoisonError},
};
pub(super) use store::Store;
use trace::{From, Place, Reach, Value};

const MANY: usize = 4096;
const NONE: u32 = u32::MAX;

pub(super) struct Shader {
    pub name: String,
    pub all: Vec<Reach>,
}
impl Shader {
    pub fn read(words: &[u32]) -> Option<Arc<Self>> {
        static KNOWN: LazyLock<Mutex<HashMap<Vec<u32>, Arc<Shader>>>> = LazyLock::new(Default::default);
        if !Code::is_real(words) {
            return None;
        }
        let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
        let new = || {
            let c = Code::new(words.to_vec());
            Arc::new(Self { name: c.entry(), all: trace::reach(&c).into_iter().collect() })
        };
        Some(known.entry(words.to_vec()).or_insert_with(new).clone())
    }
    #[cfg(test)]
    pub fn count(&self) -> [usize; 2] {
        let is_lost = |v: &Value| match v {
            Value::Fixed(_) => false,
            Value::Read(p, _) => p.is_lost(),
            Value::Addr(_) | Value::Lost(_) => true,
        };
        [self.all.len(), self.all.iter().filter(|r| is_lost(&r.value)).count()]
    }
}
#[cfg(test)]
impl Place {
    fn is_lost(&self) -> bool {
        match &self.from {
            From::Push => false,
            From::At(p) => p.is_lost(),
            From::Lost(_) => true,
        }
    }
}
impl Display for Place {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self.from {
            From::Push => write!(f, "push")?,
            From::At(p) => write!(f, "[{p}]")?,
            From::Lost(_) => write!(f, "?")?,
        }
        write!(f, "+{}", self.add)?;
        self.each.iter().try_for_each(|n| write!(f, "+{n}k"))
    }
}

pub(super) fn check(s: &mut State, c: vk::CommandBuffer) {
    let Some((all, pushed)) = s.commands.get(&raw(c)).and_then(|c| Some((s.shaders.get(&c.bound)?, &c.pushed))) else {
        return;
    };
    let (mut wrong, mut tried) = (vec![], 0);
    for shader in all {
        for r in &shader.all {
            let mut look = |n: u32, many: bool, at: &dyn Display| {
                tried += 1;
                if let Some(why) = s.shown(r, n, many) {
                    wrong
                        .push(format!("{} reaches for picture {n} of table {} at {at}: {why}", shader.name, r.binding));
                }
            };
            match &r.value {
                Value::Fixed(n) => look(*n, false, &"a fixed number"),
                Value::Read(p, turns) => {
                    for (many, n) in s.numbers_at(p, pushed, 1) {
                        if let Some(n) = n {
                            look(turns.iter().fold(n as u32, |n, t| t.to(n)), many, p);
                        }
                    }
                }
                Value::Addr(_) | Value::Lost(_) => {}
            }
        }
    }
    s.tried += tried;
    wrong.into_iter().for_each(|w| s.fault(c, w));
}

impl State {
    fn numbers_at(&self, p: &Place, pushed: &[u8], words: usize) -> Vec<(bool, Option<u64>)> {
        let whole = |all: Vec<Option<u32>>| all.iter().rev().try_fold(0u64, |sum, w| Some(sum << 32 | (*w)? as u64));
        match &p.from {
            From::Lost(_) => vec![],
            From::Push => {
                let word = |k: usize| {
                    let at = p.add as usize + k * 4;
                    let b = pushed.get(at..at + 4)?;
                    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                };
                if p.each.is_empty() { vec![(false, whole((0..words).map(word).collect()))] } else { vec![] }
            }
            From::At(inner) => {
                let mut out = vec![];
                for (many, base) in self.numbers_at(inner, pushed, 2) {
                    let Some(base) = base.filter(|b| *b != 0) else { continue };
                    let Some(room) = self.behind(base) else { continue };
                    let read = self.words(base);
                    for add in spots(p, room, words as u64 * 4) {
                        let word = |k: usize| read(base + add + k as u64 * 4);
                        out.push((many || !p.each.is_empty(), whole((0..words).map(word).collect())));
                    }
                }
                out.truncate(MANY);
                out
            }
        }
    }
    fn shown(&self, r: &Reach, n: u32, many: bool) -> Option<String> {
        let none = n == NONE || n == 0 && r.binding == 0 && !r.solid;
        if none {
            return (!r.asked && !many).then(|| "that means there is none, and the shader does not ask".into());
        }
        let Some((view, want)) = self.shown.get(&(r.binding, n)) else {
            return Some("nothing was ever put there".into());
        };
        let Some(v) = self.views.get(view) else { return Some("its view was never made".into()) };
        let name = &v.name;
        if self.dead.contains(view) || self.dead.contains(&v.image) {
            return Some(format!("{name} is gone"));
        }
        if v.solid != r.solid {
            return Some(format!(
                "{name} is {}, the shader takes it for the other",
                if v.solid { "3D" } else { "flat" }
            ));
        }
        if format!("{:?}", v.format).contains("UINT") != r.whole {
            return Some(format!("{name} is {:?}, the shader reads another kind of number", v.format));
        }
        let p = self.images.get(&v.image)?;
        let mips = p.layouts.iter().enumerate().skip(v.mip as usize).take(v.mips as usize);
        let (mip, is) = mips.filter(|(_, l)| *l != want).next()?;
        Some(format!("{name} mip {mip} has to be {} there, but it is {}", layout(*want), layout(*is)))
    }
}
fn spots(p: &Place, room: u64, size: u64) -> Vec<u64> {
    let mut steps: Vec<u64> = p.each.iter().map(|n| *n as u64).filter(|n| *n > 0).collect();
    steps.sort_unstable_by(|a, b| b.cmp(a));
    let (mut all, mut room_here) = (vec![0], room);
    for step in steps {
        let count = (room_here / step).min(MANY as u64);
        all = all.iter().flat_map(|a| (0..count.max(1)).map(move |k| a + k * step)).take(MANY).collect();
        room_here = step;
    }
    all.into_iter().map(|a| a + p.add as u64).filter(|a| a + size <= room).collect()
}
