//! Pick walkable lanes from the same connected ground anchors as the
//! district. Keep this random stream separate from spawns and loot.
use super::*;
use crate::game::front;
use sapphire_math::{Pcg32, det};
use std::f32::consts::TAU;

fn clear_site(g: &Game, p: Vec3, r: f32) -> bool {
    let m = &g.map;
    m.free(p, r)
        && m.ceiling(p, r) > 3.6
        && m.sites.iter().all(|q| p.distance_squared(*q) > 7. * 7.)
        && m.pads
            .iter()
            .chain(&m.drums)
            .chain(&m.loot)
            .chain(&m.traps)
            .all(|q| p.distance_squared(*q) > 3.25 * 3.25)
        && g.armory
            .cases
            .iter()
            .all(|c| c.pos.distance_squared(p) > 4. * 4.)
}

// The walking capsule is 36 cm wide on either side of its center.
// Oversample at 50 cm spacing with a wider envelope so even thin rails
// cannot lie between samples. Avoid forced launches and kiosk capture.
fn lane(g: &Game, a: Vec3, b: Vec3, from_anchor: bool) -> bool {
    let m = &g.map;
    let v = b - a;
    let crosses = |p: &Vec3| {
        let nearest = a + v * (((*p - a).dot(v) / v.length_squared()).clamp(0., 1.));
        p.distance_squared(nearest)
    };
    if (!from_anchor
        && (m.sites.iter().any(|p| crosses(p) < 4. * 4.)
            || m.pads.iter().any(|p| crosses(p) < 2. * 2.)
            || m.traps.iter().any(|p| crosses(p) < 2. * 2.)))
        || m.drums.iter().any(|p| crosses(p) < 1.25 * 1.25)
    {
        return false;
    }
    let steps = (v.length() * 2.).ceil() as usize;
    (1..=steps).all(|i| {
        let p = a.lerp(b, i as f32 / steps as f32);
        if !from_anchor && m.id == 5 && i * 2 >= steps {
            // Room to fly the complete rotor span past any low canopies.
            m.free(p, 1.42) && m.ceiling(p, 1.42) > 3.6
        } else {
            m.free(p, 0.68)
        }
    })
}

fn run(g: &Game, pickup: Vec3, offset: f32) -> Option<Route> {
    let center = det::atan2(-pickup.x, pickup.z);
    let gate_needed = gated(g.map.id);
    // Prefer the longer return to the station. A launch or sprint always
    // has a continuous ground route. Gates have extra lateral clearance.
    for length in [40., 32., 24., 19.] {
        for j in 0..32 {
            let spoke = if j % 2 == 0 { 1. } else { -1. } * ((j + 1) / 2) as f32;
            let dir = front(center + offset + TAU * spoke / 32.);
            let drop = pickup + dir * length;
            let gate = pickup.lerp(drop, 0.5);
            if clear_site(g, drop, 1.75)
                && (!gate_needed || clear_site(g, gate, GATE) && g.map.ceiling(gate, GATE) > 5.)
                && lane(g, pickup, drop, false)
            {
                return Some(Route { pickup, gate, drop });
            }
        }
    }
    None
}

fn place(g: &Game, site: Vec3, other: Option<Route>, rng: &mut Pcg32) -> Route {
    let mut anchors = Vec::from([site]);
    anchors.extend_from_slice(&g.map.pads);
    anchors[1..].sort_by_key(|p| p.distance_squared(site) as u32);
    anchors.push(Vec3::Z * 10.);
    for anchor in anchors {
        let phase = rng.unit_f32() * TAU;
        for radius in [15., 10., 21., 8.] {
            for i in 0..24 {
                let pickup = anchor + front(phase + TAU * (i * 7 % 24) as f32 / 24.) * radius;
                if other.is_some_and(|r| pickup.distance_squared(r.pickup) < 21. * 21.)
                    || !clear_site(g, pickup, 1.65)
                    || !lane(g, anchor, pickup, true)
                {
                    continue;
                }
                if let Some(route) = run(g, pickup, (rng.unit_f32() - 0.5) * 0.9) {
                    return route;
                }
            }
        }
    }
    // The central forecourt is reserved even on a dense custom street plan.
    let z = if other.is_some_and(|r| r.pickup.z > 0.) {
        -1.
    } else {
        1.
    };
    Route {
        pickup: Vec3::Z * (z * 13.),
        gate: Vec3::ZERO,
        drop: Vec3::Z * (-z * 13.),
    }
}

pub(super) fn routes(g: &Game) -> [Route; 2] {
    let mut rng = Pcg32::new(g.map.seed, 3789 + u64::from(g.map.id));
    let n = rng.below(2) as usize * 2;
    let a = place(g, g.map.sites[n], None, &mut rng);
    let b = place(g, g.map.sites[2 - n], Some(a), &mut rng);
    [a, b]
}
