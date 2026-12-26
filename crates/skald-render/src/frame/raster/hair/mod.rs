pub(super) mod rows;
mod store;

use crate::{
    GroomDesc, Instance, Level, Resources,
    frame::{
        Ctx,
        eye::Eye,
        figures::Skins,
        hair::{
            gpu::HairGpu,
            near::{Near, all_near},
        },
    },
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use rows::{KEPT, LockRow, PARTS};
use skald_draw::{Depth, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Bound, Cmd, Gpu, Pipe, PipeDesc, Pipelines, Steps};
use std::collections::BTreeSet;
use store::Store;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PlantPush {
    row: u64,
    locks: u64,
    count: u32,
    pad: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Locks {
    rows: u64,
    heaps: u64,
}
pub struct Strips {
    plant: Pipe,
    draw: Steps,
    near: Vec<Near>,
    store: Store,
    turn: u64,
    new: Vec<PlantPush>,
    copies: u32,
}
impl Strips {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        Ok(Self {
            plant: pl.later(PipeDesc::compute("light_hair.slang", "plant_hair")),
            draw: Steps::later(pl, pass()?),
            near: vec![],
            store: Default::default(),
            turn: 0,
            new: vec![],
            copies: 0,
        })
    }
    pub fn pipes(&self) -> impl Iterator<Item = Pipe> + use<> {
        std::iter::once(self.plant).chain(self.draw.pipes().to_vec())
    }
    pub fn any(&self) -> bool {
        self.copies > 0
    }
    pub fn begin(&mut self, res: &Resources, things: &[Instance], eye: &Eye, q: Level) -> BTreeSet<u32> {
        self.turn += 1;
        self.copies = 0;
        self.new.clear();
        self.near.clear();
        if q == Level::Off || !res.has_grooms() {
            self.store.clear();
            return Default::default();
        }
        self.near = all_near(res, things, eye);
        self.near.iter().map(|n| n.skin).collect()
    }
    pub fn plan(
        &mut self,
        gpu: &Gpu,
        cmd: &Cmd,
        res: &Resources,
        (things, skins): (&[Instance], &Skins),
        (eye, q): (&Eye, Level),
    ) -> Result<u64> {
        let pool = res.pool.as_ref().map_or(0, |b| b.addr);
        let (mut all, mut shares, mut grown) = (vec![], vec![], vec![]);
        for n in &std::mem::take(&mut self.near) {
            let i = &things[n.thing];
            let m = &res.meshes[i.mesh as usize];
            let Some(skin) = skins.get(&n.skin).filter(|s| s.seen && s.count >= m.turf_need()) else { continue };
            let Some(c) = self.store.find(gpu, m, (n.slot, &n.groom), self.turn)? else { continue };
            if let Some(new) = c.new {
                let row = HairGpu {
                    verts: m.gpu.verts,
                    idx: m.gpu.rt_idx,
                    now: pool + skin.at,
                    sums: cmd.data(&new.sums),
                    g: GroomDesc { clump: rows::clump(&n.groom, c.grown), ..n.groom.clone() }.gpu(1.0),
                    ball: c.ball,
                    tris: new.sums.len() as u32,
                    grown: new.grown,
                    ..HairGpu::zeroed()
                };
                self.new.push(PlantPush { row: cmd.data(&[row]), locks: c.locks, count: KEPT.min(new.grown), pad: 0 });
            }
            let there = 1.0 - i.dissolve.abs();
            shares.push((rows::wants(c.grown, &n.groom, (n.scale, n.px, there), rows::least_px(q)), n.px));
            all.push(LockRow {
                locks: c.locks,
                thing: n.thing as u32,
                material: n.material,
                first: 0,
                count: 0,
                width: 0.0,
                least: rows::least_px(q),
                root: n.groom.root,
                taper: n.groom.taper,
                tip: n.groom.tip,
                sway: rows::sway(&n.groom, n.scale),
                length: n.groom.length,
                scale: n.scale,
                focal: eye.focal,
                ball: c.ball[3] * n.scale,
                thick: rows::thick(&n.groom),
                vary: 0.0,
            });
            grown.push(c.grown);
        }
        rows::fit(&mut shares, rows::most(q));
        for ((r, (s, _)), g) in all.iter_mut().zip(&shares).zip(&grown) {
            (r.count, r.width, r.vary) = (s.count, s.width, rows::vary(s.count, *g));
        }
        let (heaps, copies) = rows::lay(&mut all);
        self.copies = copies;
        if copies == 0 {
            return Ok(0);
        }
        Ok(cmd.data(&[Locks { rows: cmd.data(&all), heaps: cmd.data(&heaps) }]))
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx) {
        let new = std::mem::take(&mut self.new);
        if self.copies == 0 && new.is_empty() {
            return;
        }
        cmd.scope("hair", |cmd| {
            cmd.barrier();
            for p in &new {
                cmd.dispatch(x.pl.get(self.plant), p, [p.count.div_ceil(64), 1, 1]);
            }
            if !new.is_empty() {
                cmd.barrier();
            }
            let bound = Bound { buffers: &[x.f.into()], images: &[&x.t.vis, &x.t.depth[x.cur]] };
            self.draw.record(cmd, x.pl, &bound, &[(Go::Draw { corners: PARTS * 6, copies: self.copies }, ())]);
        });
    }
}
pub(super) fn pass() -> Result<Pass> {
    let mut p = Plan::new::<()>("raster hair");
    let frame = p.buffer("frame");
    let (ids, depth) = (p.image("numbers", Format::R32U), p.image("depth", Format::Depth32F));
    let draw = Draw::new("raster hair", "raster_hair_draw.slang", ["hair_vs", "hair_fs"]);
    let depth = Depth { image: depth, clear: None, writes: true };
    p.step(Step::raster(&[Target { image: ids, clear: None }], Some(depth), &[draw]).reads(&[frame]));
    p.done()
}
