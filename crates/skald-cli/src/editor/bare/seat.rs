use super::table::Table;
use crate::{
    dev::Dev,
    engine::{Ahead, Engine},
    session::Session,
    unseen,
};
use anyhow::Result;
use skald_core::{files::Workspace, script::Game};
use skald_editor::{Editor, play::Mode};
use std::{
    mem::{swap, take},
    rc::Rc,
    time::Duration,
};

const SIZE: [u32; 2] = [1600, 900];

#[derive(Default)]
pub struct Seat(Option<Box<Session>>);

impl Seat {
    fn answer(&mut self, dev: &mut Dev, ed: &mut Editor, game: &mut Game) -> Result<()> {
        if self.0.is_none() {
            self.0 = Some(Box::new(sit(&ed.root, &ed.game, &ed.docs.scene)?));
        }
        let Some(s) = &mut self.0 else { return Ok(()) };
        ed.docs.p.publish(&s.e.a);
        (s.paused, s.error) = (ed.play.mode != Mode::Running, ed.play.error.clone());
        (dev.light, dev.still) = (true, !ed.play.on());
        let mine = game.world.clone();
        let done = s.e.swap(game).and_then(|()| dev.pump(s));
        if s.e.is_stopped() {
            s.e.release();
            ed.debug.let_go();
        }
        if !Rc::ptr_eq(&mine, &game.world) {
            swap(&mut s.e.game, game);
        }
        if ed.play.on() {
            (ed.play.error, ed.play.time) = (s.error.take(), game.world.borrow().time as f32);
        }
        done.map(drop)
    }
}
fn sit(root: &Workspace, game: &str, scene: &str) -> Result<Session> {
    let gpu = unseen::gpu(root, false, true)?;
    let ahead = Ahead::new(root, game, Some(scene), None)?.lenient(true);
    let e = Engine::still(gpu.clone(), Engine::load(&gpu, root, ahead, SIZE, Duration::MAX)?, SIZE)?;
    let mut s = Session::new(e);
    (s.auto_scale, s.unsigned) = (false, true);
    Ok(s)
}

impl Table {
    pub(super) fn live(&mut self) {
        let Some(dev) = &mut self.dev else { return };
        dev.refuse(&["quit"], "ends skald dev, and this is the editor: it ends with its --script");
        if !dev.is_asked() {
            return;
        }
        if self.halt.is_on() {
            return dev
                .refuse(&[], "has to wait, a script is stopped at a line. Let it go on first: skald editor play");
        }
        self.views.stir(40);
        if let Err(e) = self.seat.answer(dev, &mut self.shell.ed, &mut self.game) {
            dev.refuse(&[], &format!("cannot be answered: {e:#}"));
        }
        let changed = !take(&mut dev.changed).is_empty();
        let remade = take(&mut dev.remade);
        if changed {
            self.shell.ed.disk_changed();
        }
        if remade {
            self.rebuild();
        }
    }
}
