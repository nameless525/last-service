//! Wounds use a separate random stream, so changing the spray density never
//! changes the shape of a muzzle flash, a death animation or a later shot.
use super::{
    Event, Game, Mat, Mesh, Pcg32, TAU, UP, Vec3, Vertex, axis, blade, direction, rgba, sat, v,
};
use crate::district::{District, LIMIT};

const AIR_LIMIT: usize = 320;
const MARK_LIMIT: usize = 168;
const POOL_LIMIT: usize = 32;

#[derive(Default)]
pub(super) struct Gore {
    air: Vec<Drop>,
    marks: Vec<Mark>,
    pools: Vec<Mark>,
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Fleck,
    Jet,
    Fragment,
    // A slow, heavy drop from a fatal wound feeds a spreading pool.
    Pool,
}

struct Drop {
    form: Form,
    start: Vec3,
    velocity: Vec3,
    age: f32,
    radius: f32,
    seed: f32,
}

struct Face {
    p: Vec3,
    normal: Vec3,
    lo: Vec3,
    hi: Vec3,
}

struct Mark {
    face: Face,
    along: Vec3,
    radius: f32,
    age: f32,
    seed: f32,
    pool: bool,
}

fn keep_newest<T>(items: &mut Vec<T>, max: usize) {
    items.drain(..items.len().saturating_sub(max));
}

impl Gore {
    pub(super) fn tick(&mut self, g: &Game, dt: f32, tick: u64) {
        if g.haunt.reduced {
            self.air.clear();
            self.marks.clear();
            self.pools.clear();
            return;
        }
        let mut rng = Pcg32::new(g.seed ^ 0x51a5_1eed, tick);
        let mut muzzle = g.muzzle();
        let mut gun = g.weapon_id();
        let mut blast = g.pos + UP;
        for &event in &g.events {
            match event {
                Event::Shot {
                    muzzle: p, weapon, ..
                } => {
                    muzzle = p;
                    gun = weapon;
                }
                Event::Blast { kind: 15, pos } => blast = pos,
                Event::Discharge => blast = g.pos + UP,
                // Trace every pellet separately. Only the coalesced wound
                // below can throw a fragment or leave a large pool.
                Event::Impact { pos, blood: true } if gun == 0 => {
                    let axis = (pos - muzzle).normalize_or(g.forward());
                    let velocity = axis * 8. + direction(&mut rng) * 4.6;
                    self.emit(Form::Fleck, pos, velocity, 0.026, &mut rng);
                }
                Event::Hit {
                    pos,
                    zone,
                    kill,
                    damage,
                    ..
                } if damage > 0 && zone != 4 => {
                    let source = if zone == 5 { blast } else { muzzle };
                    let incoming = (pos - source).normalize_or(g.forward());
                    // Rifle: narrow, long exit spray. Shotgun: a broad fan.
                    // Automatic weapons get much shorter, lighter pulses.
                    let (speed, width, count) = match gun {
                        _ if zone == 5 => (8., 8., 16),
                        0 => (10., 7.3, 20),
                        1 => (7., 4.3, 12),
                        2 => (10., 4.1, 10),
                        3 => (17., 4.9, 18),
                        4 => (6.5, 3.8, 7),
                        _ => (13., 7.3, 23),
                    };
                    let critical = matches!(zone, 2 | 3);
                    let lift = match zone {
                        1 => -0.5,
                        2 => 3.6,
                        3 | 5 => 2.7,
                        _ => 1.65,
                    };
                    let volume =
                        0.69 + sat(damage as f32 / 95.) * 0.44 + if kill { 0.23 } else { 0. };
                    let count = if zone == 1 { count / 2 } else { count }
                        + if critical { 10 } else { 0 }
                        + if kill { 16 } else { 0 };
                    let side = incoming.cross(UP).normalize_or(Vec3::X);
                    let sweep = if rng.unit_f32() < 0.5 { -1. } else { 1. };
                    for i in 0..count {
                        let noise = direction(&mut rng);
                        let force = 0.48 + rng.unit_f32() * 0.67;
                        // A torn edge splays sideways across the silhouette.
                        // Shorter counter-jets recoil towards the entrance.
                        let bias = match i % 5 {
                            0 => side * (width * sweep) + incoming * 1.8,
                            1 => incoming * (-speed * 0.29),
                            _ => incoming * speed,
                        };
                        let velocity = (bias + noise * width + UP * lift) * force;
                        let (form, radius) = if i % 4 == 0 {
                            (Form::Jet, 0.055)
                        } else {
                            (Form::Fleck, 0.021)
                        };
                        self.emit(form, pos, velocity, radius * volume, &mut rng);
                    }
                    if kill || (critical && damage >= 65) {
                        let pieces = if critical { 7 } else { 4 };
                        for _ in 0..pieces {
                            let velocity = incoming * (speed * 0.3)
                                + UP * 3.8
                                + direction(&mut rng) * (width * 0.77);
                            self.emit(Form::Fragment, pos, velocity, 0.081 * volume, &mut rng);
                        }
                    }
                    if kill {
                        self.emit(
                            Form::Pool,
                            pos,
                            incoming * 0.87 - UP,
                            0.49 * volume,
                            &mut rng,
                        );
                    }
                }
                _ => {}
            }
        }
        keep_newest(&mut self.air, AIR_LIMIT);
        for marks in [&mut self.marks, &mut self.pools] {
            marks.retain_mut(|m| {
                m.age += dt;
                m.age < m.lifetime()
            });
        }
        self.air.retain_mut(|d| {
            let from = d.at(d.age);
            d.age += dt;
            let travel = d.at(d.age) - from;
            let Some(face) = contact(&g.map, from, travel) else {
                return d.age < 3. && from.y > 0.;
            };
            let n = face.normal;
            let tangent = travel - n * n.dot(travel);
            let along = tangent.normalize_or(if n.y == 0. { -UP } else { axis(d.seed) });
            let pool = d.form == Form::Pool;
            let radius = if pool {
                d.radius
            } else {
                d.radius * if n.y == 0. { 4.5 } else { 2.7 }
            };
            // Keep broad stains in their own budget so a burst of automatic
            // fire can't immediately erase the aftermath of a kill.
            let target = if pool {
                &mut self.pools
            } else {
                &mut self.marks
            };
            target.push(Mark {
                face,
                along,
                radius,
                seed: d.seed,
                age: 0.,
                pool,
            });
            false
        });
        keep_newest(&mut self.marks, MARK_LIMIT);
        keep_newest(&mut self.pools, POOL_LIMIT);
    }

    fn emit(&mut self, form: Form, start: Vec3, velocity: Vec3, size: f32, rng: &mut Pcg32) {
        self.air.push(Drop {
            form,
            start,
            velocity,
            age: 0.,
            radius: size * (0.62 + rng.unit_f32() * 0.77),
            seed: rng.unit_f32() * TAU,
        });
    }

    pub(super) fn draw(&self, m: &mut Mesh, eye: Vec3) {
        for stain in self.pools.iter().chain(&self.marks) {
            stain.draw(m, eye);
        }
        for drop in &self.air {
            drop.draw(m, eye);
        }
    }
}

// Sweep the full segment through the nearby solids, including thin ledges
// and suspended awnings. The spatial bins have a 3.5 m border, much larger
// than the longest step at 60 Hz. Return the first face and its clip bounds.
fn contact(map: &District, p: Vec3, delta: Vec3) -> Option<Face> {
    let mut result = None;
    let mut nearest = 1.;
    if delta.y < 0. && p.y + delta.y <= 0. {
        nearest = -p.y / delta.y;
        result = Some(Face {
            p: p + delta * nearest,
            normal: UP,
            lo: Vec3::splat(-LIMIT),
            hi: Vec3::splat(LIMIT),
        });
    }
    let inv = delta.signum() / delta.abs().max(Vec3::splat(1e-8));
    let mut test = |x, z, w, d, bottom, h| {
        let lo = v(x - w * 0.5, bottom, z - d * 0.5);
        let hi = v(x + w * 0.5, h, z + d * 0.5);
        let a = (lo - p) * inv;
        let b = (hi - p) * inv;
        let entry = a.min(b);
        let t = entry.max_element();
        if t < 0. || t > nearest || t > a.max(b).min_element() {
            return;
        }
        let normal = if t == entry.x {
            Vec3::X * -delta.x.signum()
        } else if t == entry.y {
            UP * -delta.y.signum()
        } else {
            Vec3::Z * -delta.z.signum()
        };
        nearest = t;
        result = Some(Face {
            p: p + delta * t,
            normal,
            lo,
            hi,
        });
    };
    for b in map.near(p) {
        test(b.x, b.z, b.w, b.d, 0., b.h);
    }
    for b in map.near_extras(p) {
        test(b.x, b.z, b.w, b.d, b.bottom, b.h);
    }
    result
}

impl Drop {
    // Analytic drag in the horizontal plane, with ballistic rise and fall.
    // Re-sample the same arc for each taper, including in quarter-speed time.
    fn at(&self, t: f32) -> Vec3 {
        let drag = match self.form {
            Form::Fleck => 2.6,
            Form::Jet => 1.55,
            _ => 0.82,
        };
        let reach = (1. - (-drag * t).exp()) / drag;
        self.start + self.velocity.with_y(0.) * reach + UP * (t * (self.velocity.y - 8.2 * t))
    }

    fn draw(&self, m: &mut Mesh, eye: Vec3) {
        let head = self.at(self.age);
        let dist = head.distance(eye);
        let focus = sat((dist - 0.86) * 1.4) * sat((65. - dist) * 0.125);
        if focus <= 0. {
            return;
        }
        let r = self.radius * focus;
        if self.form == Form::Fragment {
            let angle = self.seed + self.age * (13. + self.seed);
            let axis = axis(self.seed + self.age * 7.);
            let a = axis * r;
            let b = (UP * angle.cos() + axis.cross(UP) * angle.sin()) * r;
            let c = axis.cross(b) * 0.57;
            // Asymmetric, tumbling lobes. A hard cut through one end
            // exposes a pale splinter between the dark facets.
            let rim = [head + a, head + b * 0.6, head - a * 1.36, head - b * 0.88];
            for i in 0..4 {
                let x = rim[i];
                let y = rim[(i + 1) % 4];
                m.tri(
                    x,
                    y,
                    head + c,
                    Mat::flesh([0xf74042, 0xc41435, 0x76051b, 0x450919][i]),
                );
                m.tri(
                    y,
                    x,
                    head - c,
                    Mat::flesh([0x78041b, 0x400314, 0xaa0b29, 0xe12636][i]),
                );
            }
            if self.seed > 3.4 {
                m.tube(
                    head,
                    head + a * 1.39 - b * 0.29,
                    r * 0.31,
                    r * 0.15,
                    4,
                    Mat::flesh(0xffc7a2),
                );
            }
            return;
        }
        let jet = self.form == Form::Jet;
        let r = if self.form == Form::Pool { r * 0.13 } else { r };
        let span = if jet { 0.127 } else { 0.033 };
        let span = self.age.min(span * (1. - 0.67 * sat(self.age * 1.8)));
        let tail = self.at(self.age - span);
        // At point blank the tip can already be past the camera while
        // the tail is still in front of it. Keep the near plane clear.
        let path = head - tail;
        let closest = tail + path * sat((eye - tail).dot(path) / path.length_squared().max(1e-8));
        let r = r * sat((closest.distance(eye) - 0.61) * 4.);
        if r <= 0. {
            return;
        }
        let along = (head - tail).normalize_or(UP);
        let side = along.cross(eye - head).normalize_or(m.right);
        let tip = head + along * r;
        let left = head + side * r;
        let right = head - side * r;
        let ink = Mat::new(0x460319).alpha(0.98);
        let red = Mat::new(if self.seed < 1.8 { 0xac0023 } else { 0xee0826 }).alpha(0.97);
        if jet {
            // Rounded bead at the lip, a pinched neck and smaller droplets
            // shearing away from the sides as the stream stretches.
            let cap = side * r * 0.59;
            m.quad(left, tip + cap, tip - cap, right, red);
            m.tri(tip + cap, tip + along * r * 0.29, tip - cap, red);
            let bend = self.at(self.age - span * 0.45) + side * r * self.seed.sin() * 0.56;
            let thin = side * r * 0.36;
            m.tri(tail, bend + thin, bend - thin, ink);
            m.quad(bend + thin, left, right, bend - thin, ink);
            m.tri(tail, bend + thin * 0.84, bend - thin * 0.47, red);
            m.quad(
                bend + thin * 0.84,
                left,
                head - side * r * 0.36,
                bend - thin * 0.47,
                red,
            );
            blade(
                m,
                eye,
                left.lerp(head, 0.48),
                bend,
                r * 0.16,
                Mat::new(0xff9490).alpha(0.89),
            );
            for i in 0..3 {
                let t = 0.24 + 0.21 * i as f32;
                let drift = (self.seed + i as f32 * 2.4).sin();
                let bead = self.at(self.age - span * t)
                    + side * r * drift * (1.2 + sat(self.age * 3.) * 4.);
                let w = r * (0.19 + 0.1 * drift);
                let back = bead - along * w * 2.7;
                m.quad(
                    bead + along * w,
                    bead - side * w,
                    back,
                    bead + side * w,
                    red,
                );
            }
        } else {
            m.tri(left, tip, right, red);
            m.tri(tail, left, right, red);
            if self.seed > 2. {
                m.tri(
                    head,
                    left,
                    head.lerp(tail, 0.44),
                    Mat::new(0xff9993).alpha(0.83),
                );
            }
        }
    }
}

impl Mark {
    fn lifetime(&self) -> f32 {
        if self.pool {
            48.
        } else if self.radius > 0.13 {
            27.
        } else {
            14.
        }
    }

    fn draw(&self, m: &mut Mesh, eye: Vec3) {
        let Face {
            p,
            normal: n,
            lo,
            hi,
        } = self.face;
        let dist = p.distance(eye);
        let alpha =
            sat((self.lifetime() - self.age) * 0.51) * sat((22. + 44. * self.radius - dist) * 0.23);
        if alpha <= 0. || n.dot(eye - p) <= 0. {
            return;
        }
        let k = self.seed;
        let wall = n.y == 0.;
        let wet = sat(1. - self.age * 0.11);
        let r = self.radius
            * if self.pool {
                0.28 + 0.72 * (1. - (-self.age * 1.31).exp())
            } else {
                0.53 + 0.47 * sat(self.age * 16.)
            };
        let x = self.along * r;
        let y = n.cross(x) * if self.pool { 0.78 } else { 0.52 + k * 0.035 };
        // Clip every point, including the tips of drips, at the boundaries
        // of the receiving face. Leave room for painted pavement markings.
        let point = |q: Vec3, color: u32, opacity: f32| Vertex {
            pos: (q.clamp(lo, hi) + n * 0.018).to_array(),
            normal: n.to_array(),
            rgba: rgba(color, opacity * alpha),
            data: [0.; 4],
        };
        let center = point(p, 0x320316, 0.98);
        let rim = |angle: f32| {
            let radius = 1. + 0.17 * (angle * 3. + k).sin() + 0.12 * (angle * 7. - k).cos();
            (x * angle.cos() + y * angle.sin()) * radius
        };
        let steps = if self.radius > 0.14 { 19 } else { 7 };
        let edge = 0x58061a + (((45. * wet) as u32) << 16);
        let mut prev = rim(0.);
        for i in 1..=steps {
            let next = rim(TAU * i as f32 / steps as f32);
            m.trans.extend_from_slice(&[
                center,
                point(p + prev, edge, 0.92),
                point(p + next, edge, 0.92),
            ]);
            // Jagged, directional spurs breaking into satellite beads.
            if steps > 7 && i % 3 == 1 {
                let tip = prev * (1.24 + 0.34 * (k + i as f32).cos());
                let side = n.cross(prev) * 0.087;
                let heel = p + prev * 0.73;
                m.trans.extend_from_slice(&[
                    point(heel - side, edge, 0.89),
                    point(heel + side, edge, 0.91),
                    point(p + tip, edge, 0.78),
                    point(p + tip * 1.12 + side, edge, 0.92),
                    point(p + tip * 1.12 - side, edge, 0.87),
                    point(p + tip * 1.25, edge, 0.91),
                ]);
            }
            if wet > 0. && i % 6 == 0 {
                m.trans.extend_from_slice(&[
                    point(p + prev * 0.82, 0xff7775, wet * 0.32),
                    point(p + prev * 0.9, 0xf73754, wet * 0.67),
                    point(p + next * 0.83, 0xff5677, 0.),
                ]);
            }
            prev = next;
        }
        if wall && self.radius > 0.09 {
            let across = UP.cross(n) * r;
            for i in -1..=1 {
                let q = p + across * (i as f32 * 0.4);
                let width = across * 0.069;
                let length = (2.4 + 1.2 * (k + 2. * i as f32).cos()) * sat(self.age * 0.65).sqrt();
                let tip = q - UP * length * r;
                let red = |q| point(q, 0x69031a, 0.89);
                m.trans.extend_from_slice(&[
                    red(q - width),
                    red(q + width),
                    red(tip + width * 0.55),
                    red(tip + width * 0.55),
                    red(tip - width * 0.55),
                    red(q - width),
                    red(tip + width),
                    red(tip - width),
                    red(tip - UP * r * 0.14),
                ]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        district::Solid,
        effects::Effects,
        game::{DT, Input},
    };

    #[test]
    fn shotgun_headshot_leaves_one_pool_and_reduced_mode_clears_it() {
        let mut g = Game::new(7);
        g.enemies.clear();
        g.barrels.clear();
        g.spawn(0, v(0.62, 0., 2.6));
        g.pitch = -0.0027;
        g.tick(Input {
            fire: true,
            ..Default::default()
        });
        assert!(g.headshot && g.kills == 1);
        let mut effects = Effects::default();
        effects.tick(&g);
        let drops = &effects.gore.air;
        assert_eq!(drops.iter().filter(|d| d.form == Form::Pool).count(), 1);
        assert!(drops.iter().any(|d| d.form == Form::Fragment));
        assert!(drops.iter().map(|d| d.velocity.z).sum::<f32>() < 0.);
        let mut mesh = Mesh::default();
        let eye = g.camera();
        g.events.clear();
        for _ in 0..140 {
            effects.tick(&g);
            mesh.clear(eye, Vec3::X, UP);
            effects.gore.draw(&mut mesh, eye);
            assert!(
                mesh.vertices
                    .iter()
                    .chain(&mesh.trans)
                    .all(|v| Vec3::from_array(v.pos).is_finite())
            );
        }
        assert!(!mesh.trans.is_empty());
        assert_eq!(effects.gore.pools.iter().filter(|m| m.pool).count(), 1);
        g.haunt.reduced = true;
        effects.tick(&g);
        assert!(
            effects.gore.air.is_empty()
                && effects.gore.pools.is_empty()
                && effects.gore.marks.is_empty()
        );
    }

    #[test]
    fn thin_cover_catches_fast_spray_and_clips_wall_runoff() {
        let mut map = District::new(7, 0);
        map.add_extra(Solid {
            x: 0.,
            z: 0.,
            w: 0.04,
            d: 0.6,
            h: 1.4,
            bottom: 0.8,
        });
        let face = contact(&map, v(-0.1, 1., 0.), Vec3::X * 0.32).unwrap();
        assert_eq!(face.normal, -Vec3::X);
        assert!((face.p.x + 0.02).abs() < 1e-5);
        let mark = Mark {
            face,
            along: -UP,
            seed: 1.,
            age: 3.,
            radius: 0.71,
            pool: false,
        };
        let mut mesh = Mesh::default();
        mark.draw(&mut mesh, v(-1., 1., 0.));
        assert!(!mesh.trans.is_empty());
        for vertex in &mesh.trans {
            let [x, y, z] = vertex.pos;
            assert!((x + 0.038).abs() < 1e-5 && (0.8..=1.4).contains(&y) && z.abs() <= 0.3);
        }
        let roof = contact(&map, UP * 1.6, -UP * 0.32).unwrap();
        assert_eq!(roof.normal, UP);
        assert!((roof.p.y - 1.4).abs() < 1e-5);
        let ceiling = contact(&map, UP * 0.6, UP * 0.32).unwrap();
        assert_eq!(ceiling.normal, -UP);
    }

    #[test]
    fn armor_is_dry_and_chain_reactions_stay_bounded() {
        let mut g = Game::new(19);
        let mut fx = Gore::default();
        let hit = |zone| Event::Hit {
            pos: UP,
            zone,
            head: false,
            kill: true,
            damage: 148,
        };
        g.events = vec![hit(4)];
        fx.tick(&g, DT, 1);
        assert!(fx.air.is_empty());
        g.events = vec![hit(5); 30];
        fx.tick(&g, DT, 2);
        assert_eq!(fx.air.len(), AIR_LIMIT);
        g.events.clear();
        for i in 3..200 {
            fx.tick(&g, DT, i);
            assert!(fx.marks.len() <= MARK_LIMIT && fx.pools.len() <= POOL_LIMIT);
        }
        assert!(fx.air.is_empty());
        assert!(!fx.pools.is_empty());
    }
}
