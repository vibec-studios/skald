use crate::{GroomDesc, Level, frame::hair::plan::shows_at};
use bytemuck::{Pod, Zeroable};

pub const PARTS: u32 = 4;
pub const HEAP: u32 = 64;
pub const KEPT: u32 = 8192;

pub fn most(q: Level) -> u32 {
    q.of([0, 5_000, 10_000, 16_000, 24_000])
}
pub fn least_px(q: Level) -> f32 {
    q.of([0.0, 1.5, 1.2, 1.0, 1.0])
}
const WIDEST: f32 = 3.0;

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct LockRow {
    pub locks: u64,
    pub thing: u32,
    pub material: u32,
    pub first: u32,
    pub count: u32,
    pub width: f32,
    pub least: f32,
    pub root: [f32; 3],
    pub taper: f32,
    pub tip: [f32; 3],
    pub sway: f32,
    pub length: f32,
    pub scale: f32,
    pub focal: f32,
    pub ball: f32,
    pub thick: f32,
    pub vary: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Share {
    pub count: u32,
    pub width: f32,
}
pub fn wants(grown: f32, g: &GroomDesc, (scale, px, there): (f32, f32, f32), least: f32) -> Share {
    let wide = g.width * scale * px;
    let come = shows_at(g.length * scale * px) * there.clamp(0.0, 1.0);
    let all = grown * (wide / least).min(1.0);
    let kept = all.min(KEPT as f32);
    Share { count: (kept * come) as u32, width: broad(g.width * scale, px, grown / kept.max(1.0)) }
}
fn broad(width: f32, px: f32, more: f32) -> f32 {
    (width * more.max(1.0)).min((WIDEST / px).max(width))
}
pub fn fit(all: &mut [(Share, f32)], most: u32) {
    let sum: u32 = all.iter().map(|s| s.0.count).sum();
    if sum <= most {
        return;
    }
    let part = most as f32 / sum as f32;
    for (s, px) in all {
        *s = Share { count: (s.count as f32 * part) as u32, width: broad(s.width, *px, 1.0 / part) };
    }
}
pub fn thick(g: &GroomDesc) -> f32 {
    0.75 * g.density * 1e4 * g.length * g.width
}
pub fn vary(count: u32, grown: f32) -> f32 {
    (count as f32 / grown.max(1.0)).sqrt().clamp(0.35, 1.0)
}
pub fn clump(g: &GroomDesc, grown: f32) -> f32 {
    let strips = g.density * 1e4 * g.clump_size * g.clump_size * (KEPT as f32 / grown).min(1.0);
    g.clump * (strips / 24.0).clamp(0.25, 1.0)
}
pub fn sway(g: &GroomDesc, scale: f32) -> f32 {
    let long = (0.05 / (g.length * scale)).sqrt().clamp(0.3, 1.6);
    let beat = std::f32::consts::TAU * (1.0 + 6.0 * g.stiff) * long;
    1.5 * g.wind / (beat * beat)
}
pub fn lay(rows: &mut [LockRow]) -> (Vec<u32>, u32) {
    let mut heaps = vec![];
    for (n, r) in rows.iter_mut().enumerate() {
        r.first = heaps.len() as u32 * HEAP;
        heaps.extend((0..r.count.div_ceil(HEAP)).map(|_| n as u32));
    }
    let all = heaps.len() as u32 * HEAP;
    (heaps, all)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scalp() -> GroomDesc {
        GroomDesc { density: 200.0, length: 0.12, width: 0.00007, ..Default::default() }
    }
    #[test]
    fn strips_stand_for_many_hairs_and_are_never_thinner_than_a_pixel() {
        let g = scalp();
        let s = wants(50_000.0, &g, (1.0, 800.0, 1.0), 1.0);
        assert!((2799..=2801).contains(&s.count), "{s:?}");
        assert!((s.width * 800.0 - 1.0).abs() < 1e-3, "{s:?}");
        let close = wants(50_000.0, &g, (1.0, 8000.0, 1.0), 1.0);
        assert_eq!(close.count, KEPT);
        assert!(close.width > g.width && close.width * 8000.0 <= WIDEST * 1.001, "{close:?}");
        assert_eq!(wants(50_000.0, &g, (1.0, 10.0, 1.0), 1.0).count, 0, "nobody sees them from afar");
    }
    #[test]
    fn all_coats_share_the_strips_of_a_quality() {
        let one = (Share { count: 3000, width: 0.001 }, 1000.0);
        let mut all = vec![one; 3];
        fit(&mut all, 4500);
        assert!(all.iter().all(|s| s.0.count == 1500 && (s.0.width - 0.002).abs() < 1e-6), "{all:?}");
        let mut few = vec![one];
        fit(&mut few, 4500);
        assert_eq!(few[0], one);
    }
    #[test]
    fn every_strip_finds_its_coat() {
        let row = |count| LockRow { count, ..LockRow::zeroed() };
        let mut rows = [row(100), row(0), row(64)];
        let (heaps, all) = lay(&mut rows);
        assert_eq!((heaps, all), (vec![0, 0, 2], 192));
        assert_eq!(rows.map(|r| r.first), [0, 128, 128]);
    }
    #[test]
    fn a_few_wide_strips_do_not_gather_in_tufts() {
        let g = GroomDesc { density: 80.0, clump: 0.6, clump_size: 0.016, ..Default::default() };
        assert_eq!(clump(&g, 4000.0), 0.6);
        assert!((clump(&g, 800_000.0) - 0.15).abs() < 1e-6);
    }
    #[test]
    fn soft_hair_swings_further_than_bristles() {
        let of = |stiff| sway(&GroomDesc { stiff, ..scalp() }, 1.0);
        assert!(of(0.2) > 3.0 * of(1.0));
        assert_eq!(sway(&GroomDesc { wind: 0.0, ..scalp() }, 1.0), 0.0);
    }
}
