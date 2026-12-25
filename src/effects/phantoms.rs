//! Interruptible casts live with the enemy. Only the release and debris
//! have an independent lifetime, so killing a caster clears the danger.
use super::*;
use crate::game::Enemy;

const HUSH: u8 = 31;
const MEDUSA: u8 = 32;
const CROOKED: u8 = 33;
pub(super) const RAT_KING: u8 = 34;
pub(super) const LISTEN: u8 = 35;
pub(super) const STORM: u8 = 36;
pub(super) const RUSH: u8 = 37;
pub(super) const SWARM: u8 = 38;
const PALE: u32 = 0xfff4da;

pub(super) fn cast(m: &mut Mesh, g: &Game, e: &Enemy) {
    match e.kind {
        HUSH if e.attack < 0.7 => listen(m, e),
        MEDUSA => storm(m, g, e),
        CROOKED if e.attack < 0.94 => road(m, g, e, false),
        RAT_KING if e.attack < 0.7 => road(m, g, e, true),
        RAT_KING if e.attack < 0.94 && e.stage != 1 => swarm(m, e),
        _ => {}
    }
}

// The pressure ridges close on both ears while listening. They reverse
// direction and turn red as soon as a shot has been heard.
fn listen(m: &mut Mesh, e: &Enemy) {
    let t = e.attack / 0.7;
    let heard = e.stage == 1;
    let hue = if heard { RED } else { attack_color(LISTEN) };
    let power = if heard {
        1.7
    } else if e.attack >= 0.3 {
        1.06
    } else {
        0.49
    };
    let head = e.head_center();
    for sign in [-1., 1.] {
        let side = e.heading.cross(UP) * sign;
        let ear = head + side * 0.72 + UP * 0.35;
        m.glow(ear, 0.79, hue, 0.48 * power);
        for i in 0..3 {
            let pulse = (t * 1.78 + i as f32 / 3.).fract();
            let wave = if heard { pulse } else { 1. - pulse };
            let r = 0.55 + wave;
            let point = |s: f32| {
                let angle = s * 1.05 - 0.14;
                ear + r * (side * angle.cos() + UP * angle.sin())
            };
            for j in -6..6 {
                let a = point(j as f32 / 6.);
                let b = point((j + 1) as f32 / 6.);
                let width = (0.043 - 0.005 * (j as f32).abs()) * side;
                let opacity = power * 4. * wave * (1. - wave);
                m.quad(a, b, b + width, a + width, glow(hue, opacity));
                if heard {
                    let tip = (a + b) * 0.5 + side * 0.17 * (t * 47. + j as f32 * 2.36).sin();
                    m.tri(a, b, tip, glow(PALE, opacity * 0.84));
                }
            }
        }
    }
    if heard {
        m.light(head + e.heading * 0.5, hue, 3.6, 3.7);
    }
}

// The three marks share their positions with the damage check. Keep the
// next two quiet until the first leader has almost reached the pavement.
fn storm(m: &mut Mesh, g: &Game, e: &Enemy) {
    for i in 0..3 {
        let release = 0.7 + i as f32 * 0.1;
        if e.attack >= release {
            continue;
        }
        let Some(pos) = crate::horde::storm_point(g, e, i) else {
            continue;
        };
        let p = pos + UP * 0.073;
        // Before release the attack advances 0.7 in 1.4 s. Recovery
        // advances the remaining 0.3 over 1.35 s.
        let seconds = (0.7 - e.attack).max(0.) * 2. + (release - e.attack.max(0.7)) * 4.5;
        let charge = sat(1. - seconds / 0.94);
        let hue = attack_color(STORM);
        let strength = 0.37 + charge * 1.34;
        let radius = 2.35;
        let core = p + UP * (0.16 + 6. * (1. - charge).powi(2));
        let mut prev = Vec3::X;
        for j in 1..=36 {
            let d = axis(j as f32 * TAU / 36.);
            let a = p + prev * radius;
            let b = p + d * radius;
            m.tri(p, a, b, glow(hue, 0.037 * strength));
            m.quad(a, b, b - d * 0.084, a - prev * 0.084, glow(hue, strength));
            if j % 3 == 0 && charge > 0. {
                let channel = b - d * (radius * (1. - charge));
                let tip = channel + UP * (0.17 + 0.11 * (turbulence(j) + charge));
                blade(m, m.eye, channel, tip, 0.032, glow(PALE, strength));
            }
            prev = d;
        }
        if charge > 0. {
            m.glow(core, 0.94, hue, charge);
            m.light(core, hue, 2.4 * charge, 4.);
            for j in 0..5 {
                let d = axis(j as f32 * TAU / 5. + charge);
                let tip = core + UP * 1.4 + d * 0.32;
                blade(m, m.eye, tip, core, 0.027, glow(hue, charge));
            }
        }
    }
}

fn turbulence(i: i32) -> f32 {
    (i as f32 * 2.399).sin()
}

// Low, crooked scratch marks distinguish the jumpable rush from the
// denser, wider line of rat tracks.
fn road(m: &mut Mesh, g: &Game, e: &Enemy, rats: bool) {
    let p = e.pos + UP * 0.062;
    let f = e.heading;
    let side = f.cross(UP);
    let (width, reach, lock, kind) = if rats {
        (1.9, 19.2, 0.25, SWARM)
    } else {
        (1.25, (e.target - e.pos).dot(f) + 3., 0.28, RUSH)
    };
    let mut length = g.trace_world(p + UP * 0.25, f, 0.).min(reach);
    if e.pos.y > 0.16 {
        // Stop the windup on the roof that supports the caster.
        let mut step = 0.25;
        while step < length {
            if e.pos.y - g.map.floor(p + f * step, 0.) > if rats { 0.16 } else { 0.3 } {
                length = step;
                break;
            }
            step += 0.25;
        }
    }
    if length <= 0. {
        return;
    }
    let color = attack_color(kind);
    let strength = if e.attack < lock { 0.41 } else { 1.12 };
    let count = (length * 1.08).ceil() as i32;
    let lead = sat(e.attack / 0.7);
    for sign in [-1., 1.] {
        let out = side * sign;
        let a = p + out * width;
        let b = a + f * length;
        m.quad(p, a, b, p + f * length, glow(color, 0.046 * strength));
        m.quad(
            a,
            b,
            b - out * 0.049,
            a - out * 0.049,
            glow(color, strength),
        );
        for j in 0..count {
            let t = (j as f32 + 0.5) / count as f32;
            let foot = a.lerp(b, t);
            let pulse = sat(1. - (t - lead).abs() * 4.);
            let rake = f * (0.21 + 0.19 * pulse) - out * 0.34;
            let ink = glow(color, (0.67 + pulse) * strength);
            for n in 0..3 {
                let base = foot - f * (0.28 - n as f32 * 0.101);
                blade(m, m.eye, base, base + rake, 0.037, ink);
            }
            if rats && j % 3 == 0 {
                let track = foot - out * (0.47 + 0.24 * turbulence(j));
                rat(m, track, f, e.attack * 37. + j as f32, 0.73);
            }
        }
        if !rats && e.attack >= 0.7 {
            for j in 0..5 {
                let trail = a - out * (0.19 + 0.12 * j as f32) + UP * (0.04 * j as f32);
                blade(
                    m,
                    m.eye,
                    trail,
                    trail - f * (1.5 + 0.74 * turbulence(j)),
                    0.026,
                    glow(color, 0.87),
                );
            }
        }
    }
}

// Low wedges with a humped spine, two ears, pricked eyes and a naked tail.
// Animating the spine and the tail out of phase breaks up the moving mass.
fn rat(m: &mut Mesh, p: Vec3, f: Vec3, phase: f32, size: f32) {
    let x = f.cross(UP) * size;
    let f = f * size;
    let y = UP * size;
    let fur = Mat::lit(0x211a25, 0.28);
    let skin = Mat::lit(0xad655c, 0.48);
    let back = p + y * (0.231 + 0.045 * phase.sin()) - f * 0.075;
    let rump = p - f * 0.22 + y * 0.091;
    let snout = p + f * 0.32 + y * (0.086 + 0.029 * phase.cos());
    let neck = p + f * 0.148 + y * 0.18;
    for sign in [-1., 1.] {
        let flank = p + y * 0.034 + x * sign * 0.139;
        let cheek = snout - f * 0.131 + x * 0.083 * sign;
        let ear = neck + x * 0.072 * sign;
        m.tri(rump, back, flank, fur);
        m.quad(back, neck, cheek, flank, fur);
        m.tri(neck, snout, cheek, fur);
        m.tri(
            ear - f * 0.059,
            ear + y * 0.061 + x * sign * 0.041,
            ear + f * 0.039,
            skin,
        );
        let gleam = cheek.lerp(neck, 0.42) + x * sign * 0.018;
        m.tri(
            gleam - y * 0.017,
            gleam + y * 0.024,
            gleam + f * 0.051,
            glow(0xff7d31, 2.),
        );
    }
    let bend = rump - f * 0.23 + x * 0.124 * phase.sin() - y * 0.052;
    let tip = bend - f * 0.21 + x * 0.151 * (phase - 1.5).sin();
    m.quad(
        rump - x * 0.021,
        rump + x * 0.021,
        bend + x * 0.016,
        bend - x * 0.016,
        skin,
    );
    m.tri(bend - x * 0.016, bend + x * 0.016, tip, skin);
    blade(m, m.eye, back, neck, 0.015 * size, glow(0xb7a196, 0.41));
}

fn swarm(m: &mut Mesh, e: &Enemy) {
    let p = e.target + UP * 0.048;
    let side = e.heading.cross(UP);
    let hue = attack_color(SWARM);
    let age = (e.attack - 0.7) * 5.;
    let x = side * 1.9;
    let z = e.heading * 1.5;
    stain(m, p, x * 1.12, z * 1.22, age, 0x09050d, 0.96, 22);
    // The pack still runs after a crossing, but can only hit once.
    for s in [-1., 1.].into_iter().filter(|_| e.stage == 0) {
        let a = p + x * s;
        let b = p + z * s;
        m.quad(
            a - z,
            a + z,
            a + z - x * 0.023 * s,
            a - z - x * 0.023 * s,
            glow(hue, 0.83),
        );
        m.quad(
            b - x,
            b + x,
            b + x - z * 0.043 * s,
            b - x - z * 0.043 * s,
            glow(hue, if s > 0. { 1.67 } else { 0.51 }),
        );
    }
    let count = if m.eye.distance_squared(p) < 24. * 24. {
        48
    } else {
        24
    };
    for i in 0..count {
        let phase = i as f32 * 2.399 + age * 27.;
        let along = (i / 8) as f32 / ((count / 8) - 1) as f32 - 0.5;
        let across = (i % 8) as f32 - 3.5;
        let foot = p
            + side * (across * 0.464 + phase.cos() * 0.129)
            + e.heading * (along * 2.48 + 0.143 * (phase * 0.53).sin());
        rat(m, foot, e.heading, phase, 1.02 + 0.25 * turbulence(i));
    }
}

pub(super) fn scatter(m: &mut Mesh, fx: &Particle) {
    let t = fx.age / fx.life;
    for i in 0..17 {
        let dir = axis(fx.spin + i as f32 * 2.399);
        let spread = (1. - (1. - t).powi(2)) * (1.84 + 0.74 * turbulence(i));
        let p = fx.p + dir * spread;
        rat(m, p, dir, t * 23. + i as f32, 0.93 * sat((1. - t) * 3.));
    }
}

// A forked main channel with a pale broken core. The discharge dies
// in place so the afterimage never reads as a second attack.
fn strike(m: &mut Mesh, p: Vec3, t: f32, k: f32) {
    let hue = attack_color(STORM);
    let hot = (1. - t).powi(3);
    let mut rng = Pcg32::new(k.to_bits() as u64, 39);
    let mut at = p;
    for i in 0..20 {
        let d = direction(&mut rng).with_y(0.);
        let next = at + UP * 0.73 + d * 0.48;
        let width = 0.094 * (1. - t);
        let off = d.cross(UP).normalize_or(m.right) * width;
        m.quad(
            at - off,
            at + off,
            next + off,
            next - off,
            glow(hue, hot * 2.),
        );
        blade(m, m.eye, at, next, width * 0.73, glow(0xf5ffff, hot * 4.6));
        if i % 3 == 0 {
            let mid = at - d * 1.1 + UP * 0.41;
            let tip = mid - d * 0.56 + UP * 1.4;
            blade(m, m.eye, at, mid, width * 0.54, glow(hue, hot * 1.85));
            blade(m, m.eye, mid, tip, width * 0.29, glow(PALE, hot));
            m.glow(at, 0.84, hue, hot);
        }
        at = next;
    }
    m.light(p + UP * 1.7, hue, hot * 11., 5.);
    for i in 0..11 {
        let d = axis(k + i as f32 * 2.399);
        let bend = p + d * 0.94 + d.cross(UP) * turbulence(i) * 0.36;
        let end = p + d * 2.35;
        blade(m, m.eye, p, bend, 0.054, glow(PALE, 1.6 * hot));
        blade(m, m.eye, bend, end, 0.047, glow(hue, 1.71 * hot));
    }
}

pub(super) fn impact(m: &mut Mesh, fx: &Particle, kind: u8) {
    let t = fx.age / fx.life;
    let p = fx.p;
    let hue = attack_color(kind);
    let fade = 1. - t;
    if kind == STORM {
        strike(m, p, t, fx.spin);
    } else if kind == LISTEN {
        let (right, up) = (m.right, m.up);
        for i in 0..3 {
            let radius = 0.39 + (t + i as f32 * 0.12) * 2.1;
            let point = |j: i32| {
                let a = TAU * j as f32 / 32.;
                p + (right * a.cos() + up * a.sin()) * radius
            };
            let mut a = point(0);
            for j in 1..=32 {
                let b = point(j);
                blade(m, m.eye, a, b, 0.036, glow(hue, fade * 1.83));
                a = b;
            }
        }
    } else {
        for j in 0..8 {
            let d = axis(fx.spin + TAU * j as f32 / 8.);
            let a = p + d * t;
            let b = a + d * fade * 1.1 + UP * 0.26 * fade;
            blade(m, m.eye, a, b, 0.053, glow(hue, fade));
        }
    }
}

pub(super) fn death(fx: &mut Effects, e: &Enemy, rng: &mut Pcg32) {
    let head = e.head_center();
    match e.kind {
        HUSH => {
            for s in [-1., 1.] {
                let side = crate::game::front(e.yaw).cross(UP) * s;
                let ear = head + side * 0.72 + UP * 0.35;
                fx.spray(rng, Kind::Petal, ear, UP + side * 3., 2.6, 12);
                fx.spray(rng, Kind::Vapor, ear, side, 1.8, 2);
            }
        }
        MEDUSA => {
            for i in 0..9 {
                let d = axis(i as f32 * 2.399);
                fx.spray(
                    rng,
                    Kind::Spark(attack_color(STORM)),
                    head + d,
                    UP * 2. + d,
                    3.,
                    5,
                );
                fx.spray(rng, Kind::Vapor, head + d, UP * 1.8, 1.3, 2);
            }
        }
        CROOKED => {
            fx.spray(rng, Kind::Ivory, e.pos + UP * 1.32, UP * 2.9, 4.1, 22);
            fx.spray(rng, Kind::Blood, head, UP * 1.7, 3.9, 8);
        }
        RAT_KING => {
            fx.emit(Kind::Scurry, e.pos + UP * 0.041, Vec3::ZERO, 0.86, 1., rng);
            fx.spray(rng, Kind::Ivory, head, UP * 2., 4.2, 19);
        }
        _ => {}
    }
}
