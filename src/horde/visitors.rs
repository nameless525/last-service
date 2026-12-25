//! District visitors. Their clock is shared with the other hunters. These
//! queries also drive the live previews, including late changes to cover.
use super::hunters::{CHEST, LOW};
use super::nightmares::{exposed, reach};
use super::*;

const EYES: Vec3 = Vec3::new(0., 1.58, 0.);

pub(super) fn can_aim(g: &Game, e: &Enemy) -> bool {
    let ground = surface(&g.map, g.pos);
    match e.kind {
        PORTER => exposed(g, e.pos + CHEST, ground + LOW),
        VOYEUR => exposed(g, e.head_center(), g.pos + EYES),
        LINEN if e.stage == 1 => true,
        LINEN => (e.pos.y - g.pos.y).abs() < 1.3 && exposed(g, e.pos + CHEST, g.pos + CHEST),
        DRAIN => exposed(g, e.head_center(), g.pos + CHEST) && (ground.y - e.pos.y).abs() < 0.45,
        _ => {
            (ground.y - e.pos.y).abs() < 0.45
                && exposed(g, e.pos + LOW, ground + LOW)
                && exposed(g, e.pos + CHEST, ground + CHEST)
        }
    }
}

pub(crate) fn eye_contact(g: &Game, e: &Enemy) -> bool {
    let gaze = e.head_center() - (g.pos + EYES);
    gaze.length_squared() <= 22. * 22.
        && g.forward().dot(gaze.normalize_or_zero()) > 0.73
        && exposed(g, e.pos + CHEST, e.head_center())
        && exposed(g, e.head_center(), g.pos + EYES)
}

pub(crate) fn linen_ally(g: &Game, e: &Enemy, ally: &Enemy) -> bool {
    ally.kind != LINEN
        && ally.dead == 0.
        && ally.hp > 0.
        && ally.hp < ally.max_hp
        && ally.pos.distance_squared(e.pos) <= 9. * 9.
        && exposed(g, e.pos + CHEST, ally.pos + CHEST)
}

pub(super) fn release(g: &mut Game, e: &Enemy, hit: &mut Hit) {
    let kind = effect(e.kind);
    let pos = match e.kind {
        PORTER => e.target,
        VOYEUR => e.head_center(),
        _ => e.pos,
    };
    g.events.push(Event::Blast { pos, kind });
    let d = g.pos - pos;
    let dist = flat(d).length();
    match e.kind {
        PORTER => {
            // Both legs must be open: placing the key, then striking its mark.
            if dist <= 2.25
                && d.y.abs() < 2.5
                && exposed(g, e.pos + CHEST, pos + LOW)
                && exposed(g, pos + LOW, g.pos + CHEST)
                && exposed(g, e.pos + CHEST, g.pos + CHEST)
            {
                hit.offer(pos, 22.);
            }
        }
        VOYEUR if eye_contact(g, e) => hit.offer(pos, 19.),
        LINEN if e.stage == 1 => {
            // The pulse cannot heal another Linen, resurrect a casualty or
            // turn into a surprise swipe when the last patient dies.
            for i in 0..g.enemies.len() {
                if linen_ally(g, e, &g.enemies[i]) {
                    let ally = &mut g.enemies[i];
                    let heal = (ally.max_hp * 0.24).min(34.);
                    ally.hp = (ally.hp + heal).min(ally.max_hp);
                }
            }
        }
        LINEN if dist <= 2.1 && d.dot(e.heading) > 0.4 * dist && can_aim(g, e) => {
            hit.offer(pos, 12.);
        }
        LULLABY if dist <= 8.5 && grounded(g, pos) && hit.damage < 13. => {
            hit.offer(pos, 13.);
            hit.drowsy = true;
        }
        THRESHOLD => {
            let dir = flat(d).normalize_or_zero();
            if dir.dot(e.heading) >= det::cos(0.66)
                && d.y.abs() < 2.15
                && dist <= pos.distance(slam_end(g, e, dir))
                && exposed(g, pos + CHEST, g.pos + CHEST)
            {
                hit.offer(pos, 24.);
            }
        }
        HEIR => {
            if dist <= 2.7 && grounded(g, pos) {
                hit.offer(pos, 23.);
            }
            // Once the bite lands, the ripples stay where they started.
            warn(g, pos, 5.8, 0.57, kind);
            warn(g, pos, 9.2, 1.14, kind);
        }
        _ => {}
    }
}

fn grounded(g: &Game, center: Vec3) -> bool {
    (g.pos.y - center.y).abs() < 0.78
        && exposed(g, center + LOW, g.pos + LOW)
        && exposed(g, center + CHEST, g.pos + CHEST)
}

pub(super) fn ring(g: &Game, h: &Hazard, hit: &mut Hit) {
    let distance = flat(g.pos - h.pos).length();
    if (h.radius - 2.3..=h.radius).contains(&distance) && grounded(g, h.pos) {
        hit.offer(h.pos, 18.);
    }
}

// Limit the projected strip at both ankle and torso height, and stop it
// at a roof edge even if the opposite rooftop is at the same elevation.
fn strip(g: &Game, from: Vec3, dir: Vec3, range: f32) -> Vec3 {
    let limit = range
        .min(reach(g, from + LOW, dir))
        .min(reach(g, from + CHEST, dir));
    let mut distance = 0_f32;
    while distance < limit {
        let next = (distance + 0.25).min(limit);
        if (surface(&g.map, from + dir * next).y - from.y).abs() > 0.22 {
            break;
        }
        distance = next;
    }
    from + dir * distance
}

pub(crate) fn slam_end(g: &Game, e: &Enemy, dir: Vec3) -> Vec3 {
    strip(g, e.pos, dir, 8.)
}

pub(crate) fn phone_lane(g: &Game, e: &Enemy, i: usize) -> Option<(Vec3, Vec3)> {
    let offset = *[0., -2.55, 2.55].get(i)?;
    let from = e.pos + side(e.heading) * offset;
    if !exposed(g, e.pos + LOW, from + LOW)
        || !exposed(g, e.pos + CHEST, from + CHEST)
        || (surface(&g.map, from).y - e.pos.y).abs() > 0.22
    {
        return None;
    }
    let end = strip(g, from, e.heading, 17.);
    (from.distance_squared(end) > 0.01).then_some((from, end))
}

pub(super) fn volley(g: &mut Game, e: &Enemy, prev: f32, hit: &mut Hit) {
    for (i, at) in [0.7, 0.78, 0.86].into_iter().enumerate() {
        if prev < at
            && e.attack >= at
            && let Some((from, end)) = phone_lane(g, e, i)
        {
            g.events.push(Event::Blast {
                pos: end,
                kind: effect(OPERATOR),
            });
            let d = g.pos - from;
            if (0. ..=from.distance(end)).contains(&d.dot(e.heading))
                && d.dot(side(e.heading)).abs() <= 0.85
                && d.y.abs() < 2.1
                && exposed(g, from + CHEST, g.pos + CHEST)
                && exposed(g, from + LOW, g.pos + LOW)
            {
                hit.offer(from, 18.);
            }
        }
    }
}

fn remaining(e: &Enemy) -> f32 {
    let overrun = if e.kind == BROCADE { 1.8 } else { 2.3 };
    ((e.target - e.pos).dot(e.heading) + overrun).max(0.)
}

// A visible path must fit the whole body. Sample more finely than the
// narrowest actor radius to prevent tunnelling through thin doors.
fn path(g: &Game, e: &Enemy, length: f32) -> f32 {
    let mut distance = 0_f32;
    let limit =
        length
            .min(reach(g, e.pos + LOW, e.heading))
            .min(reach(g, e.pos + CHEST, e.heading));
    while distance < limit {
        let step = (distance + 0.17).min(limit);
        let next = e.pos + e.heading * step;
        if actor_pos(g, e, next).distance_squared(next) > 0.0001
            || (surface(&g.map, next).y - e.pos.y).abs() > 0.2
        {
            break;
        }
        distance = step;
    }
    distance
}

pub(crate) fn charge_end(g: &Game, e: &Enemy) -> Vec3 {
    e.pos + e.heading * path(g, e, remaining(e))
}

pub(super) fn charge(g: &Game, e: &mut Enemy, dt: f32, hit: &mut Hit) {
    let (speed, width, ceiling, damage) = if e.kind == BROCADE {
        (15.8, 1.9, 0.78, 17.)
    } else {
        (20.5, 1.2, 1.55, 20.)
    };
    let t = ((e.attack - 0.7) / 0.22).clamp(0., 1.);
    let ramp = (t * 8.).min((1. - t) * 6.).clamp(0., 1.);
    let left = remaining(e);
    let want = (speed * dt * (0.25 + 0.75 * ramp)).min(left);
    // The jaws lead the body, but a player just beyond the painted end of
    // the lane is safe. Clip both distances against the same obstructions.
    let tip = path(g, e, (want + 1.24).min(left));
    let step = want.min(tip);
    e.pos += e.heading * step;
    let d = g.pos - e.pos;
    if d.y.abs() < ceiling
        && (-0.05..=tip - step).contains(&d.dot(e.heading))
        && d.dot(side(e.heading)).abs() <= width
        && exposed(g, e.pos + CHEST, g.pos + CHEST)
        && exposed(g, e.pos + LOW, g.pos + LOW)
    {
        hit.offer(e.pos, damage);
        e.stage = 1;
    } else if step < want || step >= left {
        // Keep the recovery animation running, even after an early collision.
        e.stage = 1;
    }
}
