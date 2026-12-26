use super::plan;
use crate::{GroomDesc, I_UNSEEN, Instance, Resources, frame::eye::Eye};
use glam::Vec3;

pub const MOST: usize = 200;

pub struct Near {
    pub thing: usize,
    pub skin: u32,
    pub slot: u32,
    pub material: u32,
    pub groom: GroomDesc,
    pub scale: f32,
    pub dist: f32,
    pub px: f32,
}

pub fn all_near(res: &Resources, things: &[Instance], eye: &Eye) -> Vec<Near> {
    let mut near = vec![];
    for (thing, i) in things.iter().enumerate().filter(|(_, i)| i.flags & I_UNSEEN == 0) {
        let (Some(skin), Some((pos, scale))) = (i.skinned, i.spot(eye.pos)) else { continue };
        let m = &res.meshes[i.mesh as usize];
        let high = if i.body.is_empty() { (eye.pos.y - pos.y).max(0.0).min(m.max.y * scale) } else { 0.0 };
        let dist = (pos + Vec3::Y * high).distance(eye.pos);
        let px = plan::per_metre(eye.focal, dist, m.radius * scale);
        for f in res.furry(i).filter(|f| plan::shows(f.groom.length * scale, px)) {
            let (slot, material, groom) = (f.slot, f.material, f.groom.clone());
            near.push(Near { thing, skin, slot, material, groom, scale, dist, px });
        }
    }
    near.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    near.truncate(MOST);
    near
}
