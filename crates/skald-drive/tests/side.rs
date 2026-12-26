use glam::{Quat, Vec2, Vec3};
use skald_drive::{
    Air, Car, CarDesc, Surfaces,
    car::Help,
    pilot::{Mood, Other, Pilot},
    track::{Line, Pace, Road, Skill, TrackDesc, line, pace},
};
use std::sync::Arc;

const DT: f32 = 1.0 / 60.0;

struct Racer {
    car: Car,
    pilot: Pilot,
    pace: Pace,
}
fn kart(level: f32, r: &Road, l: &Line, s: f32, t: f32) -> Racer {
    let (d, tyres) = CarDesc::preset("kart").unwrap();
    let mood = Mood { level, mistakes: 0.0, ..Default::default() };
    let pace = pace(l, &Skill::of(&d, &tyres, 0.0), mood.use_of_grip(), &|_| 1.0);
    let mut car = Car::new(Arc::new(d), &tyres, Vec3::ZERO, Quat::IDENTITY);
    car.help = Help::level(0.5);
    let (pos, rot) = r.pose(s, t);
    car.place(pos, rot, l.read(&pace.v, s));
    Racer { car, pilot: Pilot::new(mood, 5), pace }
}
fn seen(c: &Racer, r: &Road) -> Other {
    let p = r.place(c.car.origin()).unwrap_or_default();
    let v = Vec2::new(c.car.s.vel.x, c.car.s.vel.z).dot(r.at(p.s).t);
    Other { s: p.s, t: p.t, v, half: Vec2::new(c.car.desc.size[0], c.car.desc.size[1]) * 0.5, lead: 0.0 }
}
fn slide(car: &Car) -> f32 {
    let local = car.s.rot.inverse() * car.s.vel;
    if local.length() < 2.0 { 0.0 } else { local.x.atan2(-local.z).abs().to_degrees() }
}
fn run(all: &mut [Racer], r: &Road, l: &Line, seconds: f32) -> (f32, f32) {
    let ground = Surfaces::default();
    let (mut most, mut brake) = (0.0f32, 0.0f32);
    for _ in 0..(seconds / DT) as usize {
        let at: Vec<Other> = all.iter().map(|c| seen(c, r)).collect();
        for (i, c) in all.iter_mut().enumerate() {
            let near: Vec<Other> = at.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, o)| *o).collect();
            c.car.pedals = c.pilot.drive(&c.car, r, l, &c.pace, &near, DT);
            c.car.step(DT, r, &ground, &Air::default());
            most = most.max(slide(&c.car));
            brake = brake.max(c.car.pedals.brake);
        }
    }
    (most, brake)
}
#[test]
fn two_karts_go_through_a_bend_side_by_side() {
    let desc = TrackDesc::parse(include_str!("loop.toml")).unwrap();
    let r = Road::new(&desc, &Surfaces::default(), &|_, _| 0.0).unwrap();
    let l = line::best(&r, CarDesc::preset("kart").unwrap().0.lane() * 0.5 + 0.35);
    let long = CarDesc::preset("kart").unwrap().0.size[0];
    let (mut wrong, mut tried) = (vec![], 0);
    for k in 0..(r.len / 6.0) as usize {
        let s = k as f32 * 6.0;
        let t = l.read(&l.t, s);
        let alone = run(&mut [kart(0.8, &r, &l, s, t)], &r, &l, 3.0).0;
        for (over, side) in [(0.3, 1.35), (0.8, 1.35), (0.3, -1.35), (0.8, -1.35)] {
            let other = r.wrap(s + long - over);
            let beside = l.read(&l.t, other) + side;
            if beside.abs() > r.at(other).half - 0.5 {
                continue;
            }
            tried += 1;
            let mut both = [kart(0.8, &r, &l, s, t), kart(0.7, &r, &l, other, beside)];
            let (most, brake) = run(&mut both, &r, &l, 3.0);
            if most > 45.0 && alone < 45.0 {
                println!("{s} m, {over} m beside at {side} m: slides {most:.0} degrees, brakes {brake:.2}");
                wrong.push(s);
            }
        }
    }
    println!("{} of {tried} spin", wrong.len());
    assert!(tried > 60 && wrong.is_empty(), "{wrong:?}");
}
