use super::pieces::seen;
use crate::{
    Level,
    frame::{Ctx, pipes::veil},
    water::Fall,
};
use bytemuck::{Pod, Zeroable};
use glam::Vec3;
use skald_gpu::{Attach, Cmd, Pipe, Pipelines};

const FALLS: usize = 6;
const REACH: f32 = 70.0;
const AROUND: Vec3 = Vec3::new(3.0, 3.0, 3.0);
const EACH: [u32; 5] = [0, 0, 640, 1200, 2400];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    falls: u64,
    depth: u32,
    pad: u32,
}
pub struct Spray(pub Pipe);
impl Spray {
    pub fn new(pl: &mut Pipelines) -> Self {
        Self(pl.later(veil("spray of falls", "light_spray.slang", ["spray_vs", "spray_fs"])))
    }
    pub fn record(&self, cmd: &Cmd, x: &Ctx, falls: &[Fall], fine: Level) {
        let near = nearest(falls, x.eye.pos, &x.eye.frustum);
        let each = fine.of(EACH);
        if near.is_empty() || each == 0 || !x.pl.made(self.0) {
            return;
        }
        let depth = &x.t.depth[x.cur];
        let p = Push { f: x.f, falls: cmd.data(&near), depth: depth.tex, pad: 0 };
        cmd.sampled(&[depth]);
        cmd.render(&[&x.t.hdr[x.cur], &x.t.mask].map(|img| Attach { img, clear: None }), None, |c| {
            c.bind(x.pl.get(self.0), &p);
            c.draw(each * 6, near.len() as u32);
        });
    }
}
fn nearest(falls: &[Fall], cam: Vec3, planes: &[[f32; 4]]) -> Vec<Fall> {
    let away = |f: &Fall| cam.distance(f.base.into());
    let shown = |f: &&Fall| {
        let (base, wide) = (Vec3::from(f.base), Vec3::new(f.width, 0.0, f.width) * 0.5);
        away(f) < REACH && seen(planes, base - wide - AROUND, base + wide + AROUND)
    };
    let mut all: Vec<Fall> = falls.iter().filter(shown).copied().collect();
    all.sort_by(|a, b| away(a).total_cmp(&away(b)));
    all.truncate(FALLS);
    all
}

#[test]
fn only_the_nearest_falls_in_view_throw_spray() {
    let at = |x: f32| Fall { base: [x, 0.0, 0.0], width: 2.0, ..Zeroable::zeroed() };
    let all: Vec<Fall> = [30.0, 3.0, -40.0, 90.0, 12.0].map(at).into();
    let right = [[1.0, 0.0, 0.0, 0.0]];
    let found: Vec<f32> = nearest(&all, Vec3::ZERO, &right).iter().map(|f| f.base[0]).collect();
    assert_eq!(found, [3.0, 12.0, 30.0]);
    let many: Vec<Fall> = (0..20).map(|k| at(k as f32)).collect();
    assert_eq!(nearest(&many, Vec3::ZERO, &[]).len(), FALLS);
}
