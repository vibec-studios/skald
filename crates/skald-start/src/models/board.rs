use super::solid::block;
use glam::Vec3;
use skald_asset::RawMesh;

const V: fn(f32, f32, f32) -> Vec3 = Vec3::new;

fn mesh(f: impl Fn(&mut RawMesh)) -> RawMesh {
    let mut m = RawMesh::default();
    f(&mut m);
    m
}
pub fn tile() -> RawMesh {
    mesh(|m| block(m, "tile", V(0.592, 0.2, 0.592), 0.028, 30, 5, 0.35, |p| p - Vec3::Y * 0.2))
}
pub fn bollard() -> RawMesh {
    mesh(|m| {
        block(m, "stone", V(0.585, 0.56, 0.585), 0.05, 34, 21, 0.9, |p| p + Vec3::Y * 0.56);
        block(m, "stone", V(0.55, 0.09, 0.55), 0.05, 30, 23, 0.9, |p| p + Vec3::Y * 1.21);
    })
}
