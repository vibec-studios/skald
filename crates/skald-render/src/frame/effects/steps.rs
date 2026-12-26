use super::{super::pipes::veil, file};
use skald_gpu::{Pipe, Pipelines};

pub struct Pipes {
    pub reset: Pipe,
    pub begin: Pipe,
    pub step: Pipe,
    pub spawn: Pipe,
    pub more: Pipe,
    pub children: Pipe,
    pub sort: Pipe,
    pub count: Pipe,
    pub sum: Pipe,
    pub place: Pipe,
    pub cast: Pipe,
    pub light: Pipe,
    pub draw: Pipe,
    pub bands: Pipe,
}
impl Pipes {
    pub fn new(pl: &mut Pipelines, light: bool) -> Self {
        let f = file(light);
        Self {
            reset: pl.compute(f, "fx_reset"),
            begin: pl.compute(f, "fx_begin"),
            step: pl.compute(f, "fx_step"),
            spawn: pl.compute(f, "fx_spawn"),
            more: pl.compute(f, "fx_more"),
            children: pl.compute(f, "fx_children"),
            sort: pl.compute(f, "fx_sort"),
            count: pl.compute(f, "fx_count"),
            sum: pl.compute(f, "fx_sum"),
            place: pl.compute(f, "fx_place"),
            cast: pl.compute(f, "fx_cast"),
            light: pl.compute(f, "fx_light"),
            draw: pl.add(veil("effects", f, ["fx_vs", "fx_fs"])),
            bands: pl.add(veil("effect trails", f, ["fx_trail_vs", "fx_trail_fs"])),
        }
    }
    pub fn all(&self) -> [Pipe; 14] {
        let Self { reset, begin, step, spawn, more, children, sort, count, sum, place, cast, light, draw, bands } =
            self;
        [reset, begin, step, spawn, more, children, sort, count, sum, place, cast, light, draw, bands].map(|p| *p)
    }
}
