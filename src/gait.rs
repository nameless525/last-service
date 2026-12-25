//! One footfall pair per turn. Sample the walk in metres so contact survives
//! speed changes. Enemy contact history belongs to the simulation, never the
//! draw loop, so changing cameras or culling a creature cannot restart a step.
use sapphire_math::{Quat, Vec3, det};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default)]
pub struct Locomotion {
    pub facing: Option<f32>,
    pub travel: Vec3,
    pub span: f32,
    pub stride: f32,
    pub blend: f32,
    pub reach: f32,
    pub flinch: f32,
    pub motion: Response,
    previous_vy: f32,
    landing_speed: f32,
    landing_age: f32,
    feet: [Contact; 2],
}

/// Additional channels for the original biped rig. A casebook pose can
/// still be authored from just a phase, attack progress and speed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Response {
    pub attack: Option<f32>,
    pub turn: f32,
    pub air: f32,
    pub land: f32,
    pub descent: f32,
    pub limp: f32,
    pub feet: [Vec3; 2],
    pub pivot: [f32; 2],
}

#[derive(Clone, Copy, Debug, Default)]
struct Contact {
    local: Vec3,
    planted: bool,
}

#[derive(Clone, Copy)]
pub struct Stride {
    pub span_scale: f32,
    pub width: f32,
    pub lift: f32,
    pub drag: f32,
}

// Clearance and stance reflect the build of the body. Drag affects just
// the trailing leg, reducing its clearance without changing ground speed.
pub fn stride_for(kind: u8, hound: bool) -> Stride {
    let (span_scale, width, lift, drag) = match kind {
        0 => (0.92, 0.140, 0.84, 0.57), // dragging one shoe
        1 => (1.05, 0.103, 1.06, 0.17),
        2 => (1.08, 0.204, 0.85, 0.14),
        3 => (0.85, 0.197, 0.82, 0.04),
        4 => (1.08, 0.139, 1.18, 0.08),
        5 => (0.91, 0.156, 0.78, 0.36),
        6 => (0.93, 0.108, 1.07, 0.25),
        7 => (0.86, 0.171, 0.69, 0.12),
        8 => (0.96, 0.209, 0.76, 0.26),
        9 => (1.11, 0.119, 1.07, 0.13),
        10 => (0.95, 0.145, 0.95, 0.06),
        11 => (1.04, 0.119, 0.81, 0.31),
        12 => (1.01, 0.193, 0.90, 0.17),
        13 => (1.19, 0.099, 0.60, 0.40),
        14 => (1.06, 0.191, 0.86, 0.39),
        15 => (1.11, 0.121, 1.08, 0.14),
        16 => (0.94, 0.136, 0.79, 0.09),
        17 => (0.96, 0.221, 0.85, 0.09),
        18 => (1.08, 0.111, 1.11, 0.25),
        20 if hound => (1.15, 0.145, 1.11, 0.12),
        20 => (0.94, 0.171, 1.14, 0.03),
        21 => (1.14, 0.109, 0.72, 0.48),
        22 => (1.06, 0.225, 0.80, 0.11),
        23 => (0.89, 0.215, 0.74, 0.29),
        24 => (1.03, 0.155, 0.89, 0.20),
        _ => (1., 0.134, 1., 0.),
    };
    Stride {
        span_scale,
        width,
        lift,
        drag,
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Locomotion {
    pub fn advance(e: &mut crate::game::Enemy, old: Vec3, dt: f32) {
        if dt <= 0. {
            return;
        }
        let scale = if e.is_elite() || e.is_boss() {
            1.68
        } else {
            1.
        };
        let profile = stride_for(e.kind, e.bound);
        let g = &mut e.gait;
        let delta = e.pos - old;
        let shift = delta.with_y(0.);
        let distance = if e.climb > 0. {
            delta.y.abs()
        } else {
            shift.length()
        };
        let warp = distance >= 0.5;
        let actor_speed = if warp {
            0.
        } else {
            (distance / (dt * scale)).min(9.)
        };
        let turn_rate = if e.attack > 0. { 13. } else { 9. };
        let prev = g.facing.unwrap_or(e.yaw);
        let yaw = det::turn_towards(prev, e.yaw, turn_rate * dt);
        let turn = det::wrap_angle(yaw - prev);
        let desired_span = (length(actor_speed) * profile.span_scale).clamp(1.24, 4.09);
        let first = g.facing.is_none();
        if first {
            g.stride = e.stride;
            g.span = desired_span;
        }
        g.facing = Some(yaw);
        let follow = |rate: f32| 1. - (-rate * dt).exp();
        g.span += (desired_span - g.span) * follow(15.);
        let weight = if e.climb > 0. { 1. } else { 0. };
        g.reach += (weight - g.reach).clamp(-dt * 8., dt * 8.);
        g.flinch += (e.hurt - g.flinch) * follow(26.);
        // Interpolate angles, since normalizing a linear mix can flip a
        // reversing actor's ankles by 180 degrees in a single frame.
        if shift.length_squared() > 0.000003 && !warp {
            let axis = shift.normalize();
            if g.travel == Vec3::ZERO {
                g.travel = axis;
            } else {
                let angle = g.travel.cross(axis).y.atan2(g.travel.dot(axis));
                g.travel = Quat::from_rotation_y(angle.clamp(-dt * 16., dt * 16.)) * g.travel;
            }
        }
        let intensity = (actor_speed / 1.32).min(1.) * (1. - 0.5 * g.flinch);
        g.blend += (intensity - g.blend).clamp(-dt * 6., dt * 8.);
        // Avoid cycling the legs like a sprint on the way over a wall.
        let flight = if e.kind <= 24 { g.motion.air } else { 0. };
        let cadence = actor_speed.min(2.55 * g.span) * (1. - 0.85 * flight);
        g.stride = (g.stride + dt * cadence * TAU / g.span).rem_euclid(TAU);

        let motion = &mut g.motion;
        motion.turn += ((turn / (dt * 6.)).clamp(-1., 1.) - motion.turn) * follow(12.);
        let limp = (e.limp * 6.).min(1.);
        motion.limp += (limp - motion.limp) * follow(12.);
        // Combat can jump directly from 0.69 to 0.94 on a confirmed hit.
        // Show the actual strike on release, then carry the follow-through
        // across the cooldown. Never change the combat clock or aim.
        let last = motion.attack.unwrap_or(0.);
        let next = if last >= 0.7 && e.attack == 0. {
            let tail = last + 1.38 * dt;
            if tail >= 1. { 0. } else { tail }
        } else if e.attack == 0. && matches!(e.kind, 0..=24 | 39) {
            (last - 3.7 * dt).max(0.)
        } else if e.attack >= 0.7 {
            e.attack.min(last.max(0.7) + 1.38 * dt)
        } else {
            e.attack
        };
        motion.attack = Some(next);
        let apex = e.vy == 0. && g.previous_vy > 0. && g.previous_vy < 1.;
        let flying = (e.vy != 0. || apex) && e.climb == 0.;
        if !flying && g.previous_vy < -1.5 && e.climb == 0. {
            g.landing_speed = (-g.previous_vy / (8. * scale)).min(1.);
            g.landing_age = 0.;
        }
        if flying || motion.air <= 0. {
            motion.descent = smooth((1. - e.vy) / 7.);
        }
        g.previous_vy = e.vy;
        g.landing_age += dt;
        let t = g.landing_age;
        motion.land = g.landing_speed * smooth(t / 0.072) * (1. - smooth((t - 0.072) / 0.206));
        motion.air += if flying {
            (dt * 9.).min(1. - motion.air)
        } else {
            -(dt * 15.).min(motion.air)
        };

        if e.kind > 24 {
            return;
        }
        // Reproject the previous plant into the new local frame. Clamp
        // excess reach during pushes and unwind the correction at toe-off.
        let facing = Quat::from_rotation_y(yaw);
        let travel = (facing * g.travel).try_normalize().unwrap_or(Vec3::NEG_Z);
        let dominant = if e.id.is_multiple_of(2) { 1. } else { -1. };
        let planted = !warp && !flying && e.climb == 0. && e.kind != 19;
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let foot = &mut g.feet[i];
            let shoe = biped_step(g.stride, side, g.span);
            let target = profile.place(side, dominant, travel, shoe, g.blend);
            // Once the heel rises the ball of the foot becomes the pivot.
            // Release the ankle lock so toe roll can shorten the trailing leg.
            let contact = planted && shoe.contact && shoe.pitch >= -0.03;
            if contact && foot.planted {
                let local = Quat::from_rotation_y(turn) * foot.local - facing * shift / scale;
                motion.feet[i] = (local - target).clamp_length_max(0.16);
                motion.pivot[i] = (motion.pivot[i] + turn).clamp(-0.48, 0.48);
            } else {
                let decay = if warp { 0. } else { 1. - follow(20.) };
                motion.feet[i] *= decay;
                motion.pivot[i] *= decay;
            }
            foot.planted = contact;
            foot.local = target + motion.feet[i];
        }
    }
}

impl Stride {
    pub fn place(self, side: f32, dominant: f32, travel: Vec3, shoe: Step, weight: f32) -> Vec3 {
        let at = Vec3::new(
            side * self.width,
            0.,
            // During a strafe, send one foot behind the other at crossover.
            -0.034 + side * (dominant * 0.088 * (1. - weight) + 0.13 * travel.x.abs() * weight),
        );
        at + travel * (shoe.along * weight)
    }
}

#[derive(Clone, Copy)]
pub struct Step {
    pub along: f32,
    pub lift: f32,
    pub pitch: f32,
    pub contact: bool,
}

pub fn length(speed: f32) -> f32 {
    (1.20 + speed * 0.325).clamp(1.24, 4.09)
}

// Cubic Hermite interpolation. The tangent at both ends of the swing is
// the negative ground speed, preventing the foot from snapping at contact.
fn spline(a: Vec3, b: Vec3, da: Vec3, db: Vec3, u: f32) -> Vec3 {
    a.lerp(b, u * u * (3. - 2. * u)) + (da * (1. - u) - db * u) * (u * (1. - u))
}

pub fn step(phase: f32, side: f32, span: f32) -> Step {
    sample(phase, side, span, 0.)
}

/// A shuffle has a short interval of double support. Gradually trade
/// contact time for a flight phase as the legs reach running speed.
pub fn biped_step(phase: f32, side: f32, span: f32) -> Step {
    sample(phase, side, span, 1. - smooth((span - 1.75) / 0.62))
}

fn sample(phase: f32, side: f32, span: f32, walk: f32) -> Step {
    let t = (phase / TAU + if side < 0. { 0.5 } else { 0. }).rem_euclid(1.);
    let run = ((span - 1.45) / 2.35).clamp(0., 1.);
    let stride = span * (0.46 + 0.081 * walk).min((0.68 + 0.185 * run + 0.195 * walk) / span);
    let stance = stride / span;
    let front = stride * (0.44 - 0.095 * run);
    let rear = front - stride;
    let toe = 0.26 + 0.34 * run + 0.095 * walk;
    let impact = 0.10 - 0.09 * run;
    if t < stance {
        let s = t / stance;
        let tip = ((s - 0.57) / 0.43).clamp(0., 1.);
        let pitch = impact * (1. - s * 4.).max(0.).powi(2) - toe * tip * tip * (3. - 2. * tip);
        let roll = 0.177 * (1. - pitch.cos()) + 0.087 * pitch.abs().sin();
        return Step {
            along: front - t * span + roll,
            lift: sole(pitch),
            pitch,
            contact: true,
        };
    }
    let u = (t - stance) / (1. - stance);
    let a = Vec3::new(
        rear + 0.177 * (1. - toe.cos()) + 0.087 * toe.sin(),
        sole(-toe),
        -toe,
    );
    let b = Vec3::new(-0.35 - 0.21 * run, 0.156 + 0.316 * run, -0.59 - 0.70 * run);
    let c = Vec3::new(0.066 + 0.014 * run, 0.104 + 0.198 * run, -0.33 - 0.22 * run);
    let d = Vec3::new(front + 0.085 + 0.05 * run, 0.055 + 0.015 * run, 0.085);
    let end = Vec3::new(
        front + 0.177 * (1. - impact.cos()) + 0.087 * impact.sin(),
        sole(impact),
        impact,
    );
    let v = Vec3::new(-span * (1. - stance), 0., 0.);
    let rise = Vec3::new(0.53 + 0.4 * run, 0.03, -0.1);
    let pass = Vec3::new(1.52 + 0.62 * run, -0.39 - 0.60 * run, 2.56);
    let reach = Vec3::new(0., -0.42, 0.43);
    let q = if u < 0.24 {
        spline(a, b, v * 0.24, rise * 0.24, u / 0.24)
    } else if u < 0.56 {
        spline(b, c, rise * 0.32, pass * 0.32, (u - 0.24) / 0.32)
    } else if u < 0.87 {
        spline(c, d, pass * 0.31, reach * 0.31, (u - 0.56) / 0.31)
    } else {
        spline(d, end, reach * 0.13, v * 0.13, (u - 0.87) / 0.13)
    };
    Step {
        along: q.x,
        lift: q.y.max(sole(q.z)),
        pitch: q.z,
        contact: false,
    }
}
pub fn sole(a: f32) -> f32 {
    (0.087 * a.cos() + (if a < 0. { 0.196 } else { 0.071 }) * a.abs().sin() - 0.087).max(0.)
}
pub fn compression(phase: f32, span: f32) -> f32 {
    let contact = 0.46_f32.min(0.76 / span);
    ((phase - TAU * contact * 0.40) * 2.).cos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{DT, Enemy};

    #[test]
    fn shuffling_actors_never_lose_both_contacts() {
        for kind in [0, 7] {
            let span =
                length(Enemy::new(kind, Vec3::ZERO).pace()) * stride_for(kind, false).span_scale;
            for i in 0..240 {
                let phase = TAU * i as f32 / 240.;
                assert!(
                    biped_step(phase, -1., span).contact || biped_step(phase, 1., span).contact
                );
            }
        }
    }

    #[test]
    fn acceleration_and_turns_preserve_a_supporting_foot() {
        for kind in [0, 1, 2, 20, 23] {
            let mut e = Enemy::new(kind, Vec3::ZERO);
            let scale = if e.is_boss() || e.is_elite() {
                1.68
            } else {
                1.
            };
            let mut contacts = 0;
            for frame in 0..180 {
                let old = e.pos;
                let before = e.gait;
                e.yaw += 0.012;
                let speed = 2.2 + (frame as f32 * 0.1).sin() * 0.45;
                e.pos += Quat::from_rotation_y(-e.yaw) * Vec3::NEG_Z * speed * DT * scale;
                Locomotion::advance(&mut e, old, DT);
                if frame < 40 {
                    continue;
                }
                for (a, b) in before.feet.into_iter().zip(e.gait.feet) {
                    if a.planted && b.planted {
                        let at =
                            old + Quat::from_rotation_y(-before.facing.unwrap()) * a.local * scale;
                        let to = e.pos
                            + Quat::from_rotation_y(-e.gait.facing.unwrap()) * b.local * scale;
                        assert!(at.distance(to) < 0.0001, "kind {kind} frame {frame}");
                        contacts += 1;
                    }
                }
            }
            assert!(contacts > 50);
        }
    }

    #[test]
    fn skipped_impact_keeps_recovery_and_apex_keeps_tuck() {
        let mut e = Enemy::new(4, Vec3::ZERO);
        for attack in [0.56, 0.67, 0.94, 0.97, 0.] {
            e.attack = attack;
            Locomotion::advance(&mut e, Vec3::ZERO, DT);
            if attack >= 0.94 || attack == 0. {
                assert!((0.7..0.78).contains(&e.gait.motion.attack.unwrap()));
                assert_eq!(attack, e.attack);
            }
        }
        for i in -9..=20 {
            e.vy = -0.4 * i as f32;
            Locomotion::advance(&mut e, Vec3::ZERO, DT);
            if i >= 0 {
                assert_eq!(e.gait.motion.air, 1.);
            }
        }
        e.vy = 0.;
        for i in 0..20 {
            Locomotion::advance(&mut e, Vec3::ZERO, DT);
            if i == 3 {
                assert!(e.gait.motion.land > 0.9);
            }
        }
        assert_eq!(e.gait.motion.air, 0.);
        assert_eq!(e.gait.motion.land, 0.);
        assert_eq!(e.gait.motion.attack, Some(0.));
    }

    #[test]
    fn contact_tracks_the_road_and_cycles_wrap() {
        for speed in [1.3, 2.8, 4.35, 6., 8.6] {
            let span = length(speed);
            for s in [-1., 1.] {
                let start = if s < 0. { TAU * 0.5 } else { 0. };
                let mut old = step(start, s, span);
                let mut highest = 0f32;
                for i in 1..=600 {
                    let phase = start + TAU * i as f32 / 600.;
                    let next = step(phase, s, span);
                    if i < 60 && i > 30 {
                        assert!((old.along - next.along - span / 600.).abs() < 0.00035);
                    }
                    assert!((old.along - next.along).abs() < 0.012);
                    assert!((old.lift - next.lift).abs() < 0.012);
                    assert!(next.lift >= sole(next.pitch) - 0.00002);
                    highest = highest.max(next.lift);
                    old = next;
                }
                if speed > 8. {
                    assert!(highest > 0.45);
                }
                assert!((old.along - step(start, s, span).along).abs() < 0.0001);
            }
        }
    }
}
