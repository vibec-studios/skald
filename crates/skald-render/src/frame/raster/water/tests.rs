use super::{
    bed::{Bank, banks_of, reaches_of},
    pieces::{Frame, Piece, SIDE, seen},
};
use crate::WaterDesc;
use glam::{Mat4, Vec3};

const WIDE: u32 = SIDE + 1;

fn river() -> WaterDesc {
    let path = vec![[0.0, 8.0, -60.0, 4.0], [0.0, 8.0, -10.0, 4.0], [0.0, 0.0, -9.0, 4.0], [0.0, 0.0, 70.0, 6.0]];
    WaterDesc { path, flow: 2.0, ..Default::default() }
}
fn alone(d: &WaterDesc) -> Vec<Bank> {
    banks_of(d, &[])
}
fn rows(p: &Piece) -> Vec<u32> {
    (0..=SIDE).map(|c| (p.first + c * p.rows * WIDE).min(p.last)).collect()
}

#[test]
fn a_river_has_no_gaps_whether_near_or_far() {
    let banks = alone(&river());
    let all = reaches_of(&banks, 0, 3);
    assert!(all.iter().any(|r| r.falls) && all.iter().any(|r| !r.falls));
    let end = banks.len() as u32 - WIDE;
    let count = |cam: Vec3| {
        let pieces: Vec<Piece> = all.iter().flat_map(|r| r.pieces(cam)).collect();
        let mut at = 0;
        for p in &pieces {
            let rows = rows(p);
            assert_eq!((rows[0], p.pool), (at, 3));
            at = rows[SIDE as usize];
        }
        assert_eq!(at, end, "the river ends too early");
        pieces.len()
    };
    let (near, far) = (count(Vec3::ZERO), count(Vec3::X * 500.0));
    assert!(near > far, "{near} {far}");
}
#[test]
fn water_looks_up_and_flows_down() {
    let banks = alone(&river());
    let (first, last) = (banks[0], banks[banks.len() - 1]);
    let text = |b| format!("{b:?}");
    assert!(text(first).contains("8.0, -60.0") && text(last).contains("0.0, 70.0"), "{first:?} {last:?}");
    assert!(alone(&WaterDesc { size: [4.0; 2], ..Default::default() }).is_empty());
}
#[test]
fn only_the_part_of_the_picture_with_water_is_painted() {
    let look = Mat4::look_at_rh(Vec3::Y * 2.0, Vec3::new(0.0, 2.0, -1.0), Vec3::Y);
    let vp = Mat4::perspective_infinite_reverse_rh(1.0, 1.5, 0.05) * look;
    let small = Frame::around(&vp, Vec3::new(-1.0, 0.0, -21.0), Vec3::new(1.0, 0.0, -20.0)).0;
    assert!(small[0] > -0.2 && small[2] < 0.2 && small[1] > -0.3 && small[3] < 0.0, "{small:?}");
    assert_eq!(Frame::around(&vp, Vec3::splat(-9.0), Vec3::splat(9.0)), Frame::ALL);
    assert_eq!(Frame::NONE.with(Frame(small)), Frame(small));
    let right = [[1.0, 0.0, 0.0, 0.0]];
    assert!(seen(&right, Vec3::splat(-9.0), Vec3::ONE) && !seen(&right, Vec3::splat(-9.0), Vec3::splat(-1.0)));
}
#[test]
fn a_river_fades_at_its_edge_only_where_it_falls_or_crosses_a_lake() {
    let row = |all: &[Bank], z: f32| {
        let far = |b: &Bank| (b.pos[2] - z).abs();
        let at = (0..all.len()).step_by(WIDE as usize).min_by(|a, b| far(&all[*a]).total_cmp(&far(&all[*b]))).unwrap();
        [0, SIDE as usize / 2].map(|c| all[at + c].rim)
    };
    let single = alone(&river());
    assert_eq!(row(&single, -40.0), [1.0; 2], "between its banks");
    let falling = single.chunks(WIDE as usize).filter(|r| r[5].pos[1] < 6.0 && r[5].pos[1] > 1.0);
    assert!(falling.clone().count() > 5 && falling.clone().all(|r| r[0].rim < 0.1 && r[5].rim > 0.9));
    let lake = WaterDesc { pos: Vec3::new(0.0, 0.0, 60.0), size: [40.0; 2], ..Default::default() };
    let over = banks_of(&river(), &[lake]);
    assert_eq!(row(&over, 20.0), [1.0; 2], "before the lake");
    assert_eq!(row(&over, 55.0), [0.0, 1.0], "in the lake");
    assert_eq!(row(&over, 70.0), [0.0; 2], "where it ends");
}
