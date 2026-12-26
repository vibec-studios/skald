use super::{Outline, Stage};
use crate::{Value, json, project::Project, text::Block};
use std::collections::BTreeMap;

const MODELS: usize = 4;

#[derive(Default)]
pub(crate) struct Many {
    pub places: Vec<Value>,
    pub scatters: Vec<Value>,
    pub total: Value,
}
type Known = BTreeMap<String, usize>;

fn rows(b: &Block) -> usize {
    let bare = || b.values().get("rows")?.as_str().map(|t| t.lines().filter(|l| is_row(l)).count());
    b.rows().map(|r| r.rows().count()).or_else(bare).unwrap_or_default()
}
fn is_row(line: &str) -> bool {
    line.split('#').next().is_some_and(|l| !l.trim().is_empty())
}
fn looks(b: &Block) -> Option<(&'static str, Value)> {
    let own = ["prefab", "model", "sprite"].into_iter().find_map(|k| Some((k, b.values().get(k)?.clone())));
    own.or_else(|| {
        let mut all: Vec<&str> = b.rows()?.rows().filter_map(|l| l.words().next()).collect();
        all.sort_unstable();
        all.dedup();
        let named = all.iter().all(|w| w.parse::<f64>().is_err()) && !all.is_empty();
        named.then(|| ("models", json!(all[..all.len().min(MODELS)])))
    })
}

impl Project {
    pub(crate) fn many(&self, outline: &Outline) -> Many {
        let mut out = Many::default();
        let mut scattered = 0;
        for (file, b) in self.stage_files(&outline.stage).iter().flat_map(|f| self.blocks_of(f)) {
            let at = self.line(b.id).map_or_else(|| file.clone(), |line| format!("{file}:{line}"));
            if b.key == "place" {
                let mut row = json!({ "at": at, "rows": rows(b) });
                looks(b).into_iter().for_each(|(k, v)| row[k] = v);
                out.places.push(row);
            } else if b.key == "scatter" {
                let count = b.values().get("count").cloned();
                scattered += count.as_ref().and_then(Value::as_u64).unwrap_or_default();
                let models = b.values().get("models").or_else(|| b.values().get("model")).cloned();
                let more = [("count", count), ("models", models)];
                let mut row = json!({ "at": at });
                more.into_iter().filter_map(|(k, v)| Some((k, v?))).for_each(|(k, v)| row[k] = v);
                out.scatters.push(row);
            }
        }
        if self.needs_upgrade(&outline.stage).is_some() {
            return out;
        }
        let (objects, placed) = (outline.all.len(), self.placed(outline, &mut Known::new()));
        out.total = json!({ "objects": objects, "placed": placed, "things": objects + placed });
        if scattered > 0 {
            out.total["scattered_at_most"] = json!(scattered);
        }
        out
    }
    fn blocks_of<'a>(&'a self, file: &'a String) -> impl Iterator<Item = (&'a String, &'a Block)> {
        let all = self.files.get(file).into_iter().flat_map(|f| &f.blocks);
        all.filter(|b| b.list).map(move |b| (file, &**b))
    }
    fn placed(&self, outline: &Outline, known: &mut Known) -> usize {
        let brought = outline.all.iter().filter_map(|e| e.prefab.clone());
        let stages: Vec<Stage> = std::iter::once(outline.stage.clone()).chain(brought.map(Stage::Prefab)).collect();
        stages.iter().map(|stage| self.placed_by(stage, known)).sum()
    }
    fn placed_by(&self, stage: &Stage, known: &mut Known) -> usize {
        let main = stage.main();
        if let Some(n) = known.get(&main) {
            return *n;
        }
        known.insert(main.clone(), 0);
        let mut n = 0;
        for (_, b) in self.stage_files(stage).iter().flat_map(|f| self.blocks_of(f)).filter(|b| b.1.key == "place") {
            let prefab = b.values().get("prefab").and_then(Value::as_str);
            let each = prefab.map(|name| self.outline(&Stage::Prefab(name.into())));
            n += rows(b) * each.map_or(1, |o| o.all.len() + self.placed(&o, known));
        }
        known.insert(main, n);
        n
    }
}
