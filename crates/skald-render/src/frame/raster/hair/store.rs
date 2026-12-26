use super::rows::{KEPT, PARTS};
use crate::{GpuMesh, GroomDesc, frame::hair::plan};
use anyhow::Result;
use skald_gpu::{Buffer, Gpu};

const PLACES: usize = 16;
const LOCK: u64 = (PARTS as u64 + 1) * 16;

struct Coat {
    key: (u64, u32),
    groom: GroomDesc,
    grown: f32,
    ball: [f32; 4],
    place: Option<usize>,
    used: u64,
}
pub struct New {
    pub sums: Vec<f32>,
    pub grown: u32,
}
pub struct Found {
    pub locks: u64,
    pub grown: f32,
    pub ball: [f32; 4],
    pub new: Option<New>,
}
#[derive(Default)]
pub struct Store {
    coats: Vec<Coat>,
    all: Option<Buffer>,
}
impl Store {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
    pub fn find(&mut self, gpu: &Gpu, m: &GpuMesh, (slot, g): (u32, &GroomDesc), turn: u64) -> Result<Option<Found>> {
        let key = (m.key, slot);
        let all = match self.all.take() {
            Some(b) => self.all.insert(b),
            None => self.all.insert(gpu.gpu_buffer("hair strips", (PLACES as u32 * KEPT) as u64 * LOCK)?),
        };
        let at = |place: usize| all.addr + (place as u32 * KEPT) as u64 * LOCK;
        if let Some(c) = self.coats.iter_mut().find(|c| c.key == key && c.groom == *g) {
            c.used = turn;
            return Ok(c.place.map(|p| Found { locks: at(p), grown: c.grown, ball: c.ball, new: None }));
        }
        let lot = m.turf.lot(slot, g);
        let (grown, more) = plan::grown(g, lot.area);
        let place = if lot.area > 0.0 {
            match free(&mut self.coats, turn) {
                Some(p) => Some(p),
                None => return Ok(None),
            }
        } else {
            None
        };
        let grown_ = grown as f32 * more;
        self.coats.push(Coat { key, groom: g.clone(), grown: grown_, ball: lot.ball, place, used: turn });
        let new = Some(New { sums: lot.sums, grown });
        Ok(place.map(|p| Found { locks: at(p), grown: grown_, ball: lot.ball, new }))
    }
}
fn free(coats: &mut Vec<Coat>, turn: u64) -> Option<usize> {
    let taken: Vec<usize> = coats.iter().filter_map(|c| c.place).collect();
    if let Some(p) = (0..PLACES).find(|p| !taken.contains(p)) {
        return Some(p);
    }
    let old = coats.iter().enumerate().filter(|(_, c)| c.place.is_some() && c.used < turn);
    let (n, _) = old.min_by_key(|(_, c)| c.used)?;
    coats.remove(n).place
}

#[test]
fn a_new_coat_takes_the_place_that_was_not_seen_for_longest() {
    let coat = |place, used| Coat {
        key: (place as u64, 0),
        groom: GroomDesc::default(),
        grown: 1.0,
        ball: [0.0; 4],
        place: Some(place),
        used,
    };
    let mut all: Vec<Coat> = (0..PLACES).map(|p| coat(p, 5 + p as u64 % 3)).collect();
    all[7].used = 2;
    assert_eq!(free(&mut all, 9), Some(7));
    assert_eq!((all.len(), free(&mut all, 9)), (PLACES - 1, Some(7)));
    all.push(coat(7, 9));
    all.iter_mut().for_each(|c| c.used = 9);
    assert_eq!(free(&mut all, 9), None, "all of them are in the picture");
}
