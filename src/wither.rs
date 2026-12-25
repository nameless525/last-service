//! The ash front follows the final, posed body, including carried objects,
//! articulated tails and detached limbs. No bind-pose landmarks are needed.
use crate::{
    game::Enemy,
    geo::{Mat, Mesh, v},
    ragdoll::{LIFETIME, WITHER},
};
use sapphire_math::{Pcg32, Vec3};
use std::f32::consts::TAU;

pub struct Start {
    solid: usize,
    veil: usize,
    lights: usize,
}

pub fn begin(m: &Mesh) -> Start {
    Start {
        solid: m.vertices.len(),
        veil: m.trans.len(),
        lights: m.lights.len(),
    }
}

fn ramp(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

struct Front {
    center: Vec3,
    gradient: Vec3,
    floor: f32,
}

impl Front {
    // A single continuous field across every piece. Sweep along the longest
    // horizontal dimension of a fallen body, with a slight upward pitch.
    fn new(m: &Mesh, start: &Start, id: u32) -> Self {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for pt in &m.vertices[start.solid..] {
            let p = Vec3::from_array(pt.pos);
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let size = hi - lo;
        // Blend the two directions around a square footprint so a final
        // settling motion cannot flip the cut through ninety degrees.
        let t = ramp((size.x / (size.x + size.z).max(0.001) - 0.35) / 0.30);
        let x = if id & 1 == 0 { 1. } else { -1. };
        let z = if id & 2 == 0 { -1. } else { 1. };
        let axis = v(x * (0.21 + 0.79 * t), 0.65, z * (1. - 0.79 * t));
        Self {
            center: (lo + hi) * 0.5,
            floor: lo.y,
            gradient: axis * (0.56 / axis.abs().dot(size).max(0.001)),
        }
    }

    fn crossing(&self, p: Vec3) -> f32 {
        0.43 + (p - self.center).dot(self.gradient)
    }

    // The surface contracts into the ground ahead of the burning edge. The
    // same function fixes the ash's launch position at the instant it tears.
    fn shrink(&self, p: Vec3, until: f32) -> Vec3 {
        let curl = ramp((0.18 - until) * 3.);
        p.lerp(self.center.with_y(self.floor), curl * 0.16)
            - Vec3::Y * (p.y - self.floor) * 0.41 * curl
    }
}

pub fn draw(m: &mut Mesh, start: Start, enemy: &Enemy, reduced: bool) {
    if enemy.dead <= WITHER {
        return;
    }
    let t = (enemy.dead - WITHER) / (LIFETIME - WITHER);
    if t >= 1. || m.vertices.len() <= start.solid {
        m.vertices.truncate(start.solid);
        m.trans.truncate(start.veil);
        m.lights.truncate(start.lights);
        return;
    }
    // Extinguish eyes and lanterns first. Fade the existing soft contact
    // shadow out with the body, independently of the lifting ash.
    let light = 1. - ramp(t * 8.);
    if light > 0. {
        for (_, color) in &mut m.lights[start.lights..] {
            color[3] *= light;
        }
    } else {
        m.lights.truncate(start.lights);
    }
    let shade = 1. - ramp((t - 0.12) / 0.6);
    if shade > 0. {
        for pt in &mut m.trans[start.veil..] {
            let alpha = if pt.data[0] > 0. { light } else { shade };
            pt.rgba[3] = (pt.rgba[3] as f32 * alpha) as u8;
        }
    } else {
        m.trans.truncate(start.veil);
    }
    let wave = Front::new(m, &start, enemy.id);
    wave.scatter(m, &start, enemy, t, reduced);
    if t >= 0.83 {
        m.vertices.truncate(start.solid);
        return;
    }
    // Fully spent triangles leave the shadow and reflection passes too.
    // The shader adds at most +/-0.12 to this smoothly interpolated field.
    // Preserve material kind and UVs by reusing the now dark emission slot.
    let mut write = start.solid;
    for read in (start.solid..m.vertices.len()).step_by(3) {
        let mut keep = false;
        for pt in &mut m.vertices[read..read + 3] {
            let p = Vec3::from_array(pt.pos);
            let until = wave.crossing(p) - t;
            keep |= until > -0.12;
            pt.pos = wave.shrink(p, until).to_array();
            if t < 0.025 {
                pt.data[0] *= 1. - ramp(t * 40.);
            } else {
                pt.data[0] = -2. + until;
            }
        }
        if keep {
            if write != read {
                m.vertices.copy_within(read..read + 3, write);
            }
            write += 3;
        }
    }
    m.vertices.truncate(write);
}

impl Front {
    fn scatter(&self, m: &mut Mesh, start: &Start, enemy: &Enemy, t: f32, reduced: bool) {
        let dist = m.eye.distance(self.center);
        if reduced || dist > 38. {
            return;
        }
        let mut rng = Pcg32::new(enemy.id as u64, 0xa519);
        let n = if enemy.is_boss() || enemy.is_elite() || matches!(enemy.kind, 27 | 49) {
            156
        } else {
            84
        };
        let points = m.vertices.len() - start.solid;
        // Every sample keeps the same location, lifetime and random stream
        // as the front travels. Analytic flight also works on paused frames.
        for i in 0..n {
            let sample = rng.below(points as u32) as usize;
            let pt = m.vertices[start.solid + sample];
            let p = Vec3::from_array(pt.pos);
            let phase = rng.unit_f32() * TAU;
            let rise = rng.unit_f32();
            let size = rng.unit_f32();
            let delay = 0.083 * phase.sin();
            let release = self.crossing(p) + delay;
            let age = t - release;
            let life = 0.24 + 0.23 * rise;
            if age <= 0. || age >= life {
                continue;
            }
            let q = age / life;
            let alpha = ramp(q * 7.)
                * ramp((1. - q) * 2.)
                * ramp((1. - t) * 7.)
                * ramp((38. - dist) * 0.14)
                * pt.rgba[3] as f32
                / 255.;
            let drift = phase + age * (3. + size * 7.);
            let (s, c) = drift.sin_cos();
            let outward = v(phase.cos(), 0., phase.sin());
            let curl = v(c, 0., s) * (0.08 + 0.18 * rise) * q;
            let wind = v(0.82, 0., -0.36) * age * (1.2 + size);
            let loft = Vec3::Y * age * (1.1 + 2.2 * rise) * (1.2 - 0.4 * q);
            let at = self.shrink(p, -delay) + outward * (q * 0.23) + wind + curl + loft;
            if m.eye.distance_squared(at) < 0.45 || alpha < 0.005 {
                continue;
            }
            if i % 11 == 0 {
                let r = 0.14 + q * 0.28;
                crate::effects::plume(m, at, [r, r * 1.43], drift, age, phase, 0., alpha * 0.48);
            }
            if i % 3 == 0 {
                let r = (0.006 + 0.01 * size) * alpha.sqrt();
                let streak = (m.up + m.right * c) * r;
                let edge = (m.right - m.up * c) * r * 0.37;
                let tint = if size > 0.7 { 0xffbc6b } else { 0xff481d };
                m.quad(
                    at + edge,
                    at + streak,
                    at - edge,
                    at - streak * 1.52,
                    Mat::lit(tint, 1.65).alpha(alpha * 0.85),
                );
                m.glow(at, r * 2.6, tint, alpha * 1.35);
                m.glow(at, r * 7., tint, alpha * 0.4);
            } else {
                // A curled triangular flake turns edge-on in the updraft.
                let r = (0.017 + size * 0.048) * alpha.sqrt();
                let wing = v(c, 0., s) * r;
                let turn = (drift * 2.).sin();
                let fold = (Vec3::Y * turn + v(-s, 0., c) * 0.51) * r;
                let ink = Mat::new(0x110b1c).alpha(alpha * 0.96);
                let edge = 0x48252b + (((92. * (1. - ramp(q * 2.))) as u32) << 16);
                m.tri(at - wing, at + wing * 0.72, at + fold, ink);
                m.tri(
                    at - wing,
                    at - fold * 0.48,
                    at + wing * 0.72,
                    Mat::new(edge).alpha(alpha * 0.87),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game::KIND_COUNT, infected};

    #[test]
    fn every_body_sheds_its_surface_then_disappears() {
        let mut m = Mesh::default();
        let map = crate::district::District::new(7, 0);
        for kind in 0..KIND_COUNT as u8 {
            let mut enemy = Enemy::new(kind, Vec3::ZERO);
            enemy.id = 7 + kind as u32;
            crate::ragdoll::launch(&mut enemy, 0, 0, Vec3::Y, Vec3::Z, 6);
            let mut previous = usize::MAX;
            for t in [0., 0.32, 0.51, 0.72, 0.88, 1.] {
                enemy.dead = WITHER + (LIFETIME - WITHER) * t;
                m.clear(v(0., 1.6, -6.), Vec3::X, Vec3::Y);
                // Geometry emitted before this actor must not be affected.
                m.tri(Vec3::ZERO, Vec3::X, Vec3::Z, Mat::new(0xffffff));
                let start = begin(&m);
                m.glow(Vec3::Y, 0.23, 0xffffff, 1.);
                m.light(Vec3::Y, 0xffffff, 1., 3.);
                infected::draw(
                    &mut m,
                    &infected::Pose {
                        id: enemy.id,
                        kind,
                        dead: 1.,
                        distance: 6.,
                        time: 1.25,
                        ..Default::default()
                    },
                );
                crate::ragdoll::deform(&mut m, start.solid, start.veil, &enemy, &map);
                draw(&mut m, start, &enemy, false);
                assert_eq!(m.vertices[0].rgba, [255; 4]);
                assert_eq!(m.vertices.len() % 3, 0);
                assert!(m.vertices.len() <= previous, "kind {kind} at {t}");
                previous = m.vertices.len();
                assert!(
                    m.vertices
                        .iter()
                        .chain(&m.trans)
                        .all(|p| Vec3::from_array(p.pos).is_finite())
                );
                if t == 0. {
                    assert!(m.vertices.len() > 3, "kind {kind}");
                } else {
                    assert!(m.lights.is_empty());
                    assert!(m.vertices[3..].iter().all(|p| p.data[0] < -1.));
                }
                if t == 0.51 {
                    assert!(!m.trans.is_empty(), "no ash on kind {kind}");
                }
                if t >= 0.88 {
                    assert_eq!(m.vertices.len(), 3, "kind {kind}");
                }
                if t == 1. {
                    assert!(m.trans.is_empty(), "kind {kind}");
                }
            }
        }
    }

    #[test]
    fn ash_is_repeatable_and_reduced_mode_preserves_only_the_body() {
        let mut enemy = Enemy::new(1, Vec3::ZERO);
        enemy.dead = WITHER + 0.45 * (LIFETIME - WITHER);
        let sample = |reduced| {
            let mut m = Mesh::default();
            m.clear(v(0., 1.6, -6.), Vec3::X, Vec3::Y);
            let start = begin(&m);
            m.cuboid(Vec3::Y, v(1.2, 0.44, 1.85), Mat::skin(0xdfc9bb));
            draw(&mut m, start, &enemy, reduced);
            m
        };
        let a = sample(false);
        let b = sample(false);
        let c = sample(true);
        assert!(!a.trans.is_empty());
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&a.trans),
            bytemuck::cast_slice::<_, u8>(&b.trans)
        );
        assert!(c.trans.is_empty());
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&a.vertices),
            bytemuck::cast_slice::<_, u8>(&c.vertices)
        );
    }
}
