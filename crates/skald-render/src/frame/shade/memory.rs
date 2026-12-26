use super::{MOST, casters::Caster};
use std::{
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};

pub const CALM: u64 = 10;
const SPARE: usize = 1024;

#[derive(Default)]
pub struct Same(u64);
impl Hasher for Same {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.0 = self.0.rotate_left(8) ^ *b as u64);
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
}

struct Known {
    drawn: u8,
    since: u64,
    last: u64,
}
#[derive(Default)]
pub struct Memory {
    known: HashMap<u64, Known, BuildHasherDefault<Same>>,
    turn: u64,
    fresh: bool,
    size: [[u32; MOST]; 2],
}
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Seen {
    pub gone: [bool; MOST],
    pub waits: [u64; MOST],
    pub land: [bool; MOST],
}
impl Memory {
    pub fn forget(&mut self) {
        self.known.clear();
        self.size = [[0; MOST]; 2];
        self.fresh = true;
    }
    pub fn look(&mut self, turn: u64, all: &[Caster]) -> Seen {
        if self.known.len() > all.len() * 2 + SPARE {
            let last = self.turn;
            self.known.retain(|_, k| k.last == last);
        }
        let old = std::mem::replace(&mut self.turn, turn);
        let fresh = std::mem::take(&mut self.fresh);
        let mut hits = [[0; MOST]; 2];
        let mut waits = [0; MOST];
        let mut land = [false; MOST];
        for c in all.iter().filter(|c| c.stamp != 0) {
            let start = if fresh { turn - CALM } else { turn };
            let k = self.known.entry(c.stamp).or_insert(Known { drawn: 0, since: start, last: old });
            if k.last == turn {
                continue;
            }
            if k.last != old {
                k.since = turn;
            }
            k.last = turn;
            for (nr, (waits, land)) in waits.iter_mut().zip(&mut land).enumerate() {
                if k.drawn >> nr & 1 != 0 {
                    hits[c.land as usize][nr] += 1;
                } else if c.near >> nr & 1 != 0 && c.land {
                    *land = true;
                } else if c.near >> nr & 1 != 0 {
                    *waits = (*waits).max(turn - k.since);
                }
            }
        }
        let fewer = |land: usize, nr: usize| hits[land][nr] < self.size[land][nr];
        let land = std::array::from_fn(|nr| land[nr] || fewer(1, nr));
        Seen { gone: std::array::from_fn(|nr| fewer(0, nr)), waits, land }
    }
    pub fn draw(&mut self, nr: usize, all: &[Caster]) {
        self.known.values_mut().for_each(|k| k.drawn &= !(1 << nr));
        self.size.iter_mut().for_each(|s| s[nr] = 0);
        for c in all.iter().filter(|c| c.stamp != 0 && c.near >> nr & 1 != 0) {
            let Some(k) = self.known.get_mut(&c.stamp) else { continue };
            if (c.land || self.turn - k.since >= CALM) && k.drawn >> nr & 1 == 0 {
                k.drawn |= 1 << nr;
                self.size[c.land as usize][nr] += 1;
            }
        }
    }
    pub fn drawn(&self, c: &Caster) -> u8 {
        match c.stamp {
            _ if c.land => c.near,
            0 => 0,
            stamp => self.known.get(&stamp).map_or(0, |k| k.drawn),
        }
    }
}
