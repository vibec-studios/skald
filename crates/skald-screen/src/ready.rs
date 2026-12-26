use crate::What;

#[derive(Clone, Copy, Debug)]
pub struct Ready {
    pub name: &'static str,
    pub of: Option<What>,
    pub title: &'static str,
    pub help: &'static str,
}
const fn r(name: &'static str, of: Option<What>, title: &'static str, help: &'static str) -> Ready {
    Ready { name, of, title, help }
}
pub const READY: &[Ready] = &[
    r("close", None, "Close this screen", "The game goes on"),
    r("restart", None, "Play the scene again", "From its beginning, with everything as it was then"),
    r("new_game", None, "Begin a new game", "Forgets what is in store and goes to the first scene"),
    r("new_game", Some(What::Scene), "Begin a new game in", "Forgets what is in store and goes to this scene"),
    r("continue_game", None, "Go on with the last save", "Does nothing if there is none, {saved} says so"),
    r("scene", Some(What::Scene), "Go to the scene", "What is in store stays, for the next level"),
    r("screen", Some(What::Screen), "Open the screen", "On top of this one, close leads back"),
    r("main_menu", None, "Go to the main menu", "The first scene with the screen that has begin = true"),
    r("settings", None, "Open the settings", "Picture, sound, keys and language"),
    r("quit", None, "Quit the game", ""),
];

pub fn ready(call: &str) -> Option<(&'static Ready, Option<&str>)> {
    let (name, of) = call.split_once(':').map_or((call, None), |(n, of)| (n, Some(of)));
    let fits = |r: &&Ready| r.name == name && r.of.is_some() == of.is_some();
    let one = READY.iter().find(fits)?;
    of.is_none_or(|of| !of.is_empty()).then_some((one, of))
}

#[test]
fn a_name_after_the_colon_belongs_to_a_scene_or_a_screen() {
    let of = |call| ready(call).map(|(r, of)| (r.name, r.of, of));
    assert_eq!(of("restart"), Some(("restart", None, None)));
    assert_eq!(of("scene:cave"), Some(("scene", Some(What::Scene), Some("cave"))));
    assert_eq!(of("screen:shop/till"), Some(("screen", Some(What::Screen), Some("shop/till"))));
    assert_eq!(of("new_game:cave"), Some(("new_game", Some(What::Scene), Some("cave"))));
    assert!(["scene", "scene:", "restart:cave", "buy", ""].iter().all(|c| ready(c).is_none()));
}
