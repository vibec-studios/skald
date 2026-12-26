use anyhow::{Result, bail};
use skald_core::assets::Needs;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(2);

struct Lack {
    edition: u32,
    why: String,
    since: Instant,
    told: bool,
}
impl Lack {
    fn is_overdue(&self) -> bool {
        !self.told && self.since.elapsed() > PATIENCE
    }
}
#[derive(Default)]
pub struct Lacking(HashMap<String, Lack>);

impl Lacking {
    pub fn note(&mut self, mesh: String, edition: u32, why: String) {
        self.0.insert(mesh, Lack { edition, why, since: Instant::now(), told: false });
    }
    pub fn waits(&self, mesh: &str, edition: u32) -> bool {
        self.0.get(mesh).is_some_and(|l| l.edition == edition)
    }
    pub fn forbid(&self, need: &Needs, edition: u32) -> Result<()> {
        match need.models.iter().filter_map(|m| self.0.get(m)).find(|l| l.edition == edition) {
            Some(l) => bail!("{}", l.why),
            None => Ok(()),
        }
    }
    pub fn tell(&mut self, need: &Needs, edition: u32) {
        self.0.retain(|_, l| l.edition == edition);
        for (_, l) in self.0.iter_mut().filter(|(m, l)| need.models.contains(*m) && l.is_overdue()) {
            log::warn!("{}. The model appears as soon as it has the material", l.why);
            l.told = true;
        }
    }
}
