use super::*;
use crate::boot;
use skald_core::files::Workspace;
use skald_start::figure::{self, SURFACES};
use std::path::Path;

#[test]
fn a_model_waits_for_the_materials_that_come_after_it() {
    let dir = std::env::temp_dir().join(format!("skald_stock_{}", std::process::id()));
    let game = dir.join("games/t");
    let font = r#"{"x0":0,"y0":0,"h":1,"glyphs":{}}"#;
    let (title, none) = ("title = \"t\"\nstart = \"s\"\n", "");
    for (f, t) in [("game.toml", title), ("materials.toml", none), ("../../cache/cooked/font.json", font)] {
        std::fs::create_dir_all(dir.join("cache/cooked")).unwrap();
        std::fs::create_dir_all(game.join("models")).unwrap();
        std::fs::write(game.join(f), t).unwrap();
    }
    let root = Workspace::shared(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."), &dir);
    let gpu = skald_render::paper(false).unwrap();
    let mut r = boot::renderer(&gpu, &root).unwrap();
    r.res.partial = true;
    let a = Assets::open(&root, "t").unwrap();
    let mut stock = Stock::new(&gpu, &a).unwrap();
    r.res.set_materials(&a.materials().unwrap()).unwrap();
    figure::mesh().unwrap().save(&game.join("models/hero.skraw")).unwrap();
    stock.enter(Needs { models: ["hero".to_string()].into(), sets: Default::default() }, Needs::default());

    let why = stock.fill_missing(&mut r).unwrap_err().to_string();
    assert!(why.starts_with("mesh 'hero' needs material '"), "{why}");
    assert!(stock.meshes(&r, &stock.need).is_empty() && !r.res.mesh_ids.contains_key("hero"));

    let surfaces: String = SURFACES.iter().map(|(name, text)| format!("[{name}]\n{text}\n")).collect();
    std::fs::write(game.join("materials.toml"), surfaces).unwrap();
    stock.supply.wish(vec![Job::Mesh("hero".into())], r.res.names());
    r.res.set_materials(&a.materials().unwrap()).unwrap();
    stock.fill_missing(&mut r).unwrap();
    assert!(r.res.mesh_ids.contains_key("hero"));
    r.res.commit().unwrap();
    drop((stock, r));
    std::fs::remove_dir_all(&dir).unwrap();
}
