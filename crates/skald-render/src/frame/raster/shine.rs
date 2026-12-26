use crate::{
    Level, View,
    frame::{
        Ctx,
        pipes::{F16, overlay},
    },
    lamps::LightGpu,
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Cmd, Pipe, Pipelines};

const MOST: [usize; 5] = [0, 0, 6, 12, 24];
const POINT: u32 = 0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    lamps: u64,
    depth: u32,
    pad: u32,
}
pub struct Shine(Pipe);
impl Shine {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self(pl.later(overlay("shine in the air", "light_shine.slang", ["shine_vs", "shine_fs"], F16)))
    }
    pub fn wanted(&self, v: &View) -> Option<Pipe> {
        let bare = |l: &crate::Lamp| l.fog > 0.0 && l.cone.is_none();
        (is_hazy(v) && v.lights.iter().any(bare)).then_some(self.0)
    }
    pub fn chosen(&self, x: &Ctx, lamps: &[LightGpu], fog: Level) -> Vec<u32> {
        if is_hazy(x.v) && x.pl.made(self.0) { brightest(lamps, x.eye.pos, fog.of(MOST)) } else { vec![] }
    }
    pub fn draw(&self, c: &Cmd, x: &Ctx, lamps: &[u32]) {
        if lamps.is_empty() {
            return;
        }
        let p = Push { f: x.f, lamps: c.data(lamps), depth: x.t.depth[x.cur].tex, pad: 0 };
        c.bind(x.pl.get(self.0), &p);
        c.draw(lamps.len() as u32 * 6, 1);
    }
}
fn is_hazy(v: &View) -> bool {
    v.env.fog > 0.0 || !v.mists.is_empty()
}
fn brightest(lamps: &[LightGpu], cam: Vec3, most: usize) -> Vec<u32> {
    let seen = |(n, l): (usize, &LightGpu)| {
        let bright = l.color.iter().sum::<f32>() * l.fog;
        let shines = bright > 0.0 && l.kind == POINT && l.cone < -1.5;
        shines.then(|| (bright / cam.distance_squared(l.pos.into()).max(1.0), n as u32))
    };
    let mut all: Vec<_> = lamps.iter().enumerate().filter_map(seen).collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    all.truncate(most);
    all.into_iter().map(|l| l.1).collect()
}

#[test]
fn the_brightest_lamps_shine_in_the_air_and_none_on_low() {
    let lamp = |away: f32, bright: f32| LightGpu {
        pos: [away, 0.0, 0.0],
        color: [bright; 3],
        cone: -2.0,
        fog: 1.0,
        ..Zeroable::zeroed()
    };
    let spot = LightGpu { cone: 0.5, ..lamp(1.0, 90.0) };
    let all = [lamp(10.0, 1.0), LightGpu::zeroed(), lamp(2.0, 1.0), spot, lamp(10.0, 500.0)];
    assert_eq!(brightest(&all, Vec3::ZERO, 2), [4, 2]);
    assert_eq!(brightest(&all, Vec3::ZERO, Level::Low.of(MOST)), [0; 0]);
}
