mod ask;
mod bare;
mod kinds;
mod lore;
mod names;
mod show;

use super::typing::put_cursor;
use crate::{editor::Cx, job::Later};
use ask::{Ask, Found};
use egui::{Event, EventFilter, Id, Key, Modifiers, Rect, Ui};
use lore::{Lore, Word};
use skald_core::script;

#[derive(Default)]
struct List {
    found: Found,
    at: usize,
    jumps: bool,
}
#[derive(Default)]
pub struct Words {
    lore: Lore,
    later: Option<Later<Lore>>,
    round: Option<u64>,
    file: String,
    own: Vec<Word>,
    list: Option<List>,
    call: Option<(Word, usize)>,
    place: Option<Rect>,
    caret: Option<Rect>,
    last: Option<usize>,
    long: usize,
    typing: bool,
    asked: bool,
    late: bool,
}
impl Words {
    pub fn look(&mut self, ui: &Ui, cx: &Cx, file: &str, text: &str) {
        if let Some(lore) = self.later.as_ref().and_then(Later::take) {
            (self.lore, self.later) = (lore, None);
            self.late = self.typing && self.list.is_none();
        }
        let round = Some(cx.ed.library.round);
        if self.round != round && self.later.is_none() {
            self.round = round;
            let (packs, docs) = (cx.ed.docs.p.packs.clone(), cx.ed.root.engine("docs/en"));
            self.later = Some(Later::start(ui.ctx(), move || Lore::gather(&packs, &docs)));
        }
        if self.file != file {
            self.close();
            (self.file, self.own, self.last, self.long) = (file.into(), vec![], None, text.len());
            self.learn(text);
        }
    }
    fn is_open(&self) -> bool {
        self.list.is_some() || self.call.is_some()
    }
    pub fn filter(&self) -> EventFilter {
        EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: self.is_open() }
    }
    pub fn keys(&mut self, ui: &Ui, id: Id, text: &mut String) {
        if !ui.memory(|m| m.has_focus(id)) {
            return;
        }
        let hit = |key| ui.input_mut(|i| i.count_and_consume_key(Modifiers::NONE, key));
        let opens = [Modifiers::COMMAND, Modifiers::CTRL];
        self.asked |= ui.input_mut(|i| opens.iter().any(|m| i.consume_key(*m, Key::Space)));
        if self.is_open() && hit(Key::Escape) > 0 {
            return self.close();
        }
        let Some(list) = &mut self.list else { return };
        let (down, up) = (hit(Key::ArrowDown), hit(Key::ArrowUp));
        if down + up > 0 {
            let many = list.found.all.len();
            list.at = (list.at + down + many - up % many) % many;
            list.jumps = true;
        }
        let writes = ui.input(|i| i.events.iter().any(|e| matches!(e, Event::Text(_))));
        let same = list.found.all[list.at].name == list.found.typed;
        if !writes && !same && hit(Key::Enter) + hit(Key::Tab) > 0 {
            self.take(ui, id, text);
        }
    }
    pub fn follow(&mut self, ui: &Ui, id: Id, text: &mut String, place: Option<(usize, Rect)>, changed: bool) {
        let (asked, late) = (std::mem::take(&mut self.asked), std::mem::take(&mut self.late));
        let focused = ui.memory(|m| m.has_focus(id));
        if !focused {
            let over = |r: Rect| ui.input(|i| i.pointer.latest_pos().is_some_and(|p| r.contains(p)));
            if self.is_open() && self.place.is_some_and(over) {
                ui.memory_mut(|m| m.request_focus(id));
            } else {
                self.close();
            }
        }
        let at = place.map(|p| p.0);
        self.caret = place.map(|p| p.1).or(self.caret);
        let moved = focused && std::mem::replace(&mut self.last, at) != at;
        let grown = text.len() > std::mem::replace(&mut self.long, text.len());
        if changed || asked || late {
            self.typing = grown || late;
            let keeps = grown || asked || late || self.is_open();
            self.ask(text, at.filter(|_| keeps), asked);
        } else if moved {
            self.typing = false;
            self.list = None;
            self.call = self.call.take().and_then(|_| self.called(text, at));
        }
        let caret = self.caret.filter(|c| ui.clip_rect().intersects(*c));
        let picked = caret.and_then(|caret| self.show(ui, id, caret));
        if let (Some(at), Some(list)) = (picked, &mut self.list) {
            list.at = at;
            self.take(ui, id, text);
            ui.memory_mut(|m| m.request_focus(id));
        }
    }
    fn close(&mut self) {
        (self.list, self.call, self.place, self.typing) = (None, None, None, false);
    }
    fn learn(&mut self, text: &str) {
        if self.file.contains("components/")
            && let Some(kind) = script::type_of_component(&self.file, text)
        {
            self.own = Lore::read(&kind, "").members("Own");
        }
    }
    fn ask(&mut self, text: &str, at: Option<usize>, forced: bool) {
        let Some(at) = at.map(|n| byte(text, n)) else { return self.close() };
        let line = text[..at].rfind('\n').map_or(0, |n| n + 1);
        if self.list.is_none() && text[line..at].contains("self") {
            let end = text[at..].find('\n').map_or(text.len(), |n| at + n);
            self.learn(&format!("{}{}", &text[..line], &text[end..]));
        }
        let ask = Ask::new(&self.lore, &self.own, text, at);
        let found = ask.found(forced);
        let begins = text[..at].ends_with(['(', ',']) || self.call.is_some() || forced;
        self.call = begins.then(|| ask.call()).flatten();
        self.list = found.map(|found| List { found, at: 0, jumps: true });
    }
    fn called(&self, text: &str, at: Option<usize>) -> Option<(Word, usize)> {
        Ask::new(&self.lore, &self.own, text, byte(text, at?)).call()
    }
    fn take(&mut self, ui: &Ui, id: Id, text: &mut String) {
        let Some(List { found, at, .. }) = self.list.take() else { return };
        let (from, to) = (found.from, found.from + found.typed.len());
        if text.get(from..to) == Some(found.typed.as_str()) {
            let name = &found.all[at].name;
            text.replace_range(from..to, name);
            put_cursor(ui, id, text[..from + name.len()].chars().count());
        }
        self.typing = false;
    }
}
fn byte(text: &str, n: usize) -> usize {
    text.char_indices().nth(n).map_or(text.len(), |c| c.0)
}
