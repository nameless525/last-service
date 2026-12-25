//! District hazards run on the same clock as the horde. Their moving footprints
//! drive both collision and drawing. No queued blasts survive a phase change.
use crate::{
    district::COLORS,
    game::{DT, Event, Game, Phase},
    geo::{Mat, Mesh, v},
    ui::Ui,
};
use sapphire_math::{Pcg32, Vec3, det};
use std::f32::consts::{PI, TAU};

const UP: Vec3 = Vec3::Y;
const ALERT: [&str; 6] = [
    "NIGHT EXPRESS   /   CLEAR THE TRACK",
    "STORM SURGE   /   JUMP THE WAVE",
    "BLOOD BLOOM   /   KEEP MOVING",
    "SURGICAL SCAN   /   DASH THROUGH",
    "PRESSURE LEAK   /   AVOID VENTS",
    "LAST WALTZ   /   EVADE THE LIGHTS",
];
// Match horde's impact palette. These are moving volumes, so a regular
// stationary Hazard would double-hit or produce a misleading warning.
const BLAST: [u8; 6] = [14, 16, 17, 18, 19, 20];

#[derive(Default, Clone, Debug)]
pub struct Incident {
    next: f32,
    serial: u64,
    active: Option<Show>,
}

#[derive(Clone, Debug)]
struct Show {
    origin: Vec3,
    heading: f32,
    spin: f32,
    span: f32,
    warning: f32,
    duration: f32,
    age: f32,
    struck: bool,
    // The shrine locks a fresh location for each bloom.
    bloom: Vec3,
    beat: usize,
}

fn axis(a: f32) -> Vec3 {
    let (s, c) = det::sin_cos(a);
    v(c, 0., s)
}

fn stream(g: &Game) -> Pcg32 {
    Pcg32::new(
        g.map.seed ^ g.incident.serial.wrapping_mul(0x9e3779b97f4a7c15),
        81 + g.map.id as u64,
    )
}

fn ground(g: &Game) -> Vec3 {
    g.pos.with_y(g.map.floor(g.pos, 0.15))
}

pub fn tick(g: &mut Game) {
    if g.phase != Phase::Power || g.boss().is_some() {
        g.incident.active = None;
        return;
    }
    let id = g.map.id as usize;
    let heat = ((g.threat - 1.) / 6.).clamp(0., 1.);
    if g.incident.next == 0. {
        g.incident.next = 18. + stream(g).unit_f32() * 14.;
    }
    if g.incident.active.is_none() {
        if g.time < g.incident.next {
            return;
        }
        // Avoid starting inside a climb or while the player is reviving a kiosk.
        if !g.movement.grounded
            || g.kiosks
                .iter()
                .any(|k| k.progress < 1. && k.pos.distance(g.pos) < 2.5)
        {
            g.incident.next = g.time + 0.5;
            return;
        }
        g.incident.serial += 1;
        let mut rng = stream(g);
        let forward = g.movement.travel.with_y(0.).try_normalize().unwrap_or(v(
            det::sin(g.yaw),
            0.,
            -det::cos(g.yaw),
        ));
        let heading = det::atan2(forward.z, forward.x) + (rng.unit_f32() - 0.5) * 1.4;
        let spin = if rng.below(2) == 0 { 1. } else { -1. };
        let span = 0.88 + rng.unit_f32() * 0.24 + 0.08 * heat;
        let warning = 1.95 + rng.unit_f32() * 0.45 - heat * 0.4;
        let duration = if id == 2 {
            0.28 + (warning + 0.48) * (1 + rng.below(2)) as f32
        } else {
            [1.6, 3.6, 0., 4.6, 3.4, 5.8][id] * (0.9 + rng.unit_f32() * 0.2)
        };
        // Aim ahead of a runner, but never track them after the warning.
        let foot = ground(g);
        let lead = g.speed.min(8.6) * (1.15 + rng.unit_f32() * 0.65);
        let lane = g.map.trace(foot + UP, forward, 0.4);
        let target = foot + forward * lead.min((lane - 0.8).max(0.));
        let origin = if id != 2 && (g.map.floor(target, 0.) - foot.y).abs() < 0.2 {
            target
        } else {
            foot
        };
        g.incident.active = Some(Show {
            origin,
            heading,
            spin,
            span,
            warning,
            duration,
            age: 0.,
            struck: false,
            bloom: origin,
            beat: 0,
        });
        g.events.push(Event::District);
        return;
    }

    let mut show = g.incident.active.take().unwrap();
    let dt = if g.slow > 0. { DT * 0.25 } else { DT };
    show.age += dt;
    if show.age > show.warning + show.duration {
        g.incident.next = g.time + 23. + 12. * stream(g).unit_f32() - 9. * heat;
        return;
    }
    if id == 2 {
        let beat = (show.age / (show.warning + 0.48)) as usize;
        if beat != show.beat {
            show.beat = beat;
            show.bloom = ground(g);
        }
    }
    if id == 3 {
        g.terror = g.terror.max((show.age * 0.7).min(0.84));
    }
    let mut hit = None;
    show.zones(id, |zone| {
        if zone.live < 0. || g.map.resolve(zone.p, 0.04) != zone.p {
            return;
        }
        if zone.live < dt {
            g.events.push(Event::Blast {
                pos: zone.p,
                kind: BLAST[id],
            });
        }
        if !show.struck
            && zone.contains(g.pos)
            && g.map.clear(zone.p + UP * 0.45, g.pos + UP * 0.65)
        {
            hit = Some(zone.p);
        }
    });
    if let Some(from) = hit
        && g.invulnerable <= 0.
        && g.dash <= 0.
        && g.movement.climb == 0.
    {
        show.struck = true;
        g.hp = (g.hp - (8. + (3. * heat).round())).max(0.);
        g.hurt = 1.;
        g.invulnerable = 0.69;
        g.combo_time = 0.;
        g.combo = 0;
        g.events.push(Event::Hurt { from });
    }
    g.incident.active = Some(show);
}

#[derive(Clone, Copy)]
struct Zone {
    p: Vec3,
    along: Vec3,
    half: f32, // zero for discs
    radius: f32,
    height: f32,
    live: f32, // negative while telegraphing
}

impl Zone {
    fn contains(self, player: Vec3) -> bool {
        let d = player - self.p;
        let flat = d.with_y(0.);
        d.y >= -0.25
            && d.y < self.height
            && if self.half == 0. {
                flat.length_squared() <= self.radius * self.radius
            } else {
                flat.dot(self.along).abs() <= self.half
                    && flat.dot(self.along.cross(UP)).abs() <= self.radius
            }
    }
}

impl Show {
    fn zones(&self, id: usize, mut emit: impl FnMut(Zone)) {
        let live = self.age - self.warning;
        let u = live.max(0.) / self.duration;
        let dir = axis(self.heading);
        let side = dir.cross(UP);
        let size = self.span;
        let mut zone = Zone {
            p: self.origin,
            along: dir,
            half: 0.,
            radius: 1.,
            height: 2.6,
            live,
        };
        match id {
            0 => {
                // The spectral railcar travels the complete marked track.
                zone.p += dir * ((17. - 34. * u) * size * self.spin);
                zone.half = 2.7;
                zone.radius = 1.6 * size;
                emit(zone);
            }
            1 => {
                zone.p += dir * ((14. - 24. * u) * size);
                zone.along = side;
                zone.half = 12. * size;
                zone.radius = 0.8;
                zone.height = 0.78;
                emit(zone);
            }
            2 => {
                zone.p = self.bloom;
                zone.live -= self.beat as f32 * (self.warning + 0.48);
                zone.radius = 2.75 * size;
                zone.height = 1.2;
                if zone.live <= 0.28 {
                    emit(zone);
                }
            }
            3 => {
                // Pivot off-centre so there is always a safe side to cut to.
                zone.p += dir * (5. * size);
                zone.along = axis(self.heading + self.spin * (u - 0.28) * PI * 1.32);
                zone.half = 10. * size;
                zone.radius = 0.34;
                zone.height = 3.25;
                emit(zone);
            }
            4 => {
                // A ruptured manifold vents down two staggered rows.
                for i in 0..7 {
                    let n = i as f32;
                    zone.live = live - n * (self.duration - 0.72) / 6.;
                    if zone.live < -self.warning || zone.live > 0.72 {
                        continue;
                    }
                    let branch = if i % 2 == 0 { 1. } else { -1. };
                    zone.p = self.origin
                        + (dir * (n * 2.7) + side * (n.min(1.) * branch * self.spin * 1.9)) * size;
                    zone.radius = size * (1.85 + 0.21 * branch);
                    zone.height = 1.1;
                    emit(zone);
                }
            }
            _ => {
                // Counterweights swing a pair of lamps around the midway.
                let hub = self.origin + dir * (5.5 * size);
                for angle in [0., PI] {
                    let ray = axis(self.heading + angle + self.spin * (u - 0.17) * TAU);
                    zone.p = hub + ray * ((5.5 + det::sin(u * TAU * 2.)) * size);
                    zone.radius = 2.15 * size;
                    emit(zone);
                }
            }
        }
    }
}

pub fn hud(ui: &mut Ui, g: &Game) {
    let Some(show) = &g.incident.active else {
        return;
    };
    if g.phase != Phase::Power {
        return;
    }
    let id = g.map.id as usize;
    let color = COLORS[id];
    let a = (show.age * 6.).min(1.) * ((show.warning + show.duration - show.age) * 4.).min(1.);
    let label = ALERT[id];
    let w = label.len() as f32 * 10.78 + 34.;
    let x = 960. - w * 0.5;
    ui.rect(x, 113., w, 35., 0x050810, 0.84 * a);
    ui.text(960., 130., 22., label, 0, color, a, 0.5);
    let progress = if show.age < show.warning {
        show.age / show.warning
    } else {
        1. - (show.age - show.warning) / show.duration
    };
    ui.rect(x, 147., w * progress, 3., color, a);
}

fn tint(c: u32, a: f32) -> Mat {
    Mat::lit(c, 1.65).alpha(a.clamp(0., 0.98))
}

pub fn draw(m: &mut Mesh, g: &Game, t: f32) {
    let Some(show) = &g.incident.active else {
        return;
    };
    if g.phase != Phase::Power {
        return;
    }
    let id = g.map.id as usize;
    let color = COLORS[id];
    show.zones(id, |z| {
        if m.eye.distance_squared(z.p) > 55. * 55. {
            return;
        }
        let p = z.p + UP * 0.08;
        let live = z.live >= 0.;
        let charge = (1. + z.live / show.warning).clamp(0., 1.);
        let hot = if live {
            0.95
        } else {
            0.36 + charge * 0.3 + 0.13 * (t * 10.).sin()
        };
        let side = z.along.cross(UP);
        let edge = tint(color, hot);
        let white = tint(0xfff8e9, hot);
        if z.half > 0. {
            let run = z.along * z.half;
            let width = side * z.radius;
            m.quad(
                p - run - width,
                p + run - width,
                p + run + width,
                p - run + width,
                tint(color, 0.16 * hot),
            );
            for s in [-1., 1.] {
                let center = p + width * s;
                m.beam(center - run, center + run, 0.048, 0.048, edge);
            }
        } else {
            for i in 0..28 {
                let ray = |n: usize| axis(n as f32 * TAU / 28.) * z.radius;
                let a = ray(i);
                let b = ray(i + 1);
                m.tri(p, p + a, p + b, tint(color, hot * 0.13));
                m.quad(p + a, p + b, p + b * 0.95, p + a * 0.95, edge);
                if !live {
                    let r = charge * 0.94;
                    m.quad(
                        p + a * r,
                        p + b * r,
                        p + b * (r + 0.02),
                        p + a * (r + 0.02),
                        white,
                    );
                }
            }
        }
        m.light(p + UP, color, hot * 3., 4.);
        match id {
            0 => {
                let run = z.along * (17. * show.span + z.half);
                for sign in [-1., 1.] {
                    let rail = show.origin + UP * 0.08 + side * (sign * z.radius);
                    m.beam(rail - run, rail + run, 0.065, 0.065, edge);
                    for j in 0..10 {
                        let tie = show.origin + UP * 0.09 + run * (j as f32 / 5. - 0.9);
                        m.beam(
                            tie + z.along * (0.6 * show.spin) + side * sign,
                            tie,
                            0.07,
                            0.07,
                            edge,
                        );
                    }
                    let nose = p - z.along * (z.half * show.spin) + side * (sign * 1.06);
                    let lamp = nose + UP * 0.73;
                    m.glow(lamp, 1.4, 0xffecb0, 2.2 * hot);
                    m.beam(
                        lamp,
                        lamp - z.along * (5. * show.spin) - UP * 0.6,
                        0.18,
                        0.1,
                        tint(color, 0.19),
                    );
                    for j in 0..4 {
                        let a = p + side * (z.radius * sign) + z.along * (j as f32 * 1.3 - 2.5);
                        let b = a + z.along * 1.1;
                        m.quad(
                            a + UP,
                            b + UP,
                            b + UP * 2.1,
                            a + UP * 2.1,
                            tint(color, hot * 0.36),
                        );
                        m.beam(a + UP * 2.46, b + UP * 2.46, 0.08, 0.08, white);
                    }
                }
            }
            1 => {
                let crest = |u: f32| {
                    p + z.along * (u * z.half)
                        + UP * (0.72
                            + 0.16 * (u * 21. + t * 6.).sin()
                            + 0.1 * (u * 45. - t * 4.).sin())
                };
                for i in 0..44 {
                    let u = i as f32 / 22. - 1.;
                    let a = crest(u);
                    let b = crest(u + 1. / 22.);
                    m.quad(a.with_y(p.y), b.with_y(p.y), b, a, tint(color, 0.37));
                    m.quad(
                        a,
                        b,
                        b + side * 0.24 - UP * 0.1,
                        a + side * 0.24 - UP * 0.1,
                        white,
                    );
                    let f = (t * 1.7 + i as f32 * 0.618).fract();
                    m.glow(
                        a + UP * (f * (1. - f) * 2.) - side * f,
                        0.15,
                        0xbffffa,
                        1.5 - f,
                    );
                }
            }
            2 => {
                for i in 0..38 {
                    let n = i as f32;
                    let f = (n * 0.618 + t * 0.54).fract();
                    let ray = axis(n * 2.4 + t * show.spin * (1. + charge));
                    let a = p + ray * (z.radius * (1. - f * charge)) + UP * (1. - f) * 2.9;
                    let leaf = ray.cross(UP) * 0.13 + UP * (0.08 * (n + t * 5.).cos());
                    m.quad(
                        a - leaf,
                        a + ray * 0.05,
                        a + leaf,
                        a - ray * 0.05,
                        tint(if i % 3 == 0 { 0xffc7b4 } else { 0xff1949 }, 0.87),
                    );
                }
            }
            3 => {
                let run = z.along * z.half;
                m.quad(
                    p - run,
                    p + run,
                    p + run + UP * 3.25,
                    p - run + UP * 3.25,
                    tint(color, hot * 0.13),
                );
                for i in 0..4 {
                    let a = p + UP * ((i as f32 + (t * 1.65).fract()) * 0.8);
                    m.beam(a - run, a + run, 0.018, 0.018, edge);
                    m.glow(a + run * (t * 2. + i as f32).sin(), 0.36, color, 1.8);
                }
            }
            4 => {
                for i in 0..20 {
                    let n = i as f32;
                    let f = (t * 1.3 + n * 0.618).fract();
                    let a = p
                        + axis(n * 2.4) * (0.12 + f * 0.8)
                        + UP * (f * if live { 3.8 } else { charge });
                    m.glow(
                        a,
                        (0.25 + f * 0.7) * hot,
                        if i % 3 == 0 { 0xff560c } else { 0xffcf95 },
                        (1. - f) * hot,
                    );
                    m.tri(
                        a - m.right * 0.018,
                        a + m.right * 0.018,
                        a + UP * (0.23 * hot),
                        white,
                    );
                }
            }
            _ => {
                let lamp = show.origin + axis(show.heading) * (5.5 * show.span) + UP * 8.;
                m.glow(lamp, 1.45, color, 2.);
                for i in 0..18 {
                    let a = axis(i as f32 * TAU / 18. + t * show.spin) * z.radius;
                    let b = axis((i + 1) as f32 * TAU / 18. + t * show.spin) * z.radius;
                    let c = if i % 2 == 0 { color } else { 0x9b68ff };
                    m.tri(lamp, p + a, p + b, tint(c, hot * 0.085));
                    m.glow(p + a, 0.21, c, 1.55);
                    let f = (t * 0.4 + i as f32 * 0.618).fract();
                    let x = (p + a).lerp(lamp, f * 0.7);
                    m.tri(x, x + m.right * 0.075, x + UP * 0.1, tint(c, 0.8));
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn start(id: u8, seed: u64) -> Game {
        let mut g = Game::at(seed, id, false);
        let mut rng = g.rng;
        g.events.clear();
        tick(&mut g);
        assert!((18. ..=32.).contains(&g.incident.next));
        assert!(g.incident.active.is_none());
        g.time = g.incident.next;
        tick(&mut g);
        assert_eq!(g.events, [Event::District]);
        assert_eq!(rng.next_u32(), g.rng.next_u32());
        g
    }

    #[test]
    fn all_six_warn_before_striking_and_leave_a_cooldown() {
        for id in 0..6 {
            let mut g = start(id, 727);
            let hp = g.hp;
            let warning = g.incident.active.as_ref().unwrap().warning;
            assert!(warning >= 1.5);
            let mut hits = 0;
            let mut mesh = Mesh::default();
            for n in 1..660 {
                g.events.clear();
                g.invulnerable = 0.;
                g.time += DT;
                tick(&mut g);
                assert!(!g.events.contains(&Event::District));
                if n as f32 * DT < warning {
                    assert_eq!(g.hp, hp);
                }
                if n == 40 || n == 156 {
                    mesh.clear(g.pos + UP, Vec3::X, UP);
                    draw(&mut mesh, &g, g.time);
                    assert!((1..5000).contains(&mesh.trans.len()), "district {id}");
                    assert!(
                        mesh.trans
                            .iter()
                            .all(|v| v.pos.iter().all(|x| x.is_finite()))
                    );
                }
                hits += g
                    .events
                    .iter()
                    .filter(|e| matches!(e, Event::Hurt { .. }))
                    .count();
                if g.incident.active.is_none() {
                    break;
                }
            }
            assert_eq!(hits, 1, "stationary player in district {id}");
            assert_eq!(g.hp, hp - 8.);
            assert!(g.incident.next > g.time + 13.);
        }
    }

    #[test]
    fn seeded_replay_and_phase_change() {
        let mut g = start(2, 42);
        let replay = start(2, 42);
        assert_eq!(g.time, replay.time);
        assert_ne!(g.time, start(2, 43).time);
        for phase in [Phase::Boss, Phase::Exit, Phase::Upgrade, Phase::Dead] {
            g.incident = replay.incident.clone();
            g.phase = phase;
            g.events.clear();
            tick(&mut g);
            assert!(g.events.is_empty() && g.incident.active.is_none());
        }
    }

    #[test]
    fn shrine_retargets_between_blooms_and_reschedules() {
        let mut g = start(2, 53);
        let first = g.incident.active.as_ref().unwrap().clone();
        g.pos.x += 3.;
        g.slow = 1.;
        for _ in 0..240 {
            g.time += DT;
            tick(&mut g);
        }
        let show = g.incident.active.as_ref().unwrap();
        assert!((show.age - 1.).abs() < 0.001);
        assert_eq!(show.bloom, first.bloom);
        g.slow = 0.;
        let mut retargeted = false;
        for _ in 0..60 * 50 {
            g.time += DT;
            g.events.clear();
            tick(&mut g);
            if let Some(show) = &g.incident.active {
                if show.beat == 1 {
                    assert_eq!(show.bloom, ground(&g));
                    retargeted = true;
                }
                if g.events.contains(&Event::District) {
                    assert!(retargeted);
                    assert_eq!(g.incident.serial, 2);
                    assert_ne!(show.heading, first.heading);
                    return;
                }
            }
        }
        panic!("no second district warning");
    }

    #[test]
    fn tide_can_be_jumped_and_scan_can_be_dodged() {
        for id in [1, 3] {
            let mut g = start(id, 42);
            let hp = g.hp;
            if id == 1 {
                g.pos.y += 1.;
            } else {
                g.dash = 1.;
            }
            for _ in 0..500 {
                g.time += DT;
                tick(&mut g);
            }
            assert_eq!(g.hp, hp);
        }
    }
}
