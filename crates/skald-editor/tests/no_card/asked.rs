use super::Hand;
use skald_editor::theme::icons;

impl Hand {
    fn answers(&mut self, name: &str) {
        self.frames(4);
        self.key("Ctrl+A");
        self.write(name);
    }
    fn text_of(&self, file: &str) -> String {
        self.shell.ed.docs.p.text(file).unwrap()
    }
}
#[test]
fn a_thing_is_renamed_although_another_one_was_chosen_meanwhile() {
    let mut h = Hand::new();
    h.click("pedestal");
    h.key("F2");
    h.answers("plinth");
    h.click("crystal");
    h.click("OK");
    assert!(h.named("plinth").is_some() && h.named("pedestal").is_none());
    assert!(h.named("crystal").is_some());
}
#[test]
fn a_state_is_renamed_although_another_one_was_chosen_meanwhile() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_moves("moves/motion_hero.toml"));
    h.shell.ed.moves.pick = Some("guard".into());
    h.shell.ed.run("moves.rename");
    h.answers("watch");
    h.shell.ed.moves.pick = Some("idle".into());
    h.click("OK");
    let text = h.text_of("moves/motion_hero.toml");
    assert!(text.contains("[state.watch]") && !text.contains("[state.guard]"), "{text}");
    assert!(text.contains("[state.idle]"));
    assert_eq!(h.shell.ed.moves.pick.as_deref(), Some("idle"));
}
#[test]
fn a_node_is_renamed_although_another_one_was_chosen_meanwhile() {
    let mut h = Hand::new();
    assert!(h.shell.ed.open_story("dialogue/camp.talk"));
    h.shell.ed.story.talk.pick = Some("promise".into());
    h.frames(6);
    h.click(icons::TEXTBOX);
    h.answers("oath");
    h.shell.ed.story.talk.pick = Some("again".into());
    h.click("OK");
    let text = h.text_of("dialogue/camp.talk");
    assert!(text.contains("== oath") && !text.contains("== promise"), "{text}");
    assert!(text.contains("== again"));
    assert_eq!(h.shell.ed.story.talk.pick.as_deref(), Some("again"));
}
