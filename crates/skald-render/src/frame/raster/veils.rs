use super::shine::Shine;
use crate::{
    Level, View,
    frame::{Ctx, Effects, pipes::veil, volumes::Volumes},
    lamps::LightGpu,
};
use anyhow::Result;
use bytemuck::{Pod, Zeroable};
use skald_draw::{Blend, Draw, Format, Go, Pass, Plan, Step, Target};
use skald_gpu::{Attach, Bound, Cmd, Pipe, Pipelines, Steps};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FirePush {
    f: u64,
    depth: u32,
    pad: u32,
}
pub struct Veils {
    fires: Pipe,
    ribbons: Steps,
    shine: Shine,
}
impl Veils {
    pub fn new(pl: &mut Pipelines) -> Result<Self> {
        let fires = pl.later(veil("fires", "light_fire.slang", ["fire_vs", "fire_fs"]));
        Ok(Self { fires, ribbons: Steps::later(pl, ribbons()?), shine: Shine::new(pl) })
    }
    pub fn wanted(&self, v: &View) -> impl Iterator<Item = Pipe> + use<> {
        let fires = (!v.fires.is_empty()).then_some(self.fires);
        let ribbons = if v.ribbons.is_empty() { vec![] } else { self.ribbons.pipes().to_vec() };
        fires.into_iter().chain(ribbons).chain(self.shine.wanted(v))
    }
    pub fn record(
        &self,
        cmd: &mut Cmd,
        x: &Ctx,
        (volumes, effects): (&Volumes, &Effects),
        (lamps, fog): (&[LightGpu], Level),
    ) {
        let (v, color, mask, depth) = (x.v, &x.t.hdr[x.cur], &x.t.mask, &x.t.depth[x.cur]);
        let fires = v.fires.iter().filter(|f| f.scale > 0.0 && f.heat > 0.0).count() as u32;
        if !v.ribbons.is_empty() {
            let bound = Bound { buffers: &[x.f.into(), cmd.data(&v.ribbons).into()], images: &[color, mask, depth] };
            let go = Go::Draw { corners: v.ribbons.len() as u32, copies: 1 };
            cmd.scope("veils", |cmd| self.ribbons.record(cmd, x.pl, &bound, &[(go, ())]));
        }
        let lamps = self.shine.chosen(x, lamps, fog);
        if !lamps.is_empty() {
            cmd.scope("veils", |cmd| {
                cmd.sampled(&[depth]);
                cmd.render(&[Attach { img: color, clear: None }], None, |c| self.shine.draw(c, x, &lamps));
            });
        }
        if fires == 0 && !volumes.any() && !effects.any() {
            return;
        }
        cmd.scope("veils", |cmd| {
            cmd.sampled(&[depth]);
            cmd.render(&[color, mask].map(|img| Attach { img, clear: None }), None, |c| {
                if fires > 0 {
                    c.bind(x.pl.get(self.fires), &FirePush { f: x.f, depth: depth.tex, pad: 0 });
                    c.draw(fires * 36, 1);
                }
                volumes.draw(c, x, 0);
                effects.draw(c, x, 0);
            });
        });
    }
}
pub(super) fn ribbons() -> Result<Pass> {
    let mut p = Plan::new::<()>("raster ribbons");
    let (frame, bands) = (p.buffer("frame"), p.buffer("bands"));
    let targets = [("color", Format::Rgba16F), ("mask", Format::Rg8)].map(|(n, f)| p.image(n, f));
    let depth = p.image("depth", Format::Depth32F);
    let draw = Draw::new("ribbons", "raster_ribbons.slang", ["ribbons_vs", "ribbons_fs"]).blend(Blend::Premul);
    p.step(
        Step::raster(&targets.map(|image| Target { image, clear: None }), None, &[draw]).reads(&[frame, bands, depth]),
    );
    p.done()
}
