//! World-space VFX. Independent random streams keep game outcomes and
//! the positions of every particle identical across different frame rates.
use crate::game::{DT, EXIT, Event, Game, Hazard};
use crate::geo::{Mat, Mesh, Vertex, rgba, v};
use sapphire_math::{Pcg32, Vec3};
use std::f32::consts::TAU;

mod districts;
mod gore;
mod guests;
mod nightmares;
mod phantoms;
use nightmares::{BITE, ECLIPSE, GRASP, SCREAM, TONGUE, WAIL};
use phantoms::{LISTEN, RUSH, STORM, SWARM};

const GOLD: u32 = 0xffa333;
const ICE: u32 = 0x37eaff;
const RED: u32 = 0xff1237;
const ACID: u32 = 0x9dfb28;
const UP: Vec3 = Vec3::Y;

#[derive(Clone, Copy)]
enum Kind {
    Spark(u32),
    Blood,
    Petal,
    Feather,
    Ivory,
    Scurry,
    Casing(u8),
    Shard,
    Cinder,
    Vapor,
    Flare(u32),
    Lily,
    Power(u32),
    Ripple(u32),
    Burst(u8),
}

struct Particle {
    kind: Kind,
    p: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    size: f32,
    spin: f32,
}

impl Particle {
    fn step(&mut self, dt: f32, g: &Game) -> bool {
        self.age += dt;
        if self.age >= self.life {
            return false;
        }
        let (gravity, drag) = match self.kind {
            Kind::Casing(_) => (11., 0.35),
            Kind::Shard | Kind::Ivory => (17., 0.7),
            Kind::Feather => (3.8, 2.6),
            Kind::Cinder => (2.4, 1.3),
            Kind::Vapor => (-0.48, 4.8),
            Kind::Blood => (15., 2.6),
            Kind::Petal => (3.6, 3.1),
            Kind::Spark(_) => (10., 1.7),
            _ => return true,
        };
        if self.vel == Vec3::ZERO {
            return true;
        }
        self.vel *= 1. - drag * dt;
        self.vel.y -= gravity * dt;
        if matches!(self.kind, Kind::Petal | Kind::Cinder | Kind::Feather) {
            self.vel.x += (self.spin + 7. * self.age).sin() * dt * 5.;
        }
        // Sample at the new horizontal position and the previous height.
        // A fast falling casing may already have passed through the roof.
        let old_y = self.p.y;
        self.p += self.vel * dt;
        if self.vel.y >= 0. || matches!(self.kind, Kind::Vapor) {
            return true;
        }
        let floor = g.map.floor(v(self.p.x, old_y, self.p.z), 0.) + 0.015;
        if self.p.y < floor {
            self.p.y = floor;
            match self.kind {
                Kind::Casing(_) | Kind::Spark(_) | Kind::Shard | Kind::Ivory
                    if self.vel.y < -1. =>
                {
                    self.vel *= v(0.73, -0.36, 0.73);
                }
                Kind::Spark(_) | Kind::Cinder => return false,
                _ => self.vel = Vec3::ZERO,
            }
        }
        true
    }
}

struct Shot {
    start: Vec3,
    dir: Vec3,
    ends: Vec<Vec3>,
    weapon: u8,
    age: f32,
    roll: f32,
}

struct Echo {
    pos: Vec3,
    yaw: f32,
    dir: Vec3,
    age: f32,
    perfect: bool,
}

#[derive(Default)]
pub struct Effects {
    gore: gore::Gore,
    particles: Vec<Particle>,
    echoes: Vec<Echo>,
    shots: Vec<Shot>,
    // A projectile keeps its launch point even if its caster moves or dies.
    launches: Vec<(u8, Vec3, Vec3)>,
    previous_hazards: Vec<Hazard>,
    fallen: Vec<u32>,
    tick: u64,
    district: u8,
}

fn direction(rng: &mut Pcg32) -> Vec3 {
    let (x, z) = (rng.unit_f32() * TAU).sin_cos();
    let y = rng.unit_f32() * 2. - 1.;
    let h = (1. - y * y).sqrt();
    v(x * h, y, z * h)
}

impl Effects {
    fn emit(&mut self, kind: Kind, p: Vec3, vel: Vec3, life: f32, size: f32, rng: &mut Pcg32) {
        self.particles.push(Particle {
            kind,
            p,
            vel,
            age: 0.,
            life,
            size,
            spin: rng.unit_f32() * TAU,
        });
    }

    fn spray(
        &mut self,
        rng: &mut Pcg32,
        kind: Kind,
        p: Vec3,
        bias: Vec3,
        spread: f32,
        count: usize,
    ) {
        let (duration, radius) = match kind {
            Kind::Blood => (3.1, 0.029),
            Kind::Petal => (2.1, 0.080),
            Kind::Feather => (3.1, 0.164),
            Kind::Ivory => (1.83, 0.067),
            Kind::Shard => (3.2, 0.119),
            Kind::Cinder => (1.67, 0.022),
            Kind::Vapor => (0.39, 0.19),
            _ => (0.36, 0.011),
        };
        for _ in 0..count {
            let velocity = bias + direction(rng) * spread;
            let vel = velocity * (0.36 + 0.86 * rng.unit_f32());
            let life = duration * (0.55 + rng.unit_f32() * 0.87);
            let size = radius * (0.5 + rng.unit_f32());
            self.emit(kind, p + vel * 0.014, vel, life, size, rng);
        }
    }

    pub fn tick(&mut self, g: &Game) {
        if self.district != g.map.id {
            *self = Self {
                district: g.map.id,
                ..Self::default()
            };
        }
        self.tick += 1;
        let mut rng = Pcg32::new(g.seed, self.tick);
        // The player and muzzle stay in real time during a perfect dodge.
        let dt = if g.slow > 0. { DT * 0.25 } else { DT };
        self.gore.tick(g, dt, self.tick);
        self.particles.retain_mut(|p| p.step(dt, g));
        self.echoes.retain_mut(|echo| {
            echo.age += DT;
            echo.age < 0.23
        });
        self.shots.retain_mut(|s| {
            s.age += DT;
            s.age < 0.12
        });
        let right = v(g.yaw.cos(), 0., g.yaw.sin());
        let aim = g.forward();
        self.launches.retain(|(kind, target, _)| {
            g.hazards.iter().any(|h| {
                h.kind == *kind && h.pos == *target && (h.kind != districts::SPIT || h.ttl <= 2.)
            })
        });

        if g.movement.climb > 0.8 && self.tick.is_multiple_of(9) {
            let reach = if self.tick.is_multiple_of(18) {
                0.19
            } else {
                -0.19
            };
            let grip = g.pos + UP * 1.24 + UP.cross(right) * 0.27 + right * reach;
            self.spray(&mut rng, Kind::Spark(GOLD), grip, -UP * 1.3, 1.4, 4);
        }
        if g.movement.vy > 12. {
            for side in [-1., 1.] {
                let heel = g.pos + right * 0.15 * side;
                self.emit(Kind::Spark(ICE), heel, -UP * 6., 0.16, 0.014, &mut rng);
            }
        }

        if g.dash > 0. {
            if self.tick.is_multiple_of(3) || g.events.contains(&Event::Dash) {
                self.echoes.push(Echo {
                    pos: g.pos,
                    yaw: g.yaw,
                    dir: g.dash_dir,
                    age: 0.,
                    perfect: g.slow > 0.,
                });
            }
            self.spray(
                &mut rng,
                Kind::Petal,
                g.pos + UP * 1.17,
                -g.dash_dir * 3.,
                3.,
                2,
            );
        }

        for &event in &g.events {
            match event {
                Event::Shot { muzzle, weapon, .. } => {
                    self.shots.push(Shot {
                        start: muzzle,
                        dir: aim,
                        ends: Vec::new(),
                        weapon,
                        age: 0.,
                        roll: rng.unit_f32() * TAU,
                    });
                    let (port_offset, sparks) = match weapon {
                        1 => (0.12, 4),
                        2 => (0.46, 6),
                        3 => (0.71, 13),
                        4 => (0.24, 3),
                        5 => (0.24, 16),
                        _ => (0.54, 10),
                    };
                    let port = muzzle + right * 0.03 - aim * port_offset;
                    let eject = right * (1.9 + rng.unit_f32()) + UP * 2.65 - aim * 0.9;
                    self.emit(Kind::Casing(weapon), port, eject, 2.8, 1., &mut rng);
                    self.spray(&mut rng, Kind::Vapor, muzzle, aim * 3. + UP * 0.6, 0.85, 2);
                    self.spray(&mut rng, Kind::Spark(GOLD), muzzle, aim * 6., 3.2, sparks);
                }
                Event::Impact { pos, blood } => {
                    let Some(shot) = self.shots.last_mut() else {
                        continue;
                    };
                    if shot.age > 0. {
                        continue;
                    }
                    let incoming = (pos - shot.start).normalize_or(aim);
                    if shot.ends.is_empty() && incoming.dot(aim) > 0.75 {
                        shot.dir = incoming;
                    }
                    shot.ends.push(pos);
                    if !blood && pos.distance_squared(g.pos) < 80. * 80. {
                        let point = pos - incoming * 0.04;
                        self.spray(
                            &mut rng,
                            Kind::Spark(GOLD),
                            point,
                            UP * 2.2 - incoming * 3.,
                            5.,
                            7,
                        );
                        self.emit(Kind::Flare(GOLD), point, Vec3::ZERO, 0.09, 0.35, &mut rng);
                        self.spray(&mut rng, Kind::Vapor, point, UP - incoming * 1.6, 0.56, 1);
                    }
                }
                Event::Hit {
                    pos,
                    head,
                    kill,
                    zone,
                    ..
                } => {
                    let incoming = (pos - g.pos - UP * 1.3).normalize_or(aim);
                    let color = match zone {
                        3 => 0xffea6e,
                        4 => 0x8edfff,
                        5 => 0xff6c1b,
                        _ if head => 0xffb554,
                        _ => RED,
                    };
                    let power = if kill {
                        1.12
                    } else if head || zone == 3 {
                        0.84
                    } else {
                        0.55
                    };
                    // A short flash at entry, then let the jet silhouette
                    // read against the target, even under automatic fire.
                    let flesh = matches!(zone, 0..=3);
                    self.emit(
                        Kind::Flare(color),
                        pos - incoming * 0.14,
                        Vec3::ZERO,
                        if flesh { 0.093 } else { 0.145 },
                        power * if flesh { 0.68 } else { 1. },
                        &mut rng,
                    );
                    if zone == 4 {
                        self.spray(
                            &mut rng,
                            Kind::Spark(color),
                            pos,
                            UP * 1.6 - incoming * 3.,
                            6.,
                            14,
                        );
                        if !kill {
                            continue;
                        }
                    }
                    self.spray(
                        &mut rng,
                        Kind::Spark(color),
                        pos,
                        UP,
                        7.,
                        if zone == 3 {
                            20
                        } else if head {
                            13
                        } else {
                            5
                        },
                    );
                    if kill {
                        self.emit(Kind::Lily, pos, Vec3::ZERO, 0.54, 1., &mut rng);
                        self.spray(&mut rng, Kind::Petal, pos, UP * 2.9, 7., 34);
                    } else {
                        self.spray(&mut rng, Kind::Petal, pos, UP, 4.7, 5);
                    }
                }
                Event::Jump | Event::Land | Event::Pad => {
                    let (color, radius, speed, count) = match event {
                        Event::Pad => (ICE, 2.5, 10., 28),
                        Event::Land => (0xade4ff, 0.66 + g.movement.land * 0.9, 1.8, 15),
                        _ => (0xffc36f, 0.74, 2.1, 8),
                    };
                    let mut foot = g.pos;
                    foot.y = g.map.floor(g.pos, 0.15).max(g.pos.y - 0.45) + 0.065;
                    self.emit(
                        Kind::Ripple(color),
                        foot,
                        Vec3::ZERO,
                        0.29,
                        radius,
                        &mut rng,
                    );
                    self.spray(&mut rng, Kind::Spark(color), foot, UP * speed, 2.9, count);
                    if event == Event::Pad {
                        self.emit(Kind::Burst(PAD), foot, Vec3::ZERO, 0.49, 1.1, &mut rng);
                        self.spray(&mut rng, Kind::Petal, foot, UP * 7., 3., 14);
                    }
                }
                Event::Climb => {
                    let hand = g.pos + UP * 1.14 + UP.cross(right) * 0.28;
                    for s in [-1., 1.] {
                        self.spray(
                            &mut rng,
                            Kind::Spark(GOLD),
                            hand + right * s * 0.20,
                            UP * -2.,
                            1.9,
                            6,
                        );
                    }
                }
                // A short cue at the source. The sustained warning follows
                // the hunter's actual aim and disappears on interruption.
                Event::Warning {
                    kind: kind @ ECLIPSE..=SWARM,
                    pos,
                } => {
                    let (height, drift) = match kind {
                        ECLIPSE => (3.2, -1.),
                        TONGUE => (1.25, 0.6),
                        BITE => (0.86, 0.45),
                        WAIL => (2.37, 0.72),
                        LISTEN => (1.06, 0.59),
                        _ => (0.08, 2.8),
                    };
                    self.spray(
                        &mut rng,
                        Kind::Spark(attack_color(kind)),
                        pos + UP * height,
                        UP * drift,
                        2.6,
                        9,
                    );
                }
                Event::Warning {
                    pos,
                    kind: kind @ districts::BEAM..=districts::RAIN,
                } => {
                    districts::warning(self, g, pos, kind, &mut rng);
                }
                Event::Warning {
                    pos,
                    kind: kind @ guests::KEY..=guests::CROWN,
                } => guests::warning(self, pos, kind, &mut rng),
                Event::Warning { pos, kind } => {
                    if kind == 5
                        && g.hazards.iter().any(|h| h.kind == 5 && h.pos == pos)
                        && let Some(caster) =
                            g.enemies.iter().filter(|e| e.kind == 5).min_by(|a, b| {
                                a.target
                                    .distance_squared(pos)
                                    .total_cmp(&b.target.distance_squared(pos))
                            })
                    {
                        self.launches.push((kind, pos, caster.head_center()));
                    }
                    let tint = attack_color(kind);
                    let center = pos + UP * 0.13;
                    self.spray(&mut rng, Kind::Spark(tint), center, UP * 3.1, 1.4, 8);
                    if !matches!(kind, 2 | 5 | 8 | 10 | 14 | 16..=26) {
                        self.emit(Kind::Ripple(tint), center, Vec3::ZERO, 0.43, 1.25, &mut rng);
                        self.emit(
                            Kind::Flare(tint),
                            center + UP * 1.15,
                            Vec3::ZERO,
                            0.33,
                            0.5,
                            &mut rng,
                        );
                    }
                }
                Event::Blast { pos, kind } => self.blast(pos, kind, &mut rng),
                Event::Discharge => {
                    let center = g.pos + UP * 0.23;
                    for offset in [0., 0.31, 0.71] {
                        self.emit(
                            Kind::Ripple(ICE),
                            center + UP * offset,
                            Vec3::ZERO,
                            0.51 + offset * 0.3,
                            g.burst_radius - offset,
                            &mut rng,
                        );
                    }
                    for j in 0..9 {
                        let pos = center + axis(j as f32 * TAU / 9.) * (g.burst_radius * 0.425);
                        self.emit(Kind::Power(ICE), pos, Vec3::ZERO, 0.47, 0.82, &mut rng);
                        self.spray(&mut rng, Kind::Spark(ICE), pos, UP * 4., 7., 16);
                    }
                }
                Event::Dash if g.events.contains(&Event::Perfect) => {}
                Event::Dash | Event::Perfect => {
                    let tint = if event == Event::Perfect { ICE } else { RED };
                    let foot = g.pos + UP * 0.035;
                    self.spray(
                        &mut rng,
                        Kind::Spark(tint),
                        foot,
                        UP * 1.6 - g.dash_dir * 3.,
                        3.2,
                        15,
                    );
                    let radius = if g.blast_dash { 4.5 } else { 1.7 };
                    self.emit(Kind::Ripple(tint), foot, Vec3::ZERO, 0.36, radius, &mut rng);
                }
                Event::Hurt { from } => {
                    let dir = (g.pos - from).normalize_or_zero();
                    self.spray(
                        &mut rng,
                        Kind::Blood,
                        g.pos + UP * 1.1,
                        UP * 1.6 + dir * 2.,
                        3.,
                        10,
                    );
                }
                Event::Pickup { pos, health } => {
                    let color = if health { 0x70ffd7 } else { GOLD };
                    self.spray(
                        &mut rng,
                        Kind::Spark(color),
                        pos + UP * 0.32,
                        UP * 4.,
                        1.7,
                        18,
                    );
                    self.emit(
                        Kind::Ripple(color),
                        pos + UP * 0.035,
                        Vec3::ZERO,
                        0.3,
                        0.9,
                        &mut rng,
                    );
                }
                Event::Power { pos } | Event::Boss { pos } => {
                    let boss = matches!(event, Event::Boss { .. });
                    let color = if boss { RED } else { ICE };
                    let center = pos + UP * 1.55;
                    self.emit(
                        Kind::Power(color),
                        center,
                        Vec3::ZERO,
                        0.74,
                        if boss { 1.35 } else { 1. },
                        &mut rng,
                    );
                    self.emit(
                        Kind::Ripple(color),
                        pos + UP * 0.035,
                        Vec3::ZERO,
                        0.65,
                        3.5,
                        &mut rng,
                    );
                    self.spray(&mut rng, Kind::Spark(color), center, UP * 6., 5., 49);
                    if boss {
                        self.spray(&mut rng, Kind::Petal, center, UP * 4., 8., 45);
                    }
                }
                Event::Exit | Event::Clear => {
                    for offset in [-1.3, 1.3] {
                        let pos = EXIT + UP * 0.05 + Vec3::X * offset;
                        self.spray(&mut rng, Kind::Spark(GOLD), pos, UP * 8., 3., 46);
                    }
                }
                Event::Death => self.spray(&mut rng, Kind::Petal, g.pos + UP, UP * 2., 5., 36),
                Event::District | Event::Shell | Event::Swap | Event::Haunt { .. } => {}
            }
        }
        self.hunter_deaths(g, &mut rng);
        if self.particles.len() > 1400 {
            self.particles.drain(..self.particles.len() - 1400);
        }
        self.previous_hazards.clone_from(&g.hazards);
    }

    fn blast(&mut self, pos: Vec3, kind: u8, rng: &mut Pcg32) {
        let color = attack_color(kind);
        let base = if kind == 15 {
            pos - UP * 0.54
        } else {
            pos + UP * 0.08
        };
        let hazard = self
            .previous_hazards
            .iter()
            .find(|h| h.pos == pos && h.kind == kind);
        if matches!(kind, districts::BEAM..=districts::RAIN) {
            let radius = hazard.map(|h| h.radius);
            districts::blast(self, pos, kind, radius, rng);
            return;
        }
        if matches!(kind, guests::KEY..=guests::CROWN) {
            guests::blast(self, pos, kind, rng);
            return;
        }
        // The initial scream starts a rush. Only its delayed echo hits a circle.
        if kind == SCREAM && hazard.is_none() {
            self.spray(rng, Kind::Spark(color), base, UP * 3., 5., 14);
            return;
        }
        if matches!(kind, LISTEN..=SWARM) {
            let center = if kind == LISTEN { pos } else { base };
            let life = if kind == STORM { 0.48 } else { 0.31 };
            self.emit(Kind::Burst(kind), center, Vec3::ZERO, life, 1., rng);
            self.spray(rng, Kind::Spark(color), center, UP * 2.6, 4.1, 11);
            return;
        }
        if matches!(kind, GRASP | BITE | WAIL) {
            let (center, life, size) = match kind {
                GRASP => (base, 0.69, 2.65),
                BITE => (base + UP * 0.78, 0.26, 0.65),
                _ => (base + UP * 0.27, 0.25, 1.15),
            };
            self.emit(Kind::Burst(kind), center, Vec3::ZERO, life, size, rng);
            self.spray(rng, Kind::Spark(color), center, UP * 3., 4.5, 12);
            return;
        }
        if matches!(kind, ECLIPSE | TONGUE) {
            let size = if kind == ECLIPSE { 1. } else { 0.46 };
            self.emit(Kind::Burst(kind), pos, Vec3::ZERO, 0.39, size, rng);
            self.spray(rng, Kind::Spark(color), pos, UP * 1.1, 6. * size, 13);
            return;
        }
        let radius = hazard.map_or_else(
            || match kind {
                6 => 3.2,
                11 => 9.,
                15 => 6.5,
                _ => 1.48,
            },
            |h| h.radius,
        );
        if kind == 15 {
            self.emit(Kind::Burst(kind), base, Vec3::ZERO, 3.65, radius, rng);
            self.spray(rng, Kind::Shard, pos, UP * 6.7, 10.3, 24);
            self.spray(rng, Kind::Cinder, pos, UP * 5.4, 6.7, 43);
            self.spray(rng, Kind::Spark(0xff9223), pos, UP * 4., 17., 58);
            return;
        }
        let big = kind == 8;
        self.emit(Kind::Ripple(color), base, Vec3::ZERO, 0.36, radius, rng);
        self.emit(
            Kind::Burst(kind),
            base,
            Vec3::ZERO,
            if big { 0.65 } else { 0.42 },
            radius,
            rng,
        );
        self.spray(
            rng,
            Kind::Spark(color),
            pos + UP * 0.32,
            UP * 4.,
            if big { 11. } else { 5. },
            if big { 46 } else { 19 },
        );
        if matches!(kind, 6 | 8 | 13 | 17 | 22) {
            self.spray(rng, Kind::Petal, pos + UP * 0.45, UP * 4., 6., 20);
        }
    }

    pub fn draw(&self, m: &mut Mesh, g: &Game, muzzle: Vec3, eye: Vec3) {
        let light_start = m.lights.len();
        ambient(m, g.time, eye, g.map.id);
        surface_weather(m, g, eye);
        if !g.haunt.reduced {
            self.gore.draw(m, eye);
        }
        nightmares::telegraphs(m, g, eye);
        for hazard in &g.hazards {
            if eye.distance_squared(hazard.pos) < 62. * 62. {
                let source = self
                    .launches
                    .iter()
                    .find(|(kind, target, _)| *kind == hazard.kind && *target == hazard.pos)
                    .map(|&(_, _, s)| s);
                danger(m, source, hazard, eye);
            }
        }
        for shot in &self.shots {
            shot.draw(m, muzzle, eye);
        }
        for echo in &self.echoes {
            echo.draw(m, eye);
        }
        for p in &self.particles {
            if g.haunt.reduced && matches!(p.kind, Kind::Blood) {
                continue;
            }
            p.draw(m, eye);
        }
        // Preserve scene lights. Keep the strongest nearby effects in a
        // chain detonation, even when a discharge is still active.
        let lights = &mut m.lights[light_start..];
        if lights.len() > 7 {
            lights.select_nth_unstable_by(7, |a, b| {
                let weight = |&(p, c): &([f32; 4], [f32; 4])| {
                    c[3] * p[3] / (4. + eye.distance_squared(v(p[0], p[1], p[2])))
                };
                weight(b).total_cmp(&weight(a))
            });
            m.lights.truncate(light_start + 7);
        }
    }
}

// A kite with a sharp leading point and a longer taper on the tail.
fn blade(m: &mut Mesh, eye: Vec3, a: Vec3, b: Vec3, width: f32, mat: Mat) {
    let side = (b - a).cross(eye - a).normalize_or_zero() * width;
    if side.length_squared() < 1e-12 {
        return;
    }
    let c = a.lerp(b, 0.31);
    m.tri(a, c + side, c - side, mat);
    m.tri(c + side, b, c - side, mat);
}

fn axis(angle: f32) -> Vec3 {
    v(angle.cos(), 0., angle.sin())
}

fn glow(rgb: u32, intensity: f32) -> Mat {
    Mat::lit(rgb, intensity.max(1.)).alpha(intensity.clamp(0., 0.99))
}

impl Shot {
    fn draw(&self, m: &mut Mesh, muzzle: Vec3, eye: Vec3) {
        // Scale, flame length, tracer color and persistence by weapon.
        let (scale, length, tint, lifetime) = match self.weapon {
            1 => (0.63, 0.85, 0xffbf6c, 0.072),
            2 => (0.77, 1.29, 0xff8738, 0.080),
            3 => (1.04, 1.88, 0xffe8a5, 0.117),
            4 => (0.57, 1.08, 0xff8945, 0.061),
            5 => (1.12, 1.18, 0xff682a, 0.108),
            _ => (1., 1., 0xffa333, 0.094),
        };
        let fade = (1. - self.age / lifetime).max(0.);
        let f = self.dir;
        let side = f.cross(UP).normalize_or(Vec3::X);
        let up = side.cross(f);
        // Tracers peel off the moving gun almost immediately, so a rapid
        // camera turn doesn't drag the whole fan across the screen.
        let source = muzzle.lerp(self.start, (self.age * 20.).min(1.));
        for (i, &b) in self.ends.iter().enumerate().step_by(2) {
            let a = source.lerp(b, (1. - fade).powi(2));
            let width = if i == 0 {
                0.012 * scale * length
            } else {
                0.006
            };
            let lum = if i == 0 { 1.85 } else { 0.63 };
            if fade > 0. {
                blade(m, eye, a, b, width, glow(0xffe296, fade * lum));
                blade(m, eye, a, b, width * 3., glow(tint, fade * lum * 0.08));
            }
        }

        let flash = (1. - self.age / (0.088 * scale)).max(0.);
        let center = muzzle + f * (0.17 * scale);
        if fade > 0. {
            m.light(center, 0xff9843, 9. * scale * fade, 3.7 * scale);
        }
        if flash <= 0. {
            return;
        }
        let size = scale * flash.sqrt();
        m.glow(center, 0.67 * size, tint, 1.85 * flash);
        m.glow(center, 0.23 * size, 0xffefa0, 4. * flash);
        blade(
            m,
            eye,
            center - side * size * 0.66,
            center + side * size * 0.95,
            0.005,
            glow(GOLD, 0.97 * flash),
        );
        blade(
            m,
            eye,
            muzzle,
            muzzle + f * size * 1.25 * length,
            0.103 * size,
            glow(0xffc432, 3. * flash),
        );
        // Uneven orange forks around a hot core, with two long side vents.
        let vents = match self.weapon {
            1 | 4 => 5,
            2 => 7,
            3 => 8,
            _ => 11,
        };
        for i in 0..vents {
            let angle = self.roll + TAU * i as f32 / vents as f32;
            let radial = side * angle.cos() + up * angle.sin();
            let reach = [
                0.42, 0.17, 0.22, 0.11, 0.19, 0.35, 0.24, 0.12, 0.23, 0.17, 0.13,
            ][i];
            let extent = if i == 0 || i == 5 {
                0.17
            } else {
                0.55 + 0.3 * (angle * 4.).cos()
            };
            let tip = (radial * reach + f * extent * length) * size;
            let root = muzzle + f * 0.035;
            blade(
                m,
                eye,
                root,
                root + tip,
                0.042 * size,
                glow(0xff680f, 2.4 * flash),
            );
            blade(
                m,
                eye,
                root,
                root + tip * 0.68,
                0.026 * size,
                glow(0xffed85, 3.1 * flash),
            );
        }
    }
}

fn petal(m: &mut Mesh, p: Vec3, r: f32, roll: f32, yaw: f32) {
    // Twisted, pinched at the heel, with a bright, curled lip.
    let x = axis(yaw) * r;
    let z = UP.cross(x);
    let y = UP * (roll.sin() * r) + z * roll.cos();
    let bend = UP * (roll.cos() * r) - z * roll.sin();
    let heel = p - x;
    let a = p - y * 0.27;
    let b = p + y * 0.27;
    let c = p + x * 0.64 + bend * 0.16;
    let tip = p + x * 0.95 + bend * 0.46 + y * 0.09;
    m.tri(heel, a, b, Mat::lit(0xb2092b, 0.79));
    m.tri(a, c - y * 0.20, b, Mat::lit(0xf7082b, 1.19));
    m.tri(b, c - y * 0.20, c + y * 0.20, Mat::lit(0xfa153d, 1.34));
    m.tri(c - y * 0.20, tip, c + y * 0.20, Mat::lit(0xff4c51, 1.37));
}

fn ambient(m: &mut Mesh, t: f32, eye: Vec3, district: u8) {
    // Wrap in world space at the far edge of a moving square. Fade out
    // before wrapping or crossing the shoulder camera's near plane.
    let mut rng = Pcg32::new(0x1a57, 0x5e);
    let wrap = |v: f32| (v + 14.).rem_euclid(28.) - 14.;
    let (a, b, count, wind, rise) = match district {
        1 => (0x51ffe0, 0xffba68, 145, 1.8, 0.14),
        2 => (0xff763e, 0xff2852, 244, 1.04, 0.67),
        3 => (0xe9ffff, 0x81dfff, 330, 0.73, -1.24),
        4 => (0xff5c19, 0xffae34, 282, 1.23, 1.48),
        5 => (0xff43bd, 0x9b7bff, 223, 0.93, -0.53),
        _ => (GOLD, RED, 200, 1., 0.42),
    };
    for i in 0..count {
        let k = rng.unit_f32() * TAU;
        let speed = 0.5 + rng.unit_f32() * 0.46;
        let breeze = t * speed;
        let x = wrap(rng.unit_f32() * 28. - eye.x + wind * breeze + (breeze * 1.4 + k).sin());
        let z = wrap(rng.unit_f32() * 28. - eye.z + 0.62 * breeze + 0.6 * (breeze + k).cos());
        let falling = match district {
            0 => i % 3 == 0,
            2 => i % 3 != 0,
            _ => false,
        };
        // Wrap vertically too. The same world-space stream continues
        // past the camera as the player vaults from street to rooftop.
        let y = (rng.unit_f32() * 8. - eye.y + breeze * if falling { -0.72 } else { rise })
            .rem_euclid(8.)
            - 4.;
        let p = eye + v(x, y, z);
        let d = p.distance(eye);
        let fade = ((14. - d) * 0.4).clamp(0., 1.)
            * ((d - 1.) * 1.3).clamp(0., 1.)
            * ((4. - y.abs()) * 1.3).min(1.)
            * (p.y * 3.).clamp(0., 1.);
        if fade <= 0.01 {
            continue;
        }
        if falling {
            petal(
                m,
                p,
                fade * (0.049 + k * 0.005),
                k + breeze * 4.,
                k + breeze * 0.97,
            );
        } else {
            let energy = fade * (0.54 + 0.38 * (k * 2. + breeze * 3.).sin());
            let color = if i % 2 == 0 { a } else { b };
            if district == 5 && i % 3 == 0 {
                // Fluttering foil confetti.
                let x = axis(k + 4. * breeze) * 0.022 * fade;
                let y = (x.cross(UP) * (breeze * 7.).cos()
                    + UP * 0.04 * fade * (breeze * 7.).sin())
                    * 1.4;
                m.quad(
                    p - x - y,
                    p + x - y,
                    p + x + y,
                    p - x + y,
                    glow(color, energy * 1.8),
                );
                continue;
            }
            let length = match district {
                4 => 0.046,
                1 => 0.008,
                _ => 0.015,
            };
            let side = if district == 4 {
                Vec3::X * 0.014
            } else {
                Vec3::ZERO
            };
            blade(
                m,
                eye,
                p - UP * length - side,
                p + UP * length + side,
                if district == 3 { 0.014 } else { 0.009 },
                glow(
                    color,
                    if district == 3 {
                        0.85 * energy
                    } else {
                        1.8 * energy
                    },
                ),
            );
            let r = if district == 1 { 0.15 } else { 0.068 };
            m.glow(p, r, color, 0.45 * energy);
        }
    }
}

// Rain hits the actual deck below each drop. Sampling a surface just at
// the eye height also puts spray on roofs seen while jumping or climbing.
fn surface_weather(m: &mut Mesh, g: &Game, eye: Vec3) {
    let district = g.map.id;
    if !matches!(district, 0 | 1 | 4) {
        return;
    }
    let mut rng = Pcg32::new(g.seed, 86);
    let count = if district == 4 { 12 } else { 150 };
    for _ in 0..count {
        let rate = if district == 4 { 0.31 } else { 1.8 };
        let phase = rate * g.time + rng.unit_f32();
        let cycle = phase.floor();
        let t = phase.fract();
        let range = if district == 4 { 22. } else { 9. };
        let mut wrap =
            |a: f32| (rng.unit_f32() * range * 2. + cycle * 3.1 - a).rem_euclid(range * 2.) - range;
        let x = wrap(eye.x);
        let z = wrap(eye.z);
        let d = x.hypot(z);
        let opacity = sat((range - d) * 0.6) * sat((d - 0.96) * 1.5);
        if opacity < 0.01 || t > 0.57 && district != 4 {
            continue;
        }
        let mut p = eye + v(x, 0., z);
        p.y = g.map.floor(p, 0.) + 0.028;
        if eye.y - p.y > 9. {
            continue;
        }
        if district == 4 {
            let density = (std::f32::consts::PI * t).sin();
            plume(
                m,
                p + v(t * 0.61, t * 1.37, 0.),
                [1.15 + 0.81 * t, 0.56 + t],
                -0.27,
                t * 3.,
                x + z,
                0.12 * (1. - t),
                opacity * 0.24 * density,
            );
            continue;
        }
        let drop = glow(0x94cffd, opacity * (0.57 - t) * 0.73);
        let impact = t * 1.74;
        let height = UP * 0.22 * impact * (1. - impact);
        for i in 0..3 {
            let ray = axis(x + z + i as f32 * 2.1);
            let end = p + ray * (impact * 0.106) + height;
            blade(m, eye, end, end - ray * 0.022 - height * 0.62, 0.007, drop);
        }
        if t < 0.1 {
            blade(m, eye, p, p + v(-0.024, 0.175, 0.), 0.004, drop);
        }
    }
}

impl Particle {
    fn draw(&self, m: &mut Mesh, eye: Vec3) {
        let p = self.p;
        if p.distance_squared(eye) < 0.09 {
            return;
        }
        let t = self.age / self.life;
        let fade = 1. - t;
        let r = self.size;
        let k = self.spin;
        let resting = self.vel == Vec3::ZERO;
        match self.kind {
            Kind::Burst(15) => detonation(m, eye, self),
            Kind::Burst(ECLIPSE | TONGUE) => nightmares::snap(m, eye, self),
            Kind::Burst(kind @ LISTEN..=SWARM) => phantoms::impact(m, self, kind),
            Kind::Burst(kind @ districts::BEAM..=districts::RAIN) => {
                districts::impact(m, self, kind)
            }
            Kind::Burst(kind @ guests::KEY..=guests::CROWN) => guests::impact(m, self, kind),
            Kind::Scurry => phantoms::scatter(m, self),
            Kind::Burst(kind) => burst(m, eye, self, kind),
            Kind::Feather | Kind::Ivory => nightmares::fragment(m, self),
            Kind::Vapor => {
                let size = r * (0.38 + t * 1.62);
                plume(
                    m,
                    p,
                    [size, size * 0.78],
                    k * 0.18,
                    self.age,
                    k,
                    (0.21 - t).max(0.),
                    0.32 * fade,
                );
            }
            Kind::Cinder => {
                let c = if t < 0.21 {
                    0xffdb54
                } else if t < 0.55 {
                    0xff7413
                } else {
                    0xf32709
                };
                let twinkle = 0.78 + 0.22 * (k + self.age * 24.).sin();
                blade(
                    m,
                    eye,
                    p,
                    p - self.vel * 0.057 - UP * r,
                    r * 0.75,
                    glow(c, 4.1 * fade * twinkle),
                );
                m.glow(p, r * 6.7, c, 1.3 * fade * twinkle);
            }
            Kind::Shard => {
                let roll = if resting {
                    0.
                } else {
                    k + self.age * (13. + k)
                };
                let spin = axis(k + if resting { 0. } else { self.age * 8. });
                let x = spin * r * (fade * 4.).min(1.);
                let z = (spin.cross(UP) * roll.cos() + UP * roll.sin())
                    * r
                    * 0.63
                    * (fade * 4.).min(1.);
                let a = p - x - z * 0.6;
                let b = p + x * 0.85 - z;
                let c = p + x + z * 0.72;
                let d = p - x * 0.42 + z;
                m.tri(a, b, c, Mat::new(0x351f21));
                m.tri(c, d, a, Mat::new(if k < 3.3 { 0x8e261a } else { 0x201926 }));
                let heat = (1. - self.age * 1.35).max(0.);
                if heat > 0. {
                    blade(m, eye, a, b, 0.013, glow(0xff681c, heat * 2.5));
                    blade(
                        m,
                        eye,
                        b,
                        b - self.vel * 0.06,
                        0.026,
                        glow(0xff3b0f, heat * 1.7),
                    );
                    m.glow(p, r * 2.1, 0xff3009, 1.12 * heat);
                }
            }
            Kind::Spark(c) => {
                let tail = p - self.vel * 0.045;
                blade(m, eye, p, tail, r, glow(c, 3.1 * fade));
                blade(
                    m,
                    eye,
                    p,
                    tail.lerp(p, 0.51),
                    r * 0.49,
                    glow(0xfff4d1, 2.5 * fade),
                );
                m.glow(p, r * 9., c, 1.25 * fade);
            }
            Kind::Blood => {
                if resting {
                    let x = axis(k) * r * 2.4;
                    let z = x.cross(UP) * 0.59;
                    stain(m, p, x, z, k, 0x6a000e, (fade * 1.6).min(0.91), 9);
                    if k > 3.1 {
                        stain(
                            m,
                            p + x * 1.3,
                            z * 0.53,
                            x * 0.22,
                            k,
                            0x420514,
                            fade * 0.93,
                            5,
                        );
                    }
                } else {
                    let tail = p - self.vel * 0.041;
                    let color = if k > 2. { 0xab0029 } else { 0x610623 };
                    blade(m, eye, p, tail, r, Mat::lit(color, 0.46));
                    if k > 1.6 {
                        let head = p.lerp(tail, 0.19);
                        m.ball(head, Vec3::splat(r * 0.86), 5, 3, Mat::lit(0x810725, 0.36));
                    }
                    blade(
                        m,
                        eye,
                        p,
                        tail.lerp(p, 0.44),
                        r * 0.33,
                        glow(RED, 0.85 * fade),
                    );
                }
            }
            Kind::Petal => {
                let (roll, yaw) = if resting {
                    (0., k)
                } else {
                    (k + 11. * self.age, k - self.age * 4.)
                };
                petal(m, p, r * (fade * 3.).min(1.), roll, yaw);
            }
            Kind::Casing(weapon) => {
                let rot = if resting { 0. } else { self.age * 27. + k };
                let dir = if resting {
                    axis(k)
                } else {
                    axis(k + self.age * 14.) * rot.cos() + UP * rot.sin()
                };
                let scale = (fade * 6.).min(1.);
                let (length, width) = match weapon {
                    1 | 4 => (0.017, 0.007),
                    2 => (0.028, 0.007),
                    3 => (0.044, 0.009),
                    5 => (0.025, 0.011),
                    _ => (0.038, 0.012),
                };
                let d = dir * scale * length;
                let w = scale * width;
                let shell = if weapon != 0 { 0xe3a74d } else { 0xce1627 };
                m.tube(p - d, p + d, w, w, 7, Mat::lit(shell, 0.52));
                m.tube(
                    p - d * 1.05,
                    p - d * 0.49,
                    w * 1.13,
                    w * 1.05,
                    7,
                    Mat::lit(0xffcb63, 1.06),
                );
                m.tube(
                    p + d,
                    p + d * 1.02,
                    w * 0.77,
                    w * 0.77,
                    7,
                    Mat::new(0x341b12),
                );
            }
            Kind::Flare(c) => {
                m.glow(p, r * 0.75, c, 3.1 * fade);
                m.glow(p, r * 0.27, 0xffe792, 4. * fade);
                if r > 0.4 {
                    m.light(p, c, 3. * fade, 1.9);
                }
                for i in 0..6 {
                    let theta = k + i as f32 * TAU / 6.;
                    let ray = m.right * theta.cos() + m.up * theta.sin();
                    let len = r * if i % 3 == 0 { 0.78 } else { 0.33 };
                    blade(
                        m,
                        eye,
                        p,
                        p + ray * len,
                        0.028 * r * fade,
                        glow(c, 2.6 * fade),
                    );
                }
            }
            Kind::Ripple(c) => {
                let radius = r * (1. - 0.94 * fade * fade);
                let width = 0.045 * fade;
                for i in 0..48 {
                    let a = axis(TAU * i as f32 / 48.);
                    let b = axis(TAU * (i + 1) as f32 / 48.);
                    m.quad(
                        p + a * radius,
                        p + b * radius,
                        p + b * (radius + width),
                        p + a * (radius + width),
                        glow(c, 1.25 * fade),
                    );
                }
            }
            Kind::Lily => {
                // The long stamens unfurl before loose petals reach the ground.
                for i in 0..13 {
                    let out = axis(k + i as f32 * TAU / 13.);
                    let length = (0.75 + 0.19 * (i as f32 * 4.).cos()) * (1. - 0.93 * fade.powi(5));
                    let mut a = p;
                    for j in 1..=7 {
                        let s = j as f32 / 7.;
                        let b = p + length
                            * (out * s
                                + UP * s * (1.7 - 1.25 * s - t * 0.68)
                                + out.cross(UP) * s * s * 0.3);
                        let w = out.cross(UP) * (0.012 - 0.006 * s);
                        m.ribbon(a - w, a + w, b + w, b - w, glow(RED, fade * 1.87));
                        a = b;
                    }
                    m.glow(a, 0.094, GOLD, 1.7 * fade);
                    blade(
                        m,
                        eye,
                        a - 0.03 * out,
                        a + 0.03 * out,
                        0.015,
                        glow(GOLD, 2.25 * fade),
                    );
                }
            }
            Kind::Power(c) => {
                let mut rng = Pcg32::new((self.age * 21.) as u64, 1);
                m.light(p, c, 5. * fade, 5.);
                m.glow(p, 1.52 * r, c, 2.92 * fade);
                for i in 0..6 {
                    let dir = axis(k + 1.047 * i as f32);
                    let mut a = p;
                    for j in 1..=9 {
                        let s = j as f32 / 9.;
                        let jitter = direction(&mut rng) * 0.17;
                        let b = p + r * (jitter + dir * (1.2 * s) + UP * s * (3.9 - 2.4 * s));
                        blade(m, eye, a, b, 0.026, glow(c, 2.4 * fade));
                        blade(m, eye, a, b, 0.01, glow(0xfffffa, 2.8 * fade));
                        a = b;
                    }
                }
            }
        }
    }
}

impl Echo {
    fn draw(&self, m: &mut Mesh, eye: Vec3) {
        // Simple translucent forms keep echoes airy even when several
        // overlap on a forward dodge.
        let hip = self.pos + UP * 0.73;
        let dir = self.dir;
        let side = axis(self.yaw);
        let front = UP.cross(side);
        let neck = hip + dir * 0.26 + UP * 0.48;
        let distance = neck.distance(eye);
        if distance < 0.95 {
            return;
        }
        let strength = (1. - self.age / 0.23) * ((distance - 0.95) * 1.9).min(1.);
        let c = if self.perfect { ICE } else { RED };
        let dim = glow(c, 0.094 * strength);
        let bright = glow(c, 0.44 * strength);
        m.ball(
            neck + front * 0.04 + UP * 0.11,
            v(0.128, 0.154, 0.141),
            8,
            5,
            glow(0xffdbca, 0.083 * strength),
        );
        m.tube(hip, neck, 0.16, 0.194, 7, dim);
        m.tube(neck - UP * 0.056, neck + UP * 0.025, 0.17, 0.147, 8, bright);
        for s in [-1., 1.] {
            let shoulder = neck + side * (s * 0.19) - UP * 0.089;
            let elbow = shoulder + front * 0.17 - UP * 0.21;
            let hand = neck + front * (0.46 - s * 0.11) + side * 0.23 - UP * 0.15;
            let thigh = hip + side * (s * 0.092);
            let knee = thigh + dir * (0.11 - s * 0.22) - UP * (0.295 + s * 0.05);
            let foot = hip + side * (s * 0.18) - dir * (0.16 + s * 0.38) - UP * (0.57 - s * 0.08);
            m.tube(shoulder, elbow, 0.076, 0.061, 5, dim);
            m.tube(elbow, hand, 0.06, 0.046, 5, dim);
            m.tube(thigh, knee, 0.089, 0.071, 6, dim);
            m.tube(knee, foot, 0.073, 0.046, 6, dim);
            let end = neck - side * (0.49 + s * 0.12) - dir * (0.93 + s * 0.17) - UP * (0.13 * s);
            blade(m, eye, neck, end, 0.053, bright);
            blade(
                m,
                eye,
                end + dir * 0.61,
                end - dir * 0.91,
                0.012,
                glow(c, strength),
            );
        }
    }
}

// Movement jets are internal, outside the hazard IDs.
const PAD: u8 = u8::MAX;
fn attack_color(kind: u8) -> u32 {
    match kind {
        4 => 0xffa51c,
        5 => ACID,
        6 => 0xffd747,
        8 => 0xff2910,
        10 => 0x4cdcff,
        11 => 0x42ffd8,
        12 => 0xff6728,
        13 => 0xcb85ff,
        14 => 0xff3a16,
        15 => 0xff7818,
        16 => 0x00def9,
        17 => 0xff2349,
        18 => 0x64ffcb,
        19 => 0xff620a,
        20 => 0xcd40ff,
        21 => 0x97eeff,
        22 => 0xff0044,
        23 => 0xffaa13,
        24 => 0xa7fd51,
        25 => 0x4874ff,
        26 => 0xf9ff39,
        ECLIPSE => 0xffc575,
        TONGUE => 0xff4662,
        SCREAM => 0x94c8ff,
        GRASP => 0xe9564f,
        BITE => 0xeee069,
        WAIL => 0xf7a5f1,
        LISTEN => 0xff7765,
        STORM => 0x58f4ff,
        RUSH => 0x73ffc7,
        SWARM => 0xffa937,
        districts::BEAM..=districts::RAIN => districts::color(kind),
        guests::KEY..=guests::CROWN => guests::color(kind),
        PAD => ICE,
        _ => RED,
    }
}

// The boundary stays fixed at the damage radius. The second ring expands
// linearly with elapsed fuse time so pausing or slowing time is legible.
fn danger(m: &mut Mesh, source: Option<Vec3>, h: &Hazard, eye: Vec3) {
    if h.kind == guests::CROWN {
        guests::annulus(m, h);
        return;
    }
    if h.kind == districts::SPIT && h.ttl > 2. {
        districts::pool(m, h);
        return;
    }
    let p = h.pos + UP * 0.066;
    let r = h.radius;
    let c = attack_color(h.kind);
    let t = (1. - h.life / h.ttl.max(0.001)).clamp(0., 1.);
    let dist = eye.distance(p);
    let alert = t.powi(3);
    let pulse = 0.5 + 0.5 * (TAU * (t * 2. + t * t * 1.4)).sin();
    let brim = glow(c, 1.15 + 0.47 * pulse + alert);
    let floor = glow(c, 0.049 + 0.038 * pulse + 0.085 * alert);
    let inner = glow(c, 0.54 + 0.61 * t);
    let rr = r * (0.05 + 0.95 * t);
    let n = if dist > 25. {
        18
    } else if h.kind >= 16 {
        30
    } else {
        48
    };
    if h.kind >= 16 {
        stain(
            m,
            p,
            Vec3::X * r,
            Vec3::Z * r,
            h.pos.x * 2.5,
            0x080413,
            0.66,
            16,
        );
    }
    for i in 0..n {
        let a = axis(TAU * i as f32 / n as f32);
        let b = axis(TAU * (i + 1) as f32 / n as f32);
        m.tri(p, p + a * r, p + b * r, floor);
        m.quad(
            p + a * (r - 0.075),
            p + a * r,
            p + b * r,
            p + b * (r - 0.075),
            brim,
        );
        m.quad(
            p + a * (rr - 0.04),
            p + a * rr,
            p + b * rr,
            p + b * (rr - 0.04),
            inner,
        );
        if i % 2 == 0 {
            let rise = UP * (0.11 + alert * 0.38);
            m.quad(
                p + a * r,
                p + a * r + rise,
                p + b * r + rise,
                p + b * r,
                glow(c, 0.19 + alert * 0.22),
            );
        }
    }
    for i in 0..8 {
        let a = axis(TAU * i as f32 / 8. + 0.47 * t);
        let side = a.cross(UP) * 0.11;
        let tip = p + a * (r - 0.15);
        m.tri(tip - side, tip + side, tip - a * 0.26, brim);
    }
    m.glow(p + UP * 0.12, 0.76, c, 0.82 + alert);
    if dist > 33. {
        return;
    }
    match h.kind {
        districts::SPIT | districts::MINE => districts::projectile(m, source, h, t),
        GRASP => nightmares::grasp(m, eye, p, r, t, false),
        SCREAM => nightmares::wave(m, eye, p, r, t, false),
        16..=26 => apparition(m, eye, p, r, h.kind, t, false),
        5 => {
            let source = source.unwrap_or(p + UP * 3.);
            let arc = |s: f32| source.lerp(p, s) + UP * (s * (1. - s) * 8.3);
            for j in 0..7 {
                let d = j as f32 * 0.022;
                let s = (t - d).max(0.);
                let pos = arc(s);
                let size = 0.136 * (1. - d * 6.);
                if pos.distance_squared(eye) > 0.36 {
                    m.ball(pos, Vec3::splat(size), 6, 3, Mat::lit(c, 1.55));
                    m.glow(pos, size * 3., c, 0.67);
                }
                if s == 0. {
                    break;
                }
            }
        }
        10 => {
            let bolt = p + UP * (0.24 + 9. * (1. - t * t));
            m.tube(p, bolt, 0.027, 0.027, 5, glow(c, 0.54 + alert));
            m.tube(bolt, bolt + UP * 1.72, 0.12, 0.005, 6, glow(c, 2.54));
            m.glow(bolt, 0.51, c, 2.1);
            blade(
                m,
                eye,
                bolt - m.right * 0.5,
                bolt + m.right * 0.9,
                0.018,
                glow(0xfffaff, 1.23),
            );
        }
        14 => {
            for i in 0..3 {
                let line = axis(TAU * i as f32 / 6. + t * 1.7) * r;
                blade(
                    m,
                    eye,
                    p + line + UP * 0.09,
                    p - line + UP * 0.09,
                    0.024,
                    brim,
                );
            }
        }
        _ => {}
    }
}

fn burst(m: &mut Mesh, eye: Vec3, fx: &Particle, kind: u8) {
    let p = fx.p;
    let t = fx.age / fx.life;
    let fade = 1. - t;
    let r = fx.size;
    let c = attack_color(kind);
    let hot = glow(c, 2.2 * fade);
    let center = p + UP * 0.53;
    m.glow(center, 1.65, c, 1.45 * fade * fade);
    m.light(center, c, 5.5 * fade * fade, 2.4 + r.min(6.5));
    match kind {
        GRASP => nightmares::grasp(m, eye, p, r, t, true),
        BITE | WAIL => nightmares::release(m, eye, p, r, t, kind),
        SCREAM => nightmares::wave(m, eye, p, r, t, true),
        16..=26 => apparition(m, eye, p, r, kind, t, true),
        8 => {
            // Fractured fireball. Each shard has a separate trajectory
            // and a short-lived pale core that burns out before the tips.
            let pressure = (1. - fade.powi(5)) * 0.85 + 0.15;
            let size = r * 0.53;
            let lift = UP * t * size * 0.6;
            let mut rng = Pcg32::new(fx.spin.to_bits() as u64, 3);
            for i in 0..23 {
                let out = axis(i as f32 * 2.4 + fx.spin);
                let dir =
                    out * (0.22 + 0.75 * rng.unit_f32()) + UP * (0.14 + 1.23 * rng.unit_f32());
                let tip = p + lift + dir * size * pressure;
                let root = lift + p.lerp(tip, t * 0.72);
                let w = (0.09 + 0.27 * rng.unit_f32()) * size * fade;
                blade(m, eye, root, tip, w, glow(c, 1.92 * fade));
                blade(
                    m,
                    eye,
                    root,
                    root.lerp(tip, 0.75),
                    w * 0.67,
                    glow(0xffda51, 2.1 * fade * fade),
                );
                if i % 3 == 0 {
                    let soot = tip + UP * t * 0.58;
                    m.ball(
                        soot,
                        Vec3::splat((0.16 + t * 0.27) * size),
                        7,
                        4,
                        Mat::new(0x2c1f33).alpha(0.36 * t * fade),
                    );
                    m.glow(soot, size * 0.61, 0xff3216, 0.9 * fade);
                }
            }
            m.glow(center + lift, size * 1.3, 0xffb432, 3.7 * fade.powi(4));
            blade(
                m,
                eye,
                center - m.right * size,
                center + m.right * size * 1.9,
                0.049,
                glow(0xffea9c, 2.9 * fade.powi(4)),
            );
        }
        10 => {
            let mut rng = Pcg32::new((fx.age * 23.) as u64, 7);
            for i in 0..3 {
                let mut a = p;
                for j in 1..13 {
                    let b =
                        p + UP * (j as f32 * 0.89) + direction(&mut rng) * (0.12 + i as f32 * 0.23);
                    blade(m, eye, a, b, 0.115 * fade, hot);
                    blade(m, eye, a, b, 0.047 * fade, glow(0xf4ffff, 3.4 * fade));
                    a = b;
                }
            }
        }
        11 => {
            for i in 0..12 {
                let out = axis(TAU * i as f32 / 12. + fx.spin);
                let cross = p + out * (r * (0.07 + 0.69 * t)) + UP * (0.5 + t);
                m.beam(cross - UP * 0.19, cross + UP * 0.19, 0.10, 0.10, hot);
                m.beam(
                    cross - m.right * 0.19,
                    cross + m.right * 0.19,
                    0.10,
                    0.10,
                    hot,
                );
            }
        }
        14 | PAD | 13 => {
            // Short trap jets, launch-pad wind columns and ghost wisps.
            let travel = match kind {
                PAD => 4.7,
                13 => 2.,
                _ => 1.15,
            };
            for i in 0..13 {
                let angle = i as f32 * 2.4 + fx.spin;
                let length = 0.92 + 0.23 * (angle * 4.).cos();
                let out = axis(angle + t * 0.83) * r * length * 0.68;
                let foot = p + out;
                let top = foot + UP * travel * length;
                blade(m, eye, foot.lerp(top, t * t), top, 0.084 * fade, hot);
                m.glow(top, 0.18, c, 0.71 * fade);
            }
        }
        _ => {
            let height = if kind == 5 { 1.3 } else { 0.76 };
            for i in 0..18 {
                let out = axis(fx.spin + i as f32 * 2.4);
                let scale = 0.87 + 0.17 * (i as f32 * 1.4).cos();
                let end = p
                    + out * (r * (1. - 0.9 * fade * fade) * scale)
                    + UP * height * 4. * t * fade * scale;
                blade(m, eye, p.lerp(end, t * 0.85), end, 0.094 * fade, hot);
                if kind == 5 {
                    m.ball(end, Vec3::splat(0.093 * fade), 5, 3, Mat::lit(c, 1.3));
                }
            }
        }
    }
}

// Perspective-correct soft sprites. Kind 8 in film.wgsl churns each cloud
// independently, using the simulated age so it also obeys slow motion.
#[allow(clippy::too_many_arguments)]
pub(crate) fn plume(
    m: &mut Mesh,
    p: Vec3,
    extent: [f32; 2],
    roll: f32,
    age: f32,
    seed: f32,
    heat: f32,
    opacity: f32,
) {
    if opacity < 0.008 || extent[0] <= 0. || extent[1] <= 0. {
        return;
    }
    let (s, c) = roll.sin_cos();
    let x = (m.right * c + m.up * s) * extent[0];
    let y = (m.up * c - m.right * s) * extent[1];
    let color = [
        (seed.rem_euclid(TAU) * 255. / TAU) as u8,
        (age * 63.75) as u8,
        0,
        (opacity * 255.) as u8,
    ];
    let corner = |u: f32, v: f32| Vertex {
        pos: (p + x * u + y * v).to_array(),
        normal: UP.to_array(),
        rgba: color,
        data: [heat.clamp(0., 1.), 8., u, v],
    };
    let (a, b, c, d) = (
        corner(-1., -1.),
        corner(1., -1.),
        corner(1., 1.),
        corner(-1., 1.),
    );
    m.trans.extend_from_slice(&[a, b, c, a, c, d]);
}

// Soft-edged contact patches: use different inset and outer silhouettes
// to let blood soak into pavement and fire leave a feathered soot mark.
#[allow(clippy::too_many_arguments)]
fn stain(m: &mut Mesh, p: Vec3, x: Vec3, z: Vec3, k: f32, c: u32, alpha: f32, n: usize) {
    let point = |p: Vec3, a: f32| Vertex {
        pos: p.to_array(),
        normal: UP.to_array(),
        rgba: rgba(c, a),
        data: [0.; 4],
    };
    let rim = |i: usize| {
        let theta = TAU * i as f32 / n as f32;
        let (s, co) = theta.sin_cos();
        let dir = x * co + z * s;
        let radius = 0.97 + 0.15 * (theta * 3. + k).sin() + 0.16 * (theta * 7. - k).cos();
        let inner = point(p + dir * radius * 0.63, alpha * 0.91);
        (inner, point(p + dir * radius, 0.))
    };
    let center = point(p, alpha);
    let (mut a, mut b) = rim(0);
    for i in 1..=n {
        let (c, d) = rim(i);
        m.trans.extend_from_slice(&[center, a, c, a, b, c, b, d, c]);
        (a, b) = (c, d);
    }
}

fn sat(x: f32) -> f32 {
    x.clamp(0., 1.)
}

fn detonation(m: &mut Mesh, eye: Vec3, fx: &Particle) {
    let t = fx.age;
    let k = fx.spin;
    let p = fx.p;
    let dist = eye.distance(p);
    if dist > 84. {
        return;
    }
    let close = dist < 29.;
    let flash = sat(1. - t / 0.16).powi(2);
    let heat = sat(1. - t / 1.38);
    let flame = sat(1. - t / 0.92);
    let front = 1. - (-12. * (t + 0.013)).exp();
    let fire = p + UP * (0.64 + 1.85 * front + 0.94 * t);
    let orange = 0xff6614;
    let flicker = 0.91 + 0.09 * (t * 31. + k).sin();
    let scorch = 1.62 * front;
    if close {
        stain(
            m,
            p,
            Vec3::X * scorch,
            Vec3::Z * scorch,
            k,
            0x130c12,
            0.83 * sat((fx.life - t) * 1.6),
            29,
        );
        stain(
            m,
            p,
            Vec3::Z * scorch * 1.64,
            Vec3::X * scorch * 1.66,
            k,
            0x170e15,
            0.36 * sat(2.4 - t),
            23,
        );
    }
    if heat > 0. {
        m.light(
            p + UP * 1.35,
            0xff8b32,
            49. * flash + 14. * heat * heat * flicker,
            12.5,
        );
        m.light(fire + UP * 0.91, 0xff4715, 8. * heat * flicker, 7.2);
    }
    // The near-ground shock front lifts dust in a widening ring. The
    // velocity peaks at ignition and trails off at the radius of damage.
    if t < 0.57 {
        let a = sat(t / 0.48);
        let r = fx.size * (1. - 0.91 * (1. - a).powi(3));
        let mut prev = p + Vec3::X * r;
        for i in 1..=48 {
            let d = axis(TAU * i as f32 / 48.);
            let end = p + d * r;
            let n = (prev - p).normalize_or_zero();
            let width = 0.08 + 0.32 * a;
            m.quad(
                prev,
                prev + n * width,
                end + d * width,
                end,
                glow(0xffad5c, 0.71 * (1. - a).powi(2)),
            );
            if close && i % 3 == 0 && t > 0.025 {
                let scale = 0.56 + 0.65 * (i as f32 * 2.4 + k).cos().abs();
                let dust = end + UP * (0.17 + a * 0.23);
                plume(
                    m,
                    dust,
                    [scale, 0.23 + a * 0.34],
                    0.,
                    t,
                    k + i as f32,
                    0.11 * flame,
                    0.42 * (1. - a),
                );
            }
            prev = end;
        }
    }

    // Incandescent fragments are true world geometry so they appear on
    // wet pavement and cast moving shadows during the initial pulse.
    if t < 0.8 {
        let mut rng = Pcg32::new(k.to_bits() as u64, 13);
        for i in 0..13 {
            let out = axis(k + 2.4 * i as f32);
            let speed = 0.71 + 0.63 * rng.unit_f32();
            let reach = out * (1.25 + 1.82 * rng.unit_f32()) + UP * (0.7 + 2.4 * rng.unit_f32());
            let at = |s: f32| p + UP * (0.46 + 1.48 * s) + reach * (1. - (-6.7 * s * speed).exp());
            let head = at(t + 0.01);
            let trail = at((t - 0.095).max(0.));
            let r = (0.055 + 0.105 * rng.unit_f32()) * flame;
            m.tube(trail, head, r * 0.29, r, 5, Mat::lit(0xff8924, 4.8 * flame));
            m.glow(head, r * 4.7, orange, 1.9 * flame);
            if close {
                let smoke = 0.42 + 0.67 * t;
                plume(
                    m,
                    trail,
                    [smoke * 0.63, smoke],
                    k + i as f32,
                    t,
                    k + i as f32,
                    flame * 0.46,
                    0.47 * flame,
                );
            }
        }
    }

    // Roll outwards, then curl back in as the hot column entrains air.
    // Paint far to near so the cooling side of each lobe occludes the core.
    let mut rng = Pcg32::new(k.to_bits() as u64, 15);
    let mut cloud = [(0., Vec3::ZERO, 0., 0., 0., 0., 0.); 17];
    let count = if close && dist > 3.5 { 17 } else { 9 };
    for (i, cell) in cloud[..count].iter_mut().enumerate() {
        let h = rng.unit_f32();
        let seed = rng.unit_f32() * TAU;
        let angle = k + i as f32 * 2.4;
        let launch = if i == 0 { 0. } else { rng.unit_f32() * 0.12 };
        let age = (t - launch).max(0.);
        let expand = 1. - (-10. * age).exp();
        let arc = age * 2.63 + seed * 0.18;
        let bulk = if i == 0 { 2.19 } else { 1.08 + h * 0.63 };
        let width = bulk * (0.22 + expand * 0.83 + age * 0.27);
        let outward = if i == 0 {
            0.
        } else {
            expand * (1.25 + 0.93 * h + 0.45 * arc.sin())
        };
        let height = 0.59 + (0.32 + h * 2.57) * expand + age * (1.53 + h * 0.65);
        let drift = v(0.49 * age * age, 0., -0.23 * age);
        let center = p + axis(angle + age * 0.18) * outward + UP * height + drift;
        let turn = if i % 2 == 0 { 1. } else { -1. };
        let opacity = sat((fx.life - age - launch) * 0.69) * sat((t - launch) * 16. + 0.18);
        let focus = sat((eye.distance(center) - 0.78) / 1.7);
        let warm = sat(1.12 - age * (0.97 + 0.72 * h) + 0.089 * (age * 19. + seed).cos());
        *cell = (
            eye.distance_squared(center),
            center,
            width,
            turn * (age * 0.94 + seed * 0.34),
            seed,
            warm,
            opacity * focus,
        );
    }
    cloud[..count].sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
    for &(_, center, width, angle, seed, warm, opacity) in &cloud[..count] {
        plume(
            m,
            center,
            [width, width * 1.16],
            angle,
            t,
            seed,
            warm,
            opacity * 0.89,
        );
    }
    if heat > 0. {
        // The fuel pool burns lower and longer than the convecting ball.
        for i in 0..6 {
            let a = i as f32 * 2.4 + k;
            let base = p + axis(a) * (0.9 * front) + UP * (0.41 + 0.23 * (a + t * 11.).sin());
            plume(
                m,
                base,
                [0.84, 0.68 + 0.73 * heat],
                0.16 * a.sin(),
                t,
                a,
                sat(heat * 1.24),
                sat(heat * 2.3),
            );
        }
        m.glow(p + UP * 0.71, 3.42 * front, 0xff4b09, heat * heat * 0.98);
        if flame > 0. {
            m.glow(fire, 4.1 * front, 0xff7214, 0.58 * flame * flame);
        }
    }
    if close && dist > 3. && t < 1.28 {
        // Pockets of unburnt fuel rise around the rim. Dark smoke flows
        // over the first orange front, breaking up its bright silhouette.
        for i in 0..12 {
            let a = i as f32 * 2.4 + k;
            let h = 0.61 + 0.48 * (a * 1.37).sin();
            let drift = axis(a + t * 0.69) * front * (2.41 + h * 0.53);
            let lobe = p + drift + UP * (0.48 + front * (0.47 + 1.99 * h) + 1.92 * t);
            let size = front * (0.44 + 0.41 * h + 0.67 * t);
            let opacity = sat((1.28 - t) * 1.9) * sat(t * 5.);
            plume(
                m,
                lobe,
                [size, 1.23 * size],
                a + t,
                t,
                a,
                sat(0.49 + 0.2 * h - 1.12 * t),
                opacity * 0.76,
            );
        }
    }
    if t < 0.92 {
        // Long branching trails trace the fastest hot fragments. Sampling
        // earlier points along the ballistic arc gives a curved taper.
        let mut rnd = Pcg32::new(k.to_bits() as u64, 73);
        for i in 0..17 {
            let a = k + i as f32 * 2.4;
            let dir = axis(a) * (6.8 + rnd.unit_f32() * 10.5) + UP * (2.7 + rnd.unit_f32() * 9.2);
            let at = |s: f32| p + UP * (0.55 - 8.6 * s * s) + dir * (1. - (-1.85 * s).exp()) * 0.54;
            let age = t + 0.014;
            let head = at(age);
            if head.y < p.y || eye.distance_squared(head) < 0.56 {
                continue;
            }
            let middle = at((age - 0.051).max(0.));
            let tail = at((age - 0.138).max(0.));
            let edge = dir.cross(eye - head).normalize_or_zero() * flame * 0.024;
            m.tri(
                tail,
                middle + edge,
                middle - edge,
                glow(0xff540a, 1.74 * flame),
            );
            m.tri(
                middle + edge,
                head,
                middle - edge,
                glow(0xffb928, 3.51 * flame),
            );
            m.glow(head, 0.166, 0xff7b16, 2.65 * flame);
            if close {
                let size = 0.23 + 0.24 * t;
                plume(
                    m,
                    tail,
                    [size, size * 1.31],
                    a,
                    age,
                    a,
                    sat(0.46 - 0.68 * t),
                    flame * 0.64,
                );
                let mut scatter = Pcg32::new(i as u64, 74);
                for j in [0.01, 0.03, 0.08] {
                    let end = at((age - j).max(0.)) + direction(&mut scatter) * 0.11;
                    blade(
                        m,
                        eye,
                        end,
                        end - dir * 0.009,
                        0.018 * flame,
                        glow(0xffb52e, 2.9 * flame),
                    );
                }
            }
        }
    }
    if flash > 0. {
        let core = p + UP * (0.83 + front * 0.65);
        m.glow(core, 3.21, 0xffe4a6, 12. * flash);
        m.glow(core, 6.5, 0xff5f07, 1.62 * flash);
        blade(
            m,
            eye,
            core - m.right * 5.,
            core + m.right * 9.,
            0.058,
            glow(0xffcf64, 4.8 * flash),
        );
    }
}

// The tell and release are two phases of one shape. Keep motifs low while
// charging so the player can still see lanes between simultaneous attacks.
fn apparition(m: &mut Mesh, eye: Vec3, p: Vec3, r: f32, kind: u8, t: f32, released: bool) {
    let hue = attack_color(kind);
    let phase = p.x * 2.41 + p.z * 0.73;
    let turn = if released { 1. + t * 0.55 } else { t };
    let rise = if released {
        1. + (t * std::f32::consts::PI).sin() * 1.75
    } else {
        0.19 + 0.81 * t * t
    };
    let strength = if released { 1. - t } else { 0.42 + 0.46 * t };
    let edge = glow(hue, strength * 1.97);
    let ink = Mat::new(0x0c0816).alpha(0.89 * strength);
    let pale = glow(0xffeee0, strength * 0.72);
    match kind {
        16 => {
            // Undertow. Serrated dark crests collapse into a whirlpool.
            for i in 0..9 {
                let angle = phase + TAU * i as f32 / 9. + turn * 2.4;
                let radial = axis(angle);
                let hook = radial.cross(UP);
                let a = p + radial * (r * 0.87);
                let b = a + hook * r * 0.32;
                let crest =
                    a + hook * r * 0.16 + UP * rise * (0.57 + 0.21 * angle.sin()) - radial * 0.28;
                let tooth = crest + hook * 0.3 - radial * 0.19 - UP * 0.11;
                m.tri(a, b, crest, ink);
                m.tri(b, crest, tooth, glow(hue, 0.36 * strength));
                blade(m, eye, a, crest, 0.037, edge);
                blade(m, eye, tooth, crest, 0.031, pale);
            }
        }
        17 => {
            // Widow. Red thread folds into a spider lily.
            for i in 0..8 {
                let theta = phase + TAU * i as f32 / 8. + turn * 1.3;
                let a = p + axis(theta) * r * 0.94;
                let b = p + axis(theta + 0.61) * r * 0.51 + UP * 0.12;
                let crown = p + axis(theta + 1.23) * (r * 0.25) + UP * rise * 0.81;
                blade(m, eye, a, b, 0.021, edge);
                blade(m, eye, b, crown, 0.027, edge);
                blade(
                    m,
                    eye,
                    p + axis(theta + TAU / 8.) * r * 0.94,
                    b,
                    0.014,
                    edge,
                );
                petal(m, crown, 0.146 * strength, turn * 6. + theta, theta);
            }
        }
        18 => {
            // Director. A surgical grid slices up from the pavement.
            for along in [Vec3::X, Vec3::Z] {
                for i in -1..=1 {
                    let offset = along.cross(UP) * i as f32 * r * 0.47;
                    let arm = along * r * if i == 0 { 0.93 } else { 0.78 };
                    let a = p + offset - arm;
                    let b = p + offset + arm;
                    let sweep = UP
                        * if released {
                            3.7 * t.sqrt()
                        } else {
                            0.024 + 0.19 * t
                        };
                    m.quad(a, b, b + sweep, a + sweep, glow(hue, strength * 0.096));
                    blade(m, eye, a + sweep, b + sweep, 0.019, edge);
                    if released {
                        blade(m, eye, a, a + sweep, 0.022, pale);
                        blade(m, eye, b, b + sweep, 0.022, pale);
                    }
                }
            }
        }
        19 => {
            // Furnace. Fire beneath a split iron grate.
            for i in -2..=2 {
                let n = i as f32;
                let origin = p + Vec3::X * n * 0.29 * r;
                let arm = Vec3::Z * (r * (0.89 - n * n * 0.068));
                blade(m, eye, origin - arm, origin + arm, 0.058, edge);
            }
            if released || t > 0.49 {
                let heat = if released {
                    1. - 0.81 * t
                } else {
                    0.12 + t * 0.33
                };
                let height = r * rise * 0.68;
                plume(
                    m,
                    p + UP * height * 0.47,
                    [r * 0.9, height],
                    0.,
                    turn,
                    phase,
                    heat,
                    strength,
                );
            }
        }
        20 => {
            // Ringmaster. Rotating diamond blades on a collapsing crown.
            for i in 0..5 {
                let out = axis(phase + i as f32 * TAU / 5. + turn * 2.7);
                let side = out.cross(UP) * r * 0.085;
                let root = p + out * r * (0.94 - 0.61 * turn);
                let head = root + UP * rise * 1.13;
                let waist = root.lerp(head, 0.42);
                m.quad(root, waist - side, head, waist + side, ink);
                blade(m, eye, root, waist - side, 0.023, edge);
                blade(m, eye, waist - side, head, 0.03, edge);
                blade(m, eye, head, waist + side, 0.021, pale);
                m.glow(head, 0.136, hue, strength);
            }
        }
        21 => {
            // Harrier. Swept wings pinch together over the dive point.
            for side in [-1., 1.] {
                for i in 0..6 {
                    let n = i as f32 / 6.;
                    let root = p + m.right * side * n * 0.44;
                    let tip =
                        p + m.right * side * r * (0.94 - n * 0.6) + UP * (0.4 + 0.62 * n) * rise;
                    let barb = root.lerp(tip, 0.62) - UP * 0.11;
                    m.tri(root, tip, barb, ink);
                    blade(m, eye, root, tip, 0.036, edge);
                }
            }
        }
        22 => {
            // Mourner. A ragged silhouette with a red slit for a face.
            let face = p + UP * (0.68 + rise * 0.75);
            let height = face.y - p.y;
            for i in -5..=5 {
                let n = i as f32 / 5.;
                let hem = p + m.right * (n * 0.66 + 0.11 * (phase + n * 5. + turn * 7.).sin());
                let shoulder = face + m.right * n * 0.32 - UP * (height * (0.11 + 0.27 * n * n));
                m.tri(hem, hem + m.right * 0.22, shoulder, ink);
            }
            m.ball(face, Vec3::new(0.141, 0.202, 0.165), 7, 4, ink);
            blade(
                m,
                eye,
                face - m.right * 0.11,
                face + m.right * 0.16,
                0.039,
                edge,
            );
            m.glow(face, 0.32, hue, 0.87 * strength);
        }
        23 => {
            // Ram. Cracked pavement lifts in slabs.
            for i in 0..8 {
                let out = axis(i as f32 * 0.785 + phase);
                let a = p + out * r * 0.66;
                let side = UP.cross(out) * r * 0.16;
                let tip =
                    a + out * 0.35 + UP * (0.31 + 0.29 * (i as f32 * 2.43).cos().abs()) * rise;
                m.tri(a - side, a + side, tip, ink);
                blade(m, eye, a - side, tip, 0.039, edge);
                blade(m, eye, a - side, p, 0.026, edge);
            }
        }
        24 => {
            // Matron. A convulsing nest of veined, backlit sacs.
            for i in 0..5 {
                let n = i as f32 * 2.4 + phase;
                let road = axis(n);
                let size = 0.14 + 0.075 * (turn * 21. + n).sin() + 0.066 * rise;
                let egg = p + road * 0.31 * r + UP * (size + if released { t * 1.2 } else { 0. });
                m.ball(egg, v(size, size * 1.32, size), 6, 4, ink);
                m.glow(egg, size * 1.71, hue, strength);
                blade(m, eye, egg - UP * size, egg + UP * size * 1.2, 0.021, edge);
                blade(m, eye, egg, p + road * r, 0.022, edge);
            }
        }
        25 => {
            // Bellman. Three rippling sound fronts with alternating phase.
            for j in 0..3 {
                let size = (turn * 1.31 + j as f32 / 3.).fract();
                let point = |i: usize| {
                    let theta = TAU * i as f32 / 17.;
                    p + axis(theta) * size * r
                        + UP * (0.23 + 0.12 * (theta * 6. + turn * 13.).sin()) * rise
                };
                let mut a = point(0);
                for i in 1..=17 {
                    let b = point(i);
                    m.quad(
                        a,
                        b,
                        b + UP * 0.033,
                        a + UP * 0.033,
                        glow(hue, 1.68 * strength * (1. - size)),
                    );
                    a = b;
                }
            }
        }
        26 => {
            // Mantis. Twin scythes cut in opposite directions.
            let center = p + UP * rise * 0.53;
            let right = m.right;
            for direction in [-1., 1.] {
                let point = |s: f32| {
                    center
                        + right * (r * s * direction)
                        + UP * (s * 0.47)
                        + right.cross(UP) * (r * 0.65 * (1. - s * s))
                };
                let mut a = point(-1.);
                for i in 1..=12 {
                    let s = i as f32 / 6. - 1.;
                    let b = point(s);
                    let width = UP * (0.11 * sat(1. - s * s));
                    m.quad(a, b, b + width, a + width, edge);
                    blade(m, eye, a, b, 0.015, pale);
                    a = b;
                }
            }
        }
        _ => {}
    }
}
