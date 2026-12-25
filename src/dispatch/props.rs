//! Physical radio cases, a winch drone and two distinct traversal gates.
use super::*;
use crate::geo::{Mat, Mesh, v};
use sapphire_math::Quat;
use std::f32::consts::{PI, TAU};

const INK: Mat = Mat::metal(0x222639);
const STEEL: Mat = Mat::metal(0x8994a3);
const SHELL: Mat = Mat::metal(0xd9e3df);
const STRIPE: Mat = Mat::lit(0xff8051, 0.45);
const LED: Mat = Mat::eye(COLOR, 1.65);
const UP: Vec3 = Vec3::Y;

fn dial(m: &mut Mesh, r: f32, t: f32, led: Mat) {
    for j in 0..32 {
        let a = TAU * j as f32 / 32.;
        let (s, c) = a.sin_cos();
        m.obox(
            v(s * r, 0.045, c * r),
            v(r * 0.116, 0.022, if j % 4 == 0 { 0.19 } else { 0.072 }),
            Quat::from_rotation_y(a),
            led,
        );
        if (t * 14.) as i32 % 8 == j % 8 {
            m.glow(v(s * r, 0.09, c * r), 0.38, COLOR, 0.63);
        }
    }
}

fn radio(m: &mut Mesh, i: usize, near: bool, t: f32, packed: bool) {
    let body = if i == 0 { SHELL } else { Mat::metal(0x64786d) };
    m.cuboid(v(0., 0.34, 0.), v(1.12, 0.61, 0.68), body);
    for y in [0.08, 0.55] {
        m.cuboid(v(0., y, 0.), v(1.17, 0.10, 0.73), INK);
    }
    m.cuboid(v(0., 0.63, 0.), v(1.13, 0.048, 0.70), LED);
    m.cuboid(v(0., 0.69, 0.), v(1.16, 0.09, 0.73), body);
    for x in [-0.44, 0.44] {
        m.cuboid(v(x, 0.38, 0.), v(0.095, 0.73, 0.77), INK);
        m.cuboid(v(x, 0.47, 0.39), v(0.129, 0.21, 0.041), STEEL);
    }
    // Weatherproof receiver, tuned dials and a spring antenna.
    m.cuboid(v(0., 0.91, 0.), v(0.65, 0.36, 0.34), INK);
    m.cuboid(v(-0.11, 0.951, 0.18), v(0.31, 0.122, 0.014), LED);
    if packed {
        return;
    }
    m.tube(v(0.24, 1., 0.), v(0.32, 1.86, 0.), 0.023, 0.012, 5, STEEL);
    m.glow(v(0.32, 1.86, 0.), 0.26, COLOR, 1.2 + 0.8 * (t * 6.).sin());
    if !near {
        return;
    }
    for x in [-0.22, 0., 0.22] {
        m.tube(v(x, 1.09, 0.), v(x, 1.15, 0.), 0.043, 0.043, 8, STEEL);
    }
    for j in 0..6 {
        let x = 0.073 + 0.039 * j as f32;
        m.cuboid(v(x, 0.93, 0.174), v(0.015, 0.22, 0.012), STEEL);
    }
    m.text(v(-0.11, 0.952, 0.19), Vec3::X, UP, "SOS", 0.108, INK);
    if i == 0 {
        for size in [v(0.32, 0.115, 0.024), v(0.115, 0.32, 0.024)] {
            m.cuboid(v(0., 0.334, 0.349), size, Mat::lit(0xdd3044, 0.75));
        }
    } else {
        for x in [-0.12, 0., 0.12] {
            m.cuboid(v(x, 0.315, 0.35), v(0.072, 0.19, 0.03), LED);
            m.tube(v(x, 0.41, 0.35), v(x, 0.49, 0.35), 0.043, 0.011, 6, STRIPE);
        }
    }
    for x in [-0.525, 0.525] {
        for y in [0.08, 0.55] {
            m.tube(v(x, y, 0.36), v(x, y, 0.383), 0.022, 0.022, 6, STEEL);
        }
    }
    dial(m, LOAD, t, LED);
    m.light(v(0., 1.4, 0.4), COLOR, 1.35, 3.75);
}

// Retrieval drone, with two coaxial nacelles and a pulsing cone of light.
// On the midway this whole rig shuttles along the final leg of the run.
fn drone(m: &mut Mesh, height: f32, t: f32, near: bool, delivered: Option<usize>) {
    let y = height + 0.074 * (t * 3.5).sin();
    if delivered.is_none() {
        dial(m, HANDOFF, t, LED);
        m.tube(
            UP * 0.06,
            UP * (y - 0.15),
            HANDOFF * 0.87,
            0.14,
            20,
            Mat::eye(COLOR, 0.8).alpha(0.074),
        );
        m.glow(UP * 0.28, 1.2, COLOR, 0.54);
    }
    m.push(UP * y, Quat::from_rotation_z((t * 2.7).sin() * 0.036), 1.);
    m.cuboid(Vec3::ZERO, v(0.64, 0.28, 0.51), SHELL);
    m.cuboid(v(0., 0., 0.25), v(0.49, 0.15, 0.065), INK);
    m.cuboid(v(0., 0., 0.294), v(0.37, 0.07, 0.035), LED);
    m.cuboid(UP * 0.16, v(0.34, 0.084, 0.34), STRIPE);
    m.tube(UP * -0.16, UP * -0.29, 0.15, 0.1, 12, INK);
    m.glow(UP * -0.29, 0.55, COLOR, 1.8);
    for s in [-1., 1.] {
        let x = s * 0.73;
        m.beam(v(0., 0., 0.), v(x, 0.07, 0.), 0.11, 0.14, INK);
        m.tube(v(x, -0.06, 0.), v(x, 0.14, 0.), 0.13, 0.10, 8, STEEL);
        m.tube(
            v(x, 0.14, 0.),
            v(x, 0.16, 0.),
            0.37,
            0.37,
            14,
            Mat::lit(0xd8faff, 0.5).alpha(0.18),
        );
        m.obox(
            v(x, 0.15, 0.),
            v(0.72, 0.025, 0.065),
            Quat::from_rotation_y(t * 61. * s),
            INK,
        );
        if near {
            for i in 0..12 {
                let a = TAU * i as f32 / 12.;
                let (sn, c) = a.sin_cos();
                m.obox(
                    v(x + 0.39 * sn, 0.135, 0.39 * c),
                    v(0.206, 0.088, 0.028),
                    Quat::from_rotation_y(a),
                    if i % 3 == 0 { STRIPE } else { INK },
                );
            }
            for z in [-0.19, 0.19] {
                m.beam(
                    v(s * 0.21, -0.08, z),
                    v(s * 0.35, -0.36, z * 1.22),
                    0.042,
                    0.035,
                    INK,
                );
            }
            m.cuboid(v(s * 0.35, -0.36, 0.), v(0.06, 0.06, 0.62), STEEL);
        }
    }
    if let Some(i) = delivered {
        m.push(-UP * 0.94, Quat::IDENTITY, 0.61);
        radio(m, i, false, t, true);
        m.pop();
    }
    m.light(-UP * 0.49, COLOR, 2.1, 4.);
    m.pop();
}

// The lit chevrons stop at the current task. A missed gate remains the
// destination even if the player ran all the way through to the drone.
fn trail(m: &mut Mesh, r: Route, goal: Vec3, g: &Game) {
    let length = r.pickup.distance(r.drop);
    let forward = (r.drop - r.pickup) / length;
    let right = forward.cross(UP);
    let sign = (goal - g.pos).dot(forward).signum();
    let mut distance = 2.;
    while distance < length - 2. {
        let p = r.pickup + forward * distance + UP * 0.065;
        let remain = (goal - p).dot(forward) * sign;
        if remain > 2.6 && (p - g.pos).dot(forward) * sign > 0. {
            let wave = (g.time * 1.6 + remain * 0.12).fract();
            let lit = Mat::eye(COLOR, 0.55 + 1.6 * wave);
            for side in [-1., 1.] {
                m.beam(
                    p,
                    p - forward * (0.29 * sign) + right * (0.32 * side),
                    0.054,
                    0.036,
                    lit,
                );
            }
        }
        distance += 2.65;
    }
}

fn checkpoint(m: &mut Mesh, id: u8, r: Route, t: f32) {
    let d = r.drop - r.pickup;
    m.push(r.gate, Quat::from_rotation_y(d.x.atan2(d.z)), 1.);
    let wave = id == 1;
    let col = if wave { 0x56dfff } else { 0xffad55 };
    let led = Mat::eye(col, 1.5);
    dial(m, GATE, t, led);
    for s in [-1., 1.] {
        let x = 2.39 * s;
        m.cuboid(v(x, 0.13, 0.), v(0.38, 0.26, 0.38), INK);
        let height = if wave { 0.93 } else { 2.5 };
        m.tube(v(x, 0.21, 0.), v(x, height, 0.), 0.105, 0.082, 8, STEEL);
        for i in 0..5 {
            m.cuboid(
                v(x, 0.27 + (height - 0.27) * i as f32 / 4., 0.),
                v(0.21, 0.087, 0.21),
                led,
            );
        }
        m.glow(v(x, height, 0.), 0.59, col, 1.3);
    }
    if wave {
        for i in 0..36 {
            let x = (i as f32 - 17.5) * 0.13;
            let h = 0.44 + (x * 4. + t * 8.).sin() * 0.113;
            m.cuboid(v(x, h * 0.5, 0.), v(0.121, h, 0.11), led.alpha(0.31));
            m.cuboid(v(x, h, 0.), v(0.12, 0.059, 0.136), led);
            m.glow(
                v(x, h + 0.2 * (i as f32 + t * 8.).sin().abs(), 0.),
                0.084,
                col,
                0.81,
            );
        }
    } else {
        // Arcing wires trace a door in the air. Break the circuit by dashing.
        for row in 0..3 {
            let h = 0.5 + row as f32 * 0.79;
            let mut last = v(-2.39, h, 0.);
            for j in 1..=20 {
                let x = 2.39 * (j as f32 * 0.1 - 1.);
                let p = v(x, h + 0.16 * (x * 13. + t * 26. + h * 7.).sin(), 0.);
                m.beam(last, p, 0.034, 0.027, led);
                last = p;
            }
        }
    }
    m.light(UP, col, 1.48, 4.);
    m.pop();
}

pub fn draw(m: &mut Mesh, g: &Game) {
    let t = g.time;
    let d = &g.dispatch;
    if let Some(i) = d.saved
        && d.notice > 1.5
    {
        let pos = d.handoff;
        let age = 4. - d.notice;
        m.push(pos, Quat::from_rotation_y(t * 0.45), 1.);
        drone(m, 2.69 + age * age * 1.6, t, true, Some(i));
        m.pop();
        return;
    }
    if !available(g) {
        return;
    }
    if let Some(i) = d.active {
        let r = d.routes[i];
        let next = target(g).unwrap_or(r.drop);
        trail(m, r, next, g);
        if gated(g.map.id) && !d.passed {
            checkpoint(m, g.map.id, r, t);
        }
        let goal = if g.map.id == 5 { next } else { r.drop };
        let delta = m.eye - goal;
        if delta.length_squared() < 94. * 94. {
            m.push(goal, Quat::from_rotation_y(delta.x.atan2(delta.z)), 1.);
            drone(m, 2.69, t, delta.length_squared() < 32. * 32., None);
            m.pop();
        }
    } else {
        for (i, r) in d.routes.iter().enumerate() {
            let delta = m.eye - r.pickup;
            if delta.length_squared() > 82. * 82. {
                continue;
            }
            let facing = r.drop - r.pickup;
            let yaw = PI + facing.x.atan2(facing.z);
            m.push(r.pickup, Quat::from_rotation_y(yaw), 1.);
            radio(m, i, delta.length_squared() < 36. * 36., t, false);
            m.pop();
            m.push(r.pickup, Quat::from_rotation_y(delta.x.atan2(delta.z)), 1.);
            let p = UP * (1.5 + (t * 3.).sin() * 0.035);
            m.cuboid(p, v(1.26, 0.31, 0.039), INK);
            m.text(p + Vec3::Z * 0.027, Vec3::X, UP, CREW[i], 0.205, LED);
            m.pop();
        }
    }
}
