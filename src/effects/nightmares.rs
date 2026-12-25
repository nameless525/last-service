//! Follow the windup, aim lock and recovery clocks in horde::nightmares.
use super::*;
use crate::game::Enemy;

const SERAPH: u8 = 25;
const MAW: u8 = 26;
const PROCESSION: u8 = 27;
const HART: u8 = 28;
const LURE: u8 = 29;
const CHOIR: u8 = 30;
pub(super) const ECLIPSE: u8 = 29;
pub(super) const TONGUE: u8 = 30;
pub(super) const SCREAM: u8 = 31;
pub(super) const GRASP: u8 = 32;
pub(super) const BITE: u8 = 33;
pub(super) const WAIL: u8 = 34;
const BONE: u32 = 0xffefdc;
const INK: u32 = 0x0b0715;

pub(super) fn telegraphs(m: &mut Mesh, g: &Game, eye: Vec3) {
    for e in &g.enemies {
        if !e.casting || e.dead > 0. || e.attack <= 0. || eye.distance_squared(e.pos) > 42. * 42. {
            continue;
        }
        let t = e.attack / 0.7;
        match e.kind {
            SERAPH if t < 1. => eclipse(m, eye, e, t),
            MAW if t < 1. => lane(m, g, e, true, t),
            PROCESSION if e.attack < 0.92 => lane(m, g, e, false, t.min(1.)),
            HART if t < 1. => danger(
                m,
                None,
                &Hazard {
                    kind: GRASP,
                    pos: e.target,
                    radius: 2.65,
                    ttl: 1.,
                    life: 1. - t,
                },
                eye,
            ),
            LURE if t < 1. => inhalation(m, g, e, t),
            CHOIR => choir(m, e),
            districts::VESPER..=districts::SLICKER => districts::cast(m, g, e),
            guests::PORTER..=guests::HEIR => guests::cast(m, g, e),
            _ => phantoms::cast(m, g, e),
        }
    }
}

// Behind the silhouette, a black sun eats through a pearl disc.
fn eclipse(m: &mut Mesh, eye: Vec3, e: &Enemy, t: f32) {
    let normal = (eye - e.head_center()).normalize_or(e.heading);
    let right = UP.cross(normal).normalize_or(m.right);
    let up = normal.cross(right);
    let p = e.head_center() - normal * 1.16;
    let radius = 1.63 - 0.43 * t;
    let amber = attack_color(ECLIPSE);
    let strength = sat(t * 6.);
    let ring = |angle: f32| right * angle.cos() + up * angle.sin();
    let shadow = Mat::new(INK).alpha(0.82 * strength);
    m.glow(p, radius * 2.4, amber, 0.52 * strength);
    for i in 0..48 {
        let angle = i as f32 * TAU / 48.;
        let a = ring(angle);
        let b = ring(angle + TAU / 48.);
        let corona = |d: Vec3| radius * (0.02 + (1. - t).powi(2) * 0.39 * (1. + d.dot(up)));
        let outer = p + a * radius;
        let next = p + b * radius;
        m.tri(p, outer, next, shadow);
        m.quad(
            outer,
            next,
            next - b * corona(b),
            outer - a * corona(a),
            glow(amber, strength * (0.93 + t)),
        );
        let ray = ring(angle + (1. - t) * 0.5);
        let size = if i % 6 == 0 {
            0.74
        } else {
            0.13 + 0.17 * (angle * 9.).cos().abs()
        };
        let tip = p + ray * (radius + size * (1. + t * t));
        blade(
            m,
            eye,
            p + ray * radius,
            tip,
            0.023,
            glow(BONE, strength * (0.59 + t)),
        );
    }
    m.light(
        e.head_center() + normal * 0.61,
        amber,
        0.8 + 3.6 * t.powi(3),
        4.,
    );
}

// The Maw's barbs mark the catch width at chest height. Longer strokes
// pin the two edges of the Procession's charge to the road.
fn lane(m: &mut Mesh, g: &Game, e: &Enemy, maw: bool, t: f32) {
    let (start, dir, length, width, lock, hue) = if maw {
        let start = e.head_center();
        let d = e.target - start;
        (
            start,
            d.normalize_or_zero(),
            d.length().min(16.),
            0.77,
            0.35,
            attack_color(TONGUE),
        )
    } else {
        let d = (e.target - e.pos).dot(e.heading) + 2.4;
        (
            e.pos + UP * 0.08,
            e.heading,
            d,
            1.42,
            0.29,
            attack_color(SCREAM),
        )
    };
    let length = length.min(g.map.trace(start, dir, 0.));
    if length <= 0.1 {
        return;
    }
    let side = dir.cross(UP).normalize_or(m.right);
    let strength = if e.attack < lock {
        0.44
    } else {
        0.91 + 0.69 * t * t
    };
    let end = start + dir * length;
    let segments = (length * 1.35).ceil() as usize;
    for sign in [-1., 1.] {
        let out = side * sign;
        let offset = out * width;
        let tip = end + offset;
        let root = start + offset;
        let edge = glow(hue, strength);
        if !maw {
            m.quad(start, root, tip, end, glow(hue, 0.052 * strength));
            m.quad(root, tip, tip - out * 0.052, root - out * 0.052, edge);
        }
        for i in 0..segments {
            let s = i as f32 / segments as f32;
            let sweep = sat(1. - (s - t).abs() * 7.);
            let a = root.lerp(tip, s);
            let b = root.lerp(tip, s + 0.76 / segments as f32);
            let tooth = b - out * (0.09 + 0.18 * sweep) - dir * 0.16;
            if maw {
                m.tri(a, b, tooth, glow(hue, strength * (0.59 + sweep)));
                blade(m, m.eye, tooth, b, 0.021, glow(BONE, strength * 0.8));
            } else {
                let lift = b + UP * (0.13 + 0.23 * sweep) - dir * 0.19;
                m.tri(a, b, lift, Mat::new(INK).alpha(0.7));
                blade(m, m.eye, a, lift, 0.026, edge);
                m.tri(b, tooth, tooth - dir * 0.29, edge);
            }
        }
        if maw {
            let hook = end + out * width * (1. - 0.74 * t);
            blade(m, m.eye, tip + UP * 0.28, hook, 0.046, edge);
            blade(m, m.eye, tip - UP * 0.23, hook, 0.034, edge);
        }
    }
    m.glow(
        if maw { e.head_center() } else { start },
        0.75,
        hue,
        strength * 0.65,
    );
}

// A single horizontal cut of light across the Seraph, a paired set of
// curved puncture marks at the tip of the Maw's lash.
pub(super) fn snap(m: &mut Mesh, eye: Vec3, fx: &Particle) {
    let Kind::Burst(kind) = fx.kind else { return };
    let p = fx.p;
    let hue = attack_color(kind);
    let t = fx.age / fx.life;
    let fade = (1. - t).powi(2);
    let strength = fade * sat((eye.distance(p) - 0.52) * 0.64);
    m.light(p, hue, 7. * strength, 5.);
    m.glow(p, fx.size * 1.46, hue, 2.1 * strength);
    if kind == ECLIPSE {
        let x = m.right * (2.8 + t * 3.2);
        blade(
            m,
            eye,
            p - x,
            p + x,
            0.051 * fade,
            glow(BONE, 3. * strength),
        );
        for i in 0..24 {
            let a = i as f32 * TAU / 24.;
            let ray = m.right * a.cos() + m.up * a.sin();
            let root = p + ray * (1.2 + t * 1.5);
            blade(
                m,
                eye,
                root,
                root + ray * (0.32 + (a * 6.).sin().abs()),
                0.044,
                glow(hue, 2.2 * strength),
            );
        }
    } else {
        for side in [-1., 1.] {
            let x = m.right * side;
            let up = m.up;
            let arc = |s: f32| p + up * s * 0.4 + x * (0.16 + 0.4 * t - 0.23 * s * s);
            for j in -4..4 {
                let s = j as f32 / 4.;
                let a = arc(s);
                let b = arc(s + 0.25);
                m.tri(a, b, b - x * 0.1, glow(hue, strength * 1.6));
                blade(m, eye, a, b, 0.024, glow(BONE, strength));
            }
        }
    }
}

// Serrations tighten at the damage boundary, then fly out like broken glass.
pub(super) fn wave(m: &mut Mesh, eye: Vec3, p: Vec3, r: f32, t: f32, released: bool) {
    let energy = if released { 1. - t } else { 0.34 + t * 0.66 };
    let crest = if released { 1. + 0.16 * t } else { 0.98 };
    let hue = attack_color(SCREAM);
    for j in 0..32 {
        let a = TAU * j as f32 / 32.;
        let d = axis(a);
        let at = p + d * r * crest;
        let side = d.cross(UP) * r * 0.082;
        let reach = 0.54 + 0.25 * (a * 7. + t * 11.).cos() + 0.11 * (a * 13.).sin();
        let height = if released {
            1. + 1.4 * t
        } else {
            0.1 + 0.9 * t * t
        };
        let tip = at + UP * reach * height - d * r * (1. - t) * if released { 0. } else { 0.17 };
        m.tri(
            at - side,
            at + side,
            tip,
            Mat::new(INK).alpha(0.76 * energy),
        );
        blade(m, eye, at - side, tip, 0.034, glow(hue, 1.8 * energy));
        blade(m, eye, at + side, tip, 0.017, glow(BONE, energy));
    }
}

impl Effects {
    pub(super) fn hunter_deaths(&mut self, g: &Game, rng: &mut Pcg32) {
        // Identify victims directly so simultaneous kills and slow motion
        // emit just once, preserving the wing and segment positions on death.
        self.fallen
            .retain(|&id| g.enemies.iter().any(|e| e.id == id && e.dead > 0.));
        for e in &g.enemies {
            if e.dead <= 0.
                || !matches!(e.kind, SERAPH..=districts::SLICKER)
                || self.fallen.contains(&e.id)
            {
                continue;
            }
            self.fallen.push(e.id);
            let head = e.head_center();
            match e.kind {
                SERAPH => {
                    for sign in [-1., 1.] {
                        let side = crate::game::front(e.yaw).cross(UP) * sign;
                        let root = head + side * 1.15;
                        self.spray(rng, Kind::Feather, root, side * 2.7 + UP, 4.2, 16);
                        self.spray(rng, Kind::Spark(0xffddb0), root, UP * 2., 3., 7);
                    }
                }
                MAW => {
                    self.spray(rng, Kind::Ivory, head, UP * 3.3, 6.2, 23);
                    self.spray(rng, Kind::Blood, head, UP * 0.45, 3.4, 12);
                }
                HART => {
                    for sign in [-1., 1.] {
                        let fork = crate::game::front(e.yaw).cross(UP) * sign;
                        let palm = head + fork * 0.75 + UP * 0.72;
                        self.spray(rng, Kind::Ivory, palm, UP + fork, 3.4, 13);
                        self.spray(rng, Kind::Feather, palm - UP, -UP, 2.3, 5);
                    }
                }
                LURE => {
                    let out = crate::game::front(e.yaw);
                    self.spray(rng, Kind::Ivory, head, UP * 3. + out * 4., 5.3, 18);
                    self.spray(rng, Kind::Vapor, head, out * 4., 2.7, 7);
                    self.spray(rng, Kind::Blood, head, out * 1.9, 2.9, 14);
                }
                CHOIR => {
                    for i in 0..7 {
                        let d = axis(TAU * i as f32 / 7.);
                        let throat = head + d * 0.71;
                        self.spray(rng, Kind::Feather, throat, UP * 2. + d, 3.4, 4);
                        self.spray(rng, Kind::Spark(0xe6c9ff), throat, UP * 3., 1.4, 3);
                        self.emit(
                            Kind::Flare(0xf7c2ff),
                            throat,
                            Vec3::ZERO,
                            0.12 + 0.041 * i as f32,
                            0.31,
                            rng,
                        );
                    }
                }
                PROCESSION => {
                    self.spray(rng, Kind::Ivory, head, UP * 3., 4., 7);
                    for segment in e.train.into_iter().take_while(|p| *p != Vec3::ZERO) {
                        let p = segment + UP * 0.48;
                        self.spray(rng, Kind::Ivory, p, UP * 2., 2.8, 2);
                        self.spray(rng, Kind::Vapor, p, UP * 1.7, 0.3, 1);
                    }
                }
                districts::VESPER..=districts::SLICKER => districts::death(self, e, rng),
                _ => phantoms::death(self, e, rng),
            }
        }
    }
}

pub(super) fn fragment(m: &mut Mesh, fx: &Particle) {
    let feather = matches!(fx.kind, Kind::Feather);
    let radius = fx.size * sat((fx.life - fx.age) * 3.2);
    let spin = if fx.vel == Vec3::ZERO {
        0.
    } else {
        fx.age * if feather { 5. } else { 14. }
    };
    let dir = axis(fx.spin + spin * 0.38);
    let side = dir.cross(UP) * radius;
    let x = (dir * spin.cos() + UP * spin.sin()) * radius;
    let p = fx.p;
    if feather {
        let y = side * 0.23;
        let tip = p + x + y * 0.79;
        m.quad(p - x, p - y, tip, p + y, Mat::lit(0x23192a, 0.48));
        m.tri(p - x, p, p + y, Mat::lit(0x504255, 0.48));
        blade(
            m,
            m.eye,
            p - x * 1.32,
            tip,
            radius * 0.038,
            glow(0xd5a398, 0.79),
        );
    } else {
        let y = side * 0.51;
        let chin = p + x * 0.8;
        let corner = p - x - y * 0.31;
        m.tri(corner, chin - y, chin + y, Mat::lit(0xe0c8ae, 0.76));
        m.tri(
            corner,
            chin + y,
            p + x + UP * radius * 0.29,
            Mat::lit(0x994556, 0.51),
        );
    }
}

// A few fingers feel for purchase before the wrists break the surface.
// Their shadow stays on the deck even as the palms close over the centre.
pub(super) fn grasp(m: &mut Mesh, eye: Vec3, p: Vec3, r: f32, t: f32, released: bool) {
    let close = p.distance_squared(eye) < 24. * 24.;
    let spring = if released {
        1. - (1. - sat(t * 5.)).powi(3)
    } else {
        0.
    };
    let collapse = if released {
        sat((t - 0.42) * 1.73).powi(2)
    } else {
        0.
    };
    let grip = if released { sat(t * 3.1) } else { 0. };
    let pallor = Mat::lit(0xdcc2a9, 0.52);
    let bruise = Mat::lit(0x542e3b, 0.38);
    for i in 0..5 {
        let a = i as f32 * TAU / 5. + p.x;
        let d = axis(a);
        let x = UP.cross(d);
        let height = 1. + 0.24 * (a * 2.).cos();
        let origin = p + d * r * (0.56 + 0.17 * (a * 4.).sin());
        let lift = if released {
            0.51 + spring * height * 1.1 - collapse * 2.45
        } else {
            -0.06 + 0.57 * t.powi(3) + t * 0.06 * (t * 14. + a).sin()
        };
        let wrist = origin + UP * (lift - 0.5) - d * spring * 0.34;
        let palm = wrist + UP * 0.24 - d * (0.07 + grip * 0.15);
        stain(
            m,
            origin,
            x * 0.36,
            d * 0.49,
            a,
            INK,
            0.94 * (1. - collapse),
            9,
        );
        blade(
            m,
            eye,
            origin,
            origin - d * r * 0.39,
            0.028,
            glow(attack_color(GRASP), 1. - collapse),
        );
        if lift < -0.3 {
            continue;
        }
        if lift > 0.48 {
            m.tube(origin - UP * 0.11, wrist, 0.15, 0.079, 6, bruise);
            m.tube(
                origin - UP * 0.12,
                wrist + x * 0.037,
                0.104,
                0.054,
                5,
                pallor,
            );
        }
        if lift > 0.15 {
            m.tube(wrist, palm, 0.087, 0.156, 6, pallor);
            let pupil = palm - UP * 0.08 + d * 0.118;
            m.ball(pupil, v(0.05, 0.051, 0.053), 6, 3, Mat::lit(0x1e0a19, 0.4));
            m.glow(pupil + d * 0.05, 0.103, 0xff4218, 1.7);
        }
        for j in 0..5 {
            let f = j as f32 - 1.5;
            let thumb = j == 4;
            let joint = if thumb {
                wrist.lerp(palm, 0.44) + x * 0.09
            } else {
                palm + x * f * 0.075
            };
            let bone = if thumb { 0.11 } else { 0.218 - 0.02 * f * f };
            let mid = joint + x * f * 0.047 + UP * bone - d * (0.018 + grip * 0.16);
            let tip = mid + UP * bone * (0.68 - grip) + x * f * 0.013 - d * (0.079 + 0.13 * grip);
            if tip.y.max(mid.y) < p.y - 0.04 {
                continue;
            }
            if close {
                m.tube(joint, mid, 0.049, 0.032, 4, pallor);
                m.tube(mid, tip, 0.033, 0.011, 4, pallor);
            } else {
                blade(m, eye, joint, mid, 0.046, pallor);
                blade(m, eye, mid, tip, 0.033, pallor);
            }
        }
    }
}

// The bite line stays put while leaves and saliva accelerate into the throat.
fn inhalation(m: &mut Mesh, g: &Game, e: &Enemy, t: f32) {
    let p = e.pos + UP * 0.08;
    let forward = e.heading;
    let side = forward.cross(UP);
    let color = attack_color(BITE);
    let k = if e.attack < 0.18 {
        0.36
    } else {
        0.87 + t * 0.61
    };
    let edge = glow(color, k);
    let ray = |s: f32| {
        let (sin, cos) = (s * 29_f32.to_radians()).sin_cos();
        let dir = forward * cos + side * sin;
        let reach = g.trace_world(e.pos + UP * 0.98, dir, 0.).min(12.);
        (dir, reach)
    };
    let mut prev = ray(-1.);
    for i in 0..16 {
        let (a, len) = prev;
        let (b, r) = ray((i + 1) as f32 / 8. - 1.);
        let from = p + a * len;
        let to = p + b * r;
        m.tri(p, from, to, glow(color, k * 0.038));
        m.quad(
            from,
            to,
            to - b * 0.051,
            from - a * 0.051,
            glow(color, k * 0.55),
        );
        if i == 0 {
            m.quad(p, from, from + side * 0.055, p + side * 0.055, edge);
        }
        if i == 15 {
            m.quad(p, to, to - side * 0.055, p - side * 0.055, edge);
        }
        let jaw_a = p + a * len.min(2.8);
        let jaw_b = p + b * r.min(2.8);
        m.tri(jaw_a, jaw_b, (jaw_a + jaw_b) * 0.5 - a * 0.29, edge);
        prev = (b, r);
        if e.attack < 0.18 || len < 1. {
            continue;
        }
        let phase = i as f32 * 2.399;
        let s = ((e.attack - 0.18) * 3.9 + phase).fract();
        let path = |u: f32| {
            let radius = 1. + (len - 1.) * (1. - u * u);
            p + a * radius
                + UP * (0.045 + u * u * 0.76 + (phase.cos() * 0.42 + 0.49) * u * (1. - u))
        };
        let end = path(s);
        let f = sat(6. * s * (1. - s));
        blade(
            m,
            m.eye,
            path((s - 0.067).max(0.)),
            end,
            0.026 * f,
            glow(BONE, k * f),
        );
        if i % 3 == 0 {
            petal(m, end, 0.068 * f, s * 8., phase);
        }
    }
}

// Both fronts are tied to cast progress, including the pause for breath.
// The luminous band spans the entire colliding annulus on the ground.
fn choir(m: &mut Mesh, e: &Enemy) {
    let p = e.target + UP * 0.07;
    let hue = attack_color(WAIL);
    let wind = if e.attack < 0.7 {
        e.attack / 0.7
    } else {
        sat((e.attack - 0.7) / 0.16)
    };
    if e.attack < 0.86 {
        for i in 0..7 {
            let a = TAU * i as f32 / 7.;
            let d = axis(a);
            let foot = p + d * (2.25 - wind * 1.37);
            let crest = foot + UP * (0.2 + wind * 0.7) - d * 0.19;
            blade(m, m.eye, foot, crest, 0.046, glow(hue, 0.41 + wind));
            m.glow(crest, 0.21, hue, wind);
        }
    }
    for start in [0.7, 0.86] {
        let t = (e.attack - start) / 0.12;
        if !(0.0..=1.).contains(&t) {
            continue;
        }
        let radius = t * 15.;
        let n = if radius < 5. { 40 } else { 88 };
        let direction = |j: i32| axis(TAU * j as f32 / n as f32);
        let point = |j: i32| {
            let a = TAU * j as f32 / n as f32;
            p + direction(j) * radius
                + UP * (0.39 + 0.23 * (a * 7. - t * 16.).sin() + 0.12 * (a * 14. + t * 27.).cos())
        };
        let mut crest = point(0);
        for i in 0..n {
            let a = direction(i);
            let b = direction(i + 1);
            let inner = (radius - 0.3).max(0.);
            let next = point(i + 1);
            m.quad(
                p + a * inner,
                p + b * inner,
                p + b * (radius + 0.3),
                p + a * (radius + 0.3),
                glow(hue, 0.55),
            );
            m.quad(p + a * radius, p + b * radius, next, crest, glow(hue, 0.17));
            m.quad(
                crest,
                next,
                next + UP * 0.049,
                crest + UP * 0.049,
                glow(hue, 1.81),
            );
            blade(m, m.eye, crest, next, 0.019, glow(BONE, 1.24));
            crest = next;
        }
    }
}

// A jaw closing from both sides or seven voices breaking in unison.
pub(super) fn release(m: &mut Mesh, eye: Vec3, p: Vec3, r: f32, t: f32, kind: u8) {
    let hue = attack_color(kind);
    let fade = 1. - t;
    if kind == BITE {
        for sign in [-1., 1.] {
            for j in -4..=4 {
                let x = j as f32 / 4.;
                let d = m.right * r * x;
                let root = p + d + UP * sign * r * (0.71 - 0.34 * x * x) * fade;
                let tip = p + d + UP * sign * r * (0.12 - 0.37 * t);
                let w = m.right * 0.072 * fade;
                m.tri(root - w, root + w, tip, glow(BONE, fade));
                blade(m, eye, root - w, tip, 0.027, glow(hue, 1.37 * fade));
            }
        }
    } else {
        for j in 0..7 {
            let ray = axis(j as f32 * TAU / 7.);
            let a = p + ray * r * t;
            let b = p + ray * r * (1. + t) + UP * (1.2 * fade);
            blade(m, eye, a, b, 0.054 * fade, glow(hue, 1.9 * fade));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_new_cast_releases_at_its_own_origin() {
        let mut g = Game::new(87);
        g.map.traps.clear();
        g.barrels.clear();
        for k in &mut g.kiosks {
            k.pos = Vec3::splat(95.);
        }
        for (kind, effect, count) in [
            (HART, GRASP, 1),
            (LURE, BITE, 1),
            (CHOIR, WAIL, 2),
            (31, LISTEN, 0),
            (31, LISTEN, 1),
            (32, STORM, 3),
            (33, RUSH, 1),
            (34, SWARM, 1),
        ] {
            g.enemies.clear();
            g.pos = Vec3::Z * 8.;
            g.map.navigate(g.pos);
            g.spawn(kind, Vec3::ZERO);
            g.enemies[0].special = 0.;
            let mut fx = Effects::default();
            let mut mesh = Mesh::default();
            let eye = v(0., 2., 11.);
            let mut releases = 0;
            for tick in 0..184 {
                g.events.clear();
                if effect == LISTEN && count == 1 && tick == 67 {
                    g.events.push(Event::Shot {
                        muzzle: g.pos + UP,
                        weapon: 0,
                        pistol: false,
                    });
                }
                crate::horde::chase(&mut g, DT);
                fx.tick(&g);
                mesh.clear(eye, Vec3::X, UP);
                telegraphs(&mut mesh, &g, eye);
                for &event in &g.events {
                    if let Event::Blast { pos, kind } = event
                        && kind == effect
                    {
                        releases += 1;
                        assert!(
                            fx.particles
                                .iter()
                                .any(|p| matches!(p.kind,Kind::Burst(k) if k==effect)
                                    && (p.p - pos).with_y(0.).length() < 0.001)
                        );
                    }
                }
                for p in &fx.particles {
                    p.draw(&mut mesh, eye);
                }
                assert!(
                    mesh.vertices
                        .iter()
                        .chain(&mesh.trans)
                        .all(|v| Vec3::from_array(v.pos).is_finite())
                );
            }
            assert_eq!(releases, count, "hunter {kind}");
        }
    }

    #[test]
    fn rush_and_impact_share_an_event_but_only_the_impact_has_a_ring() {
        let mut fx = Effects::default();
        let mut rng = Pcg32::new(0, 1);
        let p = Vec3::Z;
        fx.blast(p, SCREAM, &mut rng);
        assert!(
            fx.particles
                .iter()
                .all(|p| matches!(p.kind, Kind::Spark(_)))
        );
        fx.previous_hazards.push(Hazard {
            pos: p,
            radius: 3.35,
            kind: SCREAM,
            life: DT,
            ttl: 0.96,
        });
        fx.blast(p, SCREAM, &mut rng);
        assert!(
            fx.particles
                .iter()
                .any(|p| matches!(p.kind, Kind::Burst(SCREAM)) && p.size == 3.35)
        );
    }

    #[test]
    fn interruptions_clear_warnings_and_deaths_emit_once() {
        let mut g = Game::new(97);
        g.enemies.clear();
        g.barrels.clear();
        for k in &mut g.kiosks {
            k.pos = Vec3::splat(95.);
        }
        let eye = v(0., 1.8, 9.);
        let mut m = Mesh::default();
        for kind in SERAPH..=districts::SLICKER {
            let mut e = Enemy::new(kind, Vec3::ZERO);
            e.heading = Vec3::Z;
            e.target = v(0., 0., 7.);
            e.attack = 0.58;
            e.casting = true;
            g.enemies.push(e);
            m.clear(eye, Vec3::X, UP);
            telegraphs(&mut m, &g, eye);
            assert!(!m.trans.is_empty());
            assert!(m.trans.iter().all(|v| Vec3::from_array(v.pos).is_finite()));
            g.enemies[0].dead = 0.01;
            m.clear(eye, Vec3::X, UP);
            telegraphs(&mut m, &g, eye);
            assert!(m.trans.is_empty());
            let mut fx = Effects::default();
            let mut rng = Pcg32::new(0, 1);
            fx.hunter_deaths(&g, &mut rng);
            let count = fx.particles.len();
            assert!(count > 0);
            fx.hunter_deaths(&g, &mut rng);
            assert_eq!(fx.particles.len(), count);
            g.enemies.clear();
        }
    }

    #[test]
    fn choir_rings_cross_the_same_point_one_second_apart() {
        let mut e = Enemy::new(CHOIR, Vec3::ZERO);
        let mut m = Mesh::default();
        e.target = Vec3::ZERO;
        for release in [0.7, 0.86] {
            e.attack = release + 0.06;
            m.clear(v(0., 1.8, 9.), Vec3::X, UP);
            choir(&mut m, &e);
            let radius = m
                .trans
                .iter()
                .map(|v| Vec3::from_array(v.pos).with_y(0.).length())
                .fold(0_f32, f32::max);
            assert!((radius - 7.8).abs() < 0.01);
        }
    }
}
