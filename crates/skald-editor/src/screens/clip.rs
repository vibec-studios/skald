use super::deeds;
use crate::{editor::Cx, toast::Tone};
use skald_edit::json;

pub fn has(cx: &Cx) -> bool {
    cx.ed.screens.picked().is_some()
}
pub fn may_go(cx: &Cx) -> bool {
    deeds::picked(cx).is_some()
}
pub fn is_open(cx: &Cx) -> bool {
    cx.ed.screens.seen.is_some() && !cx.ed.clip.is_empty()
}
fn take(cx: &mut Cx) -> Option<String> {
    let s = &cx.ed.screens;
    let (file, block) = (s.file.clone(), s.picked()?.name.clone());
    match cx.ed.docs.p.copy_block(&file, &block) {
        Ok(text) => {
            cx.ed.clip = text;
            cx.ed.copied = Some(cx.ed.clip.clone());
            Some(block)
        }
        Err(e) => {
            cx.ed.toasts.add(Tone::Bad, format!("{e:#}"));
            None
        }
    }
}
pub fn copy(cx: &mut Cx) {
    if let Some(block) = take(cx) {
        cx.ed.toasts.add(Tone::Info, format!("Copied {block}"));
    }
}
pub fn cut(cx: &mut Cx) {
    if let Some(block) = take(cx) {
        let answer = deeds::act(cx, "object.delete", json!({ "what": block }));
        deeds::warn(cx, answer.as_ref());
    }
}
pub fn paste(cx: &mut Cx) {
    let ed = &mut *cx.ed;
    match ed.docs.p.paste_blocks(&ed.screens.file, ed.screens.pick.as_deref(), &ed.clip) {
        Ok(paths) => ed.screens.pick = paths.into_iter().next(),
        Err(e) => ed.toasts.add(Tone::Bad, format!("{e:#}")),
    }
}
