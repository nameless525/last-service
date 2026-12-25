//! The rare hunters each commit to a single readable attack. Windup
//! length stays fixed at high threat. Only pursuit speed scales.
use super::*;

const CHEST: Vec3 = Vec3::new(0., 0.98, 0.);
const EYES: Vec3 = Vec3::new(0., 1.58, 0.);
const CHARGE_END: f32 = 0.92;

// Collision and telegraphs share this footprint. Discard flanks which
// would fall through a roof edge, onto another floor or across a wall.
pub(crate) fn storm_point(g: &Game, e: &Enemy, index: usize) -> Option<Vec3> {
    let offset = *[0., 3.6, -3.6].get(index)?;
    let p = surface(&g.map, e.target + side(e.heading) * offset);
    ((p.y - e.target.y).abs() < 0.42
        && g.map.ceiling(p, 0.08).is_infinite()
        && g.map.resolve(p, 0.08).distance_squared(p) < 0.001
        && clear(&g.map, e.target, p)
        && exposed(g, e.pos + CHEST, p + CHEST))
    .then_some(p)
}

// Match bullet cover, including the actual oriented plate of a Bulwark.
// Do this again at impact so freshly acquired cover always counts.
pub(super) fn exposed(g: &Game, start: Vec3, end: Vec3) -> bool {
    let delta = end - start;
    let ray = delta.normalize_or_zero();
    let distance = delta.length() - 0.005;
    distance <= reach(g, start, ray)
}

pub(super) fn reach(g: &Game, start: Vec3, ray: Vec3) -> f32 {
    let mut distance = g.trace_world(start, ray, 0.);
    for &base in &g.barrels {
        distance = distance.min(crate::game::box_hit(
            start - base - Vec3::Y * 0.59,
            ray,
            Vec3::new(0.38, 0.59, 0.38),
        ));
    }
    for shield in g
        .enemies
        .iter()
        .filter(|e| e.kind == BULWARK && e.dead == 0.)
    {
        let f = crate::game::front(shield.yaw);
        let local = |v: Vec3| Vec3::new(v.dot(side(f)), v.y, v.dot(f));
        let origin = local(start - shield.pos) - Vec3::new(0., 1.02, 0.52);
        distance = distance.min(crate::game::box_hit(
            origin,
            local(ray),
            Vec3::new(0.41, 0.50, 0.045),
        ));
    }
    distance
}

fn ready(g: &Game, e: &Enemy) -> bool {
    if e.cooldown > 0. || e.special > 0. {
        return false;
    }
    let d = g.pos - e.pos;
    match e.kind {
        SERAPH => d.length_squared() < 21. * 21. && g.map.clear(e.head_center(), g.pos + EYES),
        HART => {
            e.vy == 0.
                && d.length_squared() < 22. * 22.
                && exposed(g, e.pos + CHEST, surface(&g.map, g.pos) + CHEST)
        }
        LURE => {
            e.vy == 0.
                && d.y.abs() < 1.25
                && flat(d).length_squared() < 11.6 * 11.6
                && exposed(g, e.pos + CHEST, g.pos + CHEST)
        }
        CHOIR => flat(d).length_squared() < 14. * 14. && exposed(g, e.pos + CHEST, g.pos + CHEST),
        HUSH => {
            e.vy == 0. && d.length_squared() < 20. * 20. && exposed(g, e.pos + CHEST, g.pos + CHEST)
        }
        MEDUSA => {
            d.length_squared() < 24. * 24.
                && g.map.ceiling(g.pos, 0.08).is_infinite()
                && exposed(g, e.pos + CHEST, surface(&g.map, g.pos) + CHEST)
        }
        CROOKED | RAT_KING => {
            let range = if e.kind == CROOKED { 15. } else { 18. };
            e.vy == 0.
                && d.y.abs() < 0.75
                && d.length_squared() < range * range
                && exposed(g, e.pos + CHEST, g.pos + CHEST)
                && g.map.clear(e.pos + Vec3::Y * 0.25, g.pos + Vec3::Y * 0.25)
        }
        MAW => {
            e.vy == 0.
                && d.length_squared() < 15.5 * 15.5
                && g.map.clear(e.head_center(), g.pos + CHEST)
        }
        _ => {
            e.vy == 0.
                && d.y.abs() < 0.85
                && d.length_squared() < 14. * 14.
                && clear(&g.map, e.pos, g.pos)
        }
    }
}

fn aim(g: &Game, e: &mut Enemy) {
    e.target = match e.kind {
        SERAPH => g.pos + EYES,
        MAW => g.pos + CHEST,
        HART | MEDUSA => surface(&g.map, g.pos),
        LURE | CHOIR | HUSH | CROOKED | RAT_KING => g.pos,
        _ => prediction(g, e, 0.44),
    };
    e.heading = flat(e.target - e.pos).normalize_or(e.heading);
    e.yaw = yaw(e.heading);
    if e.kind == CHOIR {
        e.target = e.pos.with_y(surface(&g.map, g.pos).y);
    }
}

pub(super) fn step(g: &mut Game, e: &mut Enemy, dt: f32, hit: &mut Hit, pace: f32) {
    if e.attack == 0. {
        e.stage = 0;
        if !ready(g, e) {
            return pursue(g, e, dt, pace);
        }
        e.casting = true;
        aim(g, e);
        g.events.push(Event::Warning {
            pos: if matches!(e.kind, HART | MEDUSA) {
                e.target
            } else {
                e.pos
            },
            kind: effect(e.kind),
        });
    }

    let (wind, lock, recover, delay) = match e.kind {
        SERAPH => (1.32, 0.7, 0.76, 3.9),
        MAW => (0.90, 0.35, 0.6, 3.45),
        HART => (1.2, 0., 0.8, 3.6),
        LURE => (1.36, 0.18, 0.94, 3.3),
        CHOIR => (1.16, 0.7, 1.875, 4.6),
        HUSH => (1.68, 0.7, 0.85, 4.2),
        MEDUSA => (1.4, 0.24, 1.35, 4.5),
        CROOKED => (1., 0.28, 1.2, 3.45),
        RAT_KING => (1.3, 0.25, 1.5, 4.1),
        _ => (0.89, 0.29, 1.18, 3.6),
    };
    let previous = e.attack;
    if e.attack < 0.7 {
        if e.attack > 0. && e.attack < lock {
            aim(g, e);
        }
        if e.kind == SERAPH {
            altitude_step(g, e, dt, g.pos.y + 0.45);
        } else if e.kind == CHOIR {
            altitude_step(g, e, dt, e.target.y + 1.2);
        } else if e.kind == MEDUSA {
            altitude_step(g, e, dt, e.target.y + 5.4);
        } else if e.kind == HUSH
            && previous >= 0.3
            && e.stage == 0
            && g.events.iter().any(|ev| matches!(ev, Event::Shot { .. }))
            && exposed(g, e.pos + CHEST, g.pos + CHEST)
        {
            // Shot events are emitted by the weapon this tick. Holding
            // the trigger during reload or dry fire makes no noise.
            e.stage = 1;
        }
        e.attack += dt * 0.7 / wind;
        if e.attack < 0.7 {
            return;
        }
        e.attack = 0.7;
        e.special = delay;
        match e.kind {
            SERAPH => {
                let gaze = e.head_center() - (g.pos + EYES);
                g.events.push(Event::Blast {
                    pos: e.head_center(),
                    kind: ECLIPSE,
                });
                // This is mutual eye contact. Looking away at the flash
                // works even if the player stared for the entire descent.
                if gaze.length_squared() < 23. * 23.
                    && g.forward().dot(gaze.normalize_or_zero()) > 0.42
                    && g.map.clear(e.head_center(), g.pos + EYES)
                {
                    hit.offer(e.pos, 27.);
                }
            }
            MAW => lash(g, e, hit),
            HART => {
                g.events.push(Event::Blast {
                    pos: e.target,
                    kind: GRASP,
                });
                let d = g.pos - e.target;
                if flat(d).length_squared() <= 2.65 * 2.65
                    && d.y.abs() < 2.4
                    && exposed(g, e.pos + CHEST, g.pos + CHEST)
                    && g.map.clear(e.target + Vec3::Y * 0.22, g.pos + CHEST)
                {
                    hit.offer(e.pos, 21.);
                }
            }
            LURE => {
                g.events.push(Event::Blast {
                    pos: e.pos + e.heading * 1.45,
                    kind: BITE,
                });
                if in_cone(g, e, 2.8) {
                    hit.offer(e.pos, 32.);
                }
            }
            CHOIR | MEDUSA => e.vy = 0.,
            HUSH => {
                if e.stage == 1 {
                    g.events.push(Event::Blast {
                        pos: e.head_center(),
                        kind: REBUKE,
                    });
                    if e.pos.distance_squared(g.pos) < 23. * 23.
                        && exposed(g, e.pos + CHEST, g.pos + CHEST)
                    {
                        hit.offer(e.pos, 22.);
                    }
                }
            }
            RAT_KING => {
                e.target = e.pos;
                g.events.push(Event::Blast {
                    pos: e.pos,
                    kind: SWARM,
                });
            }
            _ => g.events.push(Event::Blast {
                pos: e.pos,
                kind: effect(e.kind),
            }),
        }
    } else {
        e.attack += dt * 0.3 / recover;
        if e.kind == SERAPH {
            altitude_step(g, e, dt, g.pos.y + 3.2);
        }
    }
    if e.kind == MEDUSA {
        storm(g, e, hit, previous);
    } else if e.kind == RAT_KING && previous >= 0.7 && e.attack < 0.94 && e.stage != 1 {
        swarm(g, e, hit, dt);
    } else if (e.kind == CROOKED && previous < 0.94)
        || (e.kind == PROCESSION && previous < CHARGE_END)
    {
        charge(g, e, hit, dt);
    }
    if e.kind == CHOIR {
        for (release, bit) in [(0.7, 1), (0.86, 2)] {
            if previous < release && e.attack >= release {
                g.events.push(Event::Blast {
                    pos: e.target,
                    kind: HYMN,
                });
            }
            if (release..=release + 0.12).contains(&e.attack) && e.stage & bit == 0 {
                let radius = (e.attack - release) * 125.;
                let d = g.pos - e.target;
                let distance = flat(d).length();
                if distance <= radius + 0.3 {
                    // Consume a crossing even if it was jumped or dodged.
                    // Landing inside the hollow ring is always safe.
                    e.stage |= bit;
                    if distance >= radius - 0.3
                        && d.y.abs() < 0.85
                        && exposed(g, e.target + CHEST, g.pos + CHEST)
                        && g.map.clear(e.pos + CHEST, e.target + CHEST)
                    {
                        hit.offer(e.pos, 14.);
                    }
                }
            }
        }
    }
    if e.attack >= 1. {
        e.attack = 0.;
        e.casting = false;
    }
}

fn storm(g: &mut Game, e: &Enemy, hit: &mut Hit, previous: f32) {
    for (i, release) in [0.7, 0.8, 0.9].into_iter().enumerate() {
        if previous < release
            && e.attack >= release
            && let Some(pos) = storm_point(g, e, i)
        {
            g.events.push(Event::Blast { pos, kind: STORM });
            // A roof above the player protects even the portion of the
            // footprint overlapping a doorway. Check the caster's ray too.
            let d = g.pos - pos;
            if flat(d).length_squared() <= 2.35 * 2.35
                && d.y.abs() < 4.5
                && g.map.ceiling(g.pos, 0.08).is_infinite()
                && exposed(g, e.pos + CHEST, g.pos + CHEST)
                && exposed(g, pos + Vec3::Y * 0.24, g.pos + CHEST)
            {
                hit.offer(pos, 19.);
            }
        }
    }
}

// During recovery the target is the centre of the running pack. The
// original heading never changes, even if the caster is knocked aside.
fn swarm(g: &Game, e: &mut Enemy, hit: &mut Hit, dt: f32) {
    let next = e.target + e.heading * (16. * dt);
    let p = surface(&g.map, next);
    if (p.y - next.y).abs() > 0.16
        || g.map.resolve(p, 0.13).distance_squared(p) > 0.001
        || !exposed(g, e.target + CHEST, p + CHEST)
    {
        e.stage = 1;
        return;
    }
    e.target = p;
    let d = g.pos - p;
    if e.stage == 0
        && d.dot(e.heading).abs() <= 1.5
        && d.dot(side(e.heading)).abs() <= 1.9
        && d.y.abs() < 0.85
        && g.map.clear(p + Vec3::Y * 0.18, g.pos + Vec3::Y * 0.18)
        && exposed(g, p + CHEST, g.pos + CHEST)
    {
        hit.offer(p, 18.);
        e.stage = 2;
    }
}

fn in_cone(g: &Game, e: &Enemy, range: f32) -> bool {
    let d = g.pos - e.pos;
    let dist = flat(d).length();
    d.y.abs() < 1.25 && dist <= range
        && e.heading.dot(d) >= 0.87462 * dist // cos(29 degrees)
        && exposed(g, e.pos + CHEST, g.pos + CHEST)
}

fn lash(g: &mut Game, e: &mut Enemy, hit: &mut Hit) {
    // The tongue can catch someone who steps forward along its length,
    // but never extends past its locked endpoint or through a new blocker.
    let mouth = e.head_center();
    let axis = (e.target - mouth).normalize_or_zero();
    let reach = mouth
        .distance(e.target)
        .min(16.)
        .min(g.map.trace(mouth, axis, 0.));
    e.target = mouth + axis * reach;
    let player = g.pos + CHEST;
    let along = (player - mouth).dot(axis).clamp(0., reach);
    let nearest = mouth + axis * along;
    g.events.push(Event::Blast {
        pos: e.target,
        kind: TONGUE,
    });
    if nearest.distance_squared(player) <= 0.77 * 0.77
        && g.map.clear(mouth, player)
        && hit.damage < 15.
    {
        hit.offer(e.pos, 15.);
        hit.tether = Some(e.id);
    }
}

fn charge(g: &mut Game, e: &mut Enemy, hit: &mut Hit, dt: f32) {
    let low = e.kind == CROOKED;
    let (overshoot, speed, height, width, end) = if low {
        (3., 21., 0.85, 1.25, 0.94)
    } else {
        (2.4, 20., 1.12, 1.42, CHARGE_END)
    };
    let remaining = (e.target - e.pos).dot(e.heading) + overshoot;
    let step = (speed * dt).min(remaining.max(0.));
    let next = actor_pos(g, e, e.pos + e.heading * step);
    let shielded = low && !exposed(g, e.pos + CHEST, next + CHEST);
    let blocked = shielded || (next - e.pos).dot(e.heading) < step * 0.8;
    let floor = g.map.floor(next, e.radius() * 0.8);
    let ledge = e.pos.y - floor > 0.3;
    if !ledge && !shielded {
        e.pos = next;
    }
    let d = g.pos - e.pos;
    let contact = d.y.abs() < height
        && flat(d).length_squared() < width * width
        && flat(d).dot(e.heading) > -0.1
        && (!low || exposed(g, e.pos + CHEST, g.pos + CHEST))
        && clear(&g.map, e.pos, g.pos);
    if contact {
        hit.offer(e.pos, if low { 19. } else { 23. });
    }
    if contact || ledge || blocked || remaining <= step || e.attack >= end {
        e.attack = end;
        // Give a stationary victim time to get clear after the initial hit.
        if !low {
            warn(g, e.pos, 3.35, 0.96, SCREAM);
        }
    }
}

// Update attachments after crowd separation. Reeling is a series of small
// player-controller moves. A dash or an obstruction immediately lets go.
pub(super) fn follow(g: &mut Game, dt: f32) {
    for i in 0..g.enemies.len() {
        let e = &g.enemies[i];
        if e.kind == PROCESSION {
            trail(&g.map, &g.kiosks, &mut g.enemies[i]);
        } else if e.kind == LURE
            && e.dead == 0.
            && e.casting
            && (0.18..0.7).contains(&e.attack)
            && g.dash <= 0.
            && g.invulnerable <= 0.
            && in_cone(g, e, 12.)
        {
            // Pull along the locked axis. The player retains full lateral
            // control and can peel off the narrowing edge of the cone.
            let ahead = (g.pos - e.pos).dot(e.heading);
            let pull = (ahead - e.radius() - 0.45).clamp(0., 10.8 * dt);
            g.pos = crate::motion::collide(g, g.pos - e.heading * pull);
        } else if e.kind == MAW && e.stage == 1 {
            if !e.casting
                || e.dead > 0.
                || e.attack >= 0.88
                || g.dash > 0.
                || !g.map.clear(e.head_center(), g.pos + CHEST)
            {
                g.enemies[i].stage = 0;
                continue;
            }
            let toward = flat(e.pos - g.pos);
            let pull = (toward.length() - 1.35).clamp(0., 11.5 * dt);
            let dest = g.pos + toward.normalize_or_zero() * pull;
            g.pos = crate::motion::collide(g, dest);
            if pull == 0. || g.pos.distance_squared(dest) > 0.001 {
                g.enemies[i].stage = 0;
            }
            g.enemies[i].target = g.pos + CHEST;
        }
    }
}

fn trail(map: &District, kiosks: &[Kiosk; 3], e: &mut Enemy) {
    const SPACING: f32 = 0.57;
    let mut lead = e.pos;
    let mut back = -crate::game::front(e.yaw);
    for i in 0..e.train.len() {
        let old = e.train[i];
        if old != Vec3::ZERO {
            back = (old - lead).normalize_or(back);
        }
        let desired = lead + back * SPACING;
        let mut p = resolve(map, kiosks, desired, 0.34);
        p.y = p.y.max(0.);
        // A wall stops only the normal part of a link. Slide the remaining
        // length along its face to keep the masks spaced around corners.
        if let Some(normal) = (p - desired).try_normalize() {
            let depth = (p - lead).dot(normal);
            let tangent = back - normal * back.dot(normal);
            if let Some(axis) = tangent.try_normalize() {
                let length = (SPACING * SPACING - depth * depth).max(0.).sqrt();
                p = resolve(map, kiosks, lead + normal * depth + axis * length, 0.34);
            }
        }
        p.y = p.y.max(0.);
        // Let the tail emerge from narrow spawn points as the head moves
        // away. Never invent a hitbox on the opposite side of a wall.
        if p == Vec3::ZERO
            || !(0.46..=0.65).contains(&lead.distance(p))
            || !map.clear(lead + Vec3::Y * 0.35, p + Vec3::Y * 0.35)
        {
            e.train[i..].fill(Vec3::ZERO);
            break;
        }
        e.train[i] = p;
        back = (p - lead).normalize_or(back);
        lead = p;
    }
}
