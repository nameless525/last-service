//! Attack progress 0.7 is the release frame shared by animation and perfect
//! dodge. Only the first part of a windup tracks aim.
use crate::district::District;
use crate::game::{DT, Enemy, Event, Game, Hazard, Kiosk};
use sapphire_math::{Vec3, det};

mod hunters;
mod nightmares;
mod visitors;
pub(crate) use hunters::{finger_lane, hunter_lock, mine_point, wind_seconds};
pub(crate) use nightmares::storm_point;
pub(crate) use visitors::{charge_end, eye_contact, linen_ally, phone_lane, slam_end};

const GRAVITY: f32 = 24.;
const MAX_ALIVE: usize = 65;
const BRUTE: u8 = 2;
const SPIDER: u8 = 3;
const LEAPER: u8 = 4;
const SPITTER: u8 = 5;
const SCREAMER: u8 = 6;
const BULWARK: u8 = 7;
const BLOATER: u8 = 8;
const REAPER: u8 = 9;
const WARDEN: u8 = 10;
const MEDIC: u8 = 11;
const CRUSHER: u8 = 12;
const GHOST: u8 = 13;
const UNDERTOW: u8 = 14;
const WIDOW: u8 = 15;
const DIRECTOR: u8 = 16;
const FURNACE: u8 = 17;
const RINGMASTER: u8 = 18;
const HARRIER: u8 = 19;
const MANTIS: u8 = 20;
const MOURNER: u8 = 21;
const RAM: u8 = 22;
const MATRON: u8 = 23;
const BELLMAN: u8 = 24;
const SERAPH: u8 = 25;
const MAW: u8 = 26;
const PROCESSION: u8 = 27;
const HART: u8 = 28;
const LURE: u8 = 29;
const CHOIR: u8 = 30;
const HUSH: u8 = 31;
const MEDUSA: u8 = 32;
const CROOKED: u8 = 33;
const RAT_KING: u8 = 34;
const VESPER: u8 = 35;
const OSSUARY: u8 = 36;
const MUZZLE: u8 = 37;
const BISQUE: u8 = 38;
const AUNTIE: u8 = 39;
const BROOD: u8 = 40;
const TENANT: u8 = 41;
const PALL: u8 = 42;
const PELT: u8 = 43;
const SKIM: u8 = 44;
const KNELL: u8 = 45;
const SLICKER: u8 = 46;
const PORTER: u8 = 47;
const BAGGAGE: u8 = 48;
const BROCADE: u8 = 49;
const VOYEUR: u8 = 50;
const LINEN: u8 = 51;
const DRAIN: u8 = 52;
const LULLABY: u8 = 53;
const OPERATOR: u8 = 54;
const THRESHOLD: u8 = 55;
const HEIR: u8 = 56;

// Warning/Blast use effect IDs. Slots 14 and 15 are reserved for traps/drums.
const TRAP: u8 = 14;
const TIDE: u8 = 16;
const PETAL: u8 = 17;
const LASER: u8 = 18;
const FIRE: u8 = 19;
const CAROUSEL: u8 = 20;
const DIVE: u8 = 21;
const ECHO: u8 = 22;
const SHOCK: u8 = 23;
const HATCH: u8 = 24;
const SONAR: u8 = 25;
// A short red flare on the attacker, without a delayed ground hazard.
const HUNT: u8 = 28;
const ECLIPSE: u8 = 29;
const TONGUE: u8 = 30;
const SCREAM: u8 = 31;
const GRASP: u8 = 32;
const BITE: u8 = 33;
const HYMN: u8 = 34;
const REBUKE: u8 = 35;
const STORM: u8 = 36;
const RUSH: u8 = 37;
const SWARM: u8 = 38;

fn effect(kind: u8) -> u8 {
    match kind {
        UNDERTOW => TIDE,
        WIDOW => PETAL,
        DIRECTOR => LASER,
        FURNACE => FIRE,
        RINGMASTER => CAROUSEL,
        HARRIER => DIVE,
        MOURNER => ECHO,
        RAM => SHOCK,
        MATRON => HATCH,
        BELLMAN => SONAR,
        SERAPH => ECLIPSE,
        MAW => TONGUE,
        PROCESSION => SCREAM,
        HART => GRASP,
        LURE => BITE,
        CHOIR => HYMN,
        HUSH => REBUKE,
        MEDUSA => STORM,
        CROOKED => RUSH,
        RAT_KING => SWARM,
        VESPER..=HEIR => kind + 5,
        _ => kind,
    }
}
fn height(e: &Enemy) -> f32 {
    if matches!(e.kind, VESPER..=HEIR) {
        return [
            2.60, 2.75, 1.85, 2., 2.36, 1.8, 1.84, 2.42, 2.22, 0.74, 1.95, 2.46, 2.55, 1.87, 1.05,
            1.97, 1.95, 1.54, 1.68, 2.37, 2.38, 2.02,
        ][(e.kind - VESPER) as usize];
    }
    if e.kind == SERAPH {
        3.25
    } else if e.kind == MEDUSA {
        2.65
    } else if e.kind == HUSH {
        2.25
    } else if e.is_boss() || e.is_elite() || matches!(e.kind, HART | CHOIR | RAT_KING) {
        2.95
    } else {
        1.8
    }
}

fn flat(p: Vec3) -> Vec3 {
    Vec3::new(p.x, 0., p.z)
}
fn side(p: Vec3) -> Vec3 {
    Vec3::new(-p.z, 0., p.x)
}
fn yaw(p: Vec3) -> f32 {
    det::atan2(p.x, -p.z)
}
fn decay(value: &mut f32, dt: f32) {
    *value = (*value - dt).max(0.);
}

#[derive(Default)]
struct Hit {
    from: Vec3,
    damage: f32,
    drag: bool,
    tether: Option<u32>,
    drowsy: bool,
}
impl Hit {
    // Resolve simultaneous hits as one impact independent of spawn order.
    fn offer(&mut self, from: Vec3, damage: f32) {
        if damage > self.damage {
            *self = Self {
                from,
                damage,
                drag: false,
                tether: None,
                drowsy: false,
            };
        }
    }
}

fn warn(g: &mut Game, pos: Vec3, radius: f32, ttl: f32, kind: u8) {
    g.hazards.push(Hazard {
        pos,
        radius,
        ttl,
        life: ttl,
        kind,
    });
    g.events.push(Event::Warning { pos, kind });
}

fn hazards(g: &mut Game, dt: f32, hit: &mut Hit) {
    let player = g.pos;
    let mut active = std::mem::take(&mut g.hazards);
    let mut hatches = Vec::new();
    active.retain_mut(|h| {
        h.life -= dt;
        if h.kind == effect(OSSUARY) || h.kind == effect(BISQUE) {
            return hunters::hazard(g, h, hit);
        }
        if h.life > 0. {
            return true;
        }
        g.events.push(Event::Blast {
            pos: h.pos,
            kind: h.kind,
        });
        if h.kind == effect(HEIR) {
            visitors::ring(g, h, hit);
            return false;
        }
        let (damage, height) = match h.kind {
            BRUTE => (26., 1.05),
            SPITTER => (14., 0.9),
            BLOATER => (24., 2.15),
            WARDEN => (16., 3.4),
            TRAP => (18., 1.15),
            TIDE => (19., 1.32),
            PETAL => (20., 1.25),
            LASER => (16., 3.9),
            FIRE => (18., 1.12),
            CAROUSEL => (19., 2.65),
            DIVE => (15., 1.7),
            ECHO => (14., 1.55),
            SHOCK => (23., 1.27),
            HATCH => {
                hatches.push(h.pos);
                (14., 1.15)
            }
            SONAR => (18., 1.1),
            SCREAM => (16., 0.88),
            _ => return false,
        };
        let d = player - h.pos;
        if d.y.abs() < height
            && flat(d).length_squared() <= h.radius * h.radius
            && damage > hit.damage
            && g.map.clear(h.pos + Vec3::Y * 0.28, player + Vec3::Y * 0.65)
        {
            hit.offer(h.pos, damage);
            hit.drag = h.kind == TIDE;
        }
        false
    });
    g.hazards = active;
    for p in hatches {
        if !g.at_enemy_cap(MAX_ALIVE)
            && resolve(&g.map, &g.kiosks, p, 0.35).distance_squared(p) < 0.001
            && g.enemies
                .iter()
                .all(|e| e.dead > 0. || e.pos.distance_squared(p) > 0.5)
        {
            g.spawn(SPIDER, p);
            // A hatchling gives the player time to leave the burst radius.
            if let Some(e) = g
                .enemies
                .last_mut()
                .filter(|e| e.pos == p && e.kind == SPIDER)
            {
                e.cooldown = 0.6;
            }
        }
    }
    // Stagger the circuits so neighbouring traps rarely fire together.
    for i in 0..g.map.traps.len() {
        let pos = g.map.traps[i];
        let phase = (g.time + i as f32 * 2.431 + g.map.id as f32 * 0.63) % 6.4;
        if (1. ..1. + DT).contains(&phase) && pos.distance_squared(player) < 32. * 32. {
            warn(g, pos, 2.65, 1.18, TRAP);
        }
    }
}

fn kiosk_contacts(kiosks: &[Kiosk; 3], mut p: Vec3, r: f32) -> Vec3 {
    for k in kiosks {
        if p.y >= k.pos.y + 1.25 || p.y + 1.6 < k.pos.y {
            continue;
        }
        let diff = flat(p - k.pos);
        let min = r + 0.41;
        if diff.length_squared() < min * min {
            p += diff.try_normalize().unwrap_or(Vec3::X) * min - diff;
        }
    }
    p
}

fn resolve(map: &District, kiosks: &[Kiosk; 3], p: Vec3, r: f32) -> Vec3 {
    map.resolve(kiosk_contacts(kiosks, p, r), r)
}

fn actor_pos(g: &Game, e: &Enemy, p: Vec3) -> Vec3 {
    actor_contacts(&g.map, &g.kiosks, &g.barrels, e, p)
}

fn actor_contacts(
    map: &District,
    kiosks: &[Kiosk; 3],
    barrels: &[Vec3],
    e: &Enemy,
    mut p: Vec3,
) -> Vec3 {
    if matches!(e.kind, VESPER..=HEIR) {
        let gap = e.radius() + 0.41;
        for &base in barrels {
            let diff = flat(p - base);
            if p.y < base.y + 1.18 && p.y + height(e) > base.y && diff.length_squared() < gap * gap
            {
                p += diff.normalize_or(Vec3::X) * gap - diff;
            }
        }
        // A floor-hugging ray fits under a lower span than a standing rig.
        return map.resolve_tall(kiosk_contacts(kiosks, p, e.radius()), e.radius(), height(e));
    }
    let p = resolve(map, kiosks, p, e.radius());
    if height(e) > 1.8 {
        map.resolve_tall(p, e.radius(), height(e))
    } else {
        p
    }
}

fn vertical(e: &mut Enemy, map: &District, dt: f32) -> bool {
    let ground = map.floor(e.pos, e.radius() * 0.8);
    let airborne = e.vy != 0. || e.pos.y > ground + 0.02;
    if airborne {
        let ceiling = map.ceiling(e.pos, e.radius()) - height(e);
        e.pos.y += (e.vy - 0.5 * GRAVITY * dt) * dt;
        e.vy -= GRAVITY * dt;
        if e.pos.y > ceiling && e.vy > 0. {
            e.pos.y = ceiling.max(ground);
            e.vy = -0.1;
        }
        // Falling past the edge of a suspended platform can bring a tall
        // body alongside its underside after the horizontal collision pass.
        if e.vy < 0. {
            e.pos = map.resolve_tall(e.pos, e.radius(), height(e));
        }
    }
    if e.pos.y <= ground + 0.001 && e.vy <= 0. {
        e.pos.y = ground;
        e.vy = 0.;
        return airborne;
    }
    false
}

struct Strike {
    reach: f32,
    hit: f32,
    wind: f32,
    lunge: f32,
    damage: f32,
    wait: f32,
}
fn strike(e: &Enemy) -> Strike {
    let (reach, hit, wind, lunge, damage, wait) = match e.kind {
        1 => (2.35, 1.49, 0.36, 6.5, 11., 0.61),
        BRUTE => (5.25, 2.41, 0.84, 11.5, 29., 1.03),
        SPIDER => (1.85, 1.38, 0.32, 4.4, 10., 0.55),
        LEAPER => (1.8, 1.5, 0.44, 4., 14., 0.72),
        SPITTER | WARDEN => (1.42, 1.46, 0.55, 1.9, 9., 1.1),
        SCREAMER | MEDIC => (1.4, 1.45, 0.51, 2.3, 8., 0.94),
        BULWARK => (2.25, 1.88, 0.67, 4.8, 19., 0.94),
        REAPER => (2.74, 1.64, 0.38, 8., 15., 0.48),
        CRUSHER => (2.14, 1.92, 0.61, 4., 20., 0.84),
        GHOST => (2.3, 1.54, 0.47, 6.8, 16., 0.72),
        UNDERTOW => (4.6, 2.63, 0.7, 9.4, 24., 0.81),
        WIDOW => (4.9, 2.35, 0.55, 11.8, 21., 0.63),
        DIRECTOR => (3.6, 2.4, 0.55, 7.5, 19., 0.68),
        FURNACE => (4.2, 2.8, 0.79, 7.8, 28., 0.95),
        RINGMASTER => (4.3, 2.43, 0.62, 9.4, 21., 0.78),
        HARRIER => (1.9, 1.45, 0.4, 5.5, 11., 0.65),
        // The Hound plants its feet, then commits to one straight lane.
        // Close first so a well-timed dash can also earn a perfect dodge.
        MANTIS if e.bound => (2.35, 1.62, 0.56, 20., 13., 1.05),
        MANTIS => (3.35, 1.8, 0.39, 10.6, 13., 0.8),
        MOURNER => (2.82, 1.73, 0.49, 8.3, 15., 0.69),
        RAM => (4.2, 2.35, 0.59, 9.7, 23., 0.76),
        MATRON => (3.65, 2.51, 0.71, 7.1, 20., 0.79),
        BELLMAN => (3.74, 2.42, 0.69, 7.9, 21., 0.82),
        _ => (1.46, 1.62, 0.52, 2.1, 13., 0.76),
    };
    Strike {
        reach,
        hit,
        wind,
        lunge,
        damage,
        wait,
    }
}

fn clear(map: &District, a: Vec3, b: Vec3) -> bool {
    map.clear(a + Vec3::Y * 0.84, b + Vec3::Y * 0.84)
}

fn surface(map: &District, p: Vec3) -> Vec3 {
    Vec3::new(p.x, map.floor(p, 0.05), p.z)
}

fn prediction(g: &Game, e: &Enemy, lead: f32) -> Vec3 {
    let movement = flat(g.pos - e.aim);
    // Ignore spawn discontinuities, teleportation and dashes.
    if movement.length_squared() > 0.2 * 0.2 {
        return g.pos;
    }
    let projected = g.pos + movement * (lead / DT);
    if clear(&g.map, g.pos, projected)
        && g.map.resolve(projected, 0.16).distance_squared(projected) < 0.001
    {
        projected
    } else {
        g.pos
    }
}

fn begin_special(g: &mut Game, e: &mut Enemy, dist: f32) -> bool {
    if e.special > 0. && e.kind != BLOATER {
        return false;
    }
    let dy = g.pos.y - e.pos.y;
    let valid = match e.kind {
        BRUTE => dist < 18. && dy.abs() < 1.3,
        LEAPER => (3.0..12.8).contains(&dist) && (-4.0..=5.5).contains(&dy),
        SPITTER => (3.0..=23.).contains(&dist),
        SCREAMER => dist < 21. && !g.at_enemy_cap(MAX_ALIVE),
        BLOATER => dist < 2.45 && dy.abs() < 1.5,
        WARDEN => (3.0..=27.).contains(&dist),
        MEDIC => g.enemies.iter().any(|f| {
            f.dead == 0.
                && f.id != e.id
                && f.hp < f.max_hp - 1.
                && f.pos.distance_squared(e.pos) < 81.
        }),
        CRUSHER => (3.4..13.).contains(&dist) && dy.abs() < 0.85,
        GHOST => dist > 5.5 && dist < 36.,
        UNDERTOW => dist < 26.,
        WIDOW => dist < 17. && dy.abs() < 4.,
        DIRECTOR | BELLMAN => dist < 28.,
        FURNACE => (3.0..19.).contains(&dist) && dy.abs() < 1.2,
        RINGMASTER | MOURNER => (3.0..32.).contains(&dist),
        HARRIER => dist < 12.5 && (-9.5..1.).contains(&dy),
        RAM => (3.0..15.).contains(&dist) && dy.abs() < 1.,
        MATRON => dist < 18.,
        _ => false,
    };
    if !valid {
        return false;
    }
    if !matches!(
        e.kind,
        GHOST | MEDIC | SCREAMER | LEAPER | RINGMASTER | MOURNER
    ) && !clear(&g.map, e.pos, g.pos)
    {
        return false;
    }
    e.target = surface(&g.map, prediction(g, e, 0.37));
    if matches!(e.kind, GHOST | RINGMASTER | MOURNER) {
        let back = Vec3::new(-det::sin(g.yaw), 0., det::cos(g.yaw));
        let flank = if e.id.is_multiple_of(2) { 1. } else { -1. };
        let Some(spot) = [back, side(back) * flank, -side(back) * flank, -back]
            .into_iter()
            .map(|d| {
                surface(
                    &g.map,
                    g.pos + d * if e.kind == RINGMASTER { 5.8 } else { 3.65 },
                )
            })
            .find(|&p| {
                (p.y - g.pos.y).abs() < 2.5
                    && g.map
                        .resolve_tall(p, e.radius(), height(e))
                        .distance_squared(p)
                        < 0.001
                    && clear(&g.map, p, g.pos)
            })
        else {
            return false;
        };
        e.target = spot;
    }
    // Announce offscreen ambushes at their destination, other casts at source.
    let pos = if matches!(
        e.kind,
        GHOST | LEAPER | MOURNER | RINGMASTER | HARRIER | WIDOW
    ) {
        e.target
    } else {
        e.pos
    };
    g.events.push(Event::Warning {
        pos,
        kind: effect(e.kind),
    });
    true
}

fn summon(g: &mut Game, e: &Enemy) {
    let count = if g.threat >= 3. { 3 } else { 2 };
    let mut spawned = 0;
    for i in 0..8 {
        if spawned == count || g.at_enemy_cap(MAX_ALIVE) {
            break;
        }
        let angle = e.yaw + i as f32 * 2.4;
        let spot = surface(
            &g.map,
            e.pos + Vec3::new(det::sin(angle), 0., det::cos(angle)) * 2.8,
        );
        if (spot.y - e.pos.y).abs() < 1.
            && spot.distance(g.pos) > 3.5
            && g.map.resolve(spot, 0.4).distance_squared(spot) < 0.001
            && g.enemies
                .iter()
                .all(|f| f.dead > 0. || f.pos.distance_squared(spot) > 0.9)
        {
            g.spawn(
                if spawned == 0 {
                    1
                } else if g.threat >= 2. {
                    SPIDER
                } else {
                    0
                },
                spot,
            );
            spawned += 1;
        }
    }
}

fn radial(angle: f32) -> Vec3 {
    Vec3::new(det::cos(angle), 0., det::sin(angle))
}

// Place each marker on the same level as the cast. A row broken by a wall
// deliberately leaves a safe pocket rather than reaching through it.
fn mark(g: &mut Game, center: Vec3, offset: Vec3, r: f32, delay: f32, kind: u8) {
    let p = surface(&g.map, center + offset);
    if (p.y - center.y).abs() < 0.85
        && g.map.resolve(p, 0.04).distance_squared(p) < 0.001
        && clear(&g.map, center, p)
    {
        warn(g, p, r, delay, kind);
    }
}

fn jump_to(e: &mut Enemy, flight: f32) {
    let d = e.target - e.pos;
    e.heading = flat(d) / flight;
    e.vy = d.y / flight + 0.5 * GRAVITY * flight;
}

fn blink(g: &mut Game, e: &mut Enemy) {
    e.pos = e.target;
    e.push = Vec3::ZERO;
    e.yaw = yaw(g.pos - e.pos);
    g.events.push(Event::Blast {
        pos: e.pos,
        kind: effect(e.kind),
    });
}

fn signature(g: &mut Game, e: &mut Enemy, enraged: bool) -> f32 {
    use std::f32::consts::TAU;
    let center = e.target;
    let forward = e.heading;
    let across = side(forward);
    let spin = if e.stage.is_multiple_of(2) { 1. } else { -1. };
    let phase = e.stage as f32 * 1.2;
    e.stage = e.stage.wrapping_add(1);
    match e.kind {
        UNDERTOW => {
            // Two crossing breakers. Their travel order reverses on alternate casts.
            for i in -2..=2 {
                let lane = i as f32 * spin;
                mark(
                    g,
                    center,
                    across * (lane * 2.8),
                    1.92,
                    0.99 + lane * 0.14,
                    TIDE,
                );
                mark(
                    g,
                    center,
                    forward * (lane * 2.8),
                    1.84,
                    1.62 - lane * 0.13,
                    TIDE,
                );
            }
            if enraged {
                mark(g, center, -forward * 2.6, 3.1, 2.12, TIDE);
            }
            5.7
        }
        WIDOW => {
            jump_to(e, 0.91);
            warn(g, center, 2.8, 0.91, PETAL);
            let n = if enraged { 8 } else { 5 };
            for i in 0..n {
                let arm = radial(phase + spin * TAU * i as f32 / n as f32);
                mark(
                    g,
                    center,
                    arm * (3.25 + 0.35 * i as f32),
                    1.76,
                    1.09 + 0.13 * i as f32,
                    PETAL,
                );
            }
            4.85
        }
        DIRECTOR => {
            // The Director takes health from nearby followers. Clearing the
            // escort denies healing. The draw never kills or steals a frag.
            let mut remaining = (e.max_hp - e.hp).min(62.);
            for f in &mut g.enemies {
                if remaining <= 0. {
                    break;
                }
                if f.dead == 0.
                    && !f.is_boss()
                    && !f.is_elite()
                    && f.hp > 1.
                    && f.pos.distance_squared(e.pos) < 144.
                    && clear(&g.map, e.pos, f.pos)
                {
                    let drain = (f.hp - 1.).min(21.).min(remaining);
                    f.hp -= drain;
                    f.hurt = 0.8;
                    e.hp += drain;
                    remaining -= drain;
                    g.events.push(Event::Blast {
                        pos: f.pos,
                        kind: LASER,
                    });
                }
            }
            let axis = radial(phase);
            for i in -2..=2 {
                mark(g, center, axis * (2.45 * i as f32), 1.52, 0.82, LASER);
                mark(g, center, side(axis) * (2.45 * i as f32), 1.52, 1.43, LASER);
            }
            if enraged {
                for i in 0..4 {
                    mark(
                        g,
                        center,
                        radial(phase + TAU * (i as f32 + 0.5) / 4.) * 3.45,
                        1.58,
                        1.95,
                        LASER,
                    );
                }
            }
            5.45
        }
        FURNACE | RAM => {
            g.events.push(Event::Blast {
                pos: e.pos,
                kind: effect(e.kind),
            });
            if e.kind == RAM { 4.9 } else { 4.15 }
        }
        RINGMASTER => {
            blink(g, e);
            let pivot = surface(&g.map, prediction(g, e, 0.25));
            let n = if enraged { 9 } else { 7 };
            // One missing seat is a guaranteed escape route through each ring.
            for row in 0..2 {
                for i in 1..n {
                    let spoke = phase + spin * (TAU * i as f32 / n as f32 + row as f32 * 0.49);
                    mark(
                        g,
                        pivot,
                        radial(spoke) * (6. - row as f32 * 2.95),
                        if row == 0 { 2.26 } else { 1.47 },
                        0.84 + row as f32 * 0.45,
                        CAROUSEL,
                    );
                }
            }
            warn(g, pivot, 2.45, 1.84, CAROUSEL);
            5.75
        }
        HARRIER => {
            warn(g, center, 2.23, 0.68, DIVE);
            e.heading = (center - e.pos) / 0.68;
            4.1
        }
        MOURNER => {
            let shadow = surface(&g.map, g.pos);
            blink(g, e);
            warn(g, shadow, 2.5, 0.85, ECHO);
            mark(
                g,
                shadow,
                flat(prediction(g, e, 0.57) - shadow),
                2.3,
                1.5,
                ECHO,
            );
            5.35
        }
        MATRON => {
            for i in 0..3 {
                let nest = if e.bound {
                    // The first egg cuts off a runner. The next two leave
                    // gaps either side of it to escape through.
                    match i {
                        0 => forward,
                        1 => -forward * 0.5 + across * (spin * 0.866),
                        _ => -forward * 0.5 - across * (spin * 0.866),
                    }
                } else {
                    radial(phase + TAU * i as f32 / 3.)
                };
                mark(g, center, nest * 3.55, 2.05, 1.02 + i as f32 * 0.24, HATCH);
            }
            8.2
        }
        BELLMAN => {
            warn(g, center, 2.1, 0.76, SONAR);
            for row in 1..=2 {
                let n = row * 5;
                for i in 0..n {
                    let ray = radial(phase + spin * TAU * i as f32 / n as f32);
                    mark(
                        g,
                        center,
                        ray * 3.09 * row as f32,
                        1.85,
                        0.76 + 0.48 * row as f32,
                        SONAR,
                    );
                }
            }
            6.5
        }
        _ => 0.,
    }
}

fn release(g: &mut Game, e: &mut Enemy, rage: f32) {
    let pos = e.pos;
    let kind = e.kind;
    let haste = 1. + 0.04 * (g.threat - 1.).clamp(0., 6.);
    e.special = match kind {
        BRUTE => {
            warn(g, pos, 4.55, 0.63, kind);
            // The stomp travels down the track in front of the Brute. When
            // enraged he also sweeps a parallel lane on alternating sides.
            if flat(e.target - pos).length() > 4.3 {
                let wing = side(e.heading)
                    * if e.stage.is_multiple_of(2) {
                        3.25
                    } else {
                        -3.25
                    };
                for segment in 1..=5 {
                    let offset = e.heading * (3.55 * segment as f32);
                    let ttl = 0.63 + segment as f32 * 0.14;
                    mark(g, pos, offset, 2.18, ttl, kind);
                    if rage > 1. {
                        mark(g, pos, offset + wing, 1.95, ttl + 0.25, kind);
                    }
                }
                e.stage = e.stage.wrapping_add(1);
            } else if rage > 1. {
                warn(g, e.target, 3.5, 1.08, kind);
            }
            5.8 / rage
        }
        LEAPER => {
            jump_to(e, 0.82);
            3.55
        }
        SPITTER => {
            warn(g, e.target, 3.05, 0.91, kind);
            3.8
        }
        SCREAMER => {
            g.events.push(Event::Blast { pos, kind });
            summon(g, e);
            9.8
        }
        BLOATER => {
            let blast = Vec3::Y - e.heading;
            crate::ragdoll::launch(e, 0, 5, pos + Vec3::Y, blast, 0);
            e.hp = 0.;
            e.attack = 0.;
            warn(g, pos, 3.65, 0.54, kind);
            0.
        }
        WARDEN => {
            let cross = side(e.heading) * 2.25;
            for (offset, ttl) in [(0., 0.62), (-1., 0.83), (1., 1.04)] {
                let point = e.target + cross * offset;
                if g.map.resolve(point, 0.05).distance_squared(point) < 0.001 {
                    warn(g, surface(&g.map, point), 1.47, ttl, kind);
                }
            }
            4.6
        }
        MEDIC => {
            for f in &mut g.enemies {
                if f.dead == 0.
                    && f.id != e.id
                    && f.pos.distance_squared(pos) < 81.
                    && clear(&g.map, pos, f.pos)
                {
                    f.hp = (f.hp + (f.max_hp * 0.23).min(34.)).min(f.max_hp);
                    f.limp = 0.;
                }
            }
            g.events.push(Event::Blast { pos, kind });
            5.9
        }
        CRUSHER => {
            g.events.push(Event::Blast { pos, kind });
            4.95
        }
        GHOST => {
            blink(g, e);
            6.35
        }
        _ => signature(g, e, rage > 1.) / rage,
    } / haste;
}

fn attack(g: &mut Game, e: &mut Enemy, dt: f32, hit: &mut Hit, rage: f32) {
    let special = e.casting;
    let kind = e.kind;
    let previous = e.attack;
    let s = strike(e);
    let pounce = e.bound && kind == MANTIS;
    let wind = if special {
        match kind {
            BRUTE => 0.72,
            LEAPER => 0.45,
            BLOATER => 0.26,
            SCREAMER => 0.94,
            MEDIC => 0.8,
            CRUSHER => 0.74,
            GHOST => 0.67,
            UNDERTOW | BELLMAN => 0.68,
            WIDOW => 0.59,
            DIRECTOR | MATRON => 0.81,
            FURNACE | RAM => 0.78,
            RINGMASTER | MOURNER => 0.63,
            HARRIER => 0.51,
            _ => 0.53,
        }
    } else {
        s.wind
    };
    let recovery = match (special, kind) {
        (true, LEAPER | WIDOW) => 1.23,
        (true, HARRIER) => 0.96,
        (true, FURNACE) => 1.21,
        (true, RAM) if e.bound => 1.26,
        (true, RAM) => 1.08,
        (false, MANTIS) if pounce => 0.74,
        (true, CRUSHER) => 0.98,
        (_, BRUTE | UNDERTOW..=RINGMASTER | RAM..=BELLMAN) => 0.52,
        _ => 0.36,
    };
    if e.attack < 0.7 {
        // Marked enemies give up tracking early. The remaining windup is
        // enough to sidestep, even at close range.
        if e.attack < if e.bound { 0.29 } else { 0.43 } {
            let lead = match kind {
                MANTIS if pounce => 0.59,
                RAM if e.bound && special => 0.78,
                MATRON | BELLMAN if e.bound && special => 1.28,
                RAM | MATRON | BELLMAN if e.bound => 0.42,
                RAM | CRUSHER | FURNACE => 0.41,
                WARDEN | SPITTER | DIRECTOR | UNDERTOW | BELLMAN | MATRON => 0.54,
                BRUTE if special => 0.5,
                1 | MANTIS | REAPER | BRUTE => 0.13,
                _ => 0.,
            };
            let p = if lead > 0. {
                prediction(g, e, lead)
            } else {
                g.pos
            };
            e.heading = flat(p - e.pos).normalize_or_zero();
            e.yaw = yaw(e.heading);
            if pounce {
                e.target = p;
            }
            if special
                && matches!(
                    kind,
                    SPITTER | WARDEN | BRUTE | DIRECTOR | UNDERTOW | BELLMAN | MATRON
                )
            {
                e.target = surface(&g.map, p);
            }
        }
        e.attack += dt * 0.7 * rage / wind;
        if e.attack >= 0.7 && special {
            release(g, e, rage);
        }
    } else {
        e.attack += dt * 0.3 / recovery;
    }
    if e.attack >= 0.7 {
        if special && matches!(kind, LEAPER | WIDOW) && e.vy != 0. {
            e.pos += e.heading * dt;
        } else if special && kind == HARRIER {
            let delta = e.target - e.pos;
            let step = delta.clamp_length_max(e.heading.length() * dt);
            e.vy = step.y / dt;
            e.pos += step;
        } else if e.attack < 0.93 && (!special || matches!(kind, CRUSHER | FURNACE | RAM)) {
            let charge = special;
            let dist = flat(g.pos - e.pos).length();
            let step = if charge {
                dt * match kind {
                    FURNACE => 21.5,
                    RAM if e.bound => 20.5,
                    RAM => 19.,
                    _ => 17.5,
                }
            } else if pounce {
                // Travel past the locked point on a miss. Never steer or
                // extend the lunge if the player dashes out of the lane.
                let remaining = (e.target - e.pos).dot(e.heading) + 3.4;
                if remaining <= 0. {
                    e.attack = 0.94;
                    return;
                }
                (s.lunge * dt).min(remaining)
            } else {
                (s.lunge * dt).min((dist - e.radius() - 0.28).max(0.))
            };
            let next = actor_pos(g, e, e.pos + e.heading * step);
            if charge
                && kind == FURNACE
                && g.hazards
                    .iter()
                    .rev()
                    .all(|h| h.kind != FIRE || h.pos.distance_squared(next) > 2.3 * 2.3)
            {
                warn(
                    g,
                    surface(&g.map, next),
                    if rage > 1. { 2.5 } else { 1.95 },
                    0.76,
                    FIRE,
                );
            }
            if (charge || pounce) && step > 0. && (next - e.pos).dot(e.heading) < step * 0.52 {
                // A missed charge into masonry leaves a long opening.
                e.attack = 0.96;
                e.cooldown = 1.35;
                if charge {
                    g.events.push(Event::Blast {
                        pos: next,
                        kind: effect(kind),
                    });
                }
                if kind == RAM {
                    warn(g, next, 3.55, 0.7, SHOCK);
                }
                e.pos = next;
                return;
            }
            e.pos = next;
            let d = g.pos - e.pos;
            if d.y.abs()
                < if e.is_boss() || e.is_elite() {
                    1.95
                } else {
                    1.22
                }
                && flat(d).length() < if charge { e.radius() + 1.16 } else { s.hit }
                && flat(d).dot(e.heading) > -0.12
                && clear(&g.map, e.pos, g.pos)
            {
                hit.offer(e.pos, if charge { 25. } else { s.damage });
                e.attack = 0.94;
            }
        }
    }
    if special && kind == RAM && previous < 0.93 && e.attack >= 0.93 {
        warn(g, e.pos, 3.55, 0.83, SHOCK);
    }
    if e.attack >= 1. {
        e.attack = 0.;
        e.cooldown = e.cooldown.max(if special { 0.38 } else { s.wait / rage });
        if kind == MANTIS {
            e.stage ^= 1;
            if e.stage == 1 && (!e.bound || e.cooldown <= s.wait) {
                e.cooldown = if e.bound { 0.42 } else { 0.21 };
                e.push = side(e.heading) * if e.id.is_multiple_of(2) { 9. } else { -9. };
            }
        }
        e.casting = false;
    }
}

fn climb(e: &mut Enemy, dt: f32, pace: f32) {
    let rate = match e.kind {
        MANTIS => 16.2,
        RAM..=BELLMAN if e.bound => 10.2,
        SPIDER | MAW | CROOKED => 13.8,
        AUNTIE | PELT | SKIM | MUZZLE | SLICKER | BAGGAGE | BROCADE => 11.6,
        OSSUARY | BISQUE | BROOD | TENANT | PALL | KNELL | PORTER | VOYEUR..=HEIR => 7.7,
        PROCESSION | HART | HUSH => 8.2,
        LURE | RAT_KING => 6.7,
        MOURNER | WIDOW | RINGMASTER => 11.2,
        1 | LEAPER | REAPER => 8.8,
        BRUTE | CRUSHER | UNDERTOW..=FURNACE | RAM..=BELLMAN => 6.65,
        _ => 4.45,
    };
    let step = rate * dt * pace;
    e.pos.y = (e.pos.y + step).min(e.target.y);
    if e.pos.y >= e.target.y {
        // Carry over the lip without snapping a body width in one frame.
        // Release a blocked mantle if another solid occupies the landing.
        let across = e.target - e.pos;
        e.pos += across.clamp_length_max(step);
        if across.length_squared() <= step * step {
            e.climb = 0.;
        } else {
            decay(&mut e.climb, dt * 3.);
        }
    }
}

// When under a walkable span, aim for its closest free edge before climbing.
fn escape_span(g: &Game, e: &Enemy) -> Option<Vec3> {
    if g.pos.y <= e.pos.y + 0.5 {
        return None;
    }
    let mut best = f32::INFINITY;
    let mut exit = None;
    for b in g.map.near_extras(e.pos) {
        if b.bottom < e.pos.y || g.pos.y + 0.1 < b.h || !b.contains(e.pos, e.radius() + 0.01) {
            continue;
        }
        let delta = e.pos - Vec3::new(b.x, 0., b.z);
        for (n, half) in [
            (Vec3::X, b.w * 0.5),
            (-Vec3::X, b.w * 0.5),
            (Vec3::Z, b.d * 0.5),
            (-Vec3::Z, b.d * 0.5),
        ] {
            let gap = half + e.radius() + 0.12 - delta.dot(n);
            if gap < best && clear(&g.map, e.pos, e.pos + n * gap) {
                best = gap;
                exit = Some(n);
            }
        }
    }
    exit
}

fn fly(g: &Game, e: &mut Enemy, dt: f32, pace: f32) {
    let to = flat(g.pos - e.pos);
    let dist = to.length();
    let dir = to.try_normalize().unwrap_or(Vec3::X);
    let phase = g.time * 2.35 + (e.id % 359) as f32;
    let orbit = side(dir) * if e.id.is_multiple_of(2) { 1. } else { -1. };
    let mut step = if e.kind == VESPER {
        dir * ((dist - 10.) * 0.32).clamp(-1., 1.) + orbit * (0.83 * det::sin(phase * 0.59))
    } else if e.kind == SERAPH {
        dir * ((dist - 7.5) * 0.38).clamp(-1., 1.) + orbit * (0.82 - (dist * 0.04).min(0.58))
    } else if e.kind == MEDUSA {
        dir * ((dist - 10.) * 0.29).clamp(-1., 1.) - orbit * 0.56
    } else if e.kind == CHOIR {
        dir * ((dist - 8.5) * 0.44).clamp(-1., 1.) + orbit * (0.52 * det::sin(phase * 0.6))
    } else if dist > 9. {
        dir + orbit * 0.17 * det::sin(phase)
    } else {
        dir * ((dist - 5.) * 0.33).clamp(-1., 1.) + orbit * 0.69
    };
    let mut altitude = if e.kind == VESPER {
        g.pos.y + 3.6 + 1.15 * det::sin(phase * 0.94)
    } else if e.kind == CHOIR {
        g.pos.y + 1.35 + 0.54 * det::sin(phase)
    } else if e.kind == MEDUSA {
        g.pos.y + 4.6 + 0.78 * det::sin(phase * 0.83)
    } else if e.kind == SERAPH {
        g.pos.y + 3.2 + 1.4 * det::sin(phase * 0.61)
    } else {
        g.pos.y + 3.35 + 0.52 * det::sin(phase)
    };
    if let Some(exit) = escape_span(g, e) {
        step = exit;
    } else {
        let probe = e.pos + step * 1.25;
        let roof = g.map.floor(probe.with_y(95.), e.radius());
        if roof > e.pos.y
            && (g.pos.y >= roof
                || g.map.ceiling(probe, e.radius()) < height(e) + e.pos.y
                || g.map.ceiling(probe, e.radius()).is_infinite())
        {
            altitude = altitude.max(roof + 1.5);
        }
    }
    altitude_step(g, e, dt, altitude);
    e.pos += step.normalize_or_zero() * e.pace() * pace * dt;
    e.yaw = det::turn_towards(e.yaw, yaw(dir), dt * 9.);
}

fn altitude_step(g: &Game, e: &mut Enemy, dt: f32, altitude: f32) {
    let ceiling = g.map.ceiling(e.pos, e.radius()) - height(e) - 0.08;
    let floor = g.map.floor(e.pos, e.radius() * 0.8);
    let desired = ((altitude.min(ceiling) - e.pos.y) * 3.5).clamp(-9., 11.);
    e.vy += (desired - e.vy).clamp(-dt * 34., dt * 34.);
    e.pos.y = (e.pos.y + e.vy * dt).min(ceiling).max(floor);
}

// Fade out the stare at the edge of the player's view. The view axis
// points from the player to the enemy, opposite dir.
fn attention(g: &Game, dir: Vec3) -> f32 {
    let facing = (dir.z * det::cos(g.yaw) - dir.x * det::sin(g.yaw)) * det::cos(g.pitch);
    ((facing - 0.73) / 0.2).clamp(0., 1.)
}

fn hunt(g: &Game, e: &Enemy, dist: f32, dir: Vec3, flank: f32) -> (Vec3, f32) {
    // A moving target draws the hunter out of its circling approach. Lead
    // more at range, but close on the body itself in the final few metres.
    let lead = ((dist - 2.5) * 0.094).clamp(0., 0.94);
    let intercept = flat(prediction(g, e, lead) - e.pos)
        .try_normalize()
        .unwrap_or(dir);
    let flight = (flat(g.pos - e.aim).length() / (8.6 * DT)).min(1.);
    let stalk = attention(g, dir) * ((dist - 3.) * 0.31).clamp(0., 1.) * (1. - flight);
    let (speed, arc) = match e.kind {
        MANTIS => (9.5 + 1.6 * flight - 4.8 * stalk, 0.84),
        RAM => (6.3 + 3.85 * flight, 0.),
        MATRON => (5.2 + 4.5 * flight, 0.49),
        _ => (5.7 + 4.1 * flight, -0.56),
    };
    let course = (intercept + side(dir) * (flank * arc * stalk)).normalize_or_zero();
    (course, speed)
}

fn pursue(g: &Game, e: &mut Enemy, dt: f32, pace: f32) {
    if matches!(e.kind, HARRIER | SERAPH | CHOIR | MEDUSA | VESPER) {
        return fly(g, e, dt, pace);
    }
    let r = e.radius();
    let d = g.pos - e.pos;
    let dist = flat(d).length();
    let dir = flat(d).normalize_or_zero();
    let flank = if e.id.is_multiple_of(2) { 1. } else { -1. };
    let on_roof = e.pos.y > 0.05;
    let scale = matches!(e.kind, SPIDER | MANTIS | MOURNER | WIDOW | MAW | CROOKED)
        || on_roof
        || d.y > 0.65 && dist < 29.;
    let visible = dist < 24. && clear(&g.map, e.pos, g.pos);
    let mut step = if scale || visible {
        dir
    } else {
        flat(g.map.route(e.pos, g.pos, r))
            .try_normalize()
            .unwrap_or(dir)
    };
    let mut speed = e.pace() * pace;
    if dist > 16.
        && (e.is_boss()
            || e.is_elite()
            || matches!(
                e.kind,
                1 | SPIDER | REAPER | MANTIS | MOURNER | MAW | PROCESSION
            ))
    {
        speed *= 1.28;
    }
    if matches!(e.kind, VESPER..=HEIR) && visible && d.y.abs() < 0.8 {
        (step, speed) = hunters::pursuit(g, e, dir, dist, flank, speed);
    } else if e.kind == CROOKED && visible {
        let beat = g.time * 8.2 + (e.id % 57) as f32;
        step = (dir + side(dir) * (0.56 * det::sin(beat))).normalize_or_zero();
        speed *= 1.16 + 0.45 * det::sin(beat * 2.);
    } else if matches!(e.kind, HUSH | RAT_KING) && visible && e.vy == 0. && d.y.abs() < 0.75 {
        let range = if e.kind == HUSH { 8.5 } else { 6. };
        step = (dir * ((dist - range) * 0.4).clamp(-1., 1.) + side(dir) * flank * 0.48)
            .normalize_or_zero();
    } else if e.kind == HART && visible && e.vy == 0. && d.y.abs() < 1.35 {
        // Circle the mark at a gallop, turning away from a close pursuer.
        step = (dir * ((dist - 9.) * 0.33).clamp(-1., 1.) + side(dir) * (flank * 0.76))
            .normalize_or_zero();
        speed *= 1.1 + 0.22 * det::sin(e.stride);
    } else if e.kind == LURE && visible {
        // Short, heavy bounds. Keep facing the prey between inhalations.
        let beat = det::sin(g.time * 7.3 + (e.id % 57) as f32);
        speed *= 1.12 + 0.78 * beat;
    } else if e.kind == MAW && visible {
        let beat = g.time * 6.2 + (e.id % 57) as f32;
        // Change flanks in quick bursts, with the mouth always facing prey.
        step = (dir * ((dist - 5.) * 0.44).clamp(-1., 1.) + side(dir) * (0.94 * det::sin(beat)))
            .clamp_length_max(1.);
        speed *= 1.28 + 0.33 * det::sin(beat * 2.);
    } else if e.kind == PROCESSION && visible {
        let wave = det::sin(g.time * 3.9 + (e.id % 71) as f32);
        step = (dir + side(dir) * (wave * 0.45)).normalize_or_zero();
    } else if e.bound {
        // Keep wounds and slow motion effective. At high threat, retain a
        // readable top speed and leave the windup duration unchanged.
        let chase = if visible && d.y.abs() < 1.35 {
            let (course, speed) = hunt(g, e, dist, dir, flank);
            step = course;
            speed
        } else if e.kind == MANTIS {
            10.6
        } else {
            9.2
        };
        speed = chase * pace.min(1.09);
    } else if visible && d.y.abs() < 1.35 {
        let tangent = side(dir) * flank;
        let intercept = if matches!(e.kind, 1 | REAPER | MANTIS | WIDOW) {
            flat(prediction(g, e, (dist * 0.07).min(0.8)) - e.pos).normalize_or_zero()
        } else {
            dir
        };
        match e.kind {
            // A ghost caught in the player's gaze stops before blinking.
            // Look away and it sprints toward the player's blind side.
            GHOST if dist > 5.5 => {
                let seen = attention(g, dir);
                let stop = if e.special > 0. {
                    ((0.89 - e.special) * 2.8).clamp(0., 1.)
                } else {
                    0.
                };
                step = (dir + tangent * (0.56 * (1. - seen))).normalize_or_zero();
                speed *= 1. + 0.92 * (1. - seen) - stop * seen;
            }
            // Staggered walkers break formation. One stops to stare while
            // its neighbours pass, then lurches back into the front rank.
            0 if (3.5..14.).contains(&dist) && e.hurt == 0. => {
                let t = (g.time + (e.id % 620) as f32 * 0.01) % 6.2;
                if t < 1.65 {
                    let stop = (t * 6.).min(1.) * ((0.75 - t) * 6.).clamp(0., 1.);
                    let rush = ((t - 0.6) * 4.).clamp(0., 1.) * ((1.65 - t) * 3.).min(1.);
                    speed *= 1. - stop + 1.08 * rush;
                }
            }
            MANTIS => {
                let sweep = det::sin(g.time * 6. + (e.id % 91) as f32);
                step = (intercept + tangent * sweep * 0.67).normalize_or_zero();
                speed *= if dist < 7. { 1.45 } else { 1.24 };
            }
            WIDOW => {
                step = (intercept + tangent * 0.37).normalize_or_zero();
                speed *= 1.26;
            }
            MOURNER if dist > 4. => {
                let back = Vec3::new(-det::sin(g.yaw), 0., det::cos(g.yaw));
                step = (flat(d) + back * 3.2).normalize_or_zero();
                speed *= if dir.dot(back) < 0. { 1.65 } else { 1.16 };
            }
            DIRECTOR | BELLMAN if dist < 14. && e.special < 1.45 => {
                step =
                    (dir * ((dist - 9.) * 0.5).clamp(-1., 1.) + tangent * 0.8).normalize_or_zero();
            }
            RINGMASTER if dist > 4.5 => {
                step = (dir + tangent * 0.62).normalize_or_zero();
            }
            // Runners sprint in the last stretch, Reapers approach on an arc.
            1 if (2.4..14.).contains(&dist) => {
                step = intercept;
                speed *= if dist < 8. { 1.48 } else { 1.2 };
            }
            REAPER if (3.1..16.).contains(&dist) => {
                step = (intercept + tangent * 0.73).normalize_or_zero();
                speed *= 1.35;
            }
            SPITTER | WARDEN | SCREAMER if dist < 16. => {
                let range = match e.kind {
                    SPITTER => 9.,
                    WARDEN => 13.,
                    _ => 6.,
                };
                step = (dir * ((dist - range) * 0.5).clamp(-1., 1.) + tangent * 0.63)
                    .normalize_or_zero();
            }
            MEDIC if dist < 6. => {
                // Keep another infected between the medic and the player.
                // A medic whose escort falls switches to a melee pursuit.
                if let Some(guard) = g
                    .enemies
                    .iter()
                    .filter(|f| {
                        f.dead == 0.
                            && f.kind != MEDIC
                            && (f.pos.y - e.pos.y).abs() < 1.5
                            && f.pos.distance_squared(e.pos) < 81.
                    })
                    .min_by(|a, b| {
                        a.pos
                            .distance_squared(g.pos)
                            .total_cmp(&b.pos.distance_squared(g.pos))
                    })
                {
                    let cover = flat(guard.pos - g.pos).normalize_or_zero();
                    step = (flat(guard.pos - e.pos) + cover * 3.4).normalize_or_zero();
                }
            }
            BLOATER if dist < 7. => speed *= 1.65,
            _ => {}
        }
    }

    if let Some(exit) = escape_span(g, e) {
        e.pos += exit * speed * dt;
        e.yaw = det::turn_towards(e.yaw, yaw(exit), dt * 9.);
        return;
    }

    // Kiosks and destructible drums are outside the district flow field.
    let drums = if matches!(e.kind, VESPER..=HEIR) {
        g.barrels.as_slice()
    } else {
        &[]
    };
    for base in g.kiosks.iter().map(|k| k.pos).chain(drums.iter().copied()) {
        let off = flat(base - e.pos);
        let ahead = off.dot(step);
        if (base.y - e.pos.y).abs() < 1.25
            && ahead > 0.
            && ahead < r + 0.94
            && off.dot(side(step)).abs() < r + 0.42
        {
            let lateral = if off.dot(side(step)) < 0. { 1. } else { -1. };
            step = (step * 0.24 + side(step) * lateral).normalize_or_zero();
        }
    }

    let facing = if visible
        && (e.bound
            || matches!(
                e.kind,
                GHOST
                    | BULWARK
                    | MEDIC
                    | SPITTER
                    | WARDEN
                    | SCREAMER
                    | MAW
                    | HUSH
                    | RAT_KING
                    | VESPER..=HEIR
            )) {
        dir
    } else {
        step
    };
    let turn = match e.kind {
        BULWARK => 2.45,
        PROCESSION => 4.1,
        _ => 8.,
    };
    e.yaw = det::turn_towards(e.yaw, yaw(facing), turn * dt);
    // After overshooting a dodge, bank around instead of doubling
    // straight back through the trailing body.
    if e.kind == PROCESSION && visible {
        step = crate::game::front(e.yaw);
    }
    if e.vy == 0. {
        let probe = e.pos + step * 0.19;
        let walls = g
            .map
            .near(e.pos)
            .filter(|b| b.contains(probe, r - 0.005))
            .map(|b| (b.x, b.z, b.w, b.d, b.h));
        let spans = g
            .map
            .near_extras(e.pos)
            .filter(|b| {
                b.contains(probe, r - 0.005)
                    && (b.bottom < e.pos.y + height(e) || g.pos.y >= b.h - 0.1)
            })
            .map(|b| (b.x, b.z, b.w, b.d, b.h));
        for (x, z, w, depth, top) in walls.chain(spans) {
            let rise = top - e.pos.y;
            if rise <= 0.02 || g.map.ceiling(e.pos, r) < top + height(e) {
                continue;
            }
            if rise < 1.58 {
                e.vy = (2. * GRAVITY * (rise + 0.32)).sqrt();
            } else {
                let dx = x - e.pos.x;
                let dz = z - e.pos.z;
                let normal = if dx.abs() - w * 0.5 > dz.abs() - depth * 0.5 {
                    Vec3::X * dx.signum()
                } else {
                    Vec3::Z * dz.signum()
                };
                if normal.dot(step) < 0.15 {
                    continue;
                }
                e.climb = 1.;
                e.heading = normal;
                e.yaw = yaw(normal);
                // Center the mantle on solid roof even on a corner approach.
                let lip = e.pos + normal * (r + 0.13);
                e.target = Vec3::new(
                    lip.x.clamp(x - w * 0.5, x + w * 0.5),
                    top,
                    lip.z.clamp(z - depth * 0.5, z + depth * 0.5),
                );
                return;
            }
            break;
        }
    }
    if dist > r + 0.39 || d.y.abs() > 1.1 || step.dot(dir) < 0. {
        e.pos += step * (dt * speed);
    }
}

fn weight(e: &Enemy) -> f32 {
    if e.is_boss() {
        return 5.;
    }
    if e.is_elite() {
        return 3.5;
    }
    match e.kind {
        SERAPH => 4.,
        PROCESSION | LURE => 3.,
        HART | CHOIR | HUSH | MEDUSA | RAT_KING | OSSUARY | BISQUE | BROOD | TENANT | PALL
        | KNELL | BAGGAGE | DRAIN | LULLABY | THRESHOLD | HEIR => 2.4,
        CRUSHER | BULWARK => 2.4,
        _ => 1.,
    }
}

fn separate(g: &mut Game) {
    // A stable pair order keeps deterministic replays. Heavy front ranks hold
    // the choke while smaller attackers spill around them on the same floor.
    for i in 0..g.enemies.len() {
        let (prior, rest) = g.enemies.split_at_mut(i);
        let e = &mut rest[0];
        if e.dead > 0. || e.climb > 0. {
            continue;
        }
        let r = e.radius();
        for f in prior {
            if f.dead > 0. || f.climb > 0. || (e.pos.y - f.pos.y).abs() > 1.25 {
                continue;
            }
            let diff = flat(e.pos - f.pos);
            let min = r + f.radius() + 0.065;
            if diff.length_squared() >= min * min {
                continue;
            }
            let n = diff.try_normalize().unwrap_or(Vec3::X);
            let shift = n * (min - diff.length());
            let share = weight(f) / (weight(e) + weight(f));
            e.pos = actor_contacts(&g.map, &g.kiosks, &g.barrels, e, e.pos + shift * share);
            f.pos = actor_contacts(
                &g.map,
                &g.kiosks,
                &g.barrels,
                f,
                f.pos - shift * (1. - share),
            );
        }
    }
}

fn update(g: &mut Game, e: &mut Enemy, dt: f32, hit: &mut Hit, pressure: f32) {
    if e.dead > 0. {
        crate::ragdoll::advance(e, g, dt);
        return;
    }
    let r = e.radius();
    let old = e.pos;
    if e.push.length_squared() > 25. {
        e.climb = 0.;
    }
    e.pos = actor_pos(g, e, e.pos + flat(e.push) * dt);
    e.push *= 1. - 8. * dt;
    decay(&mut e.hurt, dt * 4.);
    decay(&mut e.cooldown, dt);
    decay(&mut e.special, dt);
    decay(&mut e.limp, dt);
    let rage = if e.is_boss() && e.hp <= e.max_hp * 0.5 {
        1.32
    } else {
        1.
    };
    let pace = (1. + pressure * 0.065)
        * (0.95 + (e.id % 13) as f32 * 0.01)
        * rage
        * (1. - 0.46 * e.hurt)
        * if e.limp > 0. { 0.55 } else { 1. };
    if e.climb > 0. {
        climb(e, dt, pace);
    } else if matches!(e.kind, SERAPH..=RAT_KING) {
        nightmares::step(g, e, dt, hit, pace);
    } else if matches!(e.kind, VESPER..=HEIR) {
        hunters::step(g, e, dt, hit, pace);
    } else if e.attack > 0. {
        attack(g, e, dt, hit, rage);
    } else {
        let d = g.pos - e.pos;
        let dist = flat(d).length();
        let ready = (e.vy == 0. || e.kind == HARRIER) && e.cooldown == 0.;
        e.casting = ready && begin_special(g, e, dist);
        if e.casting
            || ready
                && e.kind != BLOATER
                && d.y.abs()
                    < if e.is_boss() || e.is_elite() {
                        1.82
                    } else {
                        1.2
                    }
                && dist < strike(e).reach
                && clear(&g.map, e.pos, g.pos)
        {
            e.attack = 0.01;
            if e.bound && !e.casting {
                g.events.push(Event::Warning {
                    pos: e.pos,
                    kind: HUNT,
                });
            }
            if e.kind == HARRIER {
                e.vy = 0.;
            }
            e.heading = flat(d).normalize_or_zero();
            e.yaw = yaw(e.heading);
        } else {
            pursue(g, e, dt, pace);
        }
    }
    e.pos = actor_pos(g, e, e.pos);
    if !matches!(e.kind, HARRIER | SERAPH | CHOIR | MEDUSA | VESPER)
        && e.climb == 0.
        && vertical(e, &g.map, dt)
        && e.casting
        && e.attack >= 0.7
        && matches!(e.kind, LEAPER | WIDOW | PELT)
    {
        if e.kind == PELT {
            hunters::land(g, e, hit);
        } else if e.kind == LEAPER {
            g.events.push(Event::Blast {
                pos: e.pos,
                kind: LEAPER,
            });
            let d = g.pos - e.pos;
            if d.y.abs() < 1.1 && flat(d).length() < 2.15 && clear(&g.map, e.pos, g.pos) {
                hit.offer(e.pos, 18.);
            }
        }
        if e.kind != PELT {
            e.attack = 0.94;
        }
    }
    if e.dead == 0.
        && g.dash == 0.
        && (e.pos.y - g.pos.y).abs() < 1.2
        && e.climb == 0.
        && !(e.kind == CROOKED && g.pos.y - e.pos.y >= 0.85)
        && !(matches!(e.kind, SKIM | BROCADE) && g.pos.y - e.pos.y >= 0.78)
    {
        let offset = flat(e.pos - g.pos);
        if offset.length_squared() < (r + 0.34).powi(2) {
            let push = offset.try_normalize().unwrap_or(Vec3::X) * (r + 0.34) - offset;
            e.pos = actor_pos(g, e, e.pos + push);
        }
    }
    crate::gait::Locomotion::advance(e, old, dt);
    let moved = old.distance(e.pos).min(18. * dt);
    e.speed = moved / dt;
    e.stride += moved
        * if e.is_boss() || e.is_elite() {
            2.1
        } else {
            3.6
        };
    e.aim = g.pos;
}

pub fn chase(g: &mut Game, dt: f32) {
    if dt <= 0. {
        return;
    }
    let pressure = (g.threat - 1.).clamp(0., 7.);
    let mut hit = Hit::default();
    hazards(g, dt, &mut hit);
    // A summoner can append fresh enemies; those start moving next tick.
    for i in 0..g.enemies.len() {
        let mut e = g.enemies[i];
        update(g, &mut e, dt, &mut hit, pressure);
        g.enemies[i] = e;
    }
    g.enemies.retain(|e| e.dead < crate::ragdoll::LIFETIME);
    separate(g);
    nightmares::follow(g, dt);
    hunters::follow(g, dt);
    if hit.damage > 0. && g.invulnerable <= 0. && g.dash <= 0. {
        if let Some(id) = hit.tether
            && let Some(maw) = g
                .enemies
                .iter_mut()
                .find(|e| matches!(e.kind, MAW | TENANT | PALL | DRAIN) && e.id == id)
        {
            maw.stage = 1;
            if maw.kind != PALL {
                maw.target = g.pos + Vec3::Y * 0.98;
            }
        }
        if hit.drowsy {
            g.drowsy = 1.;
        }
        if hit.drag
            && let Some(anchor) = g
                .enemies
                .iter()
                .find(|e| e.kind == UNDERTOW && e.dead == 0.)
        {
            let drag = flat(anchor.pos - g.pos).clamp_length_max(1.65) / 8.;
            for _ in 0..8 {
                g.pos = resolve(&g.map, &g.kiosks, g.pos + drag, 0.36);
            }
        }
        g.hp = (g.hp - hit.damage * (1. + pressure * 0.055)).max(0.);
        g.hurt = 1.;
        g.invulnerable = 0.69;
        g.combo_time = 0.;
        g.combo = 0;
        g.events.push(Event::Hurt { from: hit.from });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    mod roamers;
    mod specialists;
    mod visitors;

    fn arena() -> Game {
        let mut g = Game::new(87);
        g.enemies.clear();
        g.map.traps.clear();
        for k in &mut g.kiosks {
            k.pos = Vec3::splat(95.);
        }
        g.pos = Vec3::new(0., 0., 8.);
        g.map.navigate(g.pos);
        g
    }

    fn advance(g: &mut Game, ticks: usize) {
        for _ in 0..ticks {
            g.time += DT;
            chase(g, DT);
        }
    }

    fn hunter(kind: u8) -> Game {
        let mut g = arena();
        g.spawn(
            kind,
            if kind == SERAPH {
                Vec3::Y * 6.
            } else {
                Vec3::ZERO
            },
        );
        g.enemies[0].special = 0.;
        g
    }

    #[test]
    fn rare_attacks_warn_lock_and_respect_cover_and_dashes() {
        for kind in [SERAPH, MAW, PROCESSION] {
            let mut g = hunter(kind);
            advance(&mut g, 38);
            assert!(
                g.events
                    .iter()
                    .any(|ev| matches!(ev, Event::Warning {kind:k, ..} if *k == effect(kind)))
            );
            assert!(g.enemies[0].attack < 0.7 && g.enemies[0].casting);
            assert_eq!(g.hp, g.max_hp);
            let mut wall = g.clone();
            wall.map.add_extra(crate::district::Solid {
                x: 0.,
                z: 4.,
                bottom: 0.,
                h: 5.,
                w: 8.,
                d: 0.25,
            });
            let mut dash = g.clone();
            dash.dash = 1.;
            let mut dodge = g.clone();
            if kind == SERAPH {
                dodge.yaw = std::f32::consts::PI;
                assert!(g.enemies[0].pos.y < 3.);
            } else {
                dodge.pos.x = 4.;
            }
            advance(&mut g, 55);
            advance(&mut dodge, 55);
            advance(&mut dash, 55);
            advance(&mut wall, 55);
            assert!(g.hp < g.max_hp, "no hit {kind}");
            assert_eq!(dodge.hp, dodge.max_hp, "tracked escape {kind}");
            assert_eq!(dash.hp, dash.max_hp, "hit during dash {kind}");
            assert_eq!(wall.hp, wall.max_hp, "hit through cover {kind}");
            assert_eq!(wall.pos, dash.pos);
        }
    }

    #[test]
    fn maw_reels_a_latched_player_until_obstructed_or_interrupted() {
        let mut g = hunter(MAW);
        advance(&mut g, 56);
        assert_eq!(g.enemies[0].stage, 1);
        assert_eq!(g.enemies[0].target, g.pos + Vec3::Y * 0.98);
        let mut escape = g.clone();
        let prev = g.pos;
        escape.dash = 1.;
        let mut barrier = g.clone();
        barrier.barrels.push(Vec3::Z * 5.5);
        advance(&mut g, 22);
        advance(&mut escape, 22);
        advance(&mut barrier, 22);
        assert_eq!(escape.pos, prev);
        assert!((3.8..4.3).contains(&g.pos.z));
        assert!((6.26..6.31).contains(&barrier.pos.z));
        assert_eq!(barrier.enemies[0].stage, 0);
        assert_eq!(g.hp, g.max_hp - 15.);
    }

    #[test]
    fn hart_marks_the_roof_once_and_misses_a_moving_player() {
        let mut g = hunter(HART);
        g.map.add_extra(crate::district::Solid {
            x: 0.,
            z: 4.,
            bottom: 3.5,
            h: 4.,
            w: 12.,
            d: 12.,
        });
        g.enemies[0].pos.y = 4.;
        g.pos.y = 4.4;
        advance(&mut g, 20);
        let mark = g.pos.with_y(4.);
        assert_eq!(g.enemies[0].target, mark);
        assert!(g.events.contains(&Event::Warning {
            pos: mark,
            kind: GRASP
        }));
        let mut escape = g.clone();
        escape.pos.x = 2.75;
        advance(&mut escape, 61);
        advance(&mut g, 61);
        assert!(escape.events.contains(&Event::Blast {
            pos: mark,
            kind: GRASP
        }));
        assert_eq!(escape.hp, escape.max_hp);
        assert_eq!(g.hp, g.max_hp - 21.);
    }

    #[test]
    fn lure_locks_a_cone_and_releases_a_strafing_player() {
        let mut g = hunter(LURE);
        advance(&mut g, 34);
        let mut escape = g.clone();
        let locked = g.enemies[0].heading;
        assert!(g.pos.z < 6. && g.pos.z > 5.);
        for _ in 0..30 {
            escape.pos.x += 6. * DT;
            advance(&mut escape, 1);
            assert_eq!(escape.enemies[0].heading, locked);
        }
        let escaped_z = escape.pos.z;
        advance(&mut escape, 30);
        advance(&mut g, 46);
        assert_eq!(g.hp, g.max_hp);
        advance(&mut g, 14);
        assert!(g.pos.z > g.enemies[0].radius() + 0.35);
        assert_eq!(g.hp, g.max_hp - 32.);
        assert_eq!(escape.pos.z, escaped_z);
        assert_eq!(escape.hp, escape.max_hp);
    }

    #[test]
    fn choir_sends_two_hollow_rings_that_can_be_jumped_separately() {
        let mut g = hunter(CHOIR);
        advance(&mut g, 84);
        assert_eq!(g.hp, g.max_hp);
        let mut leap = g.clone();
        for crossed in [1, 3] {
            // Leave the ground well before the ring, land inside it.
            leap.pos.y = 1.1;
            advance(&mut leap, 14);
            advance(&mut g, 14);
            assert_eq!(leap.enemies[0].stage, crossed);
            leap.pos.y = 0.;
            g.invulnerable = 0.;
            advance(&mut leap, 46);
            advance(&mut g, 46);
        }
        assert_eq!(leap.hp, leap.max_hp);
        assert_eq!(g.hp, g.max_hp - 28.);
        assert_eq!(
            g.events
                .iter()
                .filter(|ev| matches!(ev, Event::Blast { kind: HYMN, .. }))
                .count(),
            2
        );
    }

    #[test]
    fn a_shield_or_cover_after_the_warning_stops_new_attacks() {
        for kind in [HART, LURE, CHOIR] {
            let mut g = hunter(kind);
            let p = g.pos;
            advance(&mut g, 10);
            assert!(g.enemies[0].casting);
            let mut wall = g.clone();
            wall.map.add_extra(crate::district::Solid {
                x: 0.,
                z: 4.,
                bottom: 0.,
                h: 5.,
                w: 8.,
                d: 0.25,
            });
            let mut shield = g.clone();
            shield.spawn(BULWARK, Vec3::Z * 4.);
            let mut dash = g;
            dash.dash = 1.;
            for state in [&mut wall, &mut shield, &mut dash] {
                for _ in 0..150 {
                    if state.enemies.len() > 1 {
                        state.enemies[1].pos = Vec3::Z * 4.;
                        state.enemies[1].cooldown = 1.;
                    }
                    advance(state, 1);
                }
                assert_eq!(state.hp, state.max_hp, "hit through cover {kind}");
                assert_eq!(state.pos, p, "pulled through cover {kind}");
            }
        }
    }

    #[test]
    fn procession_stops_before_burst_and_the_shockwave_can_be_jumped() {
        let mut g = hunter(PROCESSION);
        advance(&mut g, 80);
        let e = &g.enemies[0];
        let mut lead = e.pos;
        for &p in &e.train {
            assert!((lead.distance(p) - 0.57).abs() < 0.001);
            lead = p;
        }
        assert_eq!(g.hp, g.max_hp - 23.);
        assert!(g.hazards.iter().any(|h| h.kind == SCREAM && h.life > 0.7));
        let mut jump = g.clone();
        jump.pos.y = 1.1;
        jump.invulnerable = 0.;
        g.invulnerable = 0.;
        advance(&mut jump, 60);
        advance(&mut g, 60);
        assert_eq!(jump.hp - g.hp, 16.);
    }

    #[test]
    fn procession_body_follows_the_head_around_a_solid_corner() {
        let mut g = hunter(PROCESSION);
        g.map.add_extra(crate::district::Solid {
            x: -1.,
            z: 1.,
            bottom: 0.,
            h: 4.,
            w: 2.,
            d: 2.,
        });
        for i in 0..=120 {
            // A sharp left at the minimum clearance for the head.
            let t = (i - 60) as f32 * 0.07;
            let head = &mut g.enemies[0];
            head.pos = Vec3::new(0.57 - t.max(0.), 0., 2.57 + t.min(0.));
            head.yaw = if i < 60 {
                std::f32::consts::PI
            } else {
                -std::f32::consts::FRAC_PI_2
            };
            nightmares::follow(&mut g, DT);
            let mut lead = g.enemies[0].pos;
            for &p in &g.enemies[0].train {
                assert_ne!(p, Vec3::ZERO, "missing segment at tick {i}");
                assert!(g.map.resolve(p, 0.34).distance(p) < 0.001);
                assert!((lead.distance(p) - 0.57).abs() < 0.05);
                assert!(clear(&g.map, lead, p));
                lead = p;
            }
        }
    }

    #[test]
    fn dodge_or_jump_clears_delayed_ground_damage() {
        let mut g = arena();
        let p = g.pos;
        warn(&mut g, p, 2., 0.5, TRAP);
        advance(&mut g, 29);
        assert_eq!(g.hp, g.max_hp);
        let mut jump = g.clone();
        jump.pos.y = 1.65;
        let mut dash = g.clone();
        dash.dash = 1.;
        advance(&mut jump, 3);
        advance(&mut dash, 3);
        advance(&mut g, 3);
        assert_eq!(jump.hp, jump.max_hp);
        assert_eq!(dash.hp, dash.max_hp);
        assert_eq!(g.hp, g.max_hp - 18.);
        assert!(g.hazards.is_empty());
    }

    #[test]
    fn trap_is_telegraphed_once_per_cycle() {
        let mut g = arena();
        g.map.traps.push(g.pos);
        advance(&mut g, 65);
        assert_eq!(g.hazards.len(), 1);
        assert_eq!(g.hp, g.max_hp);
        advance(&mut g, 80);
        assert_eq!(g.hp, g.max_hp - 18.);
        advance(&mut g, 310);
        assert_eq!(g.hazards.len(), 1);
    }

    #[test]
    fn injured_runner_lags_and_heavy_front_rank_holds() {
        let mut g = arena();
        g.spawn(1, Vec3::ZERO);
        let mut injured = g.clone();
        injured.enemies[0].limp = 1.5;
        advance(&mut injured, 24);
        advance(&mut g, 24);
        assert!(injured.enemies[0].pos.z < g.enemies[0].pos.z * 0.65);
        let p = g.enemies[0].pos;
        g.spawn(BULWARK, p);
        separate(&mut g);
        assert!(g.enemies[0].pos.distance(p) > g.enemies[1].pos.distance(p));
        assert!(g.enemies[0].pos.distance(g.enemies[1].pos) >= 0.75);
    }

    #[test]
    fn spider_reaches_station_roof_before_walker() {
        let mut g = arena();
        g.pos = g.map.blocks.iter().find(|b| b.kind == 6).unwrap().top();
        g.map.navigate(g.pos);
        g.spawn(SPIDER, Vec3::new(0., 0., -17.));
        g.spawn(0, Vec3::new(2., 0., -17.));
        advance(&mut g, 120);
        assert_eq!(g.enemies[0].pos.y, g.pos.y);
        assert!(g.enemies[1].climb > 0. && g.enemies[1].pos.y < g.pos.y);
        advance(&mut g, 180);
        assert_eq!(g.enemies[1].pos.y, g.pos.y);
    }

    #[test]
    fn leap_follows_locked_destination() {
        let mut g = arena();
        g.spawn(LEAPER, Vec3::ZERO);
        g.enemies[0].special = 0.;
        advance(&mut g, 50);
        assert!(g.enemies[0].pos.y > 1.5);
        let mut evasive = g.clone();
        evasive.pos.x += 4.;
        advance(&mut evasive, 36);
        advance(&mut g, 36);
        assert_eq!(g.hp, g.max_hp - 18.);
        assert_eq!(evasive.hp, evasive.max_hp);
        assert_eq!(evasive.enemies[0].pos.y, 0.);
    }

    #[test]
    fn signature_attacks_warn_before_impact() {
        for kind in [
            BRUTE, UNDERTOW, WIDOW, DIRECTOR, FURNACE, RINGMASTER, HARRIER, MOURNER, RAM, MATRON,
            BELLMAN,
        ] {
            let mut g = arena();
            g.spawn(kind, Vec3::ZERO);
            g.enemies[0].special = 0.;
            advance(&mut g, 24);
            assert!(
                g.events
                    .iter()
                    .any(|event| matches!(event,Event::Warning{kind:k,..} if *k==effect(kind))),
                "missing telegraph {kind}"
            );
            assert_eq!(g.hp, g.max_hp);
            advance(&mut g, 67);
            assert!(
                g.hazards.iter().any(|h| h.kind == effect(kind))
                    || g.events
                        .iter()
                        .any(|ev| matches!(ev,Event::Blast{kind:k,..} if *k==effect(kind))),
                "no effect after cast {kind}"
            );
            advance(&mut g, 105);
            assert!(
                g.events
                    .iter()
                    .any(|ev| matches!(ev,Event::Blast{kind:k,..} if *k==effect(kind))),
                "no blast {kind}"
            );
            if kind == MATRON {
                assert!(g.enemies.iter().any(|e| e.kind == SPIDER));
            }
            if kind == UNDERTOW {
                assert!(g.pos.z < 7.);
            }
        }
    }

    #[test]
    fn director_siphons_living_followers_only() {
        let mut g = arena();
        g.spawn(DIRECTOR, Vec3::ZERO);
        g.spawn(0, Vec3::X * 2.);
        g.spawn(0, -Vec3::X * 2.);
        g.enemies[0].hp -= 100.;
        g.enemies[0].special = 0.;
        g.enemies[2].hp = 0.;
        g.enemies[2].dead = 0.01;
        let hp = g.enemies[0].hp;
        advance(&mut g, 54);
        assert_eq!(g.enemies[0].hp, hp + 21.);
        assert_eq!(g.enemies[1].hp, g.enemies[1].max_hp - 21.);
    }

    #[test]
    fn pursuers_escape_the_underpass_and_track_a_rooftop() {
        for kind in [
            MANTIS, HARRIER, RAM, MATRON, BELLMAN, SERAPH, MAW, PROCESSION, HART, LURE, CHOIR,
            HUSH, MEDUSA, CROOKED, RAT_KING, VESPER, OSSUARY, MUZZLE, BISQUE, AUNTIE, BROOD,
            TENANT, PALL, PELT, SKIM, KNELL, SLICKER, PORTER, BAGGAGE, BROCADE, VOYEUR, LINEN,
            DRAIN, LULLABY, OPERATOR, THRESHOLD, HEIR,
        ] {
            let mut g = arena();
            g.map.add_extra(crate::district::Solid {
                x: 0.,
                z: 5.,
                bottom: 3.5,
                h: 4.,
                w: 8.,
                d: 4.,
            });
            g.pos = Vec3::new(0., 4., 5.);
            g.map.navigate(g.pos);
            g.spawn(kind, g.pos.with_y(0.));
            g.enemies[0].bound = matches!(kind, MANTIS | RAM | MATRON | BELLMAN);
            g.enemies[0].special = 20.;
            let mut highest = 0_f32;
            for _ in 0..240 {
                advance(&mut g, 1);
                let e = &g.enemies[0];
                highest = highest.max(e.pos.y);
                assert!(e.pos.is_finite());
                assert!(e.pos.y + height(e) <= g.map.ceiling(e.pos, e.radius()) + 0.005);
            }
            assert!(highest >= 4., "pursuer {kind} stalled at {highest}");
        }
    }

    #[test]
    fn mantis_follows_with_second_slash() {
        let mut g = arena();
        g.spawn(MANTIS, g.pos - Vec3::Z * 2.);
        advance(&mut g, 39);
        assert_eq!(g.enemies[0].stage, 1);
        assert!(g.enemies[0].push.length() > 0.);
        advance(&mut g, 61);
        assert_eq!(g.enemies[0].stage, 0);
    }

    #[test]
    fn marked_melee_warns_locks_and_can_be_sidestepped() {
        for kind in [MANTIS, RAM, MATRON, BELLMAN] {
            let mut g = arena();
            g.spawn(kind, g.pos - Vec3::Z * 2.);
            g.enemies[0].bound = true;
            advance(&mut g, 1);
            assert!(
                g.events
                    .iter()
                    .any(|event| matches!(event, Event::Warning { kind: HUNT, .. }))
            );
            advance(&mut g, 19);
            assert!((0.29..0.49).contains(&g.enemies[0].attack));
            let mut sidestep = g.clone();
            let heading = g.enemies[0].heading;
            for _ in 0..18 {
                sidestep.pos.x += 8.6 * DT;
                advance(&mut sidestep, 1);
                assert_eq!(sidestep.enemies[0].heading, heading);
            }
            advance(&mut sidestep, 23);
            advance(&mut g, 12);
            assert_eq!(g.hp, g.max_hp, "early hit {kind}");
            advance(&mut g, 30);
            assert!(g.hp < g.max_hp, "missed stationary target {kind}");
            assert_eq!(sidestep.hp, sidestep.max_hp, "tracked sidestep {kind}");
        }
    }

    #[test]
    fn marked_hunters_can_intercept_a_straight_sprint() {
        for kind in [MANTIS, RAM, MATRON, BELLMAN] {
            let mut g = arena();
            g.pos.z = -8.;
            let gap = if kind == MANTIS { 4. } else { 5.5 };
            g.spawn(kind, g.pos - Vec3::Z * gap);
            g.enemies[0].bound = true;
            g.enemies[0].special = 0.;
            for _ in 0..128 {
                g.pos.z += 8.6 * DT;
                advance(&mut g, 1);
            }
            assert!(g.hp < g.max_hp, "runner escaped {kind}");
        }
    }

    #[test]
    fn ghost_freezes_under_observation_then_closes_when_unseen() {
        let mut g = arena();
        g.yaw = 0.;
        g.spawn(GHOST, Vec3::ZERO);
        g.enemies[0].special = 0.49;
        advance(&mut g, 12);
        assert_eq!(g.enemies[0].pos, Vec3::ZERO);
        g.yaw = std::f32::consts::PI;
        advance(&mut g, 12);
        assert!(g.enemies[0].pos.z > 1.);
    }

    #[test]
    fn hound_cannot_pounce_through_cover_or_after_repel() {
        let mut g = arena();
        g.spawn(MANTIS, g.pos - Vec3::Z * 2.);
        g.enemies[0].bound = true;
        advance(&mut g, 20);
        let mut interrupted = g.clone();
        interrupted.repel(g.pos, 5.);
        advance(&mut interrupted, 35);
        assert_eq!(interrupted.hp, interrupted.max_hp);
        assert_eq!(interrupted.enemies[0].attack, 0.);
        g.map.add_extra(crate::district::Solid {
            x: 0.,
            z: 7.,
            bottom: 0.,
            h: 2.,
            w: 8.,
            d: 0.25,
        });
        advance(&mut g, 30);
        assert_eq!(g.hp, g.max_hp);
        assert!(g.enemies[0].pos.z < 7.);
        assert!(g.enemies[0].cooldown > 1.);
    }

    #[test]
    fn specials_have_distinct_outcomes() {
        for kind in [SPITTER, SCREAMER, WARDEN, BLOATER, MEDIC, CRUSHER, GHOST] {
            let mut g = arena();
            g.spawn(
                kind,
                if kind == BLOATER {
                    g.pos - Vec3::Z
                } else {
                    Vec3::ZERO
                },
            );
            g.enemies[0].special = 0.;
            if kind == MEDIC {
                g.spawn(0, Vec3::X);
                g.enemies[1].hp = 1.;
                g.enemies[1].limp = 2.;
            }
            advance(&mut g, 60);
            match kind {
                SPITTER => assert_eq!(g.hazards.len(), 1),
                SCREAMER => assert_eq!(g.enemies.len(), 3),
                WARDEN => assert_eq!(g.hazards.len(), 3),
                BLOATER => assert!(g.hp < g.max_hp && g.enemies[0].dead > 0.),
                MEDIC => assert!(g.enemies[1].hp > 1. && g.enemies[1].limp == 0.),
                CRUSHER => assert!(g.enemies[0].pos.z > 3.5),
                GHOST => assert!(g.enemies[0].pos.z > g.pos.z),
                _ => unreachable!(),
            }
        }
    }
}
