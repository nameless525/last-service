//! Attacks specific to a district. A cast follows the animation clock until
//! release. Only the acid and porcelain projectiles survive an interruption.
use super::*;
use crate::game::Enemy;

pub(super) const VESPER: u8 = 35;
pub(super) const SLICKER: u8 = 46;
pub(super) const BEAM: u8 = VESPER + 5;
pub(super) const SPIT: u8 = 41;
const POUNCE: u8 = 42;
pub(super) const MINE: u8 = 43;
const GAZE: u8 = 44;
const NEST: u8 = 45;
const HOOK: u8 = 46;
const SNARE: u8 = 47;
const HOP: u8 = 48;
const SKATE: u8 = 49;
const SLAM: u8 = 50;
pub(super) const RAIN: u8 = SLICKER + 5;
const PEARL: u32 = 0xfff0dd;
const INK: u32 = 0x100817;

pub(super) fn color(kind: u8) -> u32 {
    match kind {
        BEAM => 0xff7046,
        SPIT => 0xb9ff29,
        POUNCE => 0xff353c,
        MINE => 0xff6cb0,
        GAZE => 0xee63ff,
        NEST => 0xffb429,
        HOOK => 0xff345f,
        SNARE => 0x99cbff,
        HOP => 0xffb69a,
        SKATE => 0x36fcd9,
        SLAM => 0xff6831,
        RAIN => 0xffd935,
        _ => RED,
    }
}

pub(super) fn warning(fx: &mut Effects, g: &Game, pos: Vec3, kind: u8, rng: &mut Pcg32) {
    let launched = matches!(kind, SPIT | MINE)
        && g.hazards
            .iter()
            .any(|h| h.kind == kind && h.pos == pos && h.ttl < 2.);
    if launched
        && let Some(caster) = g
            .enemies
            .iter()
            .filter(|e| e.kind + 5 == kind && e.casting && e.attack >= 0.7)
            .min_by(|a, b| {
                a.target
                    .distance_squared(pos)
                    .total_cmp(&b.target.distance_squared(pos))
            })
    {
        let start = if kind == MINE {
            let slot = (0..3).find(|&i| crate::horde::mine_point(g, caster, i) == Some(pos));
            doll_origin(caster, slot.unwrap_or(0), 1.)
        } else {
            caster.head_center() + caster.heading * 0.34
        };
        fx.launches.push((kind, pos, start));
    }
    let height = if launched {
        0.08
    } else {
        match kind {
            BEAM => 1.2,
            GAZE => 1.7,
            SKATE | SNARE => 0.24,
            RAIN => 0.11,
            _ => 0.87,
        }
    };
    fx.spray(
        rng,
        Kind::Spark(color(kind)),
        pos + UP * height,
        UP * 1.35,
        2.4,
        7,
    );
}

pub(super) fn death(fx: &mut Effects, e: &Enemy, rng: &mut Pcg32) {
    let k = e.kind + 5;
    let head = e.head_center();
    let side = crate::game::front(e.yaw).cross(UP);
    let (material, height) = match k {
        BEAM | SNARE => (Kind::Feather, 1.5),
        MINE | SPIT | SLAM => (Kind::Ivory, 1.15),
        GAZE | HOP => (Kind::Petal, 1.55),
        SKATE => (Kind::Vapor, 0.2),
        _ => (Kind::Blood, 0.77),
    };
    for s in [-1., 1.] {
        let wing = if k == BEAM { 1.3 } else { 0.39 };
        let root = e.pos + UP * height + side * s * wing;
        fx.spray(
            rng,
            material,
            root,
            UP * 2.5 + side * s * 1.6,
            3.1,
            if k == SKATE { 3 } else { 10 },
        );
    }
    fx.spray(rng, Kind::Spark(color(k)), head, UP * 1.82, 4.3, 13);
}

pub(super) fn cast(m: &mut Mesh, g: &Game, e: &Enemy) {
    let kind = e.kind + 5;
    let t = sat(e.attack / 0.7);
    let head = e.head_center();
    let hue = color(kind);
    if t < 1. {
        m.glow(head, 0.25 + 0.18 * t, hue, 0.22 + 0.41 * t);
    }
    match kind {
        BEAM | HOOK => line(m, g, e, kind),
        POUNCE | SKATE | GAZE if e.attack < 0.92 => lane(m, g, e, kind),
        SPIT | MINE if t < 1. => {
            if kind == SPIT {
                droplet(m, head + e.heading * 0.34, 0.07 + 0.12 * t, t);
                landing(m, e.target, 2.5, hue, e.attack >= 0.34);
            } else {
                for i in 0..3 {
                    let Some(target) = crate::horde::mine_point(g, e, i) else {
                        continue;
                    };
                    let p = doll_origin(e, i, t);
                    doll(m, p, 0.58 + 0.42 * t, t);
                    blade(m, m.eye, p, e.pos + UP * 0.87, 0.016, glow(hue, t));
                    landing(m, target, 2.05, hue, e.attack >= 0.24);
                }
            }
        }
        NEST if t < 1. => nest(m, e, t),
        SNARE if t < 1. => veil(m, e.target, 4.1, t, false),
        SNARE if e.stage == 1 && e.attack < 0.88 => {
            for i in 0..5 {
                let end = g.pos + axis(i as f32 * 2.4) * 0.27 + UP * 0.39;
                let hem = e.target + UP * 0.13 + axis(i as f32 * 2.4 + e.attack * 24.) * 0.82;
                blade(m, m.eye, hem, end, 0.065, glow(hue, 1.15));
            }
        }
        HOP if e.attack < 0.7 + 0.3 * 0.48 / 0.95 => {
            let charge = if e.attack < 0.7 {
                0.53 * t
            } else {
                0.53 + 0.47 * (e.attack - 0.7) * 0.95 / (0.3 * 0.48)
            };
            let p = e.target + UP * 0.06;
            seal(m, p, 1.95, charge, hue);
            // Tufts pointing along the approach, one pair for each hop.
            for s in [-1., 1.] {
                for i in 0..=e.stage.min(1) {
                    let d = e.heading.cross(UP) * s;
                    let base = p + d * (0.16 + i as f32 * 0.43);
                    let apex = base + (e.heading + d * 0.25) * (1.15 - 0.41 * charge) + UP * 0.24;
                    let bend = base.lerp(apex, 0.61);
                    m.quad(
                        base,
                        bend - d * 0.15,
                        apex,
                        bend + d * 0.15,
                        glow(PEARL, 0.94),
                    );
                    blade(m, m.eye, base + UP * 0.01, apex, 0.074, glow(RED, 0.95));
                }
            }
        }
        SLAM => fingers(m, g, e),
        RAIN if t < 1. => {
            if e.attack < 0.28 {
                decoy(m, e.target, e.attack / 0.28);
            } else {
                rain(m, e.target, 2.85, (e.attack - 0.28) / 0.42, false);
            }
        }
        _ => {}
    }
}

fn doll_origin(e: &Enemy, i: usize, t: f32) -> Vec3 {
    let d = axis(i as f32 * TAU / 3. + 2. * t);
    e.pos + UP * (1.35 + t * 0.64) + d * 1.18
}

// A dotted preview before launch. The solid fuse only starts on release.
fn landing(m: &mut Mesh, center: Vec3, r: f32, hue: u32, locked: bool) {
    let p = center + UP * 0.064;
    let ink = glow(hue, if locked { 1.16 } else { 0.41 });
    for i in 0..20 {
        let a = axis(i as f32 * TAU / 20.);
        let b = axis((i as f32 + 0.71) * TAU / 20.);
        m.quad(
            p + a * r,
            p + b * r,
            p + b * (r - 0.09),
            p + a * (r - 0.09),
            ink,
        );
        if locked && i % 5 == 0 {
            m.tri(p + a * r, p + b * r, p + (a + b) * 0.42 * r, ink);
        }
    }
}

// The fixed edge is the reach. The expanding fine line is the clock.
fn seal(m: &mut Mesh, p: Vec3, r: f32, t: f32, hue: u32) {
    let power = 0.58 + 1.3 * t * t;
    let n = if m.eye.distance_squared(p) > 25. * 25. {
        20
    } else {
        40
    };
    let mut a = Vec3::X;
    for i in 1..=n {
        let b = axis(i as f32 * TAU / n as f32);
        let outer = p + a * r;
        let next = p + b * r;
        m.tri(p, outer, next, glow(hue, 0.054 * power));
        m.quad(
            outer,
            next,
            next - b * 0.093,
            outer - a * 0.093,
            glow(hue, power),
        );
        let q = r * (0.06 + t * 0.94);
        m.quad(
            p + a * q,
            p + b * q,
            p + b * (q - 0.04),
            p + a * (q - 0.04),
            glow(hue, 0.83),
        );
        if i % 2 == 0 {
            let h = UP * (0.13 + 0.29 * t.powi(3));
            m.tri(
                outer,
                next,
                (outer + next) * 0.5 + h,
                glow(hue, power * 0.49),
            );
        }
        a = b;
    }
}

// Pressure fronts run ahead of the scream. The hook's red barbs instead
// point back to the host. A successful latch stays attached to the player.
fn line(m: &mut Mesh, g: &Game, e: &Enemy, kind: u8) {
    let hook = kind == HOOK;
    let latched = hook && e.stage == 1 && e.attack >= 0.7 && e.attack < 0.94;
    let s = sat((e.attack - 0.7) / 0.1);
    if !latched && s >= 1. {
        return;
    }
    let head = e.head_center();
    let end = if latched { g.pos + UP * 0.92 } else { e.target };
    let dir = (end - head).normalize_or(e.heading);
    let side = dir.cross(UP).normalize_or(m.right);
    let up = side.cross(dir);
    let hue = color(kind);
    let charge = sat(e.attack / 0.7);
    let lock = if hook { 0.32 } else { 0.39 };
    let pulse = if e.attack < lock {
        0.42
    } else {
        0.83 + charge * charge * 0.72
    };
    let radius = if hook { 0.7 } else { 0.76 };
    if e.attack < 0.7 {
        for sign in [-1., 1.] {
            let x = side * sign * radius;
            let a = head + x;
            let b = end + x;
            m.quad(a, b, b - x * 0.038, a - x * 0.038, glow(hue, pulse));
            if hook {
                for i in 0..10 {
                    let u = (i as f32 + 1. - (charge * 5.).fract()) * 0.1;
                    let q = a.lerp(b, u);
                    let bend = q + x * 0.23 + dir * 0.32;
                    m.tri(q, bend, q + dir * 0.23, glow(hue, pulse));
                    blade(m, m.eye, q, bend, 0.018, glow(PEARL, pulse));
                }
            }
        }
        if hook {
            let root = head + dir * (0.16 + 0.76 * charge);
            m.tube(head, root, 0.092, 0.044, 6, Mat::lit(0xb8213f, 0.45));
            m.glow(root, 0.28, hue, pulse);
        } else {
            blade(m, m.eye, head, end, 0.033 * charge, glow(hue, pulse));
            m.light(head + dir * 0.4, hue, pulse * 2., 3.);
        }
    }
    if !hook {
        for i in 0..4 {
            let u = (charge * 2.45 + i as f32 * 0.25 + s).fract();
            let center = head.lerp(end, u);
            if center.distance_squared(m.eye) < 1. {
                continue;
            }
            let r = radius * (0.49 + u * 0.51 + s * 0.9);
            for j in 0..20 {
                let theta = TAU * j as f32 / 20.;
                let arc = |a: f32| (side * a.cos() + up * a.sin()) * r;
                let a = arc(theta);
                let b = arc(theta + TAU / 20.);
                m.quad(
                    center + a,
                    center + b,
                    center + b * 0.954,
                    center + a * 0.954,
                    glow(hue, pulse * (1. - s)),
                );
                let point = (a + b) * (0.54 + 0.061 * (theta * 7. + charge * 35.).sin());
                m.tri(
                    center + a,
                    center + b,
                    center + point,
                    glow(PEARL, 0.48 * pulse * (1. - s)),
                );
            }
        }
        if e.attack >= 0.7 {
            let width = 0.14 * (1. - s);
            m.tube(head, end, width, width, 6, glow(PEARL, 4. * (1. - s)));
            blade(m, m.eye, head, end, width * 3.9, glow(hue, 0.65 * (1. - s)));
        }
    } else if e.attack >= 0.7 {
        let tip = if latched { end } else { end.lerp(head, s * s) };
        let mut a = head;
        for i in 1..=12 {
            let u = i as f32 / 12.;
            let b =
                head.lerp(tip, u) + side * (0.47 * u * (1. - u) * (u * 11. + e.attack * 84.).sin());
            m.tube(
                a,
                b,
                0.076 - 0.03 * u,
                0.064 - 0.03 * u,
                5,
                Mat::lit(0x922331, 0.38),
            );
            blade(
                m,
                m.eye,
                a + up * 0.065,
                b + up * 0.065,
                0.023,
                glow(hue, 1.6),
            );
            if i % 2 == 0 {
                for sign in [-1., 1.] {
                    let tooth = b + side * 0.15 * sign - dir * 0.28;
                    m.tri(a, b, tooth, Mat::lit(0xfbaf8c, 0.79));
                }
            }
            a = b;
        }
        if latched {
            seal(
                m,
                e.pos + UP * 0.065,
                2.45,
                sat((e.attack - 0.7) / 0.24),
                hue,
            );
        }
    }
}

fn lane(m: &mut Mesh, g: &Game, e: &Enemy, kind: u8) {
    let (width, extra, lock) = match kind {
        SKATE => (1.4, 2.8, 0.29),
        GAZE => (1.5, 1.4, 0.31),
        _ => (1.44, 1.9, 0.43),
    };
    let dir = e.heading;
    let p = e.pos + UP * 0.07;
    let mut length = ((e.target - e.pos).dot(dir) + extra)
        .min(g.trace_world(e.pos + UP * 0.28, dir, 0.))
        .min(g.trace_world(e.pos + UP * 0.98, dir, 0.));
    if e.pos.y > 0.2 {
        let mut distance = 0.25;
        while distance < length {
            if (g.map.floor(e.pos + dir * distance, 0.05) - e.pos.y).abs() > 0.2 {
                length = distance - 0.25;
                break;
            }
            distance += 0.25;
        }
    }
    if length <= 0.05 {
        return;
    }
    let hue = color(kind);
    let n = length.ceil() as i32;
    let t = sat(e.attack / 0.7);
    let power = if e.attack < lock {
        0.46
    } else {
        0.82 + 0.71 * t
    };
    for s in [-1., 1.] {
        let out = dir.cross(UP) * s;
        let a = p + out * width;
        let b = a + dir * length;
        m.quad(p, a, b, p + dir * length, glow(hue, 0.047 * power));
        m.quad(a, b, b - out * 0.067, a - out * 0.067, glow(hue, power));
        for i in 0..n {
            let u = (i as f32 + 0.5) / n as f32;
            let beat = sat(1. - (u - t).abs() * 4.);
            let q = a.lerp(b, u) - out * 0.26;
            let ink = glow(hue, power * (0.58 + beat));
            match kind {
                SKATE => {
                    let crest = q + dir * 0.33 + UP * (0.14 + 0.19 * beat);
                    m.tri(q - dir * 0.42, q + dir * 0.11, crest, ink);
                    blade(m, m.eye, q - dir * 0.42, crest, 0.031, glow(PEARL, power));
                }
                GAZE => {
                    // Pairs of blinking eyes print themselves along her path.
                    let slit = out * (0.075 + 0.098 * beat);
                    let arm = dir * 0.34;
                    m.quad(q - arm, q - slit, q + arm, q + slit, ink);
                    m.quad(
                        q - arm * 0.28,
                        q - slit,
                        q + arm * 0.28,
                        q + slit,
                        Mat::new(INK).alpha(0.88),
                    );
                }
                _ => {
                    for j in 0..3 {
                        let claw = q - out * (0.135 * j as f32);
                        blade(
                            m,
                            m.eye,
                            claw - dir * 0.26,
                            claw + dir * 0.35 + out * 0.19,
                            0.048,
                            ink,
                        );
                    }
                }
            }
        }
        if e.attack >= 0.7 {
            for i in 0..5 {
                let h = if kind == SKATE { 0.05 } else { 0.31 };
                let point = a - out * 0.37 + UP * (h * i as f32);
                blade(
                    m,
                    m.eye,
                    point,
                    point - dir * (1.74 + 0.85 * (i as f32 * 2.4).sin()),
                    0.062,
                    glow(hue, 0.75),
                );
            }
        }
    }
}

// Phalanges uncurl along the five real collision segments. As each one
// lands its preview disappears, leaving a short, receding bone ridge.
fn fingers(m: &mut Mesh, g: &Game, e: &Enemy) {
    let hue = color(SLAM);
    for i in 0..5 {
        let hit = 0.7 + i as f32 * 0.05;
        let age = (e.attack - hit) / 0.047;
        if age >= 1. {
            continue;
        }
        let Some((a, b)) = crate::horde::finger_lane(g, e, i) else {
            continue;
        };
        let start = a + UP * 0.064;
        let end = b + UP * 0.064;
        let d = (end - start).normalize_or(e.heading);
        let x = d.cross(UP) * 0.97;
        let seconds =
            (0.7 - e.attack).max(0.) * 1.17 / 0.7 + (hit - e.attack.max(0.7)) * 1.54 / 0.3;
        let charge = sat(1. - seconds / 1.03);
        let power = if e.attack < 0.22 {
            0.27
        } else {
            0.42 + charge.powi(2) * 1.6
        };
        if age < 0. {
            m.quad(
                start - x,
                end - x,
                end + x,
                start + x,
                glow(hue, 0.068 * power),
            );
            for sign in [-1., 1.] {
                let off = x * sign;
                m.quad(
                    start + off,
                    end + off,
                    end + off * 0.938,
                    start + off * 0.938,
                    glow(hue, power),
                );
            }
            let edge = start.lerp(end, charge);
            m.quad(
                edge - x,
                edge + x,
                edge + x - d * 0.14,
                edge - x - d * 0.14,
                glow(PEARL, power * 0.8),
            );
        }
        for j in 0..5 {
            let root = start.lerp(end, j as f32 * 0.2);
            let tip = start.lerp(end, (j + 1) as f32 * 0.2);
            let h = if age >= 0. {
                (1. - age) * 0.62
            } else {
                0.04 + charge * 0.11
            };
            let mid = root.lerp(tip, 0.6) + UP * h;
            let w = x * (0.34 + 0.17 * charge);
            let fade = 1. - sat(age);
            for off in [w, -w] {
                m.quad(
                    root,
                    root + off,
                    tip + off * 0.76,
                    tip,
                    Mat::new(INK).alpha(0.46 * fade),
                );
                m.tri(
                    root + off,
                    tip + off * 0.76,
                    mid,
                    glow(hue, 0.32 * power * fade),
                );
                blade(m, m.eye, root + off, mid, 0.034, glow(PEARL, power * fade));
            }
            if j == 4 {
                m.tri(mid - w, mid + w, tip, glow(PEARL, power * fade));
            }
        }
    }
}

fn droplet(m: &mut Mesh, p: Vec3, r: f32, t: f32) {
    let hue = color(SPIT);
    m.ball(p, v(r, r * 1.16, r), 7, 4, Mat::lit(0x70891f, 0.53));
    m.glow(p, 2.9 * r, hue, 0.68);
    for i in 0..5 {
        let a = i as f32 * 2.4 + 8. * t;
        let gleam = p + (m.right * a.cos() + m.up * a.sin()) * r;
        blade(
            m,
            m.eye,
            gleam,
            gleam + m.up * r * 0.74,
            0.16 * r,
            glow(hue, 1.7),
        );
    }
}

pub(super) fn pool(m: &mut Mesh, h: &Hazard) {
    let p = h.pos + UP * 0.045;
    let r = h.radius;
    let hue = color(SPIT);
    let age = h.ttl - h.life;
    let close = m.eye.distance_squared(p) < 22. * 22.;
    let n = if close { 24 } else { 12 };
    let mut a = Vec3::X;
    let power = 0.58 + 0.42 * sat(h.life * 2.);
    for i in 1..=n {
        let b = axis(i as f32 * TAU / n as f32);
        let edge = p + a * r;
        let next = p + b * r;
        m.tri(p, edge, next, Mat::lit(0x566908, 0.62).alpha(0.75));
        m.quad(
            edge,
            next,
            next - b * 0.058,
            edge - a * 0.058,
            glow(hue, power),
        );
        if close && i % 3 == 0 {
            let cycle = (age * 1.47 + 0.39 * i as f32).fract();
            let q = p
                + b * r * (0.49 + 0.34 * (p.z + i as f32 * 4.1).sin())
                + UP * cycle * cycle * 0.46;
            let size = 0.021 + cycle * (1. - cycle) * 0.24;
            m.glow(q, size * 2.4, hue, 1.);
            blade(
                m,
                m.eye,
                q - UP * size,
                q + UP * size,
                size,
                glow(PEARL, power),
            );
        }
        a = b;
    }
}

// A miniature china face with a painted bob and hinged jaw. Keep its
// sockets turned toward the camera as it rolls to a stop.
fn doll(m: &mut Mesh, p: Vec3, size: f32, phase: f32) {
    let normal = (m.eye - p).normalize_or(Vec3::Z);
    let angle = phase * 5.6;
    let x = (m.right * angle.cos() + m.up * angle.sin()) * size;
    let y = normal.cross(x).normalize_or(m.up) * size;
    let z = normal * size;
    let china = Mat::lit(PEARL, 0.71);
    let black = Mat::lit(INK, 0.31);
    let r = 0.222 * size;
    m.ball(p, Vec3::splat(r), 8, 5, china);
    m.ball(p + y * 0.1 - z * 0.086, Vec3::splat(r * 0.96), 7, 4, black);
    for s in [-1., 1.] {
        let eye = p + z * 0.206 + x * s * 0.087 + y * 0.017;
        m.ball(eye, Vec3::splat(size * 0.054), 5, 3, black);
        m.glow(eye + z * 0.052, size * 0.046, RED, 2.6);
        blade(
            m,
            m.eye,
            eye + z * 0.017,
            eye - y * 0.14,
            0.014 * size,
            Mat::lit(0x94081a, 0.67),
        );
        let ear = p + x * s * 0.21 + y * 0.094;
        m.tri(
            ear,
            ear + x * s * 0.157,
            ear + x * s * 0.09 + y * 0.149,
            Mat::lit(0xef204b, 0.73),
        );
    }
    let lip = p - y * 0.095 + z * 0.205;
    m.quad(
        lip - x * 0.059,
        lip + y * 0.036,
        lip + x * 0.059,
        lip - y * (0.043 + phase * 0.053),
        black,
    );
    m.glow(p, 0.56 * size, color(MINE), 0.39);
}

pub(super) fn projectile(m: &mut Mesh, source: Option<Vec3>, h: &Hazard, t: f32) {
    let acid = h.kind == SPIT;
    let p = h.pos + UP * if acid { 0.11 } else { 0.32 };
    let launch = source.unwrap_or(p + UP * 2.);
    let progress = if acid {
        t
    } else {
        sat((h.ttl - h.life) / 0.56)
    };
    let arc = |s: f32| launch.lerp(p, s) + UP * s * (1. - s) * 8.2;
    let q = arc(progress);
    if m.eye.distance_squared(q) < 0.44 {
        return;
    }
    if acid {
        droplet(m, q, 0.19, t);
    } else {
        doll(
            m,
            q + UP * 0.053 * (t * 26.).sin(),
            1.,
            progress + 0.061 * (t * 13.).sin(),
        );
        m.light(q + UP * 0.2, color(MINE), 0.56 + 1.7 * t, 2.7);
    }
    if progress < 1. {
        for i in 0..6 {
            let a = (progress - 0.025 * i as f32).max(0.);
            if a == 0. {
                break;
            }
            blade(
                m,
                m.eye,
                arc(a),
                arc((a - 0.03).max(0.)),
                0.114 - 0.017 * i as f32,
                glow(color(h.kind), 1.21),
            );
        }
    }
}

fn nest(m: &mut Mesh, e: &Enemy, t: f32) {
    let hue = color(NEST);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let d = axis(a);
        let pulse = (t * 22. + a * 3.).sin();
        let root = e.pos + d * 1.13 + UP * 0.08;
        let sac = root + UP * (0.13 + t * (0.74 + 0.29 * pulse)) - d * 0.14;
        let r = 0.068 + t * (0.123 + 0.053 * pulse);
        m.ball(sac, v(r, r * 1.24, r), 6, 3, Mat::lit(0x3c101f, 0.41));
        m.glow(sac, 2.46 * r, hue, 0.64 + t * 0.35);
        for sign in [-1., 1.] {
            let limb = sac + d * r + d.cross(UP) * sign * r * 1.43;
            blade(m, m.eye, sac + d * r, limb, 0.036, glow(hue, 1.4));
            blade(
                m,
                m.eye,
                limb,
                root + d.cross(UP) * sign * r,
                0.028,
                glow(PEARL, 0.86),
            );
        }
    }
    m.light(e.head_center() + e.heading * 0.33, hue, t * 3.2, 2.8);
}

fn veil(m: &mut Mesh, center: Vec3, r: f32, t: f32, hit: bool) {
    let p = center + UP * 0.073;
    let hue = color(SNARE);
    let phase = if hit { 1. + t } else { t };
    let fade = if hit { 1. - t } else { 0.53 + 0.47 * t };
    let height = if hit {
        0.62 + 1.81 * (t * TAU * 0.5).sin()
    } else {
        0.11 + 0.51 * t * t
    };
    if !hit {
        seal(m, p, r, t, hue);
    }
    for i in 0..10 {
        let a = i as f32 * TAU / 10. + phase * 1.5;
        let reach = if hit { 1. - 0.93 * t.sqrt() } else { 1. };
        let at = |u: f32| p + axis(a + u * 0.81) * (r * reach * (1. - 0.34 * u)) + UP * u * height;
        let mut base = at(0.);
        let mut w = axis(a).cross(UP) * 0.32;
        for j in 1..=5 {
            let u = j as f32 / 5.;
            let tip = at(u);
            let v = axis(a + u * 0.81).cross(UP) * (0.32 - u * 0.27);
            m.quad(
                base - w,
                base + w,
                tip + v,
                tip - v,
                Mat::lit(0xc1c6d7, 0.74).alpha(0.39 * fade),
            );
            blade(m, m.eye, base + w, tip + v, 0.029, glow(PEARL, fade));
            blade(m, m.eye, base - w, tip - v, 0.043, glow(hue, 1.35 * fade));
            base = tip;
            w = v;
        }
        blade(m, m.eye, base, p, 0.018, glow(hue, 0.67 * fade));
    }
}

fn decoy(m: &mut Mesh, p: Vec3, t: f32) {
    let opacity = 0.81 * (1. - (t * 2. - 1.).powi(4));
    let right = m.right;
    let collar = p + UP * (1.84 + 0.09 * (t * 31.).sin());
    for i in -6..6 {
        let x = i as f32 / 6.;
        let hem = p + right * x * 0.75 + UP * (0.12 + 0.11 * (t * 23. + i as f32).sin());
        let shoulder = collar + right * x * 0.44 - UP * 0.19 * x * x;
        m.quad(
            hem,
            hem + right * 0.12,
            shoulder + right * 0.072,
            shoulder,
            glow(color(RAIN), opacity),
        );
        blade(m, m.eye, shoulder, hem, 0.027, Mat::new(INK).alpha(opacity));
    }
    let head = collar + right * 0.55 + UP * 0.11;
    blade(m, m.eye, collar, head, 0.18, glow(PEARL, opacity));
    m.ball(
        head,
        Vec3::splat(0.21),
        7,
        4,
        Mat::lit(PEARL, 0.67).alpha(opacity),
    );
    m.glow(head, 0.63, color(RAIN), opacity);
}

fn rain(m: &mut Mesh, center: Vec3, r: f32, t: f32, hit: bool) {
    let p = center + UP * 0.067;
    let hue = color(RAIN);
    if !hit {
        seal(m, p, r, t, hue);
    }
    for i in 0..36 {
        let a = i as f32 * 2.399;
        let d = axis(a);
        let q = p + d * r * (0.55 + 0.44 * (a * 1.7).sin());
        if hit {
            let top = q + UP * (0.36 + 1.47 * (a * 4.).cos().abs());
            let tip = top + UP * (t * 2.) + d * t;
            blade(
                m,
                m.eye,
                q.lerp(tip, t),
                tip,
                0.059,
                glow(if i % 3 == 0 { PEARL } else { hue }, 1.53 * (1. - t)),
            );
        } else {
            let u = (i as f32 * 0.37 + 3.24 * t).fract();
            let drip = q + UP * (4.7 * (1. - u));
            blade(
                m,
                m.eye,
                drip,
                drip + UP * (0.43 + t * 0.83),
                0.019 + 0.008 * t,
                glow(hue, t + 0.42),
            );
            blade(
                m,
                m.eye,
                q - d * u * 0.31,
                q + d * u * 0.31,
                0.026,
                glow(PEARL, 1. - u),
            );
        }
    }
}

pub(super) fn blast(fx: &mut Effects, pos: Vec3, kind: u8, radius: Option<f32>, rng: &mut Pcg32) {
    let (height, r, life) = match kind {
        BEAM | HOOK => (0., 0.72, 0.28),
        SPIT | MINE => (0.067, radius.unwrap_or(2.05), 0.41),
        NEST => (0.75, 1.91, 0.46),
        SNARE => (0., 4.1, 0.59),
        HOP => (0.09, 1.95, 0.31),
        RAIN => (0., 2.85, 0.42),
        SLAM => (0.08, 0.92, 0.26),
        _ => (0.13, 1.34, 0.24),
    };
    let p = pos + UP * height;
    fx.emit(Kind::Burst(kind), p, Vec3::ZERO, life, r, rng);
    fx.spray(
        rng,
        Kind::Spark(color(kind)),
        p,
        UP * 2.6,
        4.4,
        if kind == SLAM { 6 } else { 12 },
    );
    match kind {
        MINE | SLAM => fx.spray(
            rng,
            Kind::Ivory,
            p + UP * 0.11,
            UP * 3.3,
            4.8,
            if kind == MINE { 18 } else { 5 },
        ),
        NEST | HOOK => fx.spray(rng, Kind::Blood, p, UP * 2.6, 5., 9),
        HOP | GAZE => fx.spray(rng, Kind::Petal, p, UP * 1.6, 4., 11),
        _ => {}
    }
}

pub(super) fn impact(m: &mut Mesh, fx: &Particle, kind: u8) {
    let t = fx.age / fx.life;
    let fade = 1. - t;
    let hue = color(kind);
    let p = fx.p;
    let r = fx.size;
    let power = fade * fade;
    m.light(p + UP * 0.52, hue, 6.1 * power, 3.8);
    m.glow(p + UP * 0.28, 1.21, hue, power * 1.39);
    match kind {
        SNARE => veil(m, p, r, t, true),
        RAIN => rain(m, p, r, t, true),
        HOOK | BEAM => {
            let x = m.right;
            let y = m.up;
            for s in [-1., 1.] {
                if kind == BEAM {
                    blade(
                        m,
                        m.eye,
                        p,
                        p + x * s * (1. + 2. * t),
                        0.063 * fade,
                        glow(PEARL, 2. * power),
                    );
                } else {
                    for i in -3..=3 {
                        let offset = i as f32 * 0.104;
                        let jaw = p + x * offset + y * s * (0.54 * fade - offset * offset);
                        m.tri(
                            jaw - x * 0.053,
                            jaw + x * 0.053,
                            jaw - y * s * 0.18,
                            glow(PEARL, power),
                        );
                    }
                }
            }
        }
        _ => {
            let count = if kind == SLAM { 7 } else { 14 };
            for i in 0..count {
                let a = fx.spin + i as f32 * TAU / count as f32;
                let out = axis(a);
                let side = out.cross(UP);
                let root = p + out * r * (1. - fade * fade);
                let h = 0.34 + 0.35 * (3. * a).sin().abs();
                let tip = root + UP * (h * fade) + out * fade * 0.37;
                if kind == SPIT || kind == NEST {
                    let high = root + UP * (4. * t * fade * h);
                    blade(m, m.eye, root, high, 0.085 * fade, glow(hue, fade));
                    m.glow(high, 0.13 * fade, hue, 1.);
                } else {
                    let curl = if matches!(kind, GAZE | POUNCE | SKATE) {
                        0.54
                    } else {
                        0.
                    };
                    let point = tip + side * curl;
                    m.tri(
                        root - side * 0.093,
                        root + side * 0.093,
                        point,
                        glow(hue, fade),
                    );
                    blade(
                        m,
                        m.eye,
                        root,
                        point,
                        0.036 * fade,
                        glow(PEARL, 1.8 * power),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> Game {
        let mut g = Game::new(87);
        g.enemies.clear();
        g.map.traps.clear();
        g.barrels.clear();
        for k in &mut g.kiosks {
            k.pos = Vec3::splat(95.);
        }
        g.pos = Vec3::Z * 8.;
        g.map.navigate(g.pos);
        g
    }

    #[test]
    fn casts_track_animation_and_release_at_combat_positions() {
        let eye = v(0., 2., 11.);
        let mut mesh = Mesh::default();
        let template = arena();
        for attack in BEAM..=RAIN {
            let mut g = template.clone();
            g.spawn(
                attack - 5,
                if attack == BEAM { UP * 4. } else { Vec3::ZERO },
            );
            if attack == GAZE {
                g.yaw = std::f32::consts::PI;
            }
            g.enemies[0].special = 0.;
            let mut fx = Effects::default();
            let mut seen = false;
            let mut blasts = 0;
            for _ in 0..175 {
                g.events.clear();
                g.time += DT;
                crate::horde::chase(&mut g, DT);
                fx.tick(&g);
                mesh.clear(eye, Vec3::X, UP);
                nightmares::telegraphs(&mut mesh, &g, eye);
                seen |= mesh.trans.len() > 12 && g.enemies[0].attack < 0.7;
                assert!(
                    mesh.trans.len() + mesh.vertices.len() < 4800,
                    "cast {attack}"
                );
                for &event in &g.events {
                    if let Event::Blast { kind, pos } = event
                        && kind == attack
                    {
                        blasts += 1;
                        assert!(fx.particles.iter().any(
                            |p| matches!(p.kind, Kind::Burst(k) if k==kind)
                                && p.age == 0.
                                && (p.p - pos).with_y(0.).length() < 0.001
                        ));
                    }
                }
                for p in &fx.particles {
                    p.draw(&mut mesh, eye);
                }
                for h in &g.hazards {
                    let launch = fx
                        .launches
                        .iter()
                        .find(|(kind, target, _)| *kind == h.kind && *target == h.pos);
                    danger(&mut mesh, launch.map(|a| a.2), h, eye);
                }
                assert!(
                    mesh.trans
                        .iter()
                        .chain(&mesh.vertices)
                        .all(|v| Vec3::from_array(v.pos).is_finite()
                            && Vec3::from_array(v.normal).is_finite())
                );
            }
            assert!(seen && blasts > 0, "attack {attack}");
            if attack == SLAM {
                assert_eq!(blasts, 5);
            }
            if attack == MINE {
                assert_eq!(blasts, 3);
            }
        }
    }

    #[test]
    fn launch_points_persist_until_impact_and_active_acid_stays_on_the_floor() {
        let mut g = arena();
        let mut fx = Effects::default();
        for kind in [SPIT, MINE] {
            let mut e = Enemy::new(kind - 5, Vec3::ZERO);
            e.target = g.pos;
            e.heading = Vec3::Z;
            e.casting = true;
            e.attack = 0.7;
            g.enemies.push(e);
            let ttl = if kind == MINE { 1.1 } else { 0.85 };
            g.hazards.push(Hazard {
                life: ttl,
                ttl,
                kind,
                pos: g.pos,
                radius: 2.5,
            });
            g.events.push(Event::Warning { pos: g.pos, kind });
        }
        fx.tick(&g);
        let launches = fx.launches.clone();
        assert_eq!(launches.len(), 2);
        assert_ne!(launches[0].2, launches[1].2);
        g.enemies.clear();
        g.events.clear();
        fx.tick(&g);
        assert_eq!(fx.launches, launches);
        g.hazards[0].life = 3.;
        g.hazards[0].ttl = 3.;
        fx.tick(&g);
        assert_eq!(fx.launches, [launches[1]]);
        let mut m = Mesh::default();
        let eye = v(0., 1.8, 11.);
        m.clear(eye, Vec3::X, UP);
        danger(&mut m, Some(UP * 8.), &g.hazards[0], eye);
        assert!(!m.trans.is_empty() && m.vertices.is_empty());
        assert!(m.trans.iter().all(|v| v.pos[1] < 0.75));
    }
}
