use super::code::{Code, ENDLESS, Step, op};
use std::collections::{BTreeSet, HashSet};

const PUSH: u32 = 9;
const LOCAL: [u32; 2] = [7, 6];
const DEEP: usize = 60;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(super) enum From {
    Push,
    At(Box<Place>),
    Lost(u32),
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(super) struct Place {
    pub from: From,
    pub add: u32,
    pub name: String,
    pub each: Vec<(u32, u32)>,
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(super) enum Value {
    Fixed(u32),
    Read(Place, Vec<Turn>),
    Addr(Place),
    Lost(u32),
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(super) enum Turn {
    Plus(u32),
    Right(u32),
    Only(u32),
    Whole,
}
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub(super) struct Reach {
    pub binding: u32,
    pub solid: bool,
    pub whole: bool,
    pub value: Value,
    pub asked: bool,
    pub near: Vec<String>,
}

pub(super) fn reach(c: &Code) -> BTreeSet<Reach> {
    let mut out = BTreeSet::new();
    let asked = asked(c);
    for i in &c.starts {
        let (kind, w) = c.line(*i);
        if !matches!(kind, op::CHAIN | op::CHAIN_INSIDE) {
            continue;
        }
        let Some([0, binding]) = c.place(w[2]) else { continue };
        let (op::TYPE_RUNTIME_ARRAY | op::TYPE_ARRAY, list) = c.of(c.pointee(c.type_of(w[2]))) else { continue };
        let (op::TYPE_IMAGE, image) = c.of(list[1]) else { continue };
        let (solid, whole) = (image[2] == 2, c.of(image[1]).0 == op::TYPE_INT);
        let mut t = Trace { c, seen: HashSet::new() };
        for value in t.value(w[3], &[], 0) {
            let near = asked.iter().filter(|a| value.place().is_some_and(|p| p.from == a.from));
            let near: BTreeSet<_> = near.map(|a| a.name.clone()).collect();
            let asked = value.place().is_some_and(|p| asked.contains(p));
            out.insert(Reach { binding, solid, whole, value, asked, near: near.into_iter().collect() });
        }
    }
    out
}
fn asked(c: &Code) -> BTreeSet<Place> {
    let mut out = BTreeSet::new();
    for i in &c.starts {
        let (op::EQUAL..=op::LAST_COMPARE, w) = c.line(*i) else { continue };
        for (id, with) in [(w[2], w[3]), (w[3], w[2])] {
            if c.constant(with).is_some() {
                let all = Trace { c, seen: HashSet::new() }.value(id, &[], 0);
                out.extend(all.iter().filter_map(|v| v.place().cloned()));
            }
        }
    }
    out
}

struct Trace<'a> {
    c: &'a Code,
    seen: HashSet<(u32, Vec<Option<u32>>)>,
}
type Path<'a> = &'a [Option<u32>];
fn joined(a: Path, b: Path) -> Vec<Option<u32>> {
    a.iter().chain(b).copied().collect()
}
impl Trace<'_> {
    fn value(&mut self, id: u32, path: Path, deep: usize) -> Vec<Value> {
        let key = (id, path.to_vec());
        if deep > DEEP {
            return vec![Value::Lost(0)];
        }
        if !self.seen.insert(key.clone()) {
            return vec![];
        }
        let out = self.found(id, path, deep + 1);
        self.seen.remove(&key);
        out
    }
    fn found(&mut self, id: u32, path: Path, deep: usize) -> Vec<Value> {
        let c = self.c;
        let (kind, w) = c.of(id);
        match kind {
            op::CONSTANT => vec![Value::Fixed(w[2])],
            op::COPY | op::U_CONVERT | op::BITCAST | op::TO_PTR => self.value(w[2], path, deep),
            op::SELECT => [w[3], w[4]].iter().flat_map(|i| self.value(*i, path, deep)).collect(),
            op::PHI => w[2..].chunks(2).flat_map(|p| self.value(p[0], path, deep)).collect(),
            op::EXTRACT => {
                let more: Vec<_> = w[3..].iter().map(|n| Some(*n)).collect();
                self.value(w[2], &joined(&more, path), deep)
            }
            op::CONSTRUCT => match path.first() {
                Some(Some(n)) if w.len() - 2 > *n as usize => self.value(w[2 + *n as usize], &path[1..], deep),
                _ => vec![Value::Lost(kind)],
            },
            op::PARAMETER => {
                let (f, nr) = c.params[&id];
                let all = c.calls.get(&f).cloned().unwrap_or_default();
                all.iter().flat_map(|i| self.value(c.line(*i).1[3 + nr], path, deep)).collect()
            }
            op::CALL => {
                let all = c.returns.get(&w[2]).cloned().unwrap_or_default();
                all.iter().flat_map(|r| self.value(*r, path, deep)).collect()
            }
            op::TO_WHOLE | op::TO_SIGNED => {
                self.value(w[2], path, deep).into_iter().map(|v| Turn::Whole.on(v)).collect()
            }
            op::ADD | op::SUB | op::SHIFT_RIGHT | op::AND | op::FIELD => {
                let Some((of, turns)) = turned(c, kind, w) else { return vec![Value::Lost(kind)] };
                let all = self.value(of, path, deep);
                all.into_iter().map(|v| turns.iter().fold(v, |v, t| t.on(v))).collect()
            }
            op::VARIABLE | op::CHAIN | op::CHAIN_INSIDE | op::PTR_CHAIN | op::PTR_CHAIN_INSIDE => {
                self.pointer(id, deep).into_iter().map(Value::Addr).collect()
            }
            op::LOAD => self.loaded(w[2], path, deep),
            _ => vec![Value::Lost(kind)],
        }
    }
    fn loaded(&mut self, ptr: u32, path: Path, deep: usize) -> Vec<Value> {
        if let Some((var, at)) = self.local(ptr) {
            return self.stored(var, &joined(&at, path), deep);
        }
        let c = self.c;
        let mut ty = c.pointee(c.type_of(ptr));
        let mut out = self.pointer(ptr, deep);
        let mut held = None;
        for n in path {
            let Some((inner, step)) = self.c.within(ty, held, *n) else { return vec![Value::Lost(ty)] };
            held = n.map(|n| (ty, n));
            out.iter_mut().for_each(|p| go(p, step, c.name(held)));
            ty = inner;
        }
        out.into_iter()
            .map(|p| if let From::Lost(k) = p.from { Value::Lost(k) } else { Value::Read(p, vec![]) })
            .collect()
    }
    fn local(&self, ptr: u32) -> Option<(u32, Vec<Option<u32>>)> {
        match self.c.of(ptr) {
            (op::VARIABLE, w) if LOCAL.contains(&w[2]) => Some((ptr, vec![])),
            (op::CHAIN | op::CHAIN_INSIDE, w) => {
                let (var, at) = self.local(w[2])?;
                let more: Vec<_> = w[3..].iter().map(|i| self.c.constant(*i)).collect();
                Some((var, joined(&at, &more)))
            }
            (op::COPY, w) => self.local(w[2]),
            _ => None,
        }
    }
    fn stored(&mut self, var: u32, path: Path, deep: usize) -> Vec<Value> {
        let mut out = vec![];
        for (to, what) in &self.c.stores {
            let Some((v, at)) = self.local(*to) else { continue };
            let meets = at.iter().zip(path).all(|(a, b)| a.is_none() || b.is_none() || a == b);
            if v == var && meets && at.len() <= path.len() {
                out.extend(self.value(*what, &path[at.len()..], deep));
            }
        }
        out
    }
    fn pointer(&mut self, ptr: u32, deep: usize) -> Vec<Place> {
        let c = self.c;
        let lost = |k| vec![Place { from: From::Lost(k), add: 0, name: String::new(), each: vec![] }];
        match c.of(ptr) {
            (op::VARIABLE, w) if w[2] == PUSH => {
                vec![Place { from: From::Push, add: 0, name: String::new(), each: vec![] }]
            }
            (kind @ (op::CHAIN | op::CHAIN_INSIDE | op::PTR_CHAIN | op::PTR_CHAIN_INSIDE), w) => {
                let mut out = self.pointer(w[2], deep + 1);
                let mut ty = c.pointee(c.type_of(w[2]));
                let mut rest = &w[3..];
                if matches!(kind, op::PTR_CHAIN | op::PTR_CHAIN_INSIDE) {
                    let size = c.stride(c.type_of(w[2])).unwrap_or(0);
                    let step = c.constant(rest[0]).map_or(Step::Each(size, ENDLESS), |n| Step::Add(n * size));
                    out.iter_mut().for_each(|p| go(p, step, None));
                    rest = &rest[1..];
                }
                let mut held = None;
                for i in rest {
                    let n = c.constant(*i);
                    let Some((inner, step)) = c.within(ty, held, n) else { return lost(ty) };
                    held = n.map(|n| (ty, n));
                    out.iter_mut().for_each(|p| go(p, step, c.name(held)));
                    ty = inner;
                }
                out
            }
            (op::VARIABLE, _) => lost(op::VARIABLE),
            _ => {
                let all = self.value(ptr, &[], deep);
                let from = |v| match v {
                    Value::Addr(p) => p,
                    Value::Read(p, turns) => {
                        let plus = |t: &Turn| if let Turn::Plus(n) = t { Some(*n) } else { None };
                        let add = turns.iter().filter_map(plus).sum();
                        Place { from: From::At(Box::new(p)), add, name: String::new(), each: vec![] }
                    }
                    Value::Fixed(n) => Place { from: From::Lost(n), add: 0, name: String::new(), each: vec![] },
                    Value::Lost(k) => Place { from: From::Lost(k), add: 0, name: String::new(), each: vec![] },
                };
                all.into_iter().map(from).collect()
            }
        }
    }
}
impl Value {
    pub(super) fn place(&self) -> Option<&Place> {
        if let Self::Read(p, _) = self { Some(p) } else { None }
    }
}
impl Turn {
    pub(super) fn to(self, n: u32) -> u32 {
        match self {
            Self::Plus(m) => n.wrapping_add(m),
            Self::Right(m) => n >> (m & 31),
            Self::Only(m) => n & m,
            Self::Whole => f32::from_bits(n) as i32 as u32,
        }
    }
    fn on(self, v: Value) -> Value {
        match v {
            Value::Fixed(n) => Value::Fixed(self.to(n)),
            Value::Read(p, mut all) => {
                all.push(self);
                Value::Read(p, all)
            }
            v => v,
        }
    }
}
fn turned(c: &Code, kind: u32, w: &[u32]) -> Option<(u32, Vec<Turn>)> {
    let (a, b) = (c.constant(w[2]), c.constant(w[3]));
    match (kind, a, b) {
        (op::ADD, _, Some(n)) => Some((w[2], vec![Turn::Plus(n)])),
        (op::ADD, Some(n), _) => Some((w[3], vec![Turn::Plus(n)])),
        (op::SUB, _, Some(n)) => Some((w[2], vec![Turn::Plus(n.wrapping_neg())])),
        (op::SHIFT_RIGHT, _, Some(n)) => Some((w[2], vec![Turn::Right(n)])),
        (op::AND, _, Some(n)) => Some((w[2], vec![Turn::Only(n)])),
        (op::AND, Some(n), _) => Some((w[3], vec![Turn::Only(n)])),
        (op::FIELD, _, Some(n)) => Some((w[2], vec![Turn::Right(n), Turn::Only((1 << c.constant(w[4])?) - 1)])),
        _ => None,
    }
}
fn go(p: &mut Place, step: Step, name: Option<String>) {
    if let Some(n) = name {
        p.name = n;
    }
    match step {
        Step::Add(n) => p.add += n,
        Step::Each(n, count) => p.each.push((n, count)),
    }
}
