use std::{
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

#[derive(Clone, Default)]
pub struct Unsaved(Arc<RwLock<BTreeMap<String, Arc<str>>>>);

impl Unsaved {
    pub fn replace(&self, all: BTreeMap<String, Arc<str>>) {
        *self.0.write().unwrap() = all;
    }
    pub fn all(&self) -> BTreeMap<String, Arc<str>> {
        self.0.read().unwrap().clone()
    }
    pub fn text(&self, rel: &str) -> Option<Arc<str>> {
        self.0.read().unwrap().get(rel).cloned()
    }
    pub(super) fn list(&self, dir: &str, ext: &str, mut have: Vec<String>) -> Vec<String> {
        let all = self.0.read().unwrap();
        let mut new = false;
        for (k, text) in all.iter() {
            let name = k.strip_prefix(dir).and_then(|k| k.strip_prefix('/')).and_then(|k| k.strip_suffix(ext));
            let Some(n) = name.and_then(|k| k.strip_suffix('.')).filter(|n| !n.contains('/')) else { continue };
            if text.is_empty() {
                have.retain(|h| h != n);
            } else if !have.iter().any(|h| h == n) {
                have.push(n.into());
                new = true;
            }
        }
        if new {
            have.sort();
        }
        have
    }
    pub(super) fn below(&self, dir: &str, ext: &str, mut have: Vec<String>) -> Vec<String> {
        let all = self.0.read().unwrap();
        let inside = |k: &&String| k.strip_prefix(dir).is_some_and(|k| k.starts_with('/')) && k.ends_with(ext);
        have.extend(all.keys().filter(inside).cloned());
        have.retain(|k| all.get(k).is_none_or(|text| !text.is_empty()));
        have.sort();
        have.dedup();
        have
    }
}

#[cfg(test)]
mod tests {
    use super::Unsaved;

    #[test]
    fn a_file_without_any_text_is_one_that_will_be_gone() {
        let names = |all: &[&str]| all.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        let u = Unsaved::default();
        let texts = [("prefabs/new.toml", "a = 1"), ("prefabs/old.toml", ""), ("prefabs/yard/gate.toml", "")];
        u.replace(texts.into_iter().map(|(n, t)| (n.to_string(), t.into())).collect());
        assert_eq!(u.list("prefabs", "toml", names(&["old", "shelf"])), ["new", "shelf"]);
        let have = names(&["prefabs/old.toml", "prefabs/shelf.toml", "prefabs/yard/gate.toml"]);
        assert_eq!(u.below("prefabs", "toml", have), ["prefabs/new.toml", "prefabs/shelf.toml"]);
    }
}
