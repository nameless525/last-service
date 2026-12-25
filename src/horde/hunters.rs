//! District specialists. Marks lock in world coordinates before release.
//! The Voyeur checks eye contact at the flash itself.
use super::nightmares::{exposed, reach};
use super::*;

pub(super) const CHEST: Vec3 = Vec3::new(0., 0.98, 0.);
pub(super) const LOW: Vec3 = Vec3::new(0., 0.28, 0.);
const HOP: f32 = 0.48;
const POUNCE_SPEED: f32 = 19.;

struct Pattern {
    range: f32,
    wind: f32,
    lock: f32,
    recovery: f32,
    delay: f32,
}

pub(crate) fn hunter_lock(kind: u8) -> f32 {
    pattern(kind, 0).lock
}

pub(crate) fn wind_seconds(e: &Enemy) -> f32 {
    (0.7 - e.attack).max(0.) * pattern(e.kind, e.stage).wind / 0.7
}

fn pattern(kind: u8, stage: u8) -> Pattern {
    // The delay runs from release, including recovery.
    let (range, wind, lock, recovery, delay) = match kind {
        VESPER => (24., 1.32, 0.39, 0.7, 3.4),
        OSSUARY => (19., 0.95, 0.34, 0.8, 4.4),
        MUZZLE => (10., 0.90, 0.43, 1.1, 2.6),
        BISQUE => (19., 1.12, 0.24, 0.8, 4.1),
        AUNTIE => (8.5, 0.78, 0.31, 1., 2.7),
        BROOD => (18., 1.45, 0., 0.9, 6.5),
        TENANT => (13., 1.07, 0.32, 1.42, 4.5),
        PALL => (14., 1.42, 0., 1.2, 4.1),
        PELT => (9., if stage == 1 { 0.5 } else { 0.82 }, 0.3, 0.95, 3.2),
        SKIM => (15., 0.93, 0.29, 1.2, 3.1),
        KNELL => (13., 1.17, 0.22, 1.54, 4.3),
        SLICKER => (19., 1.52, 0.28, 0.84, 3.6),
        PORTER => (17., 1.24, 0.31, 0.92, 3.65),
        BAGGAGE => (13.5, 1.02, 0.35, 1.38, 3.1),
        BROCADE => (12., 1.09, 0.32, 1.52, 3.4),
        VOYEUR => (22., 1.38, 0.7, 0.82, 4.3),
        LINEN if stage == 1 => (26., 1.45, 0.29, 1.14, 5.8),
        LINEN => (2.1, 0.76, 0.29, 0.68, 1.85),
        DRAIN => (15., 1.13, 0.39, 1.23, 4.15),
        LULLABY => (8.5, 1.33, 0., 1.06, 4.25),
        OPERATOR => (17., 1.21, 0.29, 1.32, 4.4),
        THRESHOLD => (8., 1.26, 0.23, 1.18, 3.5),
        HEIR => (9.2, 1.17, 0., 1.58, 4.8),
        _ => unreachable!(),
    };
    Pattern {
        range,
        wind,
        lock,
        recovery,
        delay,
    }
}

pub(super) fn pursuit(
    g: &Game,
    e: &Enemy,
    dir: Vec3,
    dist: f32,
    flank: f32,
    speed: f32,
) -> (Vec3, f32) {
    let lateral = side(dir) * flank;
    let beat = det::sin(g.time * 4.2 + (e.id % 31) as f32);
    let circle = |range: f32, strafe: f32| {
        (dir * ((dist - range) * 0.5f32).clamp(-1., 1.) + lateral * strafe).clamp_length_max(1.)
    };
    let (step, scale) = match e.kind {
        OSSUARY => (circle(5., 0.42), 1.),
        BROOD => (circle(9., 0.54), 1.),
        TENANT => (circle(6., beat * 0.49), 1.),
        BISQUE | PALL => (circle(8., -0.66), 1.),
        SLICKER => (circle(10., 0.93 * beat), 1.24),
        KNELL => (circle(5., 0.28), 1.),
        MUZZLE => (circle(4., 0.64), 1.16),
        SKIM => (circle(5., beat), 1.12),
        PELT => (circle(3., 0.67 * beat), 1. + beat * 0.49),
        PORTER => (circle(6., 0.31 * beat), 1.),
        // Hold still like abandoned luggage, then creep into range again.
        BAGGAGE if dist < 9. && e.special > 0.65 => (Vec3::ZERO, 1.),
        BAGGAGE => (circle(5., -0.26), 1.26),
        BROCADE => (circle(4., beat * 0.4), 1.06 + beat * 0.56),
        VOYEUR => (circle(11., 0.79), 1.12),
        // Stay near patients between pulses. When isolated she closes to
        // swipe instead of orbiting beyond melee range.
        LINEN
            if e.special > 1.2
                && g.enemies.iter().any(|ally| {
                    ally.kind != LINEN && ally.dead == 0. && ally.pos.distance_squared(e.pos) < 81.
                }) =>
        {
            (circle(5.5, -0.45), 1.)
        }
        LINEN => (dir, 1.08),
        DRAIN => (circle(7., -0.32 * beat), 1.),
        LULLABY => (circle(3., 0.14), 1.1 + beat * 0.29),
        OPERATOR => (circle(9., -0.55), 1.),
        THRESHOLD => (circle(3., 0.42), 1.22),
        HEIR => (circle(4., 0.24 * beat), 1.12),
        _ => (dir, 1.28),
    };
    (step, speed * scale)
}

fn watched(g: &Game, e: &Enemy) -> bool {
    let eyes = g.pos + Vec3::Y * 1.58;
    let gaze = e.head_center() - eyes;
    g.reload <= 0.
        && g.forward().dot(gaze.normalize_or_zero()) > 0.76
        && exposed(g, eyes, e.head_center())
}

fn ready(g: &Game, e: &Enemy, range: f32) -> bool {
    let d = g.pos - e.pos;
    if e.special > 0.
        || e.cooldown > 0.
        || flat(d).length_squared() > range * range
        || e.kind != VESPER && e.vy != 0.
    {
        return false;
    }
    if matches!(e.kind, PORTER..=HEIR) {
        return visitors::can_aim(g, e);
    }
    if matches!(e.kind, MUZZLE | AUNTIE | PELT | KNELL | SKIM | TENANT)
        && ((surface(&g.map, g.pos).y - e.pos.y).abs() > 0.56
            || !exposed(g, e.pos + LOW, surface(&g.map, g.pos) + LOW))
    {
        return false;
    }
    let origin = if e.kind == SKIM {
        Vec3::Y * 0.59
    } else {
        CHEST
    };
    exposed(g, e.pos + origin, g.pos + origin)
}

// Keep the fake silhouette on the player's level and out of geometry.
fn feint(g: &Game, e: &Enemy) -> Vec3 {
    let back = -crate::game::front(g.yaw);
    let center = surface(&g.map, g.pos);
    for turn in [0., 0.75, -0.75] {
        let p = surface(&g.map, center + back * 3.5 + side(back) * (turn * 3.5));
        if (p.y - center.y).abs() < 0.5
            && actor_pos(g, e, p).distance_squared(p) < 0.001
            && exposed(g, center + CHEST, p + CHEST)
        {
            return p;
        }
    }
    e.pos
}

fn aim(g: &Game, e: &mut Enemy) {
    e.heading = flat(g.pos - e.pos).normalize_or(e.heading);
    if e.kind < PORTER {
        e.yaw = yaw(e.heading);
    }
    e.target = match e.kind {
        VESPER | TENANT | DRAIN => g.pos + CHEST,
        VOYEUR => g.pos + Vec3::Y * 1.58,
        LULLABY | HEIR => e.pos,
        SLICKER => feint(g, e),
        _ => surface(&g.map, g.pos),
    };
}

fn warning(g: &mut Game, e: &Enemy) {
    let pos = if matches!(e.kind, PALL | SLICKER | PELT | PORTER) {
        e.target
    } else {
        e.pos
    };
    g.events.push(Event::Warning {
        pos,
        kind: effect(e.kind),
    });
}

pub(super) fn step(g: &mut Game, e: &mut Enemy, dt: f32, hit: &mut Hit, pace: f32) {
    if e.kind == AUNTIE && e.attack < 0.7 && watched(g, e) {
        if e.casting {
            e.cooldown = 0.42;
        }
        e.attack = 0.;
        e.casting = false;
        e.yaw = yaw(g.pos - e.pos);
        return;
    }
    if e.attack == 0. {
        e.stage = u8::from(
            e.kind == LINEN
                && e.special <= 0.
                && e.cooldown <= 0.
                && g.enemies.iter().any(|ally| linen_ally(g, e, ally)),
        );
        if !ready(g, e, pattern(e.kind, e.stage).range) {
            if e.kind == OSSUARY {
                trail(g, e);
            }
            return pursue(g, e, dt, pace);
        }
        e.casting = true;
        aim(g, e);
        warning(g, e);
    }
    let p = pattern(e.kind, e.stage);
    let prev = e.attack;
    if prev < 0.7 {
        if prev < p.lock {
            if e.kind == MUZZLE {
                let flank = if e.id.is_multiple_of(2) { 1. } else { -1. };
                let next = e.pos + side(e.heading) * (flank * 4.2 * dt);
                if (surface(&g.map, next).y - e.pos.y).abs() < 0.25
                    && exposed(g, e.pos + CHEST, next + CHEST)
                {
                    e.pos = actor_pos(g, e, next);
                }
            }
            // A dash around a corner leaves the last visible mark in place.
            if e.kind != SLICKER && (e.kind < PORTER || ready(g, e, p.range)) {
                aim(g, e);
            }
        }
        if e.kind >= PORTER {
            e.yaw = det::turn_towards(e.yaw, yaw(e.heading), dt * 9.);
        }
        e.attack = (prev + dt * 0.7 / p.wind).min(0.7);
        if e.kind == SLICKER && prev < p.lock && e.attack >= p.lock {
            e.target = surface(&g.map, g.pos);
            e.heading = flat(e.target - e.pos).normalize_or(e.heading);
            e.yaw = yaw(e.heading);
            warning(g, e);
        }
        if e.kind == VESPER {
            altitude_step(g, e, dt, e.target.y + 1.25);
        }
        if e.attack < 0.7 {
            return;
        }
        e.special = p.delay;
        release(g, e, hit);
    } else {
        e.attack += dt * 0.3 / p.recovery;
    }
    match e.kind {
        MUZZLE | AUNTIE | SKIM if prev < 0.92 => rush(g, e, dt, hit),
        VESPER => altitude_step(g, e, dt, g.pos.y + 3.9),
        KNELL => slam(g, e, prev, hit),
        OPERATOR => visitors::volley(g, e, prev, hit),
        BAGGAGE | BROCADE if prev < 0.92 && e.stage == 0 => visitors::charge(g, e, dt, hit),
        TENANT if e.stage == 1 && e.attack >= 0.94 => {
            e.stage = 0;
            if g.dash <= 0. && g.pos.distance_squared(e.pos) < 2.45 * 2.45 && linked(g, e) {
                hit.offer(e.pos, 19.);
                g.events.push(Event::Blast {
                    pos: e.head_center(),
                    kind: effect(TENANT),
                });
            }
        }
        PELT if e.vy != 0. => {
            let left = (HOP - (prev - 0.7).max(0.) * p.recovery / 0.3).max(dt);
            let travel = ((e.target - e.pos).dot(e.heading) / left).clamp(0., 20.);
            let next = e.pos + e.heading * (travel * dt);
            if exposed(g, e.pos + CHEST, next + CHEST) && exposed(g, e.pos + LOW, next + LOW) {
                e.pos = actor_pos(g, e, next);
            }
        }
        _ => {}
    }
    if e.attack >= 1. {
        e.attack = 0.;
        e.stage = 0;
        e.casting = false;
    }
}

fn release(g: &mut Game, e: &mut Enemy, hit: &mut Hit) {
    let kind = effect(e.kind);
    let pos = e.target;
    match e.kind {
        VESPER | TENANT | DRAIN => beam(g, e, hit),
        OPERATOR => {} // Each phone pair fires in volley().
        PORTER..=HEIR => visitors::release(g, e, hit),
        OSSUARY => {
            if exposed(g, e.pos + CHEST, pos + LOW) {
                warn(g, pos, 2.5, 0.85, kind);
            }
        }
        BISQUE => {
            for i in 0..3 {
                if let Some(p) = mine_point(g, e, i) {
                    warn(g, p, 2.05, 1.1 + i as f32 * 0.25, kind);
                }
            }
        }
        PALL | SLICKER => {
            let (r, dmg) = if e.kind == PALL {
                (4.1, 17.)
            } else {
                (2.85, 18.)
            };
            if exposed(g, e.pos + CHEST, pos + LOW) {
                g.events.push(Event::Blast { pos, kind });
                if inside(g, pos, r, 2.35)
                    && exposed(g, e.pos + CHEST, g.pos + CHEST)
                    && dmg > hit.damage
                {
                    hit.offer(e.pos, dmg);
                    if e.kind == PALL {
                        hit.tether = Some(e.id);
                    }
                }
            }
        }
        BROOD => hatch(g, e),
        MUZZLE => {
            // The feet meet the street just as the jaws reach the mark.
            let flight = (((pos - e.pos).dot(e.heading) - 1.) / POUNCE_SPEED).clamp(0., 0.45);
            e.vy = 0.5 * GRAVITY * flight;
            g.events.push(Event::Blast { pos: e.pos, kind });
        }
        PELT => {
            if (pos.y - e.pos.y).abs() < 0.56
                && exposed(g, e.pos + CHEST, pos + CHEST)
                && exposed(g, e.pos + LOW, pos + LOW)
            {
                e.vy = (pos.y - e.pos.y) / HOP + 0.5 * GRAVITY * HOP;
            }
        }
        KNELL => {}
        _ => g.events.push(Event::Blast { pos: e.pos, kind }),
    }
}

// Distance to a finite segment, not an infinite ray past the locked endpoint.
fn beam(g: &mut Game, e: &mut Enemy, hit: &mut Hit) {
    let start = e.head_center();
    let dir = (e.target - start).normalize_or_zero();
    let len = start.distance(e.target).min(reach(g, start, dir));
    let end = start + dir * len;
    e.target = end;
    let player = g.pos + CHEST;
    let point = start + dir * (player - start).dot(dir).clamp(0., len);
    let (radius, damage) = match e.kind {
        TENANT => (0.7, 9.),
        DRAIN => (0.82, 14.),
        _ => (0.76, 19.),
    };
    g.events.push(Event::Blast {
        pos: end,
        kind: effect(e.kind),
    });
    if player.distance_squared(point) <= radius * radius
        && damage > hit.damage
        && exposed(g, e.pos + CHEST, start)
        && exposed(g, start, player)
    {
        hit.offer(e.pos, damage);
        if matches!(e.kind, TENANT | DRAIN) {
            hit.tether = Some(e.id);
        }
    }
}

fn linked(g: &Game, e: &Enemy) -> bool {
    let anchor = if matches!(e.kind, TENANT | DRAIN) {
        e.head_center()
    } else {
        e.target + LOW
    };
    exposed(g, e.pos + CHEST, anchor) && exposed(g, anchor, g.pos + CHEST)
}

// Only a hit accepted by the damage arbiter installs a tether. Collision,
// dashing, or interrupting the caster breaks it immediately, before the bite.
pub(super) fn follow(g: &mut Game, dt: f32) {
    for i in 0..g.enemies.len() {
        let e = &g.enemies[i];
        if !matches!(e.kind, TENANT | PALL | DRAIN) || e.stage != 1 {
            continue;
        }
        let (goal, limit, speed, stop) = match e.kind {
            TENANT => (e.pos, 0.94, 11.8, e.radius() + 0.62),
            DRAIN => {
                // The hair takes up slack, yanks, then slips free.
                let pull = det::sin((e.attack - 0.7) * std::f32::consts::PI / 0.205);
                (e.pos, 0.905, 3. + 9. * pull, e.radius() + 0.86)
            }
            _ => (e.target, 0.88, 5.7, 0.12),
        };
        if e.dead > 0. || !e.casting || e.attack >= limit || g.dash > 0. || !linked(g, e) {
            g.enemies[i].stage = 0;
            continue;
        }
        let d = flat(goal - g.pos);
        let dest = g.pos + d.normalize_or_zero() * (d.length() - stop).clamp(0., dt * speed);
        let move_to = crate::motion::collide(g, dest);
        if move_to.distance_squared(dest) > 0.001 || g.map.floor(move_to, 0.32) < goal.y - 0.4 {
            g.enemies[i].stage = 0;
            continue;
        }
        g.pos = move_to;
        if e.kind != PALL {
            g.enemies[i].target = g.pos + CHEST;
        }
    }
}

fn inside(g: &Game, pos: Vec3, radius: f32, height: f32) -> bool {
    let d = g.pos - pos;
    flat(d).length_squared() <= radius * radius
        && d.y.abs() < height
        && exposed(g, pos + LOW, g.pos + CHEST)
}

pub(crate) fn mine_point(g: &Game, e: &Enemy, index: usize) -> Option<Vec3> {
    let (x, z) = *[(0., 0.), (-3.4, 1.45), (3.4, -1.45)].get(index)?;
    let p = surface(&g.map, e.target + side(e.heading) * x + e.heading * z);
    ((p.y - e.target.y).abs() < 0.35
        && g.map.resolve(p, 0.12).distance_squared(p) < 0.001
        && exposed(g, e.pos + CHEST, p + LOW)
        && exposed(g, e.target + LOW, p + LOW))
    .then_some(p)
}

// Acid and dolls use the same hazard clock as traps. The warning for a spit
// changes into a live pool in place. A trail is deposited already active.
pub(super) fn hazard(g: &mut Game, h: &mut Hazard, hit: &mut Hit) -> bool {
    let acid = h.kind == effect(OSSUARY);
    let active = acid && h.ttl > 2.;
    if active && h.life <= 0. {
        return false;
    }
    if !active {
        if h.life > 0. {
            return true;
        }
        g.events.push(Event::Blast {
            pos: h.pos,
            kind: h.kind,
        });
        if acid {
            h.ttl = 3.;
            h.life = h.ttl;
        }
    }
    if inside(g, h.pos, h.radius, if acid { 0.75 } else { 1.6 }) {
        hit.offer(
            h.pos,
            if active {
                7.
            } else if acid {
                14.
            } else {
                18.
            },
        );
    }
    acid
}

fn trail(g: &mut Game, e: &Enemy) {
    if e.vy != 0. || e.speed < 0.2 {
        return;
    }
    let pos = surface(&g.map, e.pos);
    let kind = effect(OSSUARY);
    if (e.pos.y - pos.y).abs() < 0.05
        && !g
            .hazards
            .iter()
            .any(|h| h.kind == kind && h.pos.distance_squared(pos) < 1.55 * 1.55)
    {
        g.hazards.push(Hazard {
            pos,
            kind,
            radius: 1.25,
            ttl: 3.,
            life: 3.,
        });
    }
}

fn hatch(g: &mut Game, e: &Enemy) {
    g.events.push(Event::Blast {
        pos: e.pos,
        kind: effect(BROOD),
    });
    let mut count = 0;
    for angle in [-0.85, 0.85, -1.7, 1.7, -2.6, 2.6] {
        if count >= 2 || g.at_enemy_cap(MAX_ALIVE) {
            break;
        }
        let dir = e.heading * det::cos(angle) + side(e.heading) * det::sin(angle);
        let p = surface(&g.map, e.pos + dir * 2.);
        if (p.y - e.pos.y).abs() > 0.35
            || p.distance_squared(g.pos) < 3.1 * 3.1
            || resolve(&g.map, &g.kiosks, p, 0.35).distance_squared(p) > 0.001
            || !exposed(g, e.pos + CHEST, p + CHEST)
            || !exposed(g, e.pos + LOW, p + LOW)
            || g.enemies.iter().any(|other| {
                other.dead == 0. && other.pos.distance_squared(p) < (other.radius() + 0.45).powi(2)
            })
        {
            continue;
        }
        let index = g.enemies.len();
        g.spawn(SPIDER, p);
        if let Some(child) = g.enemies.get_mut(index) {
            child.cooldown = 0.85;
            count += 1;
        }
    }
}

fn rush(g: &Game, e: &mut Enemy, dt: f32, hit: &mut Hit) {
    let (speed, overrun, radius, limit, damage) = match e.kind {
        MUZZLE => (POUNCE_SPEED, 1.9, 1.44, 1.24, 17.),
        AUNTIE => (17., 1.4, 1.5, 1.48, 19.),
        _ => (21., 2.8, 1.4, 0.78, 16.),
    };
    let left = (e.target - e.pos).dot(e.heading) + overrun;
    let travel = (speed * dt).min(left.max(0.));
    let next = e.pos + e.heading * travel;
    let origin = if e.kind == SKIM {
        Vec3::Y * 0.59
    } else {
        CHEST
    };
    let base = surface(&g.map, e.pos);
    let landing = surface(&g.map, next);
    if actor_pos(g, e, next).distance_squared(next) > 0.0001
        || (landing.y - base.y).abs() > 0.2
        || !exposed(g, e.pos + origin, next + origin)
        || !exposed(g, base + LOW, landing + LOW)
    {
        e.attack = 0.92;
        return;
    }
    e.pos = next;
    let d = g.pos - next;
    if d.y.abs() < limit
        && flat(d).length_squared() <= radius * radius
        && d.dot(e.heading) >= -0.1
        && exposed(g, next + origin, g.pos + origin)
        && exposed(g, next + LOW, g.pos + LOW)
    {
        hit.offer(next, damage);
        e.attack = 0.92;
    } else if travel >= left {
        e.attack = 0.92;
    }
}

pub(super) fn land(g: &mut Game, e: &mut Enemy, hit: &mut Hit) {
    g.events.push(Event::Blast {
        pos: e.pos,
        kind: effect(PELT),
    });
    if inside(g, e.pos, 1.95, 1.26) {
        hit.offer(e.pos, 13.);
    }
    if e.stage == 0 {
        e.special = 0.;
        if ready(g, e, 9.) {
            e.stage = 1;
            e.attack = 0.001;
            aim(g, e);
            warning(g, e);
            return;
        }
        e.special = 2.7;
    }
    e.attack = 0.86;
}

// One shared footprint for warning decals and damage. Stop at the first
// wall or roof edge instead of projecting disconnected lanes onto the street.
pub(crate) fn finger_lane(g: &Game, e: &Enemy, index: usize) -> Option<(Vec3, Vec3)> {
    if index >= 5 {
        return None;
    }
    let start = e.pos + side(e.heading) * ((index as f32 - 2.) * 1.8) + e.heading * 0.48;
    if !exposed(g, e.pos + LOW, start + LOW)
        || !exposed(g, e.pos + CHEST, start + CHEST)
        || (surface(&g.map, start).y - e.pos.y).abs() > 0.22
    {
        return None;
    }
    let mut length = reach(g, start + LOW, e.heading)
        .min(reach(g, start + CHEST, e.heading))
        .min(15.);
    let mut distance = 0.;
    while distance < length {
        distance = (distance + 0.3).min(length);
        if (surface(&g.map, start + e.heading * distance).y - e.pos.y).abs() > 0.22 {
            length = distance - 0.3;
            break;
        }
    }
    (length > 0.1).then_some((start, start + e.heading * length))
}

fn slam(g: &mut Game, e: &Enemy, prev: f32, hit: &mut Hit) {
    for (i, at) in [0.7, 0.75, 0.8, 0.85, 0.9].into_iter().enumerate() {
        if prev < at
            && e.attack >= at
            && let Some((start, end)) = finger_lane(g, e, i)
        {
            g.events.push(Event::Blast {
                pos: end,
                kind: effect(KNELL),
            });
            let d = g.pos - start;
            let along = d.dot(e.heading);
            if (0. ..=start.distance(end)).contains(&along)
                && d.y.abs() < 0.83
                && d.dot(side(e.heading)).abs() <= 0.97
                && exposed(g, start + CHEST, g.pos + CHEST)
                && exposed(g, start + LOW, g.pos + LOW)
            {
                hit.offer(start, 21.);
            }
        }
    }
}
