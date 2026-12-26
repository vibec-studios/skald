use super::place::Names;
use crate::Project;
use anyhow::{Context, Result, anyhow, ensure};
use skald_screen::{Change, Screen, change, heads, part, read};

const TABLE: &str = "[[block]]\nname = \"clip\"\nkind = \"stack\"\n";
const FILE: &str = "the copied blocks";

fn last(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}
fn alone(clip: &str, all: &[String]) -> Result<Screen> {
    let to = |(i, block): (usize, &String)| Change::Paste {
        text: clip.into(),
        block: block.clone(),
        to: format!("clip/{i}_{}", last(block)),
        after: None,
    };
    let changes: Vec<Change> = all.iter().enumerate().map(to).collect();
    let text = change(FILE, TABLE, &changes).map_err(|e| anyhow!("{e}"))?;
    read(FILE, &text).map_err(|e| anyhow!("{e}"))
}
impl Project {
    pub fn copy_block(&mut self, file: &str, block: &str) -> Result<String> {
        self.open(file)?;
        let text = self.text(file).with_context(|| format!("{file} is not open"))?;
        part(&text, block).with_context(|| format!("{file} has no block '{block}'"))
    }
    pub fn paste_blocks(&mut self, file: &str, at: Option<&str>, clip: &str) -> Result<Vec<String>> {
        let all = heads(clip);
        ensure!(!all.is_empty(), "nothing is copied that belongs into a screen. Copy a block of a screen first");
        self.open(file)?;
        let s = self.screen(file)?;
        let new = alone(clip, &all)?;
        let at = at.and_then(|at| s.find(at)).unwrap_or(0);
        let into = s.has_room(at) && !all.contains(&s.blocks[at].name);
        let up = if into { at } else { s.blocks[at].up.unwrap_or(0) };
        let mut after = Some(s.blocks[at].name.clone()).filter(|_| up != at);
        let (up, mut names) = (s.blocks[up].name.as_str(), Names::of(&s));
        let chosen = s.blocks.iter().any(|b| b.values.contains_key("first"));
        let (mut changes, mut paths) = (vec![], vec![]);
        for block in &all {
            let to = names.free(Some(up), last(block));
            changes.push(Change::Paste {
                text: clip.into(),
                block: block.clone(),
                to: to.clone(),
                after: after.clone(),
            });
            after = after.map(|_| to.clone());
            paths.push(to);
        }
        for b in new.blocks.iter().skip(1).filter(|b| chosen && b.values.contains_key("first")) {
            let mut parts = b.name.splitn(3, '/').skip(1);
            let nr = parts.next().and_then(|p| p.split('_').next()?.parse::<usize>().ok());
            let Some(top) = nr.and_then(|nr| paths.get(nr)) else { continue };
            let block = parts.next().map_or_else(|| top.clone(), |rest| format!("{top}/{rest}"));
            changes.push(Change::Set { block, key: "first".into(), value: None });
        }
        if s.preview.is_some() {
            let beside = s.children(s.find(up)).next();
            let lacks = new.samples(true).into_iter().filter(|(name, _)| !s.knows(beside, name));
            changes.extend(lacks.map(|(key, value)| Change::Preview { key, value: Some(value) }));
        }
        let label = match &paths[..] {
            [one] => format!("Paste {one}"),
            all => format!("Paste {} blocks", all.len()),
        };
        self.change_screen(file, &label, &changes)?;
        Ok(paths)
    }
}
