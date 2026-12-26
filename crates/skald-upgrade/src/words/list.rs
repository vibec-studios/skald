pub type Words = &'static [(&'static str, &'static str)];

pub const EASE: Words = &[("weich", "smooth"), ("rein", "in"), ("raus", "out"), ("halt", "hold")];
pub const MARKS: Words = &[("an", "on"), ("aus", "off"), ("frei", "free"), ("drehen_aus", "turn_off")];
pub const STATES: Words =
    &[("frei", "free"), ("angriff", "attack"), ("taumeln", "stagger"), ("tot", "dead"), ("szene", "scene")];
pub const EFFECTS: Words = &[
    ("staub", "dust"),
    ("glut", "cinders"),
    ("brocken", "chunks"),
    ("funke", "sparks"),
    ("flamme", "flames"),
    ("gischt", "spray"),
];
pub const BLOW: (&str, &str) = ("hieb", "swing");
pub const SOUNDS: [&str; 4] = ["wav", "ogg", "flac", "mp3"];
pub const HAND: (&str, &str) = ("hand_links", "hand_left");
pub const WALK: Words = &[("punkte", "points"), ("halt", "stops"), ("blick", "look"), ("ende", "done")];
pub const LENS: (&str, &str) = ("linse", "lens");
pub const HEADS: Words = &[("szene", "scene"), ("zeit", "time")];
pub const WEAPON: (&str, &str) = ("_waffe", "_weapon");
pub const SIDE: (&str, &str) = ("drei", "oblique");
pub const SAVE: (&str, &str) = ("spielstand.json", "save.json");
pub const HERO: (&str, &str) = ("held", "hero");

pub const PACK: &str = "skald/pack";
pub const FIGHTS: [&str; 6] = ["skald/combat", "skald/ai", "skald/ability", "skald/shooter", PACK, "skald/mount"];
pub const EFFECT_KEYS: [&str; 3] = ["kind", "effect", "fx"];
pub const SOUND_KEYS: [&str; 2] = ["sound", "swing"];
pub const FIGURE_KEYS: [&str; 14] =
    ["name", "who", "entity", "look", "focus", "at", "on", "hero", "parent", "target", "aim", "follow", "from", "to"];
pub const OTHER_KEYS: [&str; 24] = [
    "act",
    "anims",
    "character",
    "clip",
    "group",
    "icon",
    "idle",
    "library",
    "material",
    "materials",
    "model",
    "models",
    "motion",
    "motions",
    "moves",
    "preload",
    "say",
    "sound",
    "tags",
    "team",
    "text",
    "texture",
    "title",
    "upper",
];

pub fn new(words: Words, old: &str) -> Option<&'static str> {
    words.iter().find(|w| w.0 == old).map(|w| w.1)
}
pub fn blow(old: &str) -> Option<String> {
    numbered(old, BLOW.0).map(|rest| format!("{}{rest}", BLOW.1))
}
pub fn is_blow(name: &str) -> bool {
    [BLOW.0, BLOW.1].iter().any(|front| numbered(name, front).is_some())
}
fn numbered<'t>(name: &'t str, front: &str) -> Option<&'t str> {
    let rest = name.strip_prefix(front)?;
    let number = rest.strip_prefix('_').unwrap_or(rest);
    let good = number.bytes().all(|c| c.is_ascii_digit()) && (rest.is_empty() || !number.is_empty());
    good.then_some(rest)
}
