use super::{DRAW, Effects, Push, file};
use crate::{
    LOOK_HAZE,
    frame::{
        Ctx,
        glass::Glass,
        pipes::{F16, overlay},
    },
};
use anyhow::Result;
use skald_gpu::{Attach, Cmd, Image, ImageDesc, Pipe, Pipelines};

pub struct Haze {
    draw: Pipe,
    bend: Pipe,
    light: bool,
    img: Option<[Image; 2]>,
}
impl Haze {
    pub fn new(pl: &mut Pipelines, light: bool) -> Self {
        let f = file(light);
        let draw = pl.add(overlay("haze", f, ["haze_vs", "haze_fs"], F16));
        let bend = if light {
            pl.add(overlay("bent by haze", "raster_haze.slang", ["bent_vs", "bent_fs"], F16))
        } else {
            pl.compute(f, "haze_bend")
        };
        Self { draw, bend, light, img: None }
    }
    pub fn pipes(&self) -> [Pipe; 2] {
        [self.draw, self.bend]
    }
    fn images(&mut self, cmd: &Cmd, [w, h]: [u32; 2]) -> Result<&[Image; 2]> {
        if self.img.as_ref().is_none_or(|i| [i[0].w(), i[0].h()] != [w, h]) {
            let new = [
                cmd.gpu.image(&ImageDesc::d2("before haze", F16, w, h).storage())?,
                cmd.gpu.image(&ImageDesc::d2("haze", F16, w.div_ceil(2), h.div_ceil(2)).color())?,
            ];
            self.img.replace(new).into_iter().flatten().for_each(|i| cmd.gpu.destroy_image(i));
        }
        Ok(self.img.as_ref().unwrap())
    }
    pub fn record(&mut self, cmd: &mut Cmd, x: &Ctx, all: &Effects, glass: &Glass, behind: bool) -> Result<()> {
        let pane = glass.side(x, behind);
        if behind && pane == 0 || !x.v.effects.kinds.iter().any(|k| k.look >= LOOK_HAZE) {
            return Ok(());
        }
        let Some(push) = all.look(cmd, x) else { return Ok(()) };
        let push = Push { pane, ..push };
        let count = &all.pool().count;
        let (draw, bend, light) = (x.pl.get(self.draw), x.pl.get(self.bend), self.light);
        let [before, way] = self.images(cmd, x.t.res)?;
        cmd.scope("haze", |cmd| {
            cmd.render(&[Attach { img: way, clear: Some([0.0; 4]) }], None, |c| {
                c.bind(draw, &push);
                c.draw_indirect(count, DRAW);
            });
            let hdr = &x.t.hdr[x.cur];
            cmd.blit(hdr, before);
            cmd.sampled(&[before, way]);
            if light {
                let p = Push { sheet_a: before.tex, sheet_b: way.tex, ..push };
                cmd.render(&[Attach { img: hdr, clear: None }], None, |c| {
                    c.bind(bend, &p);
                    c.draw(3, 1);
                });
                return;
            }
            cmd.storage(&[hdr]);
            let p = Push { sheet_a: before.tex, sheet_b: way.tex, flow: hdr.rw[0], ..push };
            cmd.dispatch_px(bend, &p, x.t.res[0], x.t.res[1]);
        });
        Ok(())
    }
}
