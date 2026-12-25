//! Active ragdoll. The species rig supplies the collapsing rest pose.
//! A ballistic root, angular inertia and five damped attachments respond
//! to the actual hit and subsequent contacts in the district.
//! Only fixed ticks change state, so off-camera bodies fall the same way.
use crate::{
    district::{District, LIMIT},
    game::{Enemy, Game, front},
    geo::{Mesh, v},
};
use sapphire_math::{Mat3, Quat, Vec3};

pub const WITHER: f32 = 1.20;
pub const LIFETIME: f32 = 2.35;
const Y: Vec3 = Vec3::Y;

#[derive(Default, Debug, Clone, Copy)]
struct Joint {
    offset: Vec3,
    rate: Vec3,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Body {
    rotation: Joint,
    // Left/right forelimbs, left/right hindlimbs and the head.
    joints: [Joint; 5],
    height: f32,
    impulse: Vec3,
}

impl Body {
    pub fn interpolate(&mut self, previous: &Self, t: f32) {
        self.rotation.offset = previous.rotation.offset.lerp(self.rotation.offset, t);
        for (now, old) in self.joints.iter_mut().zip(&previous.joints) {
            now.offset = old.offset.lerp(now.offset, t);
        }
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn height(e: &Enemy) -> f32 {
    let h = (e.head_center().y - e.pos.y).max(e.radius() * 1.6);
    match e.kind {
        33 => 1.32, // The Crooked carries its head under the rib cage.
        27 => 1.58,
        29 | 38 | 42 | 45 | 52 | 53 => h.max(1.4),
        _ => h,
    }
}

pub fn launch(e: &mut Enemy, weapon: u8, zone: u8, hit: Vec3, direction: Vec3, pellets: u8) {
    let yaw = e.gait.facing.unwrap_or(e.yaw);
    let right = front(yaw).cross(Y);
    let dir = direction.normalize_or(-front(yaw));
    let h = height(e);
    let radius = e.radius();
    let blast = zone == 5;
    // Relative impulse, in m/s for an ordinary walker. Buckshot
    // accumulates only on pellets that actually hit this target.
    let impulse = if blast {
        7.9
    } else {
        match weapon {
            0 => 2.2 + 0.43 * f32::from(pellets.min(10)),
            1 => 2.6,
            2 => 3.3,
            3 => 5.1,
            4 => 2.3,
            _ => 7.6,
        }
    };
    let mass = (radius / 0.33).powf(1.35) * if e.is_boss() { 1.45 } else { 1. };
    let kick = impulse / mass;
    let old_motion = e.gait.travel * e.speed.min(7.) * 0.48;
    let linear = dir * kick + old_motion;
    e.push = linear.with_y(0.).clamp_length_max(10.);
    e.vy = (e.vy + linear.y + kick * if blast { 0.57 } else { 0.31 }).clamp(-15., 7.);
    let lever = (hit - e.pos - Y * (0.56 * h)).clamp_length_max(0.76 * h);
    let side = if e.id.is_multiple_of(2) { 1. } else { -1. };
    let torque = lever.cross(dir) * (2.4 * kick / (h * h));
    let twist = (lever.dot(right) / radius).clamp(-1., 1.) + side * 0.24;
    let mut body = Body {
        height: h,
        impulse: dir * kick,
        ..Default::default()
    };
    body.rotation.rate = (torque
        + Y.cross(dir) * (0.78 * kick)
        + Y * (twist * kick * 0.66)
        + front(yaw) * side * 0.64)
        .clamp_length_max(10.);
    for (i, joint) in body.joints.iter_mut().enumerate() {
        let limb = if i % 2 == 0 { -1. } else { 1. };
        let near = 0.5 + 0.5 * (limb * twist).clamp(-1., 1.);
        let response = match i {
            4 if zone == 2 => 0.93,
            4 => -0.23,
            2 | 3 if zone == 1 => 0.87 * near,
            2 | 3 => -0.4,
            _ if blast => 0.25,
            _ => near * 0.66 - 0.68,
        };
        joint.rate = dir * (kick * response);
        if i != 4 {
            joint.rate += (right * limb * 0.37 + Y * (0.24 + 0.13 * limb * side)) * kick;
        }
    }
    e.ragdoll = body;
    e.dead = 0.001;
    e.climb = 0.;
}

pub fn advance(e: &mut Enemy, g: &Game, dt: f32) {
    if e.dead >= WITHER && e.vy == 0. && e.push == Vec3::ZERO {
        // Static supports never move. Give the ash a stable origin and
        // let a whole crowd of settled bodies sleep until removal.
        e.dead += dt;
        return;
    }
    if e.ragdoll.height == 0. {
        // Replay fixtures and scripted deaths may not carry weapon data.
        e.ragdoll.height = height(e);
    }
    let steps = (dt * 120.).ceil().clamp(1., 16.) as usize;
    let h = dt / steps as f32;
    for _ in 0..steps {
        step(e, g, h);
    }
}

fn step(e: &mut Enemy, g: &Game, dt: f32) {
    let old = e.dead;
    e.dead += dt;
    e.hurt = (e.hurt - 4. * dt).max(0.);
    e.climb = 0.;
    let down = ease((e.dead - 0.10) / 0.72);
    let r = e.radius();
    let size = e.ragdoll.height;
    let h = (size + 0.2) * (1. - down) + 0.76 * r * down;
    let before = e.push + Y * e.vy;
    let desired = e.pos + e.push * dt;
    let mut pos = desired;
    for (base, radius, top) in g
        .kiosks
        .iter()
        .map(|k| (k.pos, 0.41, 1.25))
        .chain(g.barrels.iter().map(|&base| (base, 0.38, 1.18)))
    {
        if pos.y < base.y + top && pos.y + h > base.y {
            let diff = (pos - base).with_y(0.);
            if diff.length_squared() < (r + radius).powi(2) {
                pos += diff.normalize_or(Vec3::X) * (r + radius) - diff;
            }
        }
    }
    let map = &g.map;
    pos = map.resolve_tall(pos, r, h);
    let normal = (pos - desired).normalize_or_zero();
    let into = e.push.dot(normal).min(0.);
    e.push -= normal * (1.24 * into);
    // Query support at the old height so a fast downward step cannot
    // skip through a platform.
    let ground = map.floor(pos, 0.78 * r);
    let ceiling = map.ceiling(pos, r) - h;
    let gravity = 18.;
    pos.y += (e.vy - 0.5 * gravity * dt) * dt;
    e.vy -= gravity * dt;
    if pos.y > ceiling && e.vy > 0. {
        pos.y = ceiling.max(ground);
        e.vy *= -0.17;
    }
    let contact = pos.y <= ground;
    if contact {
        pos.y = ground;
        e.vy = if e.vy < -2.4 { -e.vy * 0.19 } else { 0. };
        let speed = e.push.length();
        e.push *= (1. - (11. + down * 4.) * dt / speed.max(0.001)).max(0.);
    } else {
        e.push *= 1. - 0.56 * dt;
    }
    e.pos = pos;
    let change = e.push + Y * e.vy - before;
    let body = &mut e.ragdoll;
    let rot = &mut body.rotation;
    if change.length_squared() > 0.64 {
        rot.rate -= Y.cross(change) * (0.95 / size);
        rot.rate.y += normal.cross(before).y * 0.56;
    }
    // Pitch and roll return to the support plane. Yaw is free until
    // friction stops the spin, leaving each body facing its own way.
    let friction = if contact { 5.4 } else { 2.45 };
    rot.rate -=
        (rot.offset.with_y(0.) * 88. + rot.rate.with_y(0.) * 3.8 + rot.rate * friction) * dt;
    rot.offset += rot.rate * dt;
    rot.offset = rot
        .offset
        .clamp(v(-0.46, -1.68, -0.46), v(0.46, 1.68, 0.46));
    let chest_hit = 0.57 + 0.069 * size;
    for (i, joint) in body.joints.iter_mut().enumerate() {
        let head = i == 4;
        let leg = i == 2 || i == 3;
        let stiffness = if head {
            205.
        } else if leg {
            137.
        } else {
            91.
        } + 8. * i as f32;
        if change.length_squared() > 0.64 {
            joint.rate -= change * if head { 0.21 } else { 0.37 };
        }
        // Stagger the inertial kick as the pelvis, shoulders and head
        // transfer weight onto the support.
        let at = chest_hit + [-0.047, 0.026, -0.126, -0.094, 0.057][i];
        if contact && old < at && e.dead >= at {
            joint.rate += Y * (1.2 + 0.37 * size) + body.impulse * 0.13;
        }
        joint.rate -= (joint.offset * stiffness + joint.rate * (7.7 + 4.3 * down)) * dt;
        joint.offset += joint.rate * dt;
        let limit = if head {
            0.108
        } else if leg {
            0.23
        } else {
            0.295
        };
        joint.offset = joint
            .offset
            .clamp_length_max(limit * size.clamp(0.87, 1.35));
    }
}

// Bound the body against nearby vertical faces once per actor. Leave the
// spine free to slide along a wall and compress the last centimetres of a
// hand against it. Do not constrain an entire train to its head's room.
fn limits(map: &District, at: Vec3, h: f32) -> (Vec3, Vec3) {
    let mut lo = v(-LIMIT, map.floor(at, 0.), -LIMIT);
    let mut hi = v(LIMIT, map.ceiling(at, 0.), LIMIT);
    let mut face = |x: f32, z: f32, w: f32, d: f32, bottom: f32, top: f32| {
        if top <= at.y + 0.02 || bottom > at.y + h {
            return;
        }
        let dx = at.x - x;
        let dz = at.z - z;
        if dz.abs() < d * 0.5 {
            if dx >= w * 0.5 {
                lo.x = lo.x.max(x + w * 0.5);
            }
            if dx <= -w * 0.5 {
                hi.x = hi.x.min(x - w * 0.5);
            }
        }
        if dx.abs() < w * 0.5 {
            if dz >= d * 0.5 {
                lo.z = lo.z.max(z + d * 0.5);
            }
            if dz <= -d * 0.5 {
                hi.z = hi.z.min(z - d * 0.5);
            }
        }
    };
    for b in map.near(at) {
        face(b.x, b.z, b.w, b.d, 0., b.h);
    }
    for b in map.near_extras(at) {
        face(b.x, b.z, b.w, b.d, b.bottom, b.h);
    }
    (lo, hi.max(lo))
}

pub fn deform(m: &mut Mesh, start: usize, trans: usize, e: &Enemy, map: &District) {
    if e.dead <= 0. || e.ragdoll.height == 0. {
        return;
    }
    let body = &e.ragdoll;
    let h = body.height;
    let down = ease((e.dead - 0.10) / 0.72);
    let (lo, hi) = limits(map, e.pos, h * (1. - down) + 0.46);
    let yaw = e.gait.facing.unwrap_or(e.yaw);
    let forward = front(yaw);
    let right = forward.cross(Y);
    let angle = body.rotation.offset;
    let response = 1. - ease((e.dead - 1.) / (WITHER - 1.));
    let rot = Mat3::from_quat(
        Quat::from_scaled_axis(angle.with_y(0.) * response) * Quat::from_rotation_y(angle.y),
    );
    let pivot = Y * (h * (0.45 - 0.34 * down));
    let legs = matches!(
        e.kind,
        0..=25 | 28 | 30 | 34 | 35 | 39 | 43 | 46 | 47 | 50 | 51 | 54 | 56
    );
    let radius = e.radius();
    let inv_r = 1. / radius;
    let inv_h = 1. / h;
    let train = matches!(e.kind, 27 | 49);
    let limbs = body.joints.map(|j| j.offset);
    for pt in m.vertices[start..].iter_mut().chain(&mut m.trans[trans..]) {
        let p = Vec3::from_array(pt.pos) - e.pos;
        let length = p.length_squared();
        let influence = if train {
            1. - ease((length - 1.25) / 4.8)
        } else {
            1.
        };
        if influence <= 0. {
            continue;
        }
        let mut q = rot * (p - pivot) + pivot;
        if e.dead < WITHER {
            // Blend across the sagittal plane. Identical vertices of
            // neighbouring triangles receive identical offsets at all LODs.
            let side = p.dot(right) * inv_r;
            let blend = ease(0.5 + side * 1.8);
            let fore = p.dot(forward) * inv_r;
            let altitude = p.y * inv_h;
            let arm = ease((side.abs() - 0.43) * 1.08);
            let (head, foot) = if legs {
                let spine = altitude * (1. - down) + (0.39 - 0.24 * fore) * down;
                (ease((spine - 0.72) * 3.6), ease((0.52 - spine) * 3.))
            } else {
                (ease((fore - 0.52) * 0.94), ease((0.26 - fore) * 0.79))
            };
            let forelimb = limbs[0].lerp(limbs[1], blend);
            let hindlimb = limbs[2].lerp(limbs[3], blend);
            let extremity = forelimb.lerp(hindlimb, foot);
            let weight = arm.max(foot * if legs { 1. } else { 0.61 });
            q += (extremity * weight).lerp(limbs[4], head * (1. - arm)) * response;
        }
        let world = e.pos + q;
        let constrained = if pt.data[1] == 4. {
            world
        } else {
            world.clamp(lo, hi)
        };
        pt.pos = (e.pos + p).lerp(constrained, influence).to_array();
        let normal = Vec3::from_array(pt.normal);
        pt.normal = normal.lerp(rot * normal, influence).to_array();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        district::Solid,
        game::{DT, KIND_COUNT},
        horde, infected,
    };

    fn arena() -> Game {
        let mut g = Game::new(13);
        g.enemies.clear();
        g.barrels.clear();
        for kiosk in &mut g.kiosks {
            kiosk.pos = Vec3::splat(60.);
        }
        g
    }

    fn falling(kind: u8, weapon: u8, zone: u8, dir: Vec3) -> Enemy {
        let mut e = Enemy::new(kind, Vec3::ZERO);
        e.id = 13;
        launch(&mut e, weapon, zone, v(0.24, 1.43, -0.06), dir, 10);
        e
    }

    #[test]
    fn impact_depends_on_weapon_mass_limb_and_angle() {
        let mut light = falling(0, 1, 2, Vec3::X);
        let mut heavy = falling(0, 5, 2, Vec3::X);
        let leg = falling(0, 5, 1, Vec3::X);
        let brute = falling(2, 5, 2, Vec3::X);
        let blast = falling(0, 0, 5, -Vec3::X);
        assert!(blast.push.x < 0. && blast.vy > heavy.vy);
        assert!(heavy.push.x > light.push.x && brute.push.x < heavy.push.x);
        assert!(leg.ragdoll.joints[3].rate.x > 0. && heavy.ragdoll.joints[3].rate.x < 0.);
        assert!(leg.ragdoll.joints[4].rate.x < 0. && heavy.ragdoll.joints[4].rate.x > 0.);
        let g = arena();
        let mut bounced = false;
        for _ in 0..85 {
            let old = heavy.vy;
            advance(&mut heavy, &g, DT);
            advance(&mut light, &g, DT);
            if old < 0. && heavy.vy > 0. {
                assert!(heavy.vy < -old);
                bounced = true;
            }
        }
        assert!(bounced);
        assert!(heavy.pos.x > light.pos.x + 0.8);
        assert!(heavy.pos.y.abs() < 1e-4 && heavy.vy == 0. && heavy.push.length() < 1e-4);
        assert!(
            heavy
                .ragdoll
                .joints
                .iter()
                .all(|j| j.offset.length() < 0.01)
        );
        assert!(heavy.ragdoll.rotation.rate.length() < 0.1);
    }

    #[test]
    fn wall_reflects_normal_component_and_roof_catches_fast_landings() {
        let mut g = arena();
        g.map.add_extra(Solid {
            x: 1.55,
            z: 0.,
            w: 0.1,
            d: 4.,
            bottom: 0.,
            h: 5.,
        });
        let mut e = falling(0, 5, 2, v(1., 0., 0.31));
        let mut rebound = false;
        for _ in 0..35 {
            advance(&mut e, &g, DT);
            assert!(e.pos.x + e.radius() <= 1.5001);
            if e.push.x < 0. {
                assert!(e.push.z > 0.);
                rebound = true;
            }
        }
        assert!(rebound);
        g.map.add_extra(Solid {
            x: 0.,
            z: 0.,
            w: 2.,
            d: 2.,
            bottom: 1.85,
            h: 2.,
        });
        let mut e = falling(0, 1, 2, -Y);
        e.pos.y = 6.;
        e.vy = -14.;
        for _ in 0..75 {
            advance(&mut e, &g, DT);
            assert!(e.pos.y >= 2. - 0.001);
        }
        assert!((e.pos.y - 2.).abs() < 0.001);
    }

    #[test]
    fn every_rig_survives_impact_and_settles_without_extra_geometry() {
        let g = arena();
        let mut m = Mesh::default();
        for kind in 0..KIND_COUNT as u8 {
            let mut e = falling(kind, 5, 2, v(0.41, 0.13, 0.86));
            for tick in 1..=80 {
                advance(&mut e, &g, DT);
                if !matches!(tick, 7 | 23 | 46 | 77) {
                    continue;
                }
                m.clear(v(0., 1.62, -5.), Vec3::X, Y);
                infected::draw(
                    &mut m,
                    &infected::Pose {
                        pos: e.pos,
                        kind,
                        id: e.id,
                        time: e.dead.min(1. / 0.95),
                        dead: (e.dead * 0.95).min(1.),
                        distance: if tick == 7 { 4. } else { 16. },
                        ..Default::default()
                    },
                );
                let count = m.vertices.len() + m.trans.len();
                let p = m.vertices[0].pos;
                deform(&mut m, 0, 0, &e, &g.map);
                assert_eq!(count, m.vertices.len() + m.trans.len());
                if tick == 7 {
                    assert_ne!(p, m.vertices[0].pos, "kind {kind}");
                }
                assert!(
                    m.vertices
                        .iter()
                        .chain(&m.trans)
                        .all(|pt| Vec3::from_array(pt.pos).is_finite()
                            && Vec3::from_array(pt.normal).is_finite()
                            && (pt.data[1] == 4. || pt.pos[1] >= -0.001)),
                    "kind {kind} tick {tick}"
                );
            }
        }
    }

    #[test]
    fn crowd_slots_count_only_living_enemies() {
        let mut g = arena();
        g.enemies = (0..64).map(|_| falling(1, 2, 0, Vec3::Z)).collect();
        assert!(!g.at_enemy_cap(64));
        for i in 0..65 {
            g.spawn(0, Vec3::X * i as f32);
        }
        assert!(g.at_enemy_cap(64));
        assert_eq!(g.enemies.len(), 128);
    }

    #[test]
    fn corpses_remain_through_the_wither_window_then_expire() {
        let mut g = arena();
        g.enemies = (0..64)
            .map(|i| falling(i % KIND_COUNT as u8, 0, 5, Vec3::X))
            .collect();
        for _ in 0..130 {
            horde::chase(&mut g, DT);
        }
        assert_eq!(g.enemies.len(), 64);
        assert!(g.enemies.iter().all(|e| e.dead > WITHER));
        for _ in 0..12 {
            horde::chase(&mut g, DT);
        }
        assert!(g.enemies.is_empty());
    }
}
