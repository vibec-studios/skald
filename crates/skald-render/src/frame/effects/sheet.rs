use super::super::{Ctx, mips::mips, pipes::F16};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_gpu::{Cmd, Gpu, Image, ImageDesc, Pipe, Pipelines, vk};

const TILE: u32 = 128;
const VOL: u32 = 64;
const KINDS: u32 = 8;
const PHASES: u32 = 8;
const ALL: u32 = KINDS * PHASES;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Push {
    f: u64,
    vol_out: u32,
    vol: u32,
    a: u32,
    b: u32,
    kind: u32,
    phase: u32,
}
pub struct Sheet {
    pub pipes: [Pipe; 2],
    pub a: Image,
    pub b: Image,
    vol: Option<Image>,
    light: bool,
    made: u32,
}
pub fn pipes(pl: &mut Pipelines, light: bool) -> [Pipe; 2] {
    let f = if light { "light_bake.slang" } else { "effect_bake.slang" };
    ["puff_shape", "puff_light"].map(|entry| pl.compute(f, entry))
}
impl Sheet {
    pub fn new(gpu: &Gpu, pl: &mut Pipelines, light: bool) -> Result<Self> {
        let sheet = |n| {
            let d = ImageDesc::d2(n, vk::Format::R8G8B8A8_UNORM, TILE * PHASES, TILE * KINDS);
            gpu.image(&d.mips(5).storage())
        };
        Ok(Self {
            pipes: pipes(pl, light),
            a: sheet("smoke a")?,
            b: sheet("smoke b")?,
            vol: Some(gpu.image(&ImageDesc::d3("puff", F16, VOL, VOL, VOL).storage())?),
            light,
            made: 0,
        })
    }
    pub fn record(&mut self, cmd: &Cmd, x: &Ctx, live: bool) {
        let Some(vol) = self.vol.take() else { return };
        let [shape, light] = self.pipes.map(|p| x.pl.get(p));
        cmd.storage(&[&self.a, &self.b]);
        let (first, end) = (self.made, until(self.made, self.light && live));
        for i in first..end {
            let (kind, phase) = if self.light { (i % KINDS, i / KINDS) } else { (i / PHASES, i % PHASES) };
            let p = Push { f: x.f, vol_out: vol.rw[0], vol: vol.tex, a: self.a.rw[0], b: self.b.rw[0], kind, phase };
            cmd.storage(&[&vol]);
            cmd.dispatch(shape, &p, [VOL / 4; 3]);
            cmd.sampled(&[&vol]);
            cmd.dispatch_px(light, &p, TILE, TILE);
        }
        for i in [&self.a, &self.b] {
            mips(cmd, i);
        }
        cmd.sampled(&[&self.a, &self.b]);
        self.made = end;
        if end < ALL {
            self.vol = Some(vol);
        } else {
            cmd.gpu.destroy_image(vol);
        }
    }
}
fn until(made: u32, in_turn: bool) -> u32 {
    match (in_turn, made) {
        (false, _) => ALL,
        (true, 0) => KINDS * 2,
        (true, _) => (made + KINDS).min(ALL),
    }
}

#[test]
fn young_smoke_has_its_pictures_first_and_no_frame_makes_them_all() {
    let all: Vec<u32> = std::iter::successors(Some(until(0, true)), |n| Some(until(*n, true))).take(8).collect();
    assert_eq!(all, [16, 24, 32, 40, 48, 56, 64, 64]);
    assert_eq!(until(0, false), ALL);
}
