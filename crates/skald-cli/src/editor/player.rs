use super::hands::Hands;
use anyhow::{Context, Result, bail, ensure};
use skald_core::{
    input::{Bits, Input},
    script::Game,
};

const HELD: u32 = 4;
const AFTER: u32 = 24;

impl dyn Hands + '_ {
    pub fn button(&mut self, action: &str) -> Result<()> {
        let down = self.bit(action)?;
        self.send(Input { down, ..Default::default() }, HELD)?;
        self.send(Input::default(), AFTER)
    }
    pub fn choose(&mut self, block: &str) -> Result<()> {
        let click = self.bit("menu_click")?;
        let place = self.plays()?.eval(&format!("return require('skald/ui/focus').place({block:?})"))?;
        let all: Vec<f32> = place.split_whitespace().filter_map(|n| n.parse().ok()).collect();
        let [x, y] = all[..] else { bail!("the game shows no '{block}' that can be clicked") };
        let at = |x: f32, down: Bits| Input { at: Some([x, y].into()), down, ..Default::default() };
        self.send(at(x + 1.0, 0), HELD)?;
        self.send(at(x, 0), HELD)?;
        self.send(at(x, click), HELD)?;
        self.send(Input::default(), AFTER)
    }
    fn bit(&mut self, action: &str) -> Result<Bits> {
        self.plays()?.world.borrow().desk.settings.actions.bit(action)
    }
    fn plays(&mut self) -> Result<&mut Game> {
        ensure!(self.open()?.ed.play.on(), "nothing is played, so nobody can play along. Press F5 first");
        self.game().context("the game is not loaded")
    }
    fn send(&mut self, keys: Input, frames: u32) -> Result<()> {
        self.hand().notes.keys = keys;
        self.frames(frames)
    }
}
