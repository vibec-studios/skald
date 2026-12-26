use super::Shelf;

impl Shelf {
    pub fn needs_rays(&self) -> Vec<&str> {
        let left = self.shaders.iter().filter(|s| {
            let d = s.does;
            d.things() || d.decal || d.water || d.particle || d.ribbon || d.cell || d.speck || d.light
        });
        left.map(|s| s.name.as_str()).collect()
    }
    pub(crate) fn left_out(&self, before: &Self) -> Option<String> {
        let all = self.needs_rays();
        let new = !all.is_empty() && all != before.needs_rays();
        new.then(|| {
            format!(
                "This graphics card has no ray tracing, so Skald draws without these shaders of the game: {}. What they \
                 belong to looks plain. Shaders that change the finished picture work.",
                all.join(", ")
            )
        })
    }
}
