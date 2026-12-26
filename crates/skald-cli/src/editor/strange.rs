use super::desk::Desk;
use std::path::PathBuf;

impl Desk {
    pub(super) fn tell_strange(&mut self, files: &[PathBuf]) {
        let Some(s) = self.game.as_mut().filter(|_| !files.is_empty()) else { return };
        s.note = None;
        let ed = &mut self.shell.ed;
        let game = ed.docs.p.game().to_path_buf();
        let name = |p: &PathBuf| p.strip_prefix(&game).unwrap_or(p).to_string_lossy().replace('\\', "/");
        let all: Vec<String> = files.iter().map(name).collect();
        ed.tell_strange(&all);
    }
}
