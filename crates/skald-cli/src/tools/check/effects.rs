use skald_core::{assets::Assets, effects::Library};

pub fn hints(a: &Assets) -> Vec<String> {
    let Ok(all) = Library::load(a) else { return vec![] };
    let own = a.list("effects", "toml");
    let bare = own.into_iter().filter(|n| all.find(n).is_some_and(|d| !d.burns_without_flow()));
    bare.map(|n| {
        format!(
            "Hint: effects/{n}.toml has a [flow] but nothing that takes its place on a card without ray tracing, far \
             away or with graphics.smoke = \"off\". Add an [[emitter]] with look = \"smoke\" or \"flame\", or a [[volume]]"
        )
    })
    .collect()
}
