//! Deterministic capture direction. Stage the cast on cut, then send the
//! same movement, reload, trigger and dodge inputs used by the live game.
use super::*;
use game::{Enemy, Event, Input as Pad};
use std::f32::consts::PI;
pub struct Shot {
    pub cam: CameraData,
    pub hud: bool,
    pub focus: f32,
    pub black: f32,
}
pub fn gate(_: f32) -> f32 {
    0.
}

fn crowd(g: &mut Game, x: f32, z: f32, lines: usize, rows: usize, cast: &[u8]) {
    for j in 0..rows {
        for i in 0..lines {
            let k = g.enemies.len();
            let pos = v(
                x + (i as f32 - (lines - 1) as f32 * 0.5) * 1.44 + (j as f32 * 2.).sin() * 0.47,
                0.,
                z - j as f32 * 1.68 - ((i * 13 + j * 7) % 5) as f32 * 0.29,
            );
            let pos = g.map.resolve(pos, 0.43);
            let mut e = Enemy::new(cast[(i + j * lines) % cast.len()], pos);
            e.yaw = (g.pos.x - pos.x).atan2(pos.z - g.pos.z);
            e.heading = (g.pos - pos).normalize_or_zero();
            e.id = k as u32 * 91;
            e.stride = k as f32;
            e.special = 1.6 + (k % 4) as f32 * 0.15;
            g.enemies.push(e)
        }
    }
}
fn rooftop(g: &Game) -> crate::district::Block {
    *g.map
        .blocks
        .iter()
        .filter(|b| {
            b.kind == 0
                && b.h > 6.
                && b.h < 15.
                && b.d > 9.
                && b.w > 7.
                && g.map.free(v(b.x, 0., b.z - b.d * 0.5 - 4.), 3.1)
        })
        .min_by_key(|b| (b.x.hypot(b.z - 41.) * 20.) as i32)
        .unwrap()
}

mod switchboard;
// Frame-locked edits. The bell, the answer, pursuit, the second call, hang up.
const CUTS: &[(u32, usize)] = &[
    (0, 1),
    (137, 0),
    (233, 47),
    (324, 3),
    (450, 48),
    (547, 49),
    (642, 50),
    (701, 7),
    (830, 8),
    (940, 11),
    (1016, 9),
    (1101, 52),
    (1172, 12),
    (1276, 10),
    (1360, 56),
    (1420, 13),
    (1525, 51),
    (1607, 55),
    (1677, 57),
    (1742, 54),
    (1812, 19),
    (2025, 53),
    (2094, 61),
    (2188, 58),
    (2249, 25),
    (2322, 23),
    (2417, 15),
    (2507, 40),
    (2553, 16),
    (2634, 44),
    (2674, 18),
    (2810, 62),
    (2885, 37),
    (2926, 42),
    (2970, 59),
    (3180, 20),
    (3468, 60),
];
fn sequence(f: u32) -> (usize, u32) {
    let index = CUTS.partition_point(|&(cut, _)| cut <= f) - 1;
    let (start, id) = CUTS[index];
    (id, f - start)
}
fn fraction(f: u32) -> f32 {
    let next = CUTS.partition_point(|&(cut, _)| cut <= f);
    let start = CUTS[next - 1].0;
    let end = CUTS.get(next).map_or(3600, |v| v.0);
    (f - start) as f32 / (end - start - 1) as f32
}
pub fn keepsake(m: &mut Mesh, q: f32) {
    let c = watch_pos();
    crate::relic::draw(m, c, 1.);
    m.light(c + v(-0.29, 0.39, -0.13), 0xffc289, 1.62, 1.12);
    m.light(c + v(0.32, 0.22, 0.26), 0x86b8cd, 0.97, 0.8);
    m.light(
        c + v(-0.15, 0.11, 0.45),
        0xed2013,
        0.68 + 0.42 * (q * 3.7).cos(),
        0.63,
    );
}
fn watch_pos() -> Vec3 {
    v(0.92, 0.018, 5.45)
}
fn cast(g: &mut Game, kind: u8, p: Vec3) {
    g.spawn(kind, p);
    let e = g.enemies.last_mut().unwrap();
    e.special = 8.;
    e.yaw = PI;
    e.heading = Vec3::Z;
}
pub fn stage(g: &mut Game, frame: u32) {
    let (i, _) = sequence(frame);
    let id = switchboard::casting(i)
        .map(|c| c.1)
        .unwrap_or_else(|| match i {
            61 => 2,
            62 => 0,
            _ => [
                0, 0, 0, 0, 0, 3, 3, 3, 3, 1, 5, 1, 0, 4, 2, 5, 0, 4, 0, 0, 0, 3, 4, 2, 1, 0, 0, 2,
                4, 3, 0, 1, 3, 4, 1, 1, 1, 5, 2, 3, 0, 5, 1, 2, 4, 3, 0,
            ][i],
        });
    *g = Game::at(727, id, false);
    g.armory.owned.fill(true);
    g.armory.cases.clear();
    g.clips = [24, 6, 34, 5];
    g.stocks = g.clips;
    g.spawn_cd = 99.;
    g.challenge_notice = 0.;
    g.enemies.clear();
    g.barrels.clear();
    g.pickups.clear();
    g.pos = v(0., 0., 8.5);
    g.terror = 0.55;
    g.time = 0.;
    g.variant = 0;
    g.pitch = 0.;
    g.yaw = 0.;
    match i {
        47..=60 => {
            g.pos = v(0., 0., -70.);
            cast(g, switchboard::casting(i).unwrap().0, v(0., 0., 1.5));
            g.terror = 0.56;
        }
        61 | 62 => {
            g.first_person = true;
            g.pos = v(0., 0., 8.);
            g.gun = if i == 61 { 2 } else { 0 };
            crowd(g, 0., 0., 6, 3, &[0, 1, 9, 11, 1, 0, 4, 0]);
            let kind = if i == 61 { 37 } else { 1 };
            cast(g, kind, v(0., 0., if i == 61 { 2.9 } else { 4.1 }));
            let r = g.enemies.last_mut().unwrap();
            r.id = 781;
            g.pitch = if i == 61 { -0.106 } else { -0.045 };
        }
        34..=46 => {
            g.pos = v(0., 0., -70.);
            let kind = [46, 46, 46, 43, 42, 39, 37, 38, 41, 35, 44, 40, 45][i - 34];
            cast(g, kind, v(0., 0., 1.5));
            g.enemies[0].yaw = if i == 34 { 0. } else { PI };
            g.terror = if i < 37 { 0.48 } else { 0.68 };
        }
        21 | 22 | 23 | 26..=33 => {
            let kind = match i {
                21 => 26,
                22 => 27,
                23 | 26 => 25,
                27 => 28,
                28 => 29,
                29 => 30,
                _ => i as u8 + 1,
            };
            cast(g, kind, v(0., 0., 1.5));
            g.terror = 0.71;
        }
        24 | 25 => {
            cast(g, if i == 24 { 26 } else { 25 }, v(0.40, 0., 1.75));
            g.enemies[0].special = 0.;
            if i == 25 {
                g.enemies[0].pos.y = 1.6;
            }
            g.gun = 3;
            g.pitch = if i == 24 { -0.04 } else { 0.2 };
        }
        4 => cast(g, 21, v(1.26, 0., 1.94)),
        5 => crowd(g, 0., -2., 9, 4, &[1, 0, 9, 12, 11, 7, 10, 8, 0, 6, 5, 0]),
        6 => cast(g, 11, v(0., 0., 0.)),
        7 | 8 => {
            g.pos.z = 7.;
            g.first_person = i == 8;
            crowd(g, 0.47, 1.65, 5, 4, &[0, 7, 0, 1, 4, 9, 0, 12, 1, 0, 3]);
            g.aim = if i == 8 { 1. } else { 0. };
        }
        9 | 11 => {
            g.pos = v(0., 0., 11.4);
            crowd(g, 0., 15.3, 4, 2, &[1, 20, 1, 9, 1, 9, 0, 0]);
            for _ in 0..if i == 9 { 18 } else { 32 } {
                g.tick(Pad {
                    movement: Vec2::Y,
                    ..Default::default()
                });
            }
        }
        10 => {
            g.gun = 2;
            g.aim = 1.;
            crowd(g, 0.48, 0.4, 7, 4, &[0, 12, 0, 6, 9, 1, 7, 1, 10, 8, 0]);
        }
        12 => {
            let b = rooftop(g);
            g.pos = b.top() + v(0., 0., -b.d * 0.5 + 6.4);
            for j in [-1.4, 0., 1.5] {
                g.spawn(20, g.pos + v(j, 0., 2.9));
            }
            for _ in 0..18 {
                g.tick(Pad {
                    movement: Vec2::Y,
                    ..Default::default()
                });
            }
        }
        13 => {
            g.pos.z = 7.;
            g.gun = 5;
            g.aim = 1.;
            g.pitch = -0.103;
            crowd(g, 0., -4.9, 7, 3, &[1, 0, 7, 0, 5, 10, 0, 0, 4, 0, 12]);
            g.barrels
                .extend([v(0.46, 0., -2.9), v(-3.1, 0., -5.9), v(3.15, 0., -6.1)]);
        }
        14 | 15 | 17 => {
            g.phase = Phase::Boss;
            g.gun = if i == 15 { 4 } else { 0 };
            g.aim = if i == 15 { 1. } else { 0. };
            for k in &mut g.kiosks {
                k.progress = 1.;
            }
            cast(
                g,
                game::boss_kind(id),
                v(0.47, 0., if i == 17 { 3. } else { -2.9 }),
            );
            g.enemies[0].special = if i == 14 { 0.77 } else { 0.14 };
            crowd(g, 0., -9.5, 7, 2, &[0, 9, 10, 0, 6, 0, 12, 11]);
        }
        16 => {
            g.pos.z = 6.;
            crowd(g, 0.4, 2.2, 5, 3, &[1, 0, 1, 11, 5, 0, 10, 20, 0, 0]);
            g.charge = 100;
        }
        18 => {
            g.aim = 1.;
            cast(g, 0, v(0.46, 0., 4.45));
            g.pitch = -0.006;
            g.enemies[0].id = 21;
        }
        19 => {
            cast(g, 31, v(-0.25, -0.94, 10.68));
            g.enemies[0].yaw = 0.;
            g.enemies[0].id = 7;
        }
        _ => {}
    }
    g.events.clear();
}
fn track(g: &Game) -> Vec2 {
    let eye = g.pos + Vec3::Y * 1.6;
    let best = g
        .enemies
        .iter()
        .filter(|e| e.dead == 0. && (e.pos - g.pos).dot(g.forward()) > 0.05)
        .min_by(|a, b| {
            let weight = |e: &Enemy| {
                let d = e.head_center() - eye;
                (1. - d.normalize_or_zero().dot(g.forward())) * 13. + d.length() * 0.37
                    - if e.is_boss() { 4. } else { 0. }
            };
            weight(a).total_cmp(&weight(b))
        });
    let Some(e) = best else { return Vec2::ZERO };
    let d = e.head_center() - eye;
    let len = d.x.hypot(d.z);
    let side = if g.first_person {
        0.
    } else {
        0.62 - 0.16 * g.aim
    };
    let yaw = d.x.atan2(-d.z) - (side / len.max(side)).asin();
    let delta = (yaw - g.yaw + PI).rem_euclid(2. * PI) - PI;
    let pitch = d.y.atan2((len * len - side * side).max(0.2).sqrt());
    Vec2::new(delta, pitch - g.pitch).clamp_length_max(0.064)
}

pub fn tick(g: &mut Game, fx: &mut effects::Effects, f: u32) {
    let (i, n) = sequence(f);
    if n == 0 {
        stage(g, f);
        *fx = Default::default();
    }
    g.events.clear();
    let t = n as f32 / 60.;
    let mut p = Pad::default();
    match i {
        47..=60 => {
            g.time += game::DT;
            switchboard::perform(g, i, fraction(f));
            return;
        }
        61 | 62 => {
            p.look = track(g).clamp_length_max(0.016);
            p.aim = i == 61 && n >= 19;
            p.fire = n >= if i == 61 { 6 } else { 22 };
            p.movement = if i == 61 {
                Vec2::new(-0.64, -0.18)
            } else {
                Vec2::new(0., -0.32)
            };
        }
        34..=46 => {
            g.time += game::DT;
            let e = &mut g.enemies[0];
            let old = e.pos;
            match i {
                34 => e.yaw = 0.,
                35 => e.attack = 0.31 * smooth((t - 0.59) * 1.07),
                36 => e.attack = 0.31 + 0.27 * smooth(t * 1.61),
                37 => e.attack = 0.58 * smooth((t - 0.23) * 1.42),
                38 => e.attack = 0.57 * smooth(t * 0.91),
                39 => e.yaw = PI + 0.16 - 0.19 * smooth(t * 1.6),
                40 | 44 => {
                    e.pos.z += game::DT * (0.77 + 3.25 * smooth(t * 1.14));
                    crate::gait::Locomotion::advance(e, old, game::DT);
                    e.attack = 0.56 * smooth(t);
                }
                41 => e.yaw = PI - 0.5 + 0.48 * smooth(t),
                42 => e.attack = 0.603 * smooth(t * 0.65),
                43 => {
                    e.pos.y = 0.42 + 0.16 * t;
                    e.attack = 0.45 * smooth(t);
                }
                45 => e.yaw = PI + 0.19 - 0.23 * smooth(t),
                _ => e.attack = 0.53 * smooth(t * 1.77),
            }
            return;
        }
        21 | 22 | 23 | 26..=33 => {
            g.time += game::DT;
            let e = &mut g.enemies[0];
            match i {
                30 => {
                    e.yaw = PI + 0.46 * (1. - smooth(t * 0.72));
                    e.attack = 0.59 * smooth(t * 0.39);
                }
                31 => {
                    e.pos.y = 0.35 + 0.33 * t;
                    e.attack = 0.67 * smooth(t);
                }
                32 => {
                    let old = e.pos;
                    e.pos.z += game::DT * (1.2 + 4.2 * t);
                    crate::gait::Locomotion::advance(e, old, game::DT);
                    e.attack = 0.66 * smooth(t);
                }
                33 => {
                    e.yaw = PI - 0.53 + 0.53 * smooth(t * 1.24);
                    e.attack = 0.70 * smooth(t * 0.94);
                }
                21 => {
                    e.yaw = PI + 0.27 - 0.27 * smooth(t * 1.33);
                    e.attack = 0.48 * smooth(t * 0.94);
                }
                22 => {
                    let old = e.pos;
                    e.yaw = PI - 0.85;
                    e.pos += v(0.75, 0., 0.66) * game::DT * (0.56 + 2.25 * smooth(t));
                    crate::gait::Locomotion::advance(e, old, game::DT);
                    e.attack = 0.59 * smooth(t * 0.69);
                }
                23 => {
                    e.pos.y = 2.24 - 1.78 * smooth(0.55 * t);
                    e.attack = 0.70 * smooth(t * 0.76);
                }
                26 => {
                    e.attack = 0.14 + 0.56 * smooth(t * 0.68);
                    e.yaw = PI + 0.16 - 0.16 * smooth(t);
                }
                27 => {
                    e.yaw = PI - 0.61 + 0.61 * smooth((t - 0.46) * 1.37);
                    e.attack = 0.48 * smooth((t - 0.9) * 0.82);
                }
                28 => {
                    e.attack = 0.68 * smooth(t * 0.62);
                }
                _ => {
                    e.attack = 0.72 * smooth(t * 0.58);
                }
            }
            return;
        }
        24 | 25 => {
            p.movement = if n > 31 {
                if i == 24 { Vec2::X } else { -Vec2::X }
            } else {
                Vec2::ZERO
            };
            p.dash = n == 35;
            p.look = if n > 32 {
                Vec2::new(if i == 24 { -0.018 } else { 0.018 }, 0.)
            } else {
                Vec2::ZERO
            };
        }
        0..=3 | 5..=7 | 19..=20 => {
            g.time += game::DT;
            if i == 3 {
                g.yaw = 0.16 * smooth((t - 1.08) * 1.16);
            }
            if i == 6 {
                let e = &mut g.enemies[0];
                e.yaw = PI - 0.57 + 0.59 * smooth((t - 0.82) * 2.27);
                e.attack = 0.53 * smooth((t - 1.38) * 1.72);
            }
            if i == 7 {
                g.aim = smooth((t - 1.) * 1.75);
            }
            if i == 19 {
                g.yaw = -0.21 * smooth((t - 1.68) * 1.3);
                g.pitch = -0.124 * (1. - smooth((t - 0.51) * 0.9));
                let e = &mut g.enemies[0];
                let creep = smooth((t - 1.43) * 0.76);
                e.pos.x = -0.25 - 0.43 * creep;
                e.pos.y = -0.94 + 1.395 * creep;
                e.pos.z = 10.68 - 0.71 * creep;
                e.attack = 0.16 * smooth((t - 2.86) * 1.69);
                e.yaw = 0.72 - 0.55 * smooth((t - 1.36) * 0.88);
            }
            return;
        }
        4 => {
            g.time += game::DT;
            let e = &mut g.enemies[0];
            let old = e.pos;
            e.pos.z += game::DT * (0.16 + 3.1 * smooth((t - 1.29) * 1.05));
            crate::gait::Locomotion::advance(e, old, game::DT);
            return;
        }
        8 => {
            p.fire = n == 7 || n == 55;
            p.aim = true;
            p.look = if n < 8 { track(g) } else { Vec2::ZERO };
        }
        9 | 11 => {
            p.movement = Vec2::Y;
        }
        18 => {
            p.aim = true;
            p.fire = n == 18;
        }
        10 | 15 => {
            p.aim = true;
            p.look = track(g).clamp_length_max(0.027);
            p.fire = n >= 3;
            p.movement = Vec2::new(if i == 15 { -0.52 } else { 0.23 }, -0.35);
        }
        12 => {
            p.movement = Vec2::Y;
            p.jump = (20..29).contains(&n);
        }
        13 => {
            p.aim = true;
            p.fire = n == 10;
        }
        16 => {
            p.movement = Vec2::Y;
            p.burst = n == 16;
        }
        _ => {}
    }
    g.tick(p);
    g.terror = g.terror.min(0.54);
    if (i == 14 || i == 17) && n == 2 {
        g.events.push(Event::Boss {
            pos: g.enemies[0].pos,
        });
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
pub fn light(m: &mut Mesh, g: &Game, f: u32) {
    let (i, n) = sequence(f);
    let q = n as f32 / 60.;
    let p = g.pos;
    let pulse = 0.5 + 0.5 * (q * 4.25).cos();
    match i {
        0 => keepsake(m, q),
        34..=60 => {
            let e = &g.enemies[0];
            let c = if i == 34 {
                e.pos + v(0., 0.97 + q * 0.13, 0.15)
            } else {
                e.head_center()
            };
            let cold = if i == 34 || i == 35 {
                0x86b9ce
            } else {
                0xb6d3e3
            };
            let light = match i {
                34 => 1.95,
                35 => 1.07,
                37 => 1.45,
                48 | 49 | 51 | 52 | 56 | 58 => 2.61,
                _ => 1.62,
            };
            m.light(c + v(-0.64, 0.22, 0.91), cold, light, 2.52);
            m.light(
                c + v(0.81, 0.44, -0.85),
                0xff3016,
                3.28 + 0.64 * pulse,
                3.52,
            );
            m.light(c + v(-1.1, 0.82, -1.6), 0x97daf0, 1.91, 4.6);
            if i == 35 {
                m.light(e.pos + v(0.86, 1.6, 1.4), 0xffbd83, 3.6, 3.7);
                m.light(e.pos + v(1., 1.5, -2.), 0xc21c11, 4.4, 6.8);
            }
            if (47..=60).contains(&i) {
                // A practical under the platform edge and red rim to separate
                // dark limbs and cables from the wet background.
                m.light(e.pos + v(-0.24, 0.35, 1.53), 0x86b3c5, 2.05, 3.42);
                m.light(e.pos + v(-1.23, 1.83, -1.06), 0xb91610, 4.74, 3.9);
            }
            if i != 35 {
                m.light(c + v(0.36, -0.31, 1.3), 0xffb997, light * 0.78, 2.46);
            }
        }
        21..=33 => {
            let e = &g.enemies[0];
            let head = e.head_center();
            if i != 28 {
                m.light(head + v(-0.56, 0.19, 1.31), 0xd6c1bc, 2.27, 3.35);
            }
            if i == 24 || i == 25 {
                m.light(p + v(-0.6, 2., -0.5), 0xe02315, 3., 2.85);
            }
            if i == 31 {
                m.light(head + v(0., -1.7, -0.25), 0x5eecff, 4.1, 3.25);
            }
            m.light(head + v(-1.14, 0.63, 1.38), 0xb6d1de, 1.26, 3.7);
            m.light(
                head + v(1.31, 0.32, -1.02),
                0xff2b18,
                4.85 + pulse * 1.8,
                4.55,
            );
            m.light(
                head + v(0.6, -0.46, 0.94),
                0xf7b091,
                0.84 + pulse * 0.53,
                2.14,
            );
            m.light(e.pos + v(-1., 1.09, -1.55), 0xa4dcdb, 1.57, 4.6);
        }
        2..=4 | 7 | 19 => {
            let flash = if i == 19 {
                smooth((q - 2.) * 1.3)
            } else {
                pulse
            };
            m.light(p + v(-1.2, 1.82, -0.76), 0x9dc9da, 0.92, 2.4);
            m.light(p + v(1.28, 1.72, 0.81), 0xf92212, 1.9 + flash * 4.8, 3.2);
            if i == 19 {
                m.light(p + v(-1.3, 2.23, 1.06), 0xff783b, 1.4 * flash, 2.55);
                m.light(p + v(-1.25, 1.64, 0.56), 0xea5137, flash * 1.12, 1.3);
            }
        }
        5 => {
            m.light(v(0., 1.4, 0.), 0xfdc3a8, 0.75, 4.);
        }
        6 | 14 | 17 => {
            let e = g.enemies[0].pos;
            m.light(e + v(-1.08, 2.34, 0.82), 0xb7ddea, 1.4, 3.);
            m.light(e + v(1.7, 1.48, 0.), 0xef2e21, 2.9 + pulse, 3.);
        }
        18 => {
            let c = g.enemies[0].pos + Vec3::Y;
            m.light(c + v(-0.96, 0.58, 1.), 0xb2eaff, 1.45, 3.6);
            m.light(c + v(0.95, 0.7, -0.9), 0xeb1517, 4.6, 3.9);
        }
        9 | 11 | 12 | 16 => {
            m.light(p + v(-1.12, 1.51, -1.8), 0x9ac9da, 1.83, 3.94);
            m.light(p + v(0.64, 1.68, 1.98), 0xeb2317, 3.22, 4.6);
            m.light(p + v(-1., 2., 0.8), 0xf64225, 2.2, 3.);
        }
        _ => {}
    }
}
pub fn shot(mode: Mode, g: &Game, t: f32, aspect: f32) -> Shot {
    let p = g.pos;
    let hero = p + Vec3::Y * 1.566;
    let lens = |eye: Vec3, at: Vec3, fov: f32, dof: bool, bank: f32| Shot {
        cam: CameraData::look_at(
            eye,
            at,
            v(bank, 1., 0.).normalize(),
            fov.to_radians(),
            aspect,
            0.045,
        ),
        focus: if dof { eye.distance(at) } else { 0. },
        hud: false,
        black: 0.,
    };
    let play = |hud: bool| {
        let eye = g.camera();
        if g.first_person {
            let zoom = smooth(g.aim);
            let fov = 68. - zoom * if g.weapon_id() == 3 { 42. } else { 22. }
                + if g.haunt.reduced {
                    0.
                } else {
                    5. * g.movement.stance + 1.8 * g.movement.sprint * (1. - zoom)
                };
            return Shot {
                cam: CameraData::look_at(
                    eye,
                    eye + g.forward(),
                    Vec3::Y,
                    fov.to_radians(),
                    aspect,
                    0.035,
                ),
                hud,
                focus: 0.,
                black: 0.,
            };
        }
        let shake = g.recoil
            * g.recoil
            * [0.012, 0.003, 0.0025, 0.008, 0.002, 0.014][g.weapon_id() as usize];
        let target = eye + g.forward() + v(shake * (g.time * 67.).sin(), shake, 0.);
        let mut out = lens(
            eye,
            target,
            57. - g.aim * (if g.weapon_id() == 3 { 34. } else { 13. })
                + g.dash * 11.
                + g.recoil * 1.5,
            false,
            0.012 * g.hurt,
        );
        out.hud = hud;
        out
    };
    let boss = |a: f32| {
        if let Some(b) = g.boss() {
            let toward = (p - b.pos).normalize_or_zero();
            let side = toward.cross(Vec3::Y);
            let eye = b.pos
                + toward * (4.75 - a * 0.7)
                + side * (1.64 - a * 0.82)
                + Vec3::Y * (0.5 + a * 0.32);
            lens(
                eye,
                b.pos + Vec3::Y * (1.7 + a * 0.32),
                45. - 4. * a,
                true,
                0.07,
            )
        } else {
            play(false)
        }
    };
    let watch = |q: f32| {
        lens(
            watch_pos() + v(0.11 - q * 0.046, 0.762 - q * 0.041, 0.411 - q * 0.026),
            watch_pos() + v(-0.008 + 0.011 * q, 0.021, 0.012),
            40. - q * 1.3,
            true,
            0.04,
        )
    };
    match mode {
        Mode::Intro | Mode::Depart => crate::story::shot(mode, g, t, aspect),
        Mode::Boss => boss(t),
        Mode::Death => {
            let q = t.min(4.);
            let mut s = lens(
                p + v(-1. - q * 0.3, 2.6 + q * 1.8, 2.),
                p + Vec3::Y * 0.9,
                47.,
                true,
                0.18,
            );
            s.black = 0.24;
            s
        }

        Mode::Film => {
            let frame = (t * 60.).round() as u32;
            let (i, n) = sequence(frame);
            let q = n as f32 / 60.;
            let forward = g.forward();
            let side = v(g.yaw.cos(), 0., g.yaw.sin());
            let shoulder = |x: f32, y: f32, d: f32, fov: f32, bank: f32| {
                let at = p + Vec3::Y * 1.54 + side * 0.44 + forward * 7.;
                lens(
                    p + side * x + Vec3::Y * y - forward * d,
                    at,
                    fov,
                    false,
                    bank,
                )
            };
            let threat = || g.enemies[0].pos;
            let mut s = match i {
                0 => watch(q),
                47..=60 => switchboard::lens(g, i, fraction(frame), aspect),
                61 | 62 | 8 => play(false),
                18 => {
                    let down = smooth((q - 0.45) * 1.14);
                    let c = threat();
                    let eye = v(-2.03 - 0.48 * q, 1.24 - 0.71 * down, 5.18 - 1.36 * q);
                    let aim = c + v(0., 1.35 - 1.03 * down, -0.15 * down);
                    lens(eye, aim, 38., true, -0.03 + down * 0.07)
                }
                34..=46 => {
                    let base = threat();
                    let face = g.enemies[0].head_center();
                    let frame = |eye: Vec3, target: Vec3, angle, bank| {
                        lens(base + eye, base + target, angle, true, bank)
                    };
                    match i {
                        34 => frame(
                            v(-0.14 + 0.09 * q, 0.78 + 0.18 * q, 1.12 - 0.086 * q),
                            v(0., 0.85 + 0.18 * q, 0.16),
                            27.,
                            -0.14 + 0.04 * q,
                        ),
                        35 => frame(
                            v(0.42 - q * 0.21, 1.12, 6.44 - 0.67 * q),
                            v(-0.17, 1.32, 0.23),
                            29.,
                            -0.014,
                        ),
                        36 => {
                            let q = q.min(1.);
                            let t = smooth((q - 0.42) * 2.);
                            frame(
                                v(-0.69 + 0.14 * q, 2.04, 1.38 - 0.27 * t),
                                v(-0.565, 1.965, 0.43),
                                31.,
                                0.1 - 0.21 * t,
                            )
                        }
                        37 => {
                            let t = smooth(q * 1.52);
                            let snap = smooth((q - 0.41) * 3.6);
                            frame(
                                v(
                                    0.39 - 0.44 * t,
                                    0.91 + 0.34 * t,
                                    3.66 - 1.47 * t - 0.32 * snap,
                                ),
                                v(0., 1.43 - 0.19 * smooth((q - 0.22) * 1.61), 0.37),
                                34.,
                                -0.048 + 0.21 * snap,
                            )
                        }
                        38 => frame(
                            v(-0.57 + 0.61 * q, 0.17, 3.48 - q * 0.98),
                            v(0., 0.47, 1.18),
                            26.,
                            -0.07,
                        ),
                        39 => frame(
                            v(0.33 - 0.5 * q, 1.31 + 0.26 * q, 3.39 - 0.87 * q),
                            v(0., 1.55 + q * 0.1, 0.94),
                            28.,
                            0.034,
                        ),
                        40 => frame(
                            v(-0.56 + q * 0.49, 0.56 + 0.27 * q, 4.89 - q * 1.14),
                            v(0., 1.09, 1.28),
                            28.,
                            0.088 - 0.12 * q,
                        ),
                        41 => lens(
                            face + v(0.74 - 0.86 * q, 0.09 + q * 0.13, 2.75 - 0.89 * q),
                            face + v(0., 0., 0.25),
                            31.,
                            true,
                            0.082,
                        ),
                        42 => frame(
                            v(-0.47 + 0.31 * q, 0.48 + 0.17 * q, 4.04 - 0.94 * q),
                            v(0., 0.91 + 0.11 * q, 1.42),
                            30.,
                            -0.11 + 0.084 * q,
                        ),
                        43 => frame(
                            v(-0.24 + q * 0.63, 1.27 + 0.46 * q, 3.91 - 1.97 * q),
                            v(0.71, 1.59, 0.06),
                            29.,
                            0.04 - 0.16 * q,
                        ),
                        44 => frame(
                            v(0.68 - 0.91 * q, 0.29, 3.64 - q * 1.48),
                            v(0., 0.34, 0.84),
                            26.,
                            0.026,
                        ),
                        45 => frame(
                            v(-0.78 + q * 0.59, 0.85, 3.68 - q * 1.18),
                            v(0., 0.84, 1.17),
                            31.,
                            0.038,
                        ),
                        _ => frame(
                            v(-0.65 + q * 0.66, 0.39, 4.16 - q * 1.23),
                            v(0., 0.68, 0.92),
                            31.,
                            0.065,
                        ),
                    }
                }
                30 => lens(
                    threat() + v(-0.91 + q * 0.33, 0.96 + q * 0.12, 4.85 - 0.94 * q),
                    threat() + v(0., 1.14, 0.62),
                    25.,
                    true,
                    0.012,
                ),
                31 => lens(
                    threat() + v(0.75 - q * 0.5, 0.76 + q * 0.42, 4.82 - q * 1.69),
                    threat() + v(0., 1.57, 0.56),
                    35.,
                    true,
                    0.04,
                ),
                32 => lens(
                    threat() + v(-0.8 + 0.76 * q, 0.28, 3.53 - q * 1.34),
                    threat() + v(0., 0.61, 0.81),
                    31.,
                    true,
                    -0.03,
                ),
                33 => lens(
                    threat() + v(0.54 - q * 0.49, 1.43 + q * 0.28, 4.37 - q * 1.85),
                    threat() + v(0., 1.91, 0.69),
                    32.,
                    true,
                    0.04,
                ),
                21 => lens(
                    threat() + v(-0.72 + q * 0.42, 1.02 + q * 0.23, 2.61 - q * 0.39),
                    threat() + v(0., 1.34, 0.65),
                    31.,
                    true,
                    -0.057,
                ),
                22 => lens(
                    threat() + v(0.22 + q * 0.92, 0.65 + q * 0.32, 5.36 - q * 0.86),
                    threat() + v(-0.88 + 0.66 * q, 1.29, -0.27),
                    32.,
                    true,
                    0.044,
                ),
                23 => lens(
                    v(0.87 - q * 0.52, 0.39 + 0.21 * q, 7.23 - q * 0.67),
                    threat() + v(0., 2.11, 0.),
                    42.,
                    false,
                    0.026,
                ),
                24 | 25 => lens(
                    p + v(if i == 24 { -0.66 } else { 0.85 }, 1.44, 2.67),
                    threat().lerp(p + Vec3::Y * 1.61, 0.48) + Vec3::Y * 0.76,
                    44.,
                    false,
                    -0.05,
                ),
                26 => lens(
                    threat() + v(-0.36 + q * 0.25, 2.19 + q * 0.21, 3. - q * 0.83),
                    threat() + v(0., 2.52, 0.44),
                    29.,
                    true,
                    -0.032,
                ),
                27 => lens(
                    threat() + v(0.75 - q * 0.31, 1.57 + q * 0.22, 5.36 - q * 0.89),
                    threat() + v(0., 2.31, 0.92),
                    33.,
                    true,
                    0.015,
                ),
                28 => lens(
                    threat() + v(-0.32 + q * 0.2, 0.73 + q * 0.1, 3.4 - q * 0.76),
                    threat() + v(0., 1., 0.44),
                    33.,
                    true,
                    0.,
                ),
                29 => lens(
                    threat() + v(-0.89 + q * 0.47, 1.38 + q * 0.46, 5.83 - q * 1.32),
                    threat() + v(0., 2.13 + q * 0.19, 0.36),
                    37.,
                    true,
                    -0.034,
                ),
                1 => lens(
                    v(-31. + q * 1.8, 9.8 + q * 0.23, -11.4),
                    v(-26. + q * 0.5, 10.82, -20.),
                    22.,
                    true,
                    0.,
                ),
                2 => lens(
                    p + v(-1.52 + q * 0.3, 0.36 + 0.2 * q, 5.35 - 0.65 * q),
                    p + v(0.72, 1.34, -1.),
                    36.,
                    false,
                    0.,
                ),
                3 => lens(
                    p + v(-1.18 + q * 0.28, 1.49 + 0.05 * q, -0.57 - q * 0.17),
                    hero + v(0.045, 0.033, -0.132),
                    17.,
                    true,
                    -0.035,
                ),
                4 => lens(
                    p + v(0.39 + q * 0.095, 1.43, 1.1),
                    p + v(0.65, 1.51, -2.6),
                    34.,
                    false,
                    0.,
                ),
                5 => lens(
                    v(-1.6 + q * 0.85, 1.05, 6. - q * 1.39),
                    v(0., 1.35, -2.),
                    23.,
                    true,
                    -0.035,
                ),
                6 => lens(
                    threat() + v(0.29 - 0.128 * q, 1.45, 1.6 - q * 0.216),
                    g.enemies[0].head_center(),
                    22.,
                    true,
                    -0.08,
                ),
                7 => lens(
                    p + v(0.83 - 0.12 * q, 1.31 + 0.11 * q, -1.39),
                    p + v(0.09, 1.52, -0.29),
                    23.,
                    true,
                    0.025,
                ),

                9 => lens(
                    p + v(3.34, 0.38 + q * 0.43, -2.13 + q * 1.54),
                    p + v(0., 0.98, 0.18),
                    34.,
                    false,
                    0.04,
                ),
                10 => shoulder(1.24, 1.33, 1.68, 34., 0.034),
                11 => lens(
                    p + v(-0.81 + q * 0.65, 0.23 + q * 0.56, -4.46 + q * 0.9),
                    p + v(0., 0.95, 0.),
                    31.,
                    false,
                    -0.067,
                ),
                12 => lens(
                    p + v(-2.26, 1.17 + q * 0.66, 3.48),
                    p + v(0.2, 0.57, -0.9),
                    45.,
                    false,
                    -0.041,
                ),
                13 => shoulder(1.27, 1.18, 1.8 + q * 0.6, 38., -0.042),
                14 => lens(
                    threat() + v(-1.67 + q * 1.45, 1.1 + q * 0.32, 4.61 - q * 0.98),
                    threat() + Vec3::Y * 2.28,
                    38.,
                    true,
                    0.055,
                ),
                15 => shoulder(1.16, 1.34, 1.56, 35., -0.05),
                16 => lens(
                    p + v(-2., 1.29 + q * 1.34, 3.8),
                    p + v(0., 1., -1.),
                    44.,
                    false,
                    0.07,
                ),
                17 => lens(
                    threat() + v(1.26 - q, 1.08, 4. - q),
                    threat() + Vec3::Y * 2.4,
                    43.,
                    true,
                    -0.045,
                ),

                19 => {
                    let eye = p + v(0.21 - q * 0.09, 1.54, -1.12 + q * 0.04);
                    let mut s = lens(eye, hero + v(-0.134, 0.009, -0.12), 21.5, true, 0.);
                    s.focus += (eye.distance(g.enemies[0].head_center()) - s.focus)
                        * smooth((q - 2.1) * 1.46);
                    s
                }
                _ => lens(v(0., 1., 3.), v(0., 3., -12.), 35., false, 0.),
            };
            s.black = match i {
                1 => 1. - smooth(q * 1.36),
                7 => 1. - smooth((q - 0.22) * 3.),
                50 => smooth((q - 0.78) * 7.),
                59 => 1. - smooth(q * 2.2) + smooth((q - 3.12) * 4.),
                60 => 1. - smooth((q - 0.44) * 6.5) + smooth((q - 1.53) * 10.),
                19 => 1. - smooth(q * 2.65) + smooth((q - 3.5) * 5.9),
                20 => 2.,
                34 => 1. - smooth(q * 1.61) * 0.92,
                35 => 0.11,
                36 => smooth((q - 0.86) * 11.),

                _ => 0.,
            };
            s
        }
        _ => play(mode == Mode::Play),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trailer_camera_path() {
        let mut g = Game::new(727);
        stage(&mut g, 0);
        let mut effects = effects::Effects::default();
        let mut regions = 0u8;
        let mut bad = Vec::new();
        for tick_index in 0..3600 {
            if tick_index > 0 {
                tick(&mut g, &mut effects, tick_index);
            }
            let shot = shot(Mode::Film, &g, tick_index as f32 / 60., 2.39);
            regions |= 1 << g.map.id;
            let p = shot.cam.position;
            let near = |b: Vec3, r: f32, h: f32| {
                (p - b).with_y(0.).length() < r && p.y >= b.y && p.y < b.y + h
            };
            let reason = if !p.is_finite()
                || p.y < 0.045
                || g.map.resolve_tall(p, 0.06, 0.06).distance(p) > 0.02
            {
                "building"
            } else if g.barrels.iter().any(|&b| near(b, 0.49, 1.25)) {
                "barrel"
            } else if g.kiosks.iter().any(|k| near(k.pos, 0.54, 1.5)) {
                "terminal"
            } else if g
                .enemies
                .iter()
                .any(|e| e.dead == 0. && near(e.pos, e.radius(), e.head_center().y - e.pos.y))
            {
                "cast"
            } else {
                continue;
            };
            bad.push((tick_index, reason));
        }
        assert_eq!(regions, 63);
        assert!(
            bad.is_empty(),
            "{:?}",
            bad.iter().step_by(6).collect::<Vec<_>>()
        );
    }
}

// The collision radius of a creature excludes hair, props and extended arms.
// Check the actual posed triangle soup at each final cut and throughout the
// camera move. A conservative sphere about the eye encloses the near plane.
#[cfg(test)]
#[test]
#[ignore = "real-time camera and animation sweep"]
fn projected_cast_clearance() {
    let mut g = Game::new(727);
    let mut effects = effects::Effects::default();
    let mut mesh = Mesh::default();
    let mut faults = Vec::new();
    let mut took_hit = false;
    for frame in 0..3600 {
        tick(&mut g, &mut effects, frame);
        let (id, _) = sequence(frame);
        if id == 20 {
            continue;
        }
        if id == 18 {
            took_hit |= g.enemies[0].dead > 1.50;
        }
        let t = frame as f32 / 60.;
        let lens = shot(Mode::Film, &g, t, 2304. / 964.);
        if lens.black >= 1. {
            continue;
        }
        scene::draw(&mut mesh, &g, &effects, &lens.cam, t, 0.);
        let view = lens.cam.view;
        let eye = lens.cam.position;
        let mut distance2 = f32::INFINITY;
        for tri in mesh.vertices.as_chunks::<3>().0 {
            let a = Vec3::from_array(tri[0].pos);
            let b = Vec3::from_array(tri[1].pos);
            let c = Vec3::from_array(tri[2].pos);
            let nearest = eye.clamp(a.min(b).min(c), a.max(b).max(c));
            if nearest.distance_squared(eye) > 0.0225 {
                continue;
            }
            if [a, b, c].iter().all(|p| view.transform_point3(*p).z >= 0.) {
                continue;
            }
            distance2 = distance2.min(nearest.distance_squared(eye));
        }
        if distance2 < 0.010 {
            faults.push((frame, id, distance2.sqrt()));
        }
    }
    assert!(
        faults.is_empty(),
        "{} near-plane risks. {:?}",
        faults.len(),
        faults.iter().take(16).collect::<Vec<_>>()
    );
    assert!(took_hit, "the fatal shot missed");
}
