//! The carriage set lives above the world, out of reach of district geometry.
//! Camera and cast share one cut list, sampled from absolute session time.
use crate::{CameraData, Game, Mesh, Mode, Vec3, director::Shot, geo::Mat, hero, infected, v};
use sapphire_math::Quat;
use std::f32::consts::PI;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

const DECK: Vec3 = v(0., 80., 0.);
const BLUE: u32 = 0x88e8ff;
const RED: u32 = 0xff291b;
const GOLD: u32 = 0xffb35d;
const DARK: Mat = Mat::new(0x121723);
const IRON: Mat = Mat::metal(0x354053);
const BRASS: Mat = Mat::metal(0xd2934a);
const STEEL: Mat = Mat::metal(0x8d9bad);
const PAINT: Mat = Mat::new(0x607080);

#[derive(Copy, Clone, PartialEq)]
enum Set {
    Speaker,
    Rails,
    Driver,
    Officer,
    Sisters,
    Watch,
    Signal,
    Gate,
    Hand,
    Crowd,
    Split,
}

fn cut(mode: Mode, n: u32, t: f32) -> (Set, f32) {
    use Set::*;
    let cuts: &[(f32, Set)] = if mode == Mode::Intro {
        &[(0., Speaker), (3., Rails), (6., Driver), (9.2, Officer)]
    } else {
        match n {
            1 => &[(0., Driver), (3.18, Signal), (6.35, Officer)],
            2 => &[(0., Watch), (3.4, Driver), (6.92, Gate)],
            3 => &[(0., Officer), (3.17, Gate), (6.55, Hand)],
            4 => &[(0., Driver), (3.04, Hand), (6.82, Crowd)],
            5 => &[(0., Rails), (3.3, Officer), (6.84, Driver)],
            6 => &[(0., Gate), (3.1, Hand), (6.6, Split), (10.26, Sisters)],
            _ => &[(0., Rails), (3.36, Sisters)],
        }
    };
    let &(start, set) = cuts
        .iter()
        .rev()
        .find(|&&(a, _)| t >= a)
        .unwrap_or(&cuts[0]);
    (set, t - start)
}
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn knock(t: f32) -> f32 {
    [3.7, 4.05, 5.1]
        .into_iter()
        .map(|start| ease((t - start + 0.085) * 12.) * (1. - ease((t - start) * 4.)))
        .sum()
}
pub fn shot(mode: Mode, g: &Game, t: f32, aspect: f32) -> Shot {
    use Set::*;
    let (set, q) = cut(mode, g.night, t);
    let h = knock(t);
    let (eye, at, fov, bank): (Vec3, Vec3, f32, f32) = match set {
        Speaker => (
            v(-0.44 + 0.061 * q, 1.44, 1.18 - 0.13 * q),
            v(0.047, 1.59, 0.2),
            25.,
            -0.078,
        ),
        Rails => (
            v(7.9 - q * 0.9, 0.47 + 0.16 * q, 6.8),
            v(-2. + 1.7 * q, 1.91, 0.),
            34.,
            0.041,
        ),
        Driver => (
            v(-0.68 + 0.092 * q, 1.52 + 0.029 * q, -1.04 + 0.07 * q),
            v(0.074, 1.590, -0.119),
            27.,
            -0.024,
        ),
        Officer => (
            v(0.81 - 0.14 * q, 1.65 - 0.04 * q, -0.84 - 0.04 * q),
            v(-0.076, 1.565, -0.12),
            22.8,
            0.026,
        ),
        Sisters => (
            v(-0.28 + q * 0.12, 1.43, -1.64 - 0.18 * q),
            v(0., 1.5, -0.1),
            24.,
            0.,
        ),
        Watch => (
            v(0.16 - 0.054 * q, 1.24, 0.29 - q * 0.024),
            v(-0.01, 0.988, 0.026),
            34.,
            0.05,
        ),
        Signal => (
            v(0.35 - 0.074 * q, 1.54 - h * 0.008, 0.89 - 0.086 * q),
            v(-0.049, 1.59, 0.185),
            24.,
            0.,
        ),
        Gate => (
            v(0.33 - q * 0.1, 1.35, 3.09 - q * 0.41),
            v(0., 1.39, -0.095),
            34.,
            -0.039,
        ),
        Hand => (
            v(-0.27 + 0.076 * q, 1.55, 0.83 - 0.044 * q + 0.014 * h),
            v(0., 1.49, -0.09),
            24.,
            0.019,
        ),
        Crowd => (
            v(0., 1.42, 0.87 + 0.55 * q),
            v(0., 1.47, -0.15),
            39.,
            -0.015 * q,
        ),
        Split => (
            v(-0.39 + 0.38 * q, 1.08 + q * 0.43, 5.25 + q * 1.24),
            v(-0.12 - q * 0.34, 1.74, 0.),
            32.,
            0.,
        ),
    };
    let end = super::duration(mode, g) as f32 / 60.;
    let hfov = (0.5 * fov.to_radians()).tan() * (1.68 / aspect).max(1.);
    let cam = CameraData::look_at(
        eye + DECK,
        at + DECK,
        v(bank, 1., 0.).normalize(),
        2. * hfov.atan(),
        aspect,
        0.035,
    );
    Shot {
        cam,
        focus: eye.distance(at),
        hud: false,
        black: 1. - ease(t * 2.8) * ease((end - t) * 2.3),
    }
}

pub fn stage(m: &mut Mesh, c: &CameraData, mode: Mode, g: &Game, t: f32) {
    use Set::*;
    let inv = c.view.transpose();
    m.clear(
        c.position - DECK,
        inv.x_axis.truncate(),
        inv.y_axis.truncate(),
    );
    let (set, q) = cut(mode, g.night, t);
    match set {
        Speaker | Signal => intercom(m, t, set == Signal),
        Driver | Officer | Sisters => cab(m, t, q, set, g.night == 6, super::caption(g, mode, t).0),
        Rails | Split => viaduct(m, q, set == Split),
        Gate | Hand | Crowd => guard(m, t, q, set, g.night),
        Watch => keepsake(m, t),
    }
    // The baked watch, character skinning and local lights all use metres.
    for a in m.vertices.iter_mut().chain(&mut m.trans) {
        a.pos[1] += DECK.y;
    }
    for lamp in &mut m.lights {
        lamp.0[1] += DECK.y;
    }
    m.eye += DECK;
}

fn disc(m: &mut Mesh, p: Vec3, r: f32, d: f32, mat: Mat) {
    m.tube(p - Z * d, p, r, r, 36, mat);
}
fn plate(m: &mut Mesh, p: Vec3, w: f32, h: f32, mat: Mat) {
    m.cuboid(p, v(w, h, 0.006), mat);
}
fn bolt(m: &mut Mesh, p: Vec3) {
    disc(m, p, 0.008, 0.004, STEEL);
    plate(m, p + Z * 0.001, 0.009, 0.0018, DARK);
}
fn intercom(m: &mut Mesh, t: f32, signal: bool) {
    m.cuboid(v(0., 1.5, -0.04), v(3., 3., 0.08), IRON);
    for i in -8..=8 {
        plate(m, v(0., 1.59 + i as f32 * 0.046, 0.002), 1.9, 0.004, DARK);
    }
    for s in [-1., 1.] {
        for i in 0..3 {
            let x = s * (0.25 + i as f32 * 0.031);
            m.tube(
                v(x, 0.9, 0.021),
                v(x, 2.4, 0.021),
                0.013,
                0.013,
                10,
                if i == 1 { BRASS } else { DARK },
            );
        }
    }
    m.cuboid(v(0., 1.59, 0.047), v(0.437, 0.405, 0.096), PAINT);
    let p = v(0., 1.59, 0.099);
    for x in [-0.199, 0.199] {
        for y in [-0.18, 0.18] {
            bolt(m, p + v(x, y, 0.002));
        }
    }
    let h = if signal {
        knock(t)
    } else {
        0.36 + 0.28 * (35. * t).sin().abs()
    };
    let col = if signal { GOLD } else { RED };
    let light = Mat::eye(col, 0.24 + h * 4.4);
    let p = p + Y * 0.023;
    for (z, r, mat) in [
        (0.003, 0.155, DARK),
        (0.012, 0.139, STEEL),
        (0.016, 0.129, DARK),
    ] {
        disc(m, p + Z * z, r, 0.012, mat);
    }
    if signal {
        disc(m, p + Z * 0.02, 0.108, 0.01, BRASS);
        m.ball(p + Z * 0.024, v(0.099, 0.099, 0.063), 40, 20, light);
        m.glow(p + Z * 0.095, 0.35, col, h * 1.34);
    } else {
        m.tube(p + Z * 0.017, p + Z * 0.088, 0.08, 0.159, 48, PAINT);
        m.tube(p + Z * 0.088, p + Z * 0.098, 0.165, 0.165, 48, STEEL);
        disc(m, p + Z * 0.102, 0.15, 0.006, DARK);
        disc(m, p + Z * 0.103, 0.1, 0.004, light);
        for i in -13..=13 {
            let y = i as f32 * 0.011;
            let w = (0.148f32.powi(2) - y * y).sqrt();
            m.cuboid(p + v(0., y, 0.107), v(w * 2., 0.007, 0.008), IRON);
        }
        m.tube(
            p + Z * 0.112,
            p + Z * (0.166 + 0.005 * h),
            0.047,
            0.027,
            32,
            STEEL,
        );
    }
    let tag = v(0., 1.433, 0.114);
    plate(m, tag, 0.3, 0.054, DARK);
    m.text(
        tag + Z * 0.004,
        X,
        Y,
        if signal {
            "GUARD  /  06"
        } else {
            "PA  /  23:59"
        },
        0.034,
        light,
    );
    m.light(p + v(0.26, 0.15, 0.2), BLUE, 3., 0.9);
    m.light(p + v(-0.14, 0., 0.21), col, 1.8 + 4.7 * h, 0.74);
}

fn keepsake(m: &mut Mesh, t: f32) {
    m.cuboid(v(0., 0.93, 0.), v(1., 0.08, 0.9), Mat::cloth(0x2c2831));
    for i in 0..22 {
        let x = i as f32 * 0.019 - 0.21;
        m.cuboid(v(x, 0.971, 0.), v(0.001, 0.001, 0.8), Mat::cloth(0x786852));
    }
    crate::relic::draw(m, v(0., 0.972, 0.), 0.56);
    m.light(v(-0.21, 1.15, 0.15), GOLD, 2.7, 0.67);
    m.light(v(0.12, 1.14, -0.18), BLUE, 1.6, 0.56);
    m.light(v(-0.4 + t * 0.18, 1.04, 0.17), RED, 2.5, 0.4);
}

fn viaduct(m: &mut Mesh, t: f32, split: bool) {
    let front = if split {
        77.49 + (t - 0.39).max(0.).powi(2) * 0.71
    } else {
        -26. + t * 10.8
    };
    for i in 0..6 {
        let leave = if split && i == 5 {
            (t - 0.39).max(0.).powi(2) * 0.78
        } else {
            0.
        };
        let x = front - i as f32 * 17.22 - leave;
        if x.abs() > 43. {
            continue;
        }
        m.push(v(0., -8.73, 21.3), Quat::IDENTITY, 1.);
        crate::station::coach(m, x, i);
        m.pop();
        for side in [-1., 1.] {
            m.cuboid(v(x + side * 8.27, 0.64, 0.), v(1., 0.18, 0.22), IRON);
        }
        if i == 0 {
            for z in [-0.93, 0.93] {
                let p = v(x + 8.62, 1.21, z);
                m.glow(p, 1.45, BLUE, 1.3);
                m.light(p + X * 1.3, BLUE, 4., 6.);
            }
        }
        if i == 5 {
            let p = v(x + 7.24, 1.63, 1.68);
            plate(m, p, 1.15, 0.31, DARK);
            m.text(p + Z * 0.009, X, Y, "GUARD", 0.277, Mat::eye(RED, 2.4));
            let lamp = p + v(0.76, 0.43, -0.018);
            disc(m, lamp, 0.072, 0.1, Mat::eye(RED, 2.));
            m.glow(lamp + Z * 0.1, 0.59, RED, 0.6 + 0.48 * (t * 5.6).sin());
            m.light(p + Z * 0.54, RED, 3., 3.);
        }
    }
    m.cuboid(v(0., -0.36, 0.), v(108., 0.6, 4.7), DARK);
    for s in [-1., 1.] {
        m.cuboid(v(0., 0., s * 0.77), v(110., 0.081, 0.12), STEEL);
        m.cuboid(
            v(0., -0.11, s * 2.34),
            v(110., 0.08, 0.12),
            Mat::lit(GOLD, 1.2),
        );
        m.cuboid(v(0., 4.8, s * 0.5), v(110., 0.023, 0.023), IRON);
    }
    for i in -9..=8 {
        let x = i as f32 * 5.3;
        m.cuboid(v(x, 2.4, -1.97), v(0.17, 5.7, 0.17), STEEL);
        m.cuboid(v(x, 4.91, 0.), v(0.11, 0.2, 4.2), IRON);
        m.beam(v(x, 3.34, -2.), v(x, 4.9, 0.1), 0.095, 0.095, IRON);
        m.light(
            v(x, 3.9, 2.63),
            if i % 2 == 0 { 0xff8455 } else { BLUE },
            2.7,
            6.,
        );
        let top = 4. + (i as f32 * 93.).sin() * 5.;
        m.cuboid(v(x, top - 8., -16.), v(4.9, 16., 4.), DARK);
        for u in -3..=3 {
            for j in 1..9 {
                if (u + i * j) % 3 == 0 {
                    continue;
                }
                plate(
                    m,
                    v(x + 0.6 * u as f32, top - j as f32 * 0.8, -13.99),
                    0.32,
                    0.37,
                    Mat::lit(if u % 2 == 0 { GOLD } else { BLUE }, 0.6),
                );
            }
        }
    }
    if split {
        for i in 0..32 {
            let a = i as f32 * 4.73;
            let f = (t - 0.4 - (i % 4) as f32 * 0.04).clamp(0., 0.7);
            if f <= 0. {
                continue;
            }
            let p = v(
                0.26 + a.sin() * f * 3.,
                0.71 + f * (a.cos() * 2.8 - 5. * f),
                f * 2.,
            );
            m.beam(
                p,
                p + v(a.sin(), a.cos() - f * 4., 1.) * 0.1,
                0.014,
                0.012,
                Mat::eye(GOLD, 4.),
            );
            m.glow(p, 0.19, RED, 0.8);
        }
    }
}
// Nao wears a railway cap and has her own colouring. The sisters share the
// face rig, including breathing, eye glints, blinks and loose hair movement.
fn sister(m: &mut Mesh, t: f32, base: Vec3, yaw: f32, pitch: f32, nao: bool, talk: f32) {
    let start = m.vertices.len();
    hero::draw(
        m,
        &hero::Pose {
            pos: base,
            yaw,
            pitch,
            time: t,
            stride: 0.,
            speed: 0.,
            span: 1.5,
            travel: -Z,
            draw: -1.,
            vault: 0.,
            dash: 0.,
            recoil: 0.,
            reload: 0.,
            pistol: false,
            weapon: 0,
            aim: 0.,
            air: 0.,
            vy: 0.,
            climb: 0.,
            land: 0.,
        },
    );
    let root = Quat::from_rotation_y(-yaw);
    let breath = (t * 2.75).sin();
    let lean = -0.053 + 0.18 * pitch;
    let body = Quat::from_rotation_x(lean) * Quat::from_rotation_y(-0.39);
    let waist = v(0., 0.921 + breath * 0.004, 0.);
    let head = waist + body * v(0., 0.503, -0.007) + v(0., 0.168, -0.035);
    let gaze = Quat::from_rotation_x(pitch * 0.72 + breath * 0.019)
        * Quat::from_rotation_y(-0.035 - 0.055 * (t * 1.9).sin());
    // Move the lower lip and jaw in head space only for the sister
    // transmitting over the radio. The boom and headphones stay rigid.
    if talk > 0. {
        let jaw = root * gaze;
        let origin = base + root * head;
        for vert in &mut m.vertices[start..] {
            let mut point = jaw.conjugate() * (Vec3::from_array(vert.pos) - origin);
            if point.z < -0.083 && point.y < -0.07 && point.y > -0.12 && point.x.abs() < 0.044 {
                let w = ease((0.044 - point.x.abs()) / 0.037) * ease((-0.070 - point.y) / 0.00165);
                point.y -= 0.0045 * talk * w;
                vert.pos = (origin + jaw * point).to_array();
            }
        }
    }
    if nao {
        for vert in &mut m.vertices[start..] {
            let [r, g, b, _] = vert.rgba;
            if vert.data[0] == 0.074 || vert.data[0] == 0.42 {
                vert.rgba = [r / 5, g / 5, b / 4, 255];
                vert.data[0] *= 0.29;
            } else if r > 125 && g < 90 && b < 110 && vert.data[1] == 7. {
                vert.rgba = [g / 2, r / 2, r / 2, 255];
            } else if [r, g, b] == [255, 148, 24] || [r, g, b] == [181, 78, 23] {
                vert.rgba = [19, g, g.saturating_add(18), 255];
            }
        }
        m.push(
            base + root * head,
            root * gaze * Quat::from_rotation_z(-0.05),
            1.,
        );
        let felt = Mat::cloth(0x172638);
        m.tube(Y * 0.053, Y * 0.121, 0.144, 0.145, 32, felt);
        m.tube(Y * 0.106, Y * 0.175, 0.143, 0.163, 32, felt);
        m.ball(Y * 0.172, v(0.164, 0.036, 0.164), 32, 9, felt);
        for y in [0.063, 0.095] {
            m.tube(Y * y, Y * (y + 0.005), 0.146, 0.146, 32, BRASS);
        }
        m.ball(v(0., 0.05, -0.109), v(0.142, 0.009, 0.104), 32, 8, IRON);
        m.ball(v(0., 0.055, -0.112), v(0.138, 0.009, 0.104), 32, 8, felt);
        let badge = v(0., 0.119, -0.157);
        disc(m, badge, 0.022, 0.006, BRASS);
        for s in [-1., 1.] {
            for j in 0..3 {
                let p = badge + v(s * 0.014, j as f32 * 0.006 - 0.009, 0.);
                m.beam(
                    p,
                    p + v(s * (0.021 + j as f32 * 0.005), 0.01, 0.005),
                    0.004,
                    0.004,
                    BRASS,
                );
            }
        }
        m.pop();
    }
    m.push(base, root, 1.);
    let cloth = Mat::cloth(if nao { 0x213046 } else { 0x32394f });
    for s in [-1., 1.] {
        let p = waist + body * v(s * 0.177, 0.404, -0.02);
        let elbow = p + v(0.074 * s, -0.267, 0.031);
        let wrist = elbow + v(-0.08 * s, -0.128, -0.209);
        m.ball(p, Vec3::splat(0.083), 14, 8, cloth);
        m.tube(p, elbow, 0.082, 0.063, 14, cloth);
        m.tube(
            p.lerp(elbow, 0.21),
            p.lerp(elbow, 0.31),
            0.08,
            0.079,
            14,
            if nao { BRASS } else { STEEL },
        );
        m.tube(elbow, wrist, 0.063, 0.044, 12, cloth);
        m.ball(elbow, Vec3::splat(0.063), 10, 6, cloth);
        m.ball(
            wrist - Z * 0.037,
            v(0.043, 0.043, 0.077),
            12,
            6,
            Mat::cloth(0xd7dbe8),
        );
    }
    // Over-ear communications set, with the boom on the camera side.
    let s = if nao { -1. } else { 1. };
    m.push(head, gaze, 1.);
    let p = v(s * 0.129, -0.031, -0.01);
    m.ball(p, v(0.024, 0.049, 0.043), 18, 10, IRON);
    m.tube(p, p + X * s * 0.025, 0.035, 0.031, 16, DARK);
    let tip = v(0.074 * s, -0.077, -0.142);
    let elbow = p + v(0.014 * s, -0.036, -0.093);
    m.tube(p, elbow, 0.0035, 0.0035, 8, STEEL);
    m.tube(elbow, tip, 0.0035, 0.0035, 8, STEEL);
    m.ball(tip, v(0.017, 0.009, 0.011), 12, 8, DARK);
    m.ball(
        tip - Z * 0.011,
        Vec3::splat(0.0035),
        8,
        4,
        Mat::eye(RED, 2.),
    );
    m.pop();
    m.pop();
}
fn cab(m: &mut Mesh, t: f32, q: f32, set: Set, dawn: bool, speaker: &str) {
    let talk = ease((q - 0.21) * 6.)
        * ease((2.99 - q) * 4.)
        * (0.6 * (t * 12.).sin().abs() + 0.4 * (t * 6.9).cos().abs());
    let both = set == Set::Sisters;
    let pitch = -0.23 + 0.26 * ease((q - 0.68) * 1.34) - 0.067 * ease((q - 2.17) * 2.);
    if set != Set::Officer {
        sister(
            m,
            t + 2.29,
            X * if both { 0.285 } else { 0. },
            if both {
                -0.28 + 0.28 * ease(q - 1.)
            } else {
                -0.28 + 0.23 * ease(q)
            },
            pitch,
            true,
            if speaker == super::NAO { talk } else { 0. },
        );
    }
    if set != Set::Driver {
        sister(
            m,
            t,
            X * if both { -0.285 } else { 0. },
            if both {
                0.36 - 0.32 * ease(q)
            } else {
                0.25 - 0.28 * ease(q * 0.83)
            },
            pitch * 0.9,
            false,
            if speaker == super::RIN && !both {
                talk
            } else {
                0.
            },
        );
    }
    m.cuboid(v(0., 1.2, 1.47), v(4.2, 2.4, 0.2), PAINT);
    m.cuboid(v(0., 1.1, 1.33), v(0.93, 2.2, 0.11), IRON);
    for (z, w, h, mat) in [
        (1.26, 0.61, 0.61, DARK),
        (1.24, 0.56, 0.55, Mat::lit(0x124557, 0.7)),
    ] {
        plate(m, v(0., 1.62, z), w, h, mat);
    }
    for s in [-1., 1.] {
        let x = s * 0.985;
        m.cuboid(v(x, 1.56, 1.274), v(0.84, 0.91, 0.27), DARK);
        for i in -3..=3 {
            for j in 0..6 {
                let c = if (i + j) % 4 == 0 { RED } else { BLUE };
                let p = v(x + 0.103 * i as f32, 1.34 + 0.097 * j as f32, 1.13);
                m.cuboid(
                    p,
                    v(0.074, 0.039, 0.045),
                    Mat::lit(c, if (i * 3 + j) % 3 == 0 { 2.9 } else { 0.18 }),
                );
            }
        }
        m.tube(
            v(s * 0.53, 0., 0.99),
            v(s * 0.53, 2.3, 0.99),
            0.022,
            0.022,
            14,
            STEEL,
        );
        m.cuboid(v(s * 1.49, 1.46, 0.), v(0.08, 1.6, 3.3), DARK);
        for j in -4..=4 {
            let z = (j as f32 * 0.35 + 2.16 * t).rem_euclid(3.15) - 1.58;
            m.cuboid(
                v(s * 1.43, 1.56, z),
                v(0.038, 0.69, 0.086),
                Mat::lit(if dawn { GOLD } else { BLUE }, 1.8),
            );
        }
    }
    m.light(
        v(-0.84, 1.87, -0.98),
        if dawn { GOLD } else { 0xd5ffff },
        if dawn { 3.8 } else { 1.8 },
        3.3,
    );
    m.light(v(0.71, 1.6, -0.57), 0xffb084, 1.65, 2.22);
    m.light(v(0.66, 1.87, 0.42), if dawn { GOLD } else { RED }, 3.4, 2.1);
    m.light(v(-0.67, 1.42, 0.35), BLUE, 3.3, 2.);
    let x = (q * 1.88).rem_euclid(4.) - 2.;
    m.light(v(x, 1.67, -0.6), if dawn { GOLD } else { BLUE }, 1.16, 1.37);
}

fn palm(m: &mut Mesh, p: Vec3, h: f32, time: f32) {
    let skin = Mat::flesh(0xc49b85);
    m.push(p + Z * h * 0.047, Quat::from_rotation_z(0.18), 1.);
    m.tube(
        v(-0.095, -0.46, -0.26),
        v(0., -0.029, 0.),
        0.045,
        0.031,
        10,
        skin,
    );
    m.ball(Vec3::ZERO, v(0.052, 0.071, 0.027), 18, 12, skin);
    for i in 0..5 {
        let base = v(
            (i as f32 - 1.5) * 0.024,
            if i == 4 { -0.016 } else { 0.036 },
            0.,
        );
        let mut a = base;
        for j in 0..3 {
            let flex = (time * 4. + i as f32).sin() * 0.004;
            let step = v(
                (i as f32 - 1.5) * 0.009,
                [0.027, 0.039, 0.043, 0.036, 0.02][i],
                flex - h * 0.003,
            );
            let b = a + step;
            let r = 0.014 - 0.002 * j as f32;
            m.tube(a, b, r, r - 0.002, 9, skin);
            m.ball(b, Vec3::splat(r * 0.91), 10, 6, skin);
            if i == 1 && j == 0 {
                m.tube(a.lerp(b, 0.36), a.lerp(b, 0.56), 0.015, 0.015, 12, BRASS);
            }
            if j == 2 {
                m.ball(
                    b + v(0., -0.008, 0.008),
                    v(0.008, 0.015, 0.004),
                    10,
                    6,
                    Mat::flesh(0x501526),
                );
            }
            a = b;
        }
    }
    m.pop();
}
fn guard(m: &mut Mesh, t: f32, q: f32, set: Set, n: u32) {
    let h = knock(t);
    let slam = if n == 3 { ease((t - 5.65) * 2.2) } else { 1. };
    m.cuboid(v(0., 1., -2.), v(7., 4., 0.12), DARK);
    for s in [-1., 1.] {
        m.cuboid(v(1.47 * s, 1.2, 1.1), v(0.1, 2.5, 4.6), IRON);
        m.cuboid(v(s * 1.04, 1.1, -0.082), v(1.04, 2.2, 0.13), PAINT);
        for y in [0.64, 0.71, 1.78] {
            plate(m, v(1.04 * s, y, 0.), 1.04, 0.046, Mat::lit(0x0c7d82, 1.1));
        }
        m.cuboid(v(0.575 * s, 1.04, 0.024), v(0.116, 2.14, 0.15), DARK);
        m.tube(
            v(s * 0.647, 0., 0.14),
            v(s * 0.647, 2.1, 0.14),
            0.023,
            0.023,
            16,
            STEEL,
        );
        for y in [0.8, 1.11, 1.34, 1.74, 1.99] {
            bolt(m, v(0.568 * s, y, 0.103));
        }
        plate(m, v(s * 0.96, 1.467, 0.), 0.37, 0.51, Mat::cloth(0xe1d8b8));
        for i in 0..13 {
            plate(
                m,
                v(s * 0.96, 1.68 - 0.031 * i as f32, 0.006),
                if i % 4 == 0 { 0.224 } else { 0.31 },
                0.014,
                if i == 0 { Mat::eye(RED, 0.7) } else { DARK },
            );
        }
    }
    m.cuboid(v(0., 1.13, -0.91), v(1.1, 0.029, 1.87), DARK);
    m.cuboid(v(0., 1.97, 0.), v(1.14, 0.24, 0.13), DARK);
    m.text(
        v(0., 1.98, 0.072),
        X,
        Y,
        "06   GUARD",
        0.119,
        Mat::lit(GOLD, 2.9),
    );
    m.push(X * (1. - slam) * 1.04 + Z * h * 0.008, Quat::IDENTITY, 1.);
    m.cuboid(v(0., 0.57, -0.09), v(1.03, 1.14, 0.13), IRON);
    for s in [-1., 1.] {
        m.cuboid(v(0.432 * s, 1.5, -0.09), v(0.172, 0.78, 0.13), IRON);
        m.cuboid(v(0.354 * s, 1.49, -0.019), v(0.033, 0.739, 0.055), DARK);
        m.cuboid(v(0., 1.49 + 0.36 * s, -0.019), v(0.72, 0.039, 0.056), DARK);
    }
    plate(
        m,
        v(0., 1.49, -0.047),
        0.69,
        0.72,
        Mat::lit(0x4c8085, 0.53).alpha(0.1),
    );
    for i in -6..=6 {
        let u = i as f32 * 0.055;
        let y = 1.78 - (u * 81.).sin().abs() * 0.44;
        m.beam(
            v(u, 1.84, -0.052),
            v(u + 0.009, y, -0.052),
            0.002,
            0.002,
            Mat::new(0x731928),
        );
    }
    m.pop();
    if n == 2 {
        m.light(v(0., 1.61, -0.61), RED, 1.1, 1.9);
        palm(m, v(-0.04, 1.15 + 0.31 * ease(q * 0.57), -0.091), 0., t);
    } else {
        let rush = if n == 3 { ease((t - 4.89) * 1.35) } else { 1. };
        infected::draw(
            m,
            &infected::Pose {
                pos: v(0.07, -0.058, -1.52 + 1.054 * rush),
                yaw: PI + 0.053 * (q * 2.).cos(),
                time: t,
                kind: 0,
                attack: 0.16 * h,
                distance: 1.,
                ..Default::default()
            },
        );
        palm(
            m,
            v(
                -0.109,
                1.45 + q.sin() * 0.015 - (1. - rush) * 0.59,
                -0.131 - (1. - rush) * 0.44,
            ),
            h,
            t,
        );
        if set == Set::Crowd {
            for s in [-1., 1.] {
                palm(
                    m,
                    v(0.22 * s, 1.21 + ease(q * 0.74) * 0.31, -0.093),
                    0.,
                    t + s,
                );
            }
        }
    }
    m.light(
        v(-0.17, 1.68, -0.065),
        if n == 6 { GOLD } else { RED },
        2.2 + h,
        0.86,
    );
    m.light(v(0.21, 1.43, 0.1), BLUE, 1.1, 0.91);
    m.light(v(-0.97, 1.83, 0.96), RED, 3.2, 2.65);
    m.light(v(0.93, 1.95, 0.41), BLUE, 2.4, 2.1);
}

pub fn indoors(mode: Mode, g: &Game, t: f32) -> bool {
    matches!(mode, Mode::Intro | Mode::Depart)
        && !matches!(cut(mode, g.night, t).0, Set::Rails | Set::Split)
}
