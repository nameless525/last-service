//! Field weapons. Each unclaimed gun travels to the next district.
//! Use a separate stream so revising a drop cannot reroll the opening pack.
use crate::{
    district::District,
    game::{DT, Event, Game, front},
    geo::{Mat, Mesh, v},
};
use sapphire_math::{Pcg32, Quat, Vec3};
use std::f32::consts::TAU;

#[derive(Default, Clone, Debug)]
pub struct Armory {
    pub owned: [bool; 6],
    pub cases: Vec<Case>,
    pub announced: Option<u8>,
    pub notice: f32,
    pub origin: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Case {
    pub pos: Vec3,
    pub gun: u8,
}

const NOTICE: f32 = 3.2;
const REACH: f32 = 1.7;
const HEIGHT: f32 = 0.76;
const LOAD: [u32; 4] = [24, 6, 34, 5];

// Two preferred opening weapons per district. The station has long avenues,
// docks have exposed wharves, and the foundry fields heavy front ranks.
const KITS: [[u8; 4]; 6] = [
    [2, 4, 3, 5],
    [3, 2, 5, 4],
    [4, 5, 3, 2],
    [4, 2, 3, 5],
    [5, 3, 2, 4],
    [2, 5, 3, 4],
];

pub fn place(g: &mut Game) {
    let map = &g.map;
    let arm = &mut g.armory;
    arm.owned[..2].fill(true);
    arm.cases.clear();
    arm.announced = None;
    arm.notice = 0.;
    arm.origin = Vec3::ZERO;

    let mut rng = Pcg32::new(map.seed, 1801 + u64::from(map.id));
    let mut kit = KITS[map.id as usize];
    if rng.below(4) == 0 {
        kit.swap(0, 1);
    }
    if rng.below(2) == 0 {
        kit.swap(1, 3);
    }

    // Offset to the right of the opening sightline. Running straight
    // ahead picks it up before the first rank closes the gap.
    let start = v(
        1.16 + 0.24 * rng.unit_f32(),
        0.,
        6.1 + 0.75 * rng.unit_f32(),
    );
    for gun in kit {
        if arm.owned[gun as usize] {
            continue;
        }
        let pos = match arm.cases.len() {
            0 => start,
            n => along_route(map, map.sites[n - 1], &arm.cases, &mut rng),
        };
        arm.cases.push(Case { pos, gun });
    }
}

// Start at a known connected point. Test the entire walk to the case,
// including foot clearance, headroom, utility boxes and the roof lip.
fn walkable(map: &District, a: Vec3, b: Vec3) -> bool {
    let steps = (a.distance(b) * 2.).ceil() as usize;
    (1..=steps).all(|i| {
        let p = a.lerp(b, i as f32 / steps as f32);
        (map.floor(p, -0.72) - p.y).abs() < 0.01
            && map.resolve(p, if i == steps { 0.95 } else { 0.68 }) == p
            && map.drums.iter().all(|&d| d.distance_squared(p) > 1.4)
    })
}

fn along_route(map: &District, site: Vec3, cases: &[Case], rng: &mut Pcg32) -> Vec3 {
    let phase = TAU * rng.unit_f32();
    let roof = site.y > 0.;
    let radii = if roof {
        [5., 4., 3.5, 3.]
    } else {
        [10., 7.5, 5., 3.5]
    };
    // The roof terminal has a connected launch pad. Keep its reward
    // upstairs. A tight street can instead use a nearby connected pad.
    let mut anchors = vec![site];
    if !roof {
        anchors.extend_from_slice(&map.pads);
        anchors[1..].sort_by_key(|p| p.distance_squared(site) as u32);
    }
    let mut best = None;
    let mut clearance = 0.;
    for a in anchors {
        for r in radii {
            for i in 0..24 {
                let p = a + front(phase + TAU * (i * 7 % 24) as f32 / 24.) * r;
                let spacing = cases
                    .iter()
                    .map(|case| p.distance_squared(case.pos))
                    .fold(f32::INFINITY, f32::min);
                if spacing > clearance
                    && map
                        .sites
                        .iter()
                        .chain(&map.loot)
                        .chain(&map.pads)
                        .chain(&map.traps)
                        .chain(&map.drums)
                        .all(|q| p.distance_squared(*q) >= 2.85 * 2.85)
                    && walkable(map, a, p)
                {
                    if spacing >= 16. * 16. {
                        return p;
                    }
                    clearance = spacing;
                    best = Some(p);
                }
            }
        }
    }
    // Preserve the walk even when space is tighter than the ideal spread.
    // Reserve the open left side of the spawn plaza for a blocked route.
    best.unwrap_or_else(|| v(-4., 0., 9.))
}

pub fn collect(g: &mut Game) {
    g.armory.notice = (g.armory.notice - DT).max(0.);
    if g.armory.notice == 0. {
        g.armory.announced = None;
    }
    let Some(index) = g.armory.cases.iter().position(|case| {
        let delta = case.pos - g.pos;
        if delta.y.abs() > 1.1 || delta.length_squared() > REACH * REACH {
            return false;
        }
        let eye = g.pos + Vec3::Y * 1.36;
        let sight = case.pos + Vec3::Y * HEIGHT - eye;
        g.trace_world(eye, sight.normalize_or_zero(), 0.025) >= sight.length()
    }) else {
        return;
    };
    let Case { gun, pos } = g.armory.cases.remove(index);
    let slot = gun as usize - 2;
    g.armory.owned[gun as usize] = true;
    g.clips[slot] = LOAD[slot];
    g.stocks[slot] = LOAD[slot];
    g.armory.announced = Some(gun);
    g.armory.notice = NOTICE;
    g.armory.origin = pos;
    g.events.push(Event::Pickup { pos, health: false });
}

// Match the in-hand finishes. A brighter inlay keeps a recognizable
// silhouette under an outage without illuminating the entire receiver.
const INK: Mat = Mat::metal(0x202336);
const STEEL: Mat = Mat::metal(0x6c829b);
const PAINT: Mat = Mat::metal(0xd5e2eb);
fn accent(gun: u8) -> u32 {
    [0x46f3ea, 0xffbe55, 0xff5daa, 0xff613d][gun as usize - 2]
}

// Local centimetres. Recessed gasket, guards, double latches and carry grip.
fn suitcase(m: &mut Mesh, led: Mat, detail: bool) {
    m.ball(
        v(0., 2., 0.),
        v(81., 0.25, 41.),
        16,
        2,
        Mat::new(0x0b0b18).alpha(0.44),
    );
    m.cuboid(v(0., 13., 0.), v(127., 23., 47.), INK);
    m.cuboid(v(0., 18., 0.), v(128., 1.8, 48.), led);
    m.cuboid(v(0., 25., 0.), v(122., 3., 43.), STEEL);
    m.cuboid(v(0., 26., 0.), v(117., 2., 38.), INK);
    for side in [-1., 1.] {
        m.cuboid(v(57. * side, 13.5, 0.), v(10., 27., 50.), STEEL);
        m.cuboid(v(57. * side, 27., 0.), v(4., 1., 30.), led);
        if !detail {
            continue;
        }
        for x in [32., 45.] {
            m.cuboid(v(x * side, 14., 0.), v(5., 28., 49.), INK);
        }
        for z in [-1., 1.] {
            m.cuboid(v(32. * side, 17., z * 25.), v(8., 12., 3.), STEEL);
            m.cuboid(v(32. * side, 18., z * 27.), v(5., 5., 1.5), led);
            m.cuboid(v(11. * side, 10., z * 27.), v(3., 4., 9.), STEEL);
        }
        m.cuboid(v(0., 10., side * 31.), v(25., 5., 4.), INK);
        m.cuboid(v(0., 27., side * 13.), v(48., 1., 1.8), led);
    }
}

// Display models share the grip and trigger guard, with distinct stock,
// sight, magazine and muzzle profiles. +X points toward the shoulder.
fn model(m: &mut Mesh, gun: u8, led: Mat) {
    let scope = gun == 3;
    let smg = gun == 4;
    let heavy = gun == 5;
    let paint = match gun {
        3 => Mat::metal(0xc49b61),
        4 => Mat::metal(0x797997),
        _ => PAINT,
    };
    let x = if heavy { 14. } else { 17. };
    m.push(Vec3::X * x, Quat::IDENTITY, 1.);
    m.beam(v(0., 0., 0.), v(6., -18., 0.), 7., 6., INK);
    m.cuboid(v(5., -17., 0.), v(8., 2., 6.4), STEEL);
    m.cuboid(v(-5., -8., 0.), v(13., 1.5, 3.), STEEL);
    m.cuboid(v(-11., -5., 0.), v(1.6, 7., 3.), STEEL);
    m.beam(v(-5., -2., 0.), v(-7., -6., 0.), 1.5, 2., led);
    m.pop();
    if heavy {
        m.cuboid(v(-3., 3., 0.), v(41., 9., 6.), paint);
        m.cuboid(v(-13., -2., 0.), v(20., 4., 5.), STEEL);
        m.cuboid(v(-2., 8., 0.), v(39., 1.7, 4.), INK);
        m.cuboid(v(-20., 9., 0.), v(2., 3., 2.), led);
        m.tube(v(-25., 3., 0.), v(-23., 3., 0.), 3., 3., 8, INK);
        m.tube(v(-2., 1., 0.), v(10., 1., 0.), 6., 6., 10, INK);
        for i in 0..5 {
            m.push(
                v(0., 1., 0.),
                Quat::from_rotation_x(i as f32 * TAU / 5.),
                1.,
            );
            m.cuboid(v(4., 5.8, 0.), v(9., 1., 2.), STEEL);
            m.pop();
        }
        m.cuboid(v(-13., 4., 0.), v(15., 1.5, 6.4), led);
        return;
    }
    let (muzzle, fore, butt) = match gun {
        3 => (-66., -29., 59.),
        4 => (-39., -13., 38.),
        _ => (-55., -34., 52.),
    };
    m.tube(v(muzzle, 0., 0.), v(fore, 0., 0.), 2., 2., 8, STEEL);
    let tip = muzzle + if scope { 17. } else { 7. };
    m.tube(v(muzzle, 0., 0.), v(tip, 0., 0.), 3., 3., 8, INK);
    m.cuboid(v(fore * 0.5, 0., 0.), v(-fore, 9., 7.), STEEL);
    m.cuboid(v(fore + 1., 0., 0.), v(2.5, 10., 8.), led);
    for i in 0..if smg { 2 } else { 6 } {
        m.cuboid(v(fore + 5. + i as f32 * 4., 1., 0.), v(2., 3., 7.5), INK);
    }
    m.cuboid(v(9., 0., 0.), v(27., 12., 8.), paint);
    m.cuboid(v(7., 6., 0.), v(30., 2., 5.), INK);
    m.cuboid(v(9., 1., 0.), v(14., 3., 8.6), INK);
    m.cuboid(v(9., -2., 0.), v(14., 1., 8.6), led);
    m.beam(
        v(21., 2., 0.),
        v(butt, 0., 0.),
        if smg { 2. } else { 5. },
        5.,
        STEEL,
    );
    m.beam(v(21., -3., 0.), v(butt, -9., 0.), 2., 4., INK);
    if !smg {
        m.cuboid(v(butt - 9., -2., 0.), v(18., 10., 7.), paint);
    }
    m.cuboid(v(butt, -4., 0.), v(4., 17., 7.5), INK);
    m.cuboid(v(butt, -4., 0.), v(1., 10., 8.), led);
    if scope {
        m.cuboid(v(0., -8., 0.), v(11., 9., 6.), INK);
        for x in [-4., 13.] {
            m.cuboid(v(x, 10., 0.), v(3., 8., 5.), STEEL);
        }
        m.tube(v(-17., 14., 0.), v(21., 14., 0.), 3., 3., 8, INK);
        m.tube(v(-17., 14., 0.), v(-7., 14., 0.), 5., 3., 8, STEEL);
        m.tube(v(-17.5, 14., 0.), v(-17., 14., 0.), 4.5, 4.5, 8, led);
        m.cuboid(v(7., 17., 0.), v(5., 4., 5.), INK);
    } else {
        let mag = if smg {
            v(-2., -24., 0.)
        } else {
            v(-7., -21., 0.)
        };
        m.beam(Vec3::ZERO, mag, if smg { 5. } else { 9. }, 6., INK);
        m.cuboid(mag, v(if smg { 6. } else { 9. }, 2., 7.), led);
        if smg {
            m.cuboid(v(-13., -8., 0.), v(5., 13., 5.), INK);
        }
        m.cuboid(v(8., 9., 0.), v(11., 6., 5.), INK);
        m.cuboid(v(8., 10., 0.), v(6., 2., 5.3), led);
    }
}

pub fn draw(m: &mut Mesh, g: &Game, t: f32) {
    for &Case { pos, gun } in &g.armory.cases {
        let view = m.eye - pos;
        if view.length_squared() > 72. * 72. {
            continue;
        }
        let detail = view.length_squared() < 24. * 24.;
        let color = accent(gun);
        let pulse = (t * 3.1 + gun as f32).sin();
        let led = Mat::eye(color, 1.8 + pulse * 0.3);
        let yaw = (-pos.x).atan2(10. - pos.z) + 0.13;
        m.push(pos, Quat::from_rotation_y(yaw), 0.01);
        suitcase(m, led, detail);
        m.pop();
        let pivot = pos + Vec3::Y * (HEIGHT + 0.04 * pulse);
        let angle = view.x.atan2(view.z) + 0.24 * (t * 1.3).sin();
        let scale = match gun {
            3 => 0.011,
            4 => 0.014,
            5 => 0.019,
            _ => 0.012,
        };
        m.push(
            pivot,
            Quat::from_rotation_y(angle) * Quat::from_rotation_z(-0.08),
            scale,
        );
        model(m, gun, led);
        m.pop();

        m.light(pos + v(0., 0.48, 0.), color, 2.2 + 0.3 * pulse, 2.9);
        m.glow(pos + Vec3::Y * 0.43, 0.86, color, 0.35 + pulse * 0.07);
        if detail {
            for i in 0..8 {
                let life = (t * 0.63 + i as f32 * 0.375).fract();
                let (s, c) = (i as f32 * 2.4 + t * 0.5).sin_cos();
                let p = pos + v(s * 0.54, 0.3 + life, c * 0.23);
                m.glow(p, 0.045, color, life * (1. - life) * 5.);
            }
        }
    }
    // In addition to the standard pickup sparks, fold the case light
    // into the player. The trail follows a sprint or dodge.
    let age = (NOTICE - g.armory.notice) / 0.48;
    if let Some(gun) = g.armory.announced
        && age < 1.
    {
        let color = accent(gun);
        let from = g.armory.origin + Vec3::Y * HEIGHT;
        let to = g.pos + Vec3::Y * 1.15;
        let p = from.lerp(to, age);
        m.light(p, color, 3. * (1. - age), 2.6);
        for i in 0..8 {
            let (s, c) = (i as f32 * TAU / 8. + age * 4.).sin_cos();
            let tail = v(s, age * 1.8, c) * (1. - age) * 0.61;
            let tip = p + tail;
            m.beam(
                tip,
                tip + tail * 0.25,
                0.016,
                0.016,
                Mat::eye(color, 2.).alpha(1. - age),
            );
            m.glow(tip, 0.09, color, 1. - age);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        district::Solid,
        game::{Input, Phase},
    };
    use sapphire_math::Vec2;

    #[test]
    fn seeded_routes_have_four_distinct_reachable_weapons() {
        for id in 0..6 {
            let mut openers = [false; 6];
            for seed in 0..32 {
                let mut g = Game::at(seed, id, seed % 2 == 0);
                let drops = g.armory.cases.clone();
                place(&mut g);
                assert_eq!(g.armory.cases, drops);
                assert_eq!(drops.len(), 4);
                assert_eq!(g.armory.owned, [true, true, false, false, false, false]);
                openers[drops[0].gun as usize] = true;
                assert!(drops[0].pos.distance(g.pos) < 5. && drops[0].pos.x.abs() < REACH);
                assert_eq!(drops[2].pos.y, g.map.sites[1].y);
                for (i, &Case { pos, gun }) in drops.iter().enumerate() {
                    assert!((2..6).contains(&gun));
                    assert!(
                        drops[..i]
                            .iter()
                            .all(|c| c.gun != gun && c.pos.distance(pos) >= 16.)
                    );
                    assert!(
                        g.map
                            .sites
                            .iter()
                            .chain(&g.map.loot)
                            .chain(&g.map.traps)
                            .chain(&g.map.pads)
                            .chain(&g.map.drums)
                            .all(|q| pos.distance(*q) > 2.8)
                    );
                    let anchor = if i == 0 { g.pos } else { g.map.sites[i - 1] };
                    assert!(
                        walkable(&g.map, anchor, pos)
                            || g.map.pads.iter().any(|&a| walkable(&g.map, a, pos))
                    );
                    assert!(
                        g.map.clear(anchor + Vec3::Y, pos + Vec3::Y * HEIGHT)
                            || g.map
                                .pads
                                .iter()
                                .any(|&a| g.map.clear(a + Vec3::Y, pos + Vec3::Y * HEIGHT))
                    );
                }
            }
            assert_eq!(openers.iter().filter(|&&v| v).count(), 2);
        }
    }

    #[test]
    fn running_forward_collects_once_without_swapping_and_survives_travel() {
        let mut g = Game::new(82);
        g.enemies.clear();
        g.clips.fill(0);
        g.stocks.fill(0);
        let first = g.armory.cases[0];
        let mut events = 0;
        for _ in 0..45 {
            g.tick(Input {
                movement: Vec2::Y,
                ..Input::default()
            });
            events += g
                .events
                .iter()
                .filter(|&&e| {
                    e == Event::Pickup {
                        pos: first.pos,
                        health: false,
                    }
                })
                .count();
        }
        assert_eq!(events, 1);
        assert_eq!(g.armory.announced, Some(first.gun));
        assert_eq!(g.weapon_id(), 0);
        assert_eq!(g.armory.cases.len(), 3);
        let slot = first.gun as usize - 2;
        assert_eq!(g.clips[slot], LOAD[slot]);
        assert_eq!(g.stocks[slot], LOAD[slot]);
        g.phase = Phase::Upgrade;
        g.choose(0);
        assert!(g.armory.owned[first.gun as usize]);
        assert!(g.armory.cases.iter().all(|c| c.gun != first.gun));
        assert_eq!(g.armory.cases.len(), 3);
        assert_eq!(g.armory.announced, None);
        for case in g.armory.cases.clone() {
            g.pos = case.pos;
            collect(&mut g);
            assert_eq!(g.armory.announced, Some(case.gun));
            let slot = case.gun as usize - 2;
            assert_eq!(g.clips[slot], LOAD[slot]);
            assert_eq!(g.stocks[slot], LOAD[slot]);
        }
        assert_eq!(g.armory.owned, [true; 6]);
        place(&mut g);
        assert!(g.armory.cases.is_empty());
    }

    #[test]
    fn every_model_and_light_trail_draws_at_close_range() {
        let mut g = Game::new(38);
        let mut m = Mesh::default();
        for case in g.armory.cases.clone() {
            g.armory.cases = vec![case];
            g.pos = case.pos;
            for picked_up in [false, true] {
                if picked_up {
                    collect(&mut g);
                }
                m.clear(g.pos + v(0., 1.6, 4.), Vec3::X, Vec3::Y);
                draw(&mut m, &g, 1.);
                assert_eq!(m.lights.len(), 1);
                assert!(!m.vertices.is_empty() && !m.trans.is_empty());
                for vert in m.vertices.iter().chain(&m.trans) {
                    assert!(Vec3::from_array(vert.pos).distance(g.pos) < 2.);
                }
            }
            for _ in 0..200 {
                collect(&mut g);
            }
            assert_eq!(g.armory.announced, None);
        }
    }

    #[test]
    fn barrier_blocks_collection_even_within_reach() {
        let mut g = Game::new(7);
        let p = g.armory.cases[0].pos;
        g.pos = p + Vec3::Z * 1.4;
        g.map.add_extra(Solid {
            x: p.x,
            z: p.z + 0.7,
            w: 3.,
            d: 0.2,
            bottom: 0.,
            h: 3.,
        });
        collect(&mut g);
        assert_eq!(g.armory.cases.len(), 4);
        g.pos = p;
        collect(&mut g);
        assert_eq!(g.armory.cases.len(), 3);
    }
}
