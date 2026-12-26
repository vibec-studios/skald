use crate::{editor::Editor, toast::Tone};
use std::time::{Duration, Instant};

const AFTER: Duration = Duration::from_secs(2);
const MOST: usize = 6;

impl Editor {
    pub fn heed_own_work(&mut self) {
        let packs = &self.projects;
        if self.import.is_busy() || self.sound.stock.is_busy() || packs.assets.is_busy() || packs.packages.is_busy() {
            self.wrote_files();
        }
    }
    pub fn wrote_files(&mut self) {
        self.sync.made = Some(Instant::now());
    }
    pub fn tell_strange(&mut self, files: &[String]) {
        let mut all = self.strange(files);
        if all.len() > MOST {
            let more = all.len() + 1 - MOST;
            all.truncate(MOST - 1);
            all.push(format!("and {more} more"));
        }
        if !all.is_empty() {
            self.toasts.add(Tone::Agent, all.join(", "));
        }
    }
    fn strange(&self, files: &[String]) -> Vec<String> {
        if self.sync.made.is_some_and(|at| at.elapsed() < AFTER) {
            return vec![];
        }
        files.iter().filter(|f| !self.docs.p.wrote(f)).cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use skald_core::files::Workspace;
    use skald_edit::json;
    use std::{fs, path::Path};

    #[test]
    fn only_a_file_that_somebody_else_wrote_is_told() {
        let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let game = std::env::temp_dir().join(format!("skald_strange_{}", std::process::id()));
        fs::remove_dir_all(&game).ok();
        fs::create_dir_all(game.join("scenes")).unwrap();
        fs::write(game.join("game.toml"), "title = \"own\"\nstart = \"start\"\n").unwrap();
        fs::write(game.join("scenes/start.toml"), "[[object]]\nname = \"lamp\"\npos = [0, 0, 0]\n").unwrap();
        let (root, name) = Workspace::of(&home, &game);
        let mut ed = Editor::new(root, &name);
        ed.docs.apart();
        ed.docs.open("start").unwrap();
        let thing = ed.docs.p.find("start", "lamp").unwrap();
        let files = ["scenes/start.toml", "models/tree.glb"].map(String::from);

        ed.docs.p.edit("Move", |p| p.set(thing, "pos", json!([1, 0, 0]))).unwrap();
        ed.docs.p.save().unwrap();
        ed.disk_changed();
        assert_eq!(ed.strange(&files), files[1..]);

        fs::write(game.join("scenes/start.toml"), "[[object]]\nname = \"lamp\"\npos = [2, 0, 0]\n").unwrap();
        ed.disk_changed();
        assert_eq!(ed.strange(&files), files);

        ed.disk_changed_by_me("Go back to a version");
        assert!(ed.strange(&files).is_empty());
        fs::remove_dir_all(game).ok();
    }
}
