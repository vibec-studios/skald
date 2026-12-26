use skald_render::Frill;
use std::{
    path::Path,
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
    },
};

static CARD: Mutex<String> = Mutex::new(String::new());
static PRESET: Mutex<String> = Mutex::new(String::new());
static SEEN: Mutex<Option<Seen>> = Mutex::new(None);
static COUNT: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, PartialEq)]
pub struct Seen {
    pub scene: String,
    pub size: [u32; 2],
    pub scale: f32,
    pub flat: bool,
    pub out: Vec<Frill>,
}
impl Seen {
    fn words(&self, preset: &str) -> String {
        let [w, h] = self.size;
        let kind = if self.flat { "2D" } else { "3D" };
        let part = if self.flat { String::new() } else { format!(" at {:.0} %", self.scale * 100.0) };
        let preset = if self.out.contains(&Frill::Quality) { "low" } else { preset };
        let out: Vec<_> = self.out.iter().filter(|f| **f != Frill::Quality).map(|f| f.word()).collect();
        let without = if out.is_empty() { String::new() } else { format!(", without {}", out.join(", ")) };
        format!("{kind} scene {}, {w} x {h}{part}, quality {preset}{without}", self.scene)
    }
}

pub(super) fn card(text: String) {
    if let Ok(mut c) = CARD.lock() {
        *c = text;
    }
}
pub(super) fn preset(name: &str) {
    if let Ok(mut p) = PRESET.lock() {
        *p = name.into();
    }
}
pub fn seen(now: Seen) {
    COUNT.fetch_add(1, Relaxed);
    let Ok(mut s) = SEEN.lock() else { return };
    if s.as_ref() != Some(&now) {
        *s = Some(now);
    }
}
pub(super) fn line() -> String {
    let read = |m: &Mutex<String>| m.try_lock().map(|t| t.clone()).unwrap_or_default();
    let seen = SEEN.try_lock().ok().and_then(|s| s.clone());
    let drawn = seen.map(|s| format!("{}, picture {}", s.words(&read(&PRESET)), COUNT.load(Relaxed)));
    let first = format!("Skald {}{}", env!("CARGO_PKG_VERSION"), commit().unwrap_or_default());
    [Some(first), Some(read(&CARD)).filter(|c| !c.is_empty()), drawn]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ")
}
fn commit() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    short(&std::fs::read_to_string(exe.parent().unwrap_or(Path::new("")).join("COMMIT.txt")).ok()?)
}
fn short(text: &str) -> Option<String> {
    let (_, rest) = text.split_once("commit ")?;
    Some(format!(" ({})", rest.chars().take_while(char::is_ascii_hexdigit).take(9).collect::<String>()))
}

#[test]
fn one_line_says_how_the_last_picture_was_drawn() {
    let mut s = Seen { scene: "mill".into(), size: [1920, 1080], scale: 0.67, flat: false, out: vec![] };
    assert_eq!(s.words("medium"), "3D scene mill, 1920 x 1080 at 67 %, quality medium");
    s.out = vec![Frill::Clouds, Frill::Water, Frill::Quality];
    assert_eq!(s.words("medium"), "3D scene mill, 1920 x 1080 at 67 %, quality low, without clouds, water");
    s.flat = true;
    s.out.clear();
    assert_eq!(s.words("high"), "2D scene mill, 1920 x 1080, quality high");
    assert_eq!(short("Skald 0.3.0, commit 0123456789abcdef, with changes\n").as_deref(), Some(" (012345678)"));
}
