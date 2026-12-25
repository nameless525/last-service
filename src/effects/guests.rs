//! Cast geometry follows the enemy's animation clock. Only the Heir's two
//! aftershocks have their own fuses, and can outlive their caster.
use super::*;
use crate::{game::Enemy, horde};

pub(super) const PORTER: u8 = 47;
pub(super) const HEIR: u8 = 56;
pub(super) const KEY: u8 = PORTER + 5;
const CASE: u8 = 53;
const RUG: u8 = 54;
const FLASH: u8 = 55;
const STITCH: u8 = 56;
const HAIR: u8 = 57;
const SLEEP: u8 = 58;
const CALL: u8 = 59;
const DOOR: u8 = 60;
pub(super) const CROWN: u8 = HEIR + 5;
const BONE: u32 = 0xffedcf;
const INK: u32 = 0x110819;
const ABOVE: Vec3 = v(0., 0.066, 0.);

pub(super) fn color(kind: u8) -> u32 {
    match kind {
        KEY => 0xffbc4f,
        CASE => 0xff6044,
        RUG => 0xff2251,
        FLASH => 0xff738a,
        STITCH => 0x46ffca,
        HAIR => 0x52dcef,
        SLEEP => 0xaca0ff,
        CALL => 0xff487e,
        DOOR => 0xff7633,
        CROWN => 0xff2752,
        _ => RED,
    }
}

fn smooth(t: f32) -> f32 {
    let t = sat(t);
    t * t * (3. - 2. * t)
}

fn stroke(m: &mut Mesh, a: Vec3, b: Vec3, w: Vec3, mat: Mat) {
    m.quad(a - w, a + w, b + w, b - w, mat);
}

pub(super) fn cast(m: &mut Mesh, g: &Game, e: &Enemy) {
    let kind = e.kind + 5;
    let t = sat(e.attack / 0.7);
    let lock = horde::hunter_lock(e.kind);
    let power =
        (0.44 + 0.43 * smooth((e.attack - lock) * 23.) + 0.88 * t * t) * smooth(e.attack * 20.);
    let p = e.pos + ABOVE;
    match kind {
        KEY if t < 1. => key(m, e, t, power),
        CASE | RUG if e.attack < 0.92 && e.stage == 0 => charge(m, g, e, t, power),
        FLASH if t < 1. => focus(m, g, e, t),
        STITCH if t < 1. => linen(m, g, e, t, power),
        HAIR if e.attack < 0.905 => drain(m, g, e, t, power),
        SLEEP if t < 1. => pulse(m, p, 8.5, SLEEP, t, power),
        CALL => switchboard(m, g, e, power),
        DOOR if e.attack < 0.78 => threshold(m, g, e, t, power),
        CROWN if t < 1. => pulse(m, p, 2.7, CROWN, t, power),
        _ => {}
    }
}

// A fixed perimeter and traveling fuse. When the strike is annular, all
// three layers start at the inner boundary, leaving the safe floor unlit.
pub(super) fn annulus(m: &mut Mesh, h: &Hazard) {
    let t = sat(1. - h.life / h.ttl.max(0.001));
    pulse(
        m,
        h.pos + ABOVE,
        h.radius,
        CROWN,
        t,
        0.48 + 1.35 * t.powi(2),
    );
}

fn pulse(m: &mut Mesh, p: Vec3, r: f32, kind: u8, t: f32, power: f32) {
    let inner = if kind == CROWN && r > 2.7 {
        r - 2.3
    } else {
        0.
    };
    let fuse = inner + (r - inner) * (0.065 + 0.935 * t);
    let n = if r > 4. && m.eye.distance_squared(p) < 24. * 24. {
        64
    } else {
        32
    };
    let hue = color(kind);
    let rim = glow(hue, power);
    let floor = glow(hue, power * 0.076);
    let mut a = Vec3::X;
    for i in 1..=n {
        let angle = TAU * i as f32 / n as f32;
        let b = axis(angle);
        let band = |m: &mut Mesh, lo: f32, hi: f32, mat: Mat| {
            m.quad(p + a * lo, p + a * hi, p + b * hi, p + b * lo, mat);
        };
        if inner > 0. {
            band(m, inner, r, floor);
            band(m, inner, inner + 0.065, rim);
        } else {
            m.tri(p, p + a * r, p + b * r, floor);
        }
        band(m, r - 0.086, r, rim);
        band(m, fuse - 0.042, fuse, glow(BONE, 0.73 * power));
        if kind == CROWN {
            // Paired ranks of teeth close on the traveling seam.
            let dir = (a + b).normalize_or(a);
            let length = 0.1 + (0.46 + 0.16 * (angle * 8.).cos()) * t * t;
            let tip = p + dir * (r - length) + UP * length * 0.56;
            m.tri(p + a * r, p + b * r, tip, glow(hue, power * 0.56));
            blade(m, m.eye, p + b * r, tip, 0.029, glow(BONE, power));
            if inner > 0. {
                m.tri(
                    p + a * inner,
                    p + b * inner,
                    p + dir * (inner + length * 0.75) + UP * 0.14,
                    rim,
                );
            }
        } else if kind == SLEEP {
            let h = 0.15 + 0.22 * t + 0.12 * (angle * 5. - t * 10.).cos();
            let rise = p + b * r + UP * h;
            blade(m, m.eye, p + b * r, rise, 0.037, rim);
            if i % 4 == 0 {
                // Each eyelid falls on a slightly different beat as the
                // mattress compresses, leaving only the drifting glint.
                let u = (t * 1.4 + i as f32 * 0.37).fract();
                let q = p + b * fuse + UP * (h + 0.66 * u);
                m.glow(q, 0.25, hue, 4. * u * (1. - u) * power);
                let center = p + b * (r - 0.4) + UP * 0.27;
                let x = b.cross(UP);
                let open = 1. - smooth((t - 0.26 - 0.14 * (angle * 3.).sin()) * 1.74);
                let lid =
                    |s: f32| center + x * s * 0.31 + UP * ((1. - s * s) * (0.24 * open - 0.091));
                for j in -3..3 {
                    let a = lid(j as f32 / 3.);
                    let b = lid((j + 1) as f32 / 3.);
                    stroke(m, a, b, UP * 0.014, glow(BONE, 0.81 * power));
                    if j != -3 {
                        let lash = a + x * (j as f32 * 0.036) - UP * (0.12 - 0.07 * open);
                        blade(m, m.eye, a, lash, 0.021, rim);
                    }
                }
                if open > 0.01 {
                    m.glow(center, 0.12, hue, open * power);
                }
            }
        } else if i % 2 == 0 {
            band(m, r - 0.29, r - 0.16, glow(BONE, 0.7 * power));
        }
        a = b;
    }
}

// Four tumblers turn in succession. A suspended key turns a quarter turn,
// accelerates into its shadow and vanishes on the strike frame.
fn key(m: &mut Mesh, e: &Enemy, t: f32, power: f32) {
    let p = e.target + ABOVE;
    pulse(m, p, 2.25, KEY, t, power);
    let hue = color(KEY);
    let locked = smooth((e.attack - horde::hunter_lock(e.kind)) * 7.);
    for i in 0..4 {
        let phase = smooth((t - i as f32 * 0.17) * 3.4);
        let dir = axis((i as f32 + phase * 0.37) * TAU * 0.25);
        let edge = dir.cross(UP);
        let base = p + dir * 1.8;
        let point = base - dir * (0.32 + 0.48 * phase);
        m.quad(
            base + edge * 0.21,
            base - edge * 0.21,
            point - edge * 0.08,
            point + edge * 0.08,
            Mat::new(INK).alpha(0.81),
        );
        for s in [-1., 1.] {
            blade(
                m,
                m.eye,
                base + edge * (s * 0.21),
                point + edge * (s * 0.08),
                0.044,
                glow(hue, power),
            );
        }
    }
    if locked < 0.001 {
        return;
    }
    let x = axis(TAU * 0.25 * smooth((t - 0.57) * 3.5));
    let foot = p + UP * (2.65 * (1. - t.powi(7)));
    let bow = foot + UP * 1.09;
    // A stationary player can be directly under the key. Keep the shaft
    // out of the near plane and retain the warm reflected light.
    let distance = p.with_y(m.eye.y.clamp(foot.y, bow.y)).distance(m.eye);
    let visible = smooth((distance - 0.48) * 2.);
    let ink = glow(hue, power * locked * visible);
    let point = |a: f32| bow + (x * a.cos() + UP * a.sin()) * 0.25;
    for i in 0..16 {
        let a = point(i as f32 * TAU / 16.);
        let b = point((i + 1) as f32 * TAU / 16.);
        m.quad(a, b, b.lerp(bow, 0.22), a.lerp(bow, 0.22), ink);
    }
    stroke(m, foot, bow - UP * 0.22, x * 0.05, ink);
    for j in 0..3 {
        let tooth = foot + UP * (0.12 + j as f32 * 0.14);
        stroke(
            m,
            tooth,
            tooth + x * if j == 1 { 0.16 } else { 0.27 },
            UP * 0.047,
            ink,
        );
    }
    m.glow(foot, 0.54, hue, locked * power * visible);
    m.light(foot, hue, locked * power, 2.5);
}

fn charge(m: &mut Mesh, g: &Game, e: &Enemy, t: f32, power: f32) {
    let rug = e.kind + 5 == RUG;
    let hue = color(e.kind + 5);
    let start = e.pos + ABOVE;
    let end = horde::charge_end(g, e) + ABOVE;
    let length = start.distance(end);
    if length < 0.1 {
        return;
    }
    let dir = e.heading;
    let x = dir.cross(UP);
    let width = if rug { 1.9 } else { 1.2 };
    // Anchor the weave to the endpoint. As the caster advances, each
    // section rolls away under it without stretching the others.
    let pitch = if rug { 0.84 } else { 0.38 };
    let n = (length / pitch).ceil().min(44.) as i32;
    stroke(m, start, end, x * width, glow(hue, power * 0.061));
    for s in [-1., 1.] {
        let out = x * s;
        let rail = out * (width - 0.038);
        stroke(m, start + rail, end + rail, out * 0.038, glow(hue, power));
        for i in 0..n {
            let far = length - i as f32 * pitch;
            let span = far.min(pitch);
            if span < 0.005 {
                continue;
            }
            let u = (far - span * 0.5) / length;
            let half = dir * (span * 0.46);
            let beat = smooth(1. - (u - t).abs() * 4.);
            let center = start.lerp(end, u);
            if rug {
                // Gold lozenges buckle as the carpet rolls under them.
                let q = center + out * 1.47;
                let crest = q + UP * (0.04 + 0.28 * beat);
                m.quad(
                    q - half,
                    crest + out * 0.25,
                    q + half,
                    crest - out * 0.25,
                    glow(GOLD, power * 0.85),
                );
                m.quad(
                    q - half * 0.59,
                    crest + out * 0.15,
                    q + half * 0.59,
                    crest - out * 0.15,
                    Mat::new(0x591326).alpha(0.91),
                );
                let peak = center + UP * (0.06 + beat * 0.42);
                m.tri(peak, q - half, q + half, glow(hue, 0.13 * power));
                blade(m, m.eye, peak, crest, 0.033, glow(hue, power));
            } else {
                // Stagger the teeth of a zipper. The slider travels down
                // the lane, throwing the teeth apart from its center.
                let open = smooth((t - u) * 7.);
                let offset = out * (0.28 + open * 0.58) + half * (s * 0.48);
                let q = center + offset;
                stroke(
                    m,
                    q,
                    q - out * 0.26 + UP * (0.024 + 0.18 * beat),
                    half * 0.43,
                    glow(hue, power),
                );
                stroke(m, q, q + out * 0.17, half * 0.25, glow(BONE, power * 0.76));
            }
        }
        if e.attack >= 0.7 {
            for i in 0..6 {
                let tick = (e.attack * 18. + i as f32 * 0.41).fract();
                let root = start
                    + out * width * 0.61
                    + UP * (0.055 + i as f32 * if rug { 0.075 } else { 0.19 });
                let tip = root - dir * (0.46 + tick * 1.25);
                blade(
                    m,
                    m.eye,
                    root,
                    tip,
                    0.052,
                    glow(hue, 4. * tick * (1. - tick)),
                );
            }
        }
    }
}

// The iris closes only on eye contact. Keep the viewfinder at the lens
// so the flash is occluded by walls and never draws over the player's eyes.
fn focus(m: &mut Mesh, g: &Game, e: &Enemy, t: f32) {
    let exposed = horde::eye_contact(g, e);
    let p = e.head_center() + e.heading * 0.13;
    let normal = (g.pos + UP * 1.58 - p).normalize_or(e.heading);
    let x = normal.cross(UP).normalize_or(m.right);
    let y = x.cross(normal);
    let power = if exposed {
        0.56 + t.powi(2) * 1.43
    } else {
        0.36
    };
    let hue = if exposed { color(FLASH) } else { BONE };
    let radius = if exposed {
        0.87 - 0.61 * smooth(t)
    } else {
        0.91
    };
    let rot = t * t * 0.84;
    let iris = |a: f32| x * (a + rot).cos() + y * (a + rot).sin();
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let edge = p + iris(a) * radius;
        let seam = p + iris(a + TAU / 8.) * radius;
        let tip = p + iris(a + 0.49) * (radius + 0.18);
        m.tri(edge, seam, tip, glow(hue, 0.115 * power));
        stroke(m, edge, seam, iris(a + 0.393) * 0.012, glow(hue, power));
        blade(m, m.eye, seam, tip, 0.014, glow(BONE, power));
    }
    for side in [x, -x] {
        for up in [y, -y] {
            let corner = p + (side * 1.25 + up) * (radius + 0.17);
            stroke(
                m,
                corner,
                corner - side * 0.16,
                up * 0.014,
                glow(hue, power),
            );
            stroke(
                m,
                corner,
                corner - up * 0.16,
                side * 0.014,
                glow(hue, power),
            );
        }
    }
    if exposed {
        m.glow(p, 0.25 + t * t * 0.52, hue, 0.53 * power);
        m.light(p + normal * 0.27, hue, power, 2.1);
    }
}

// Strips of gauze rise out of the folded towels. A moving row of stitches
// shows the flow toward each wounded patient.
fn linen(m: &mut Mesh, g: &Game, e: &Enemy, t: f32, power: f32) {
    let hue = color(STITCH);
    let p = e.pos + ABOVE;
    if e.stage == 0 {
        // The solo swat only threatens the forward arc.
        let side = e.heading.cross(UP);
        let limit = 0.4_f32.acos();
        let ray = |u: f32| e.heading * u.cos() + side * u.sin();
        let mut a = ray(-limit);
        for i in 1..=24 {
            let b = ray(limit * (i as f32 / 12. - 1.));
            m.tri(p, p + a * 2.1, p + b * 2.1, glow(hue, 0.09 * power));
            m.quad(
                p + a * 2.02,
                p + a * 2.1,
                p + b * 2.1,
                p + b * 2.02,
                glow(hue, power),
            );
            let r = 0.14 + t * 1.96;
            m.quad(
                p + a * (r - 0.036),
                p + a * r,
                p + b * r,
                p + b * (r - 0.036),
                glow(BONE, power),
            );
            a = b;
        }
        for i in -2..=2 {
            let x = e.heading.cross(UP) * (i as f32 * 0.12);
            blade(
                m,
                m.eye,
                p + x + e.heading * 0.65,
                p + x * 2. + e.heading * (2. - x.length()),
                0.058,
                glow(BONE, power),
            );
        }
        return;
    }
    let root = e.pos + UP * 1.01 + e.heading * 0.4;
    m.glow(root, 0.52, hue, power);
    m.light(root + e.heading * 0.32, hue, 1.9 * power, 3.3);
    for ally in g.enemies.iter().filter(|a| horde::linen_ally(g, e, a)) {
        let end = ally.pos.lerp(ally.head_center(), 0.72);
        let side = (end - root).cross(UP).normalize_or(m.right);
        let wave = |u: f32| {
            let phase = 12. * u - 8. * t + (ally.id % 41) as f32 * 0.16;
            let bend = 4. * u * (1. - u);
            let pos = root.lerp(end, u)
                + UP * (0.49 + 0.21 * phase.cos()) * bend
                + side * (phase.sin() * 0.19 * bend);
            let w = 0.072 * (side * phase.cos() + UP * phase.sin());
            (pos, w)
        };
        let n = if m.eye.distance_squared(end) < 21. * 21. {
            12
        } else {
            6
        };
        let (mut a, mut x) = wave(0.);
        for i in 1..=n {
            let u = i as f32 / n as f32;
            let (b, y) = wave(u);
            let flash = sat(1. - (u - t).abs() * 5.);
            m.quad(a - x, a + x, b + y, b - y, glow(hue, 0.18 + 0.42 * flash));
            blade(m, m.eye, a + x, b + y, 0.019, glow(BONE, power));
            blade(m, m.eye, b - y, b + y, 0.024, glow(hue, power));
            (a, x) = (b, y);
        }
        m.glow(wave(t).0, 0.28, hue, power);
        m.glow(end, 0.52, hue, power * t);
    }
}

fn drain(m: &mut Mesh, g: &Game, e: &Enemy, t: f32, power: f32) {
    let hit = e.attack >= 0.7;
    if hit && e.stage != 1 {
        return;
    }
    let head = e.head_center();
    let end = if hit { g.pos + UP * 0.98 } else { e.target };
    let dir = (end - head).normalize_or(e.heading);
    let side = dir.cross(UP).normalize_or(m.right);
    let vertical = side.cross(dir);
    let hue = color(HAIR);
    let power = power * smooth((0.905 - e.attack) * 30.);
    if !hit {
        for x in [side, -side] {
            let off = x * 0.82;
            stroke(m, head + off, end + off, x * 0.016, glow(hue, power));
        }
    }
    // Beads spiral toward the plug, collapsing onto the articulated hair
    // on contact. Leave the end clear of the first-person camera.
    for i in 0..3 {
        let phase = i as f32 * TAU / 3.;
        let at = |u: f32| {
            let a = phase + u * 11. + e.attack * 13.;
            let width = 0.095 + (0.075 + 0.48 * u) * (1. - smooth((t - 0.89) / 0.11));
            head.lerp(end, u) + (side * a.sin() + vertical * a.cos()) * width
        };
        let mut a = at(0.);
        for j in 1..=21 {
            let u = j as f32 / 22.;
            let b = at(u);
            let pulse = (0.5 + 0.5 * (phase + u * 21. + e.attack * 51.).sin()).powi(4);
            if b.distance_squared(m.eye) > 0.45 {
                blade(m, m.eye, a, b, 0.023, Mat::new(INK).alpha(0.79));
                blade(
                    m,
                    m.eye,
                    a,
                    b,
                    0.007 + 0.009 * pulse,
                    glow(hue, (0.38 + pulse) * power),
                );
                if pulse > 0.6 {
                    m.glow(b, 0.14, hue, (pulse - 0.6) * power);
                }
            }
            a = b;
        }
    }
    m.glow(head + dir * 0.18, 0.43, hue, power * 0.54);
}

// All three lines show from the start. Center first, then the two flanks,
// each with its own dial sweep and a short vertical discharge on contact.
fn switchboard(m: &mut Mesh, g: &Game, e: &Enemy, power: f32) {
    let hue = color(CALL);
    for i in 0..3 {
        let fire = 0.7 + i as f32 * 0.08;
        let age = (e.attack - fire) / 0.052;
        if age >= 1. {
            continue;
        }
        let Some((a, b)) = horde::phone_lane(g, e, i) else {
            continue;
        };
        let start = a + ABOVE;
        let end = b + ABOVE;
        let dir = (end - start).normalize_or(e.heading);
        let side = dir.cross(UP).normalize_or(m.right);
        let charge = sat(e.attack / fire);
        let fade = 1. - sat(age);
        let energy = power * fade * (0.44 + 0.56 * charge.powi(4));
        let ink = glow(hue, energy);
        stroke(m, start, end, side * 0.85, glow(hue, 0.075 * energy));
        for x in [side, -side] {
            let w = x * 0.818;
            stroke(m, start + w, end + w, x * 0.032, ink);
        }
        let dial = start.lerp(end, charge);
        stroke(
            m,
            dial - side * 0.78,
            dial + side * 0.78,
            dir * 0.034,
            glow(BONE, energy),
        );
        // Raise the coil in sync with the receiver's last recoil, then
        // dissipate its energy before the next pair discharges.
        let height = 0.08 + 0.85 * smooth((e.attack - fire + 0.035) / 0.035) * fade;
        let coil = |u: f32| {
            let angle = u * TAU * 7. - e.attack * 19.;
            start.lerp(end, u) + side * angle.cos() * 0.25 + UP * (1. + angle.sin()) * height
        };
        let mut a = coil(0.);
        for j in 1..=42 {
            let u = j as f32 / 42.;
            let b = coil(u);
            let hot = smooth(1. - (u - charge).abs() * 7.);
            stroke(m, a, b, side * 0.022, glow(hue, (0.43 + hot) * energy));
            if age >= 0. {
                let base = start.lerp(end, u);
                blade(m, m.eye, base, b, 0.047, glow(BONE, energy * 0.64));
            }
            a = b;
        }
        m.glow(dial + UP * 0.13, 0.48, hue, energy);
    }
}

// Cast the lattice through the actual opening. Each spoke terminates at
// the first wall or ledge. Two panels of light slam into the center seam.
fn threshold(m: &mut Mesh, g: &Game, e: &Enemy, t: f32, power: f32) {
    let hue = color(DOOR);
    let origin = e.pos + ABOVE;
    let side = e.heading.cross(UP);
    let fade = 1. - smooth((e.attack - 0.7) / 0.08);
    let power = power * fade;
    let edge = |u: f32| {
        let a = 0.66 * u;
        let dir = e.heading * a.cos() + side * a.sin();
        horde::slam_end(g, e, dir) + ABOVE
    };
    let mut a = edge(-1.);
    for i in 1..=24 {
        let u = i as f32 / 12. - 1.;
        let b = edge(u);
        let reach = a.distance(origin).min(b.distance(origin));
        if reach > 0.06 {
            let w = (b - a).normalize_or(side).cross(UP) * 0.036;
            m.tri(origin, a, b, glow(hue, power * 0.086));
            stroke(m, a, b, w, glow(hue, power));
            if i % 3 == 0 || i == 1 {
                let q = if i == 1 { a } else { b };
                let x = (q - origin).normalize_or(e.heading).cross(UP);
                stroke(m, origin, q, x * 0.045, Mat::new(INK).alpha(0.66 * fade));
                stroke(m, origin, q, x * 0.019, glow(hue, power));
            }
            for j in 1..=3 {
                let f = j as f32 * 0.24;
                stroke(
                    m,
                    origin.lerp(a, f),
                    origin.lerp(b, f),
                    w * 0.65,
                    glow(hue, power * 0.51),
                );
            }
        }
        a = b;
    }
    let open = 1. - smooth((t - 0.39) / 0.61);
    for sign in [-1., 1.] {
        let q = edge(sign * open);
        if q.distance_squared(origin) < 0.01 {
            continue;
        }
        let h = UP * (0.15 + 0.6 * t * t + 0.64 * (1. - fade));
        m.quad(origin, q, q + h, origin + h, glow(hue, 0.11 * power));
        blade(m, m.eye, origin + h, q + h, 0.047, glow(BONE, power));
        blade(m, m.eye, q, q + h, 0.043, glow(hue, power));
    }
}

pub(super) fn warning(fx: &mut Effects, pos: Vec3, kind: u8, rng: &mut Pcg32) {
    let height = match kind {
        KEY | RUG | SLEEP | CROWN => 0.13,
        FLASH => 1.55,
        CALL => 1.84,
        STITCH | DOOR => 1.1,
        _ => 0.57,
    };
    fx.spray(
        rng,
        Kind::Spark(color(kind)),
        pos + UP * height,
        UP * 1.45,
        1.6,
        7,
    );
}

pub(super) fn blast(fx: &mut Effects, pos: Vec3, kind: u8, rng: &mut Pcg32) {
    // Both concentric hazards have the same position and effect ID.
    // Select the one whose fuse just expired, independent of insertion order.
    let radius = match kind {
        CROWN => fx
            .previous_hazards
            .iter()
            .filter(|h| h.kind == kind && h.pos == pos && h.life <= DT + 0.0001)
            .min_by(|a, b| a.life.total_cmp(&b.life))
            .map_or(2.7, |h| h.radius),
        KEY => 2.25,
        SLEEP => 8.5,
        CASE => 1.2,
        RUG => 1.9,
        _ => 0.86,
    };
    let (height, life) = match kind {
        FLASH => (0., 0.29),
        HAIR => (0., 0.23),
        STITCH => (1.05, 0.57),
        DOOR => (0.29, 0.31),
        SLEEP => (0.08, 0.63),
        CROWN => (0.08, 0.48),
        KEY => (0.13, 0.36),
        _ => (0.09, 0.26),
    };
    let p = pos + UP * height;
    fx.emit(Kind::Burst(kind), p, Vec3::ZERO, life, radius, rng);
    if kind == CROWN && radius > 2.7 {
        for i in 0..10 {
            let q = p + axis(i as f32 * TAU / 10.) * (radius - 0.89);
            fx.spray(rng, Kind::Spark(GOLD), q, UP * 2.6, 2.5, 3);
        }
        return;
    }
    fx.spray(
        rng,
        Kind::Spark(color(kind)),
        p,
        UP * 2.8,
        4.35,
        if kind == CALL { 6 } else { 12 },
    );
    match kind {
        RUG | STITCH => fx.spray(rng, Kind::Petal, p, UP * 2.4, 3.8, 9),
        DOOR => fx.spray(rng, Kind::Shard, p, UP * 2.6, 5., 8),
        SLEEP => fx.spray(rng, Kind::Feather, p + UP * 0.55, UP * 2.3, 3.6, 14),
        CROWN => fx.spray(rng, Kind::Ivory, p, UP * 3.9, 4.5, 10),
        _ => {}
    }
}

pub(super) fn impact(m: &mut Mesh, fx: &Particle, kind: u8) {
    let t = fx.age / fx.life;
    let fade = 1. - t;
    let energy = fade * fade;
    let p = fx.p;
    let hue = color(kind);
    let radius = fx.size;
    if kind == CROWN && radius > 2.7 {
        let side = (m.eye - p).with_y(0.).normalize_or(Vec3::Z);
        m.light(
            p + side * (radius - 1.15) + UP * 0.53,
            hue,
            5.2 * energy,
            3.7,
        );
    } else {
        m.light(p + UP * 0.44, hue, 5.2 * energy, 3.2);
        m.glow(p, 1.25, hue, 1.47 * energy);
    }
    match kind {
        CROWN | SLEEP => shock(m, fx, kind, t),
        FLASH => {
            // The shutter leaves a short six-point diffraction star.
            let size = 0.48 + 1.81 * (1. - fade.powi(4));
            for i in 0..6 {
                let a = TAU * i as f32 / 6.;
                let dir = m.right * a.cos() + m.up * a.sin();
                let end = p + dir * size * if i % 3 == 0 { 1.46 } else { 0.65 };
                blade(m, m.eye, p, end, 0.042 * fade, glow(BONE, 2.4 * energy));
                blade(m, m.eye, p, end, 0.119 * fade, glow(hue, 0.43 * energy));
            }
            m.glow(p, size, BONE, 2.7 * energy);
        }
        STITCH | HAIR => {
            // Gauze unwinds outward, water pulls inward.
            let (right, up) = (m.right, m.up);
            for i in 0..9 {
                let turn = fx.spin + i as f32 * TAU / 9.;
                let point = |s: f32| {
                    let a = turn + 1.82 * s + 4.2 * t;
                    if kind == STITCH {
                        p + axis(a) * (0.37 + 1.4 * t) + UP * (0.76 * s + t - 0.8)
                    } else {
                        p + (right * a.sin() + up * a.cos())
                            * (0.12 + 0.43 * fade * (1. - s * 0.59))
                    }
                };
                let mut a = point(0.);
                for j in 1..=7 {
                    let b = point(j as f32 / 7.);
                    blade(m, m.eye, a, b, 0.042 * fade, glow(hue, fade));
                    a = b;
                }
                m.glow(a, 0.14, BONE, energy);
            }
        }
        _ => {
            // The key throws up brass teeth. The threshold leaves angular
            // splinters and a ringing phone traces a broken dial at the stop.
            let n = if kind == CALL { 10 } else { 16 };
            for i in 0..n {
                let a = fx.spin + TAU * i as f32 / n as f32;
                let dir = axis(a);
                let side = dir.cross(UP);
                let q = p + dir * radius * (1. - 0.96 * fade.powi(3));
                let height = 0.22 + 0.55 * (a * 3.).cos().abs();
                let hot = glow(hue, fade * 1.22);
                match kind {
                    KEY => {
                        let tip = q + (UP + dir * 0.48) * height * fade;
                        stroke(m, q, tip, side * 0.062, hot);
                        stroke(m, tip, tip + side * 0.12, UP * 0.041, glow(BONE, fade));
                    }
                    CALL => {
                        let b = q + side * 0.32;
                        stroke(m, q, b, dir * 0.059, hot);
                        blade(
                            m,
                            m.eye,
                            q,
                            b + UP * height * fade,
                            0.032,
                            glow(BONE, energy),
                        );
                    }
                    _ => {
                        let tip = q + (UP * height + dir * 0.34 + side * 0.19) * fade;
                        m.tri(q - side * 0.092, q + side * 0.092, tip, hot);
                        blade(m, m.eye, q - side * 0.092, tip, 0.023, glow(BONE, fade));
                    }
                }
            }
        }
    }
}

// Stay inside the actual band on the delayed hits. Its buckling inner lip
// and outer rank of teeth fold in opposing directions.
fn shock(m: &mut Mesh, fx: &Particle, kind: u8, t: f32) {
    let p = fx.p;
    let outer = fx.size;
    let inner = if kind == CROWN && outer > 2.7 {
        outer - 2.3
    } else {
        0.
    };
    let fade = 1. - t;
    let r = inner + (outer - inner) * (1. - 0.87 * fade.powi(4));
    let hue = color(kind);
    let n = if outer > 4. { 56 } else { 32 };
    let mut a = Vec3::X;
    for i in 1..=n {
        let angle = TAU * i as f32 / n as f32;
        let b = axis(angle);
        let skew = (angle * 7. + fx.spin).sin();
        let h = fade * (0.53 + 0.28 * skew + 1.2 * t);
        let q = p + a * r;
        let next = p + b * r;
        m.quad(
            q,
            next,
            next - b * 0.16,
            q - a * 0.16,
            glow(hue, 1.56 * fade),
        );
        if kind == CROWN {
            let tip = q.lerp(next, 0.47) + UP * h - a * fade * 0.18;
            m.tri(q, next, tip, Mat::new(INK).alpha(0.8 * fade));
            blade(m, m.eye, q, tip, 0.037, glow(GOLD, 1.6 * fade));
            blade(m, m.eye, next, tip, 0.028, glow(BONE, fade));
            if inner > 0. {
                let lip = p + a * (inner + 0.37);
                m.tri(
                    lip,
                    p + b * (inner + 0.37),
                    lip + UP * h * 0.66 + a * 0.27,
                    glow(hue, fade),
                );
            }
        } else {
            let top = q + UP * h - a * 0.64;
            m.quad(
                q,
                next,
                next + UP * h - b * 0.64,
                top,
                glow(hue, 0.29 * fade),
            );
            let fleck = top + UP * (1.3 * t + skew * 0.16);
            m.glow(fleck, 0.24, hue, fade);
            blade(m, m.eye, top, fleck + a * 0.33, 0.033, glow(BONE, fade));
        }
        a = b;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> Game {
        let mut g = Game::new(87);
        g.enemies.clear();
        g.barrels.clear();
        g.map.traps.clear();
        for k in &mut g.kiosks {
            k.pos = Vec3::splat(95.);
        }
        g.yaw = 0.;
        g.pos = Vec3::Z * 7.9;
        g.map.navigate(g.pos);
        g
    }

    #[test]
    fn casts_and_discharges_follow_live_combat() {
        let template = arena();
        let mut mesh = Mesh::default();
        for kind in KEY..=CROWN {
            let mut g = template.clone();
            if kind == STITCH {
                g.pos.z = 1.75;
            }
            g.spawn(kind - 5, Vec3::ZERO);
            g.enemies[0].special = 0.;
            let mut fx = Effects::default();
            let mut seen = false;
            let mut releases = Vec::new();
            for _ in 0..166 {
                g.events.clear();
                g.time += DT;
                horde::chase(&mut g, DT);
                fx.tick(&g);
                let eye = g.pos + UP * 1.58;
                mesh.clear(eye, Vec3::X, UP);
                nightmares::telegraphs(&mut mesh, &g, eye);
                seen |= g.enemies[0].attack < 0.7 && mesh.trans.len() > 24;
                assert!(
                    mesh.trans.len() < 4800 && mesh.vertices.is_empty(),
                    "cast {kind}"
                );
                for &event in &g.events {
                    if let Event::Blast { kind: k, pos } = event
                        && k == kind
                    {
                        let particle = fx
                            .particles
                            .iter()
                            .find(|a| {
                                matches!(a.kind,Kind::Burst(id) if id==kind)
                                    && a.age == 0.
                                    && a.p.with_y(pos.y).distance_squared(pos) < 0.0001
                            })
                            .expect("impact on the release frame");
                        releases.push(particle.size);
                    }
                }
                for particle in &fx.particles {
                    particle.draw(&mut mesh, eye);
                }
                assert!(
                    mesh.trans
                        .iter()
                        .chain(&mesh.vertices)
                        .all(|v| Vec3::from_array(v.pos).is_finite()
                            && Vec3::from_array(v.normal).is_finite()
                            && v.data.iter().all(|value| value.is_finite())),
                    "geometry {kind}"
                );
            }
            assert!(seen && !releases.is_empty(), "missing effect {kind}");
            if kind == CROWN {
                assert_eq!(releases, [2.7, 5.8, 9.2]);
            }
            if kind == CALL {
                assert_eq!(releases.len(), 3);
            }
        }
    }

    #[test]
    fn cover_cuts_off_each_lane_and_door_panel_after_aim_locks() {
        let mut g = arena();
        let mut m = Mesh::default();
        let eye = g.pos + UP * 1.58;
        let mut screened = g.clone();
        screened.map.add_extra(crate::district::Solid {
            x: 0.,
            z: 3.5,
            bottom: 0.,
            h: 5.,
            w: 14.,
            d: 0.1,
        });
        for kind in [CASE, RUG, CALL, DOOR] {
            g.spawn(kind - 5, Vec3::ZERO);
            let mut e = g.enemies.pop().unwrap();
            e.target = g.pos;
            e.attack = 0.67;
            e.casting = true;
            m.clear(eye, Vec3::X, UP);
            cast(&mut m, &g, &e);
            assert!(m.trans.iter().any(|v| v.pos[2] > 6.), "open {kind}");
            m.clear(eye, Vec3::X, UP);
            cast(&mut m, &screened, &e);
            assert!(!m.trans.is_empty());
            assert!(m.trans.iter().all(|v| v.pos[2] < 3.5), "screened {kind}");
        }
    }

    #[test]
    fn aftershock_warnings_leave_both_safe_regions_clear() {
        let mut m = Mesh::default();
        let eye = v(3.1, 1.9, 12.);
        for r in [5.8, 9.2] {
            for life in [1., 0.61, 0.01] {
                m.clear(eye, Vec3::X, UP);
                let h = Hazard {
                    kind: CROWN,
                    pos: v(0., 3., 0.),
                    radius: r,
                    life,
                    ttl: 1.,
                };
                danger(&mut m, None, &h, eye);
                assert!(!m.trans.is_empty());
                for v in &m.trans {
                    let radius = Vec3::from_array(v.pos).with_y(0.).length();
                    assert!((r - 2.301..=r + 0.001).contains(&radius), "{r}: {radius}");
                }
            }
        }
    }

    #[test]
    fn gauze_tracks_wounds_and_disappears_on_interruption() {
        let mut g = arena();
        g.spawn(STITCH - 5, Vec3::ZERO);
        g.spawn(0, Vec3::Z * 4.);
        g.enemies[0].special = 0.;
        g.enemies[1].hp *= 0.5;
        horde::chase(&mut g, DT);
        assert_eq!(g.enemies[0].stage, 1);
        let mut m = Mesh::default();
        let eye = g.pos + UP * 1.58;
        m.clear(eye, Vec3::X, UP);
        nightmares::telegraphs(&mut m, &g, eye);
        let healing = m.trans.len();
        g.enemies[1].hp = g.enemies[1].max_hp;
        m.clear(eye, Vec3::X, UP);
        nightmares::telegraphs(&mut m, &g, eye);
        assert!(m.trans.len() + 60 < healing);
        g.enemies[0].casting = false;
        m.clear(eye, Vec3::X, UP);
        nightmares::telegraphs(&mut m, &g, eye);
        assert!(m.trans.is_empty() && m.lights.is_empty());
    }
}
