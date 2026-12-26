use super::look;
use crate::{
    editor::Cx,
    named::Named,
    theme::{self, icons},
};
use egui::{Role, ScrollArea, Ui};
use skald_edit::{Value, json};
use skald_screen::{READY, Ready, What};

pub fn menu(ui: &mut Ui, cx: &Cx, key: &str) -> Option<Value> {
    let mut new = None;
    let sign = theme::icon(icons::LIST_CHECKS);
    let menu = ui.menu_button(sign, |ui| {
        ui.set_min_width(200.0);
        for r in READY {
            match r.of {
                None => one(ui, r.title, r.help, || r.name.to_string(), &mut new),
                Some(what) => named(ui, cx, r, what, &mut new),
            }
        }
    });
    menu.response.named(Role::Button, &format!("Choose what {key} does"));
    menu.response.on_hover_text("What it does  (ready actions that need no script)");
    new
}
fn one(ui: &mut Ui, title: &str, help: &str, call: impl Fn() -> String, new: &mut Option<Value>) {
    let r = ui.button(title);
    r.named(Role::MenuItem, title);
    let r = if help.is_empty() { r } else { r.on_hover_text(help) };
    if r.clicked() {
        *new = Some(json!(call()));
        ui.close();
    }
}
fn named(ui: &mut Ui, cx: &Cx, r: &Ready, what: What, new: &mut Option<Value>) {
    let Some(live) = &cx.live else { return };
    ui.menu_button(format!("{} …", r.title), |ui| {
        ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
            let mut all = look::names(live.a, what);
            all.retain(|n| what != What::Screen || format!("screens/{n}.toml") != cx.ed.screens.file);
            for name in all {
                one(ui, &name, r.help, || format!("{}:{name}", r.name), new);
            }
        });
    });
}
