//! Supply runs are optional. Both calls open after the first defense. The
//! rescued crew bridges the most distant offline terminal from their end.
mod placement;
mod props;
use crate::game::{DT, Event, Game, Phase};
pub use props::draw;
use sapphire_math::Vec3;

pub const COLOR: u32 = 0x79ffad;
const CREW: [&str; 2] = ["A / MEDIC", "B / AMMO"];
const REWARD: [&str; 2] = ["+35 HP", "+12 SHELLS + STOCK"];
const GATE: f32 = 2.6;
const LOAD: f32 = 2.;
const HANDOFF: f32 = 2.5;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Route {
    pub pickup: Vec3,
    pub gate: Vec3,
    pub drop: Vec3,
}

#[derive(Clone, Debug, Default)]
pub struct Dispatch {
    pub routes: [Route; 2],
    pub active: Option<usize>,
    pub saved: Option<usize>,
    pub hold: f32,
    pub passed: bool,
    pub left: f32,
    pub notice: f32,
    loading: Option<usize>,
    elapsed: f32,
    bridged: usize,
    handoff: Vec3,
}

pub fn reset(g: &mut Game) {
    g.dispatch = Dispatch {
        routes: placement::routes(g),
        ..Dispatch::default()
    };
}

pub fn available(g: &Game) -> bool {
    g.phase == Phase::Power
        && g.defense.is_none()
        && (1..3).contains(&g.powered())
        && g.dispatch.saved.is_none()
}

pub fn rule(id: u8) -> &'static str {
    match id {
        0 => "BEAT THE DEPARTURE CLOCK",
        1 => "JUMP OVER THE BLUE WAVE",
        2 => "NO GUNFIRE UNTIL DELIVERY",
        3 => "PROTECT THE VIAL / TAKE NO DAMAGE",
        4 => "DASH THROUGH THE ARC GATE",
        _ => "CATCH THE MOVING SPOTLIGHT",
    }
}

fn gated(id: u8) -> bool {
    matches!(id, 1 | 4)
}

pub fn target(g: &Game) -> Option<Vec3> {
    if !available(g) {
        return None;
    }
    let d = &g.dispatch;
    let r = d.routes[d.active?];
    if gated(g.map.id) && !d.passed {
        return Some(r.gate);
    }
    if g.map.id == 5 {
        // The light travels the last stretch of the same verified lane,
        // so it never points at the wrong side of a wall.
        let t = (d.elapsed * 4.2 / r.gate.distance(r.drop).max(1.)) % 2.;
        return Some(r.drop.lerp(r.gate, (1. - t).abs()));
    }
    Some(r.drop)
}

pub fn prompt(g: &Game) -> Option<(String, String)> {
    let d = &g.dispatch;
    let id = g.map.id;
    if d.notice > 0.
        && let Some(i) = d.saved
    {
        return Some((
            format!("CREW SAFE / TERMINAL {} ONLINE", d.bridged + 1),
            format!("{}   +500   {}", CREW[i], REWARD[i]),
        ));
    }
    if !available(g) {
        return None;
    }
    if let Some(i) = d.active {
        let goal = target(g)?;
        let distance = g.pos.distance(goal);
        let instruction = if gated(id) && d.passed {
            "GATE CLEAR / REACH THE BEACON"
        } else {
            rule(id)
        };
        let title = if id == 0 {
            format!("{}   {:.1} S   {:.0} M", CREW[i], d.left, distance)
        } else {
            format!(
                "{}   {}   {:.0} M",
                CREW[i],
                if gated(id) && !d.passed {
                    "GATE"
                } else {
                    "DELIVER"
                },
                distance
            )
        };
        return Some((title, instruction.into()));
    }
    if let Some(i) = d.loading {
        return Some((
            format!("LOADING {}   {:.0}%", CREW[i], d.hold * 100.),
            rule(id).into(),
        ));
    }
    if d.notice > 0. {
        let why = match id {
            0 => "TRAIN DEPARTED",
            2 => "GUNSHOT DETECTED",
            _ => "VIAL BROKEN",
        };
        return Some((why.into(), "CARGO RETURNED / RETRY AT EITHER RADIO".into()));
    }
    None
}

// If the player changes their mind, walking away or committing to a
// terminal never consumes a route, adds a pursuer or blocks progress.
pub(super) fn abandon(g: &mut Game) {
    let d = &mut g.dispatch;
    d.active = None;
    d.loading = None;
    d.hold = 0.;
    d.elapsed = 0.;
    d.left = 0.;
    d.passed = false;
}

pub fn tick(g: &mut Game) {
    g.dispatch.notice = (g.dispatch.notice - DT).max(0.);
    if !available(g) {
        abandon(g);
        return;
    }
    let Some(i) = g.dispatch.active else {
        let d = &mut g.dispatch;
        let near = d.routes.iter().position(|r| {
            g.pos.distance(r.pickup) <= LOAD && g.map.clear(g.pos + Vec3::Y, r.pickup + Vec3::Y)
        });
        if d.loading != near {
            d.hold = 0.;
        }
        d.loading = near;
        if let Some(i) = near {
            d.hold = (d.hold + DT / 0.65).min(1.);
            d.notice = 0.;
            if d.hold >= 1. {
                let r = d.routes[i];
                d.left = if g.map.id == 0 {
                    2.0 + r.pickup.distance(r.drop) / 7.2
                } else {
                    0.
                };
                d.active = Some(i);
                d.loading = None;
                d.hold = 0.;
                g.events.push(Event::Pickup {
                    pos: r.pickup,
                    health: i == 0,
                });
            }
        }
        return;
    };
    let d = &mut g.dispatch;
    d.elapsed += DT;
    d.left = (d.left - DT).max(0.);
    let id = g.map.id;
    let failed = match id {
        0 => d.left <= 0.,
        2 => g.events.iter().any(|e| matches!(e, Event::Shot { .. })),
        3 => g.events.iter().any(|e| matches!(e, Event::Hurt { .. })),
        _ => false,
    };
    if failed {
        abandon(g);
        g.dispatch.notice = 3.;
        return;
    }
    let r = d.routes[i];
    if gated(id) && !d.passed {
        let height = g.pos.y - r.gate.y;
        if g.pos.with_y(r.gate.y).distance(r.gate) <= GATE
            && height < 3.
            && if id == 1 {
                height > 0.45 && !g.movement.grounded
            } else {
                g.dash > 0.
            }
        {
            d.passed = true;
            g.events.push(Event::Pad);
        }
        return;
    }
    if let Some(pos) = target(g)
        && g.pos.distance(pos) <= HANDOFF
        && g.map.clear(g.pos + Vec3::Y, pos + Vec3::Y)
    {
        deliver(g, i, pos);
    }
}

fn deliver(g: &mut Game, i: usize, pos: Vec3) {
    let Some((index, kiosk)) = g
        .kiosks
        .iter_mut()
        .enumerate()
        .filter(|(_, k)| k.progress < 1.)
        .max_by(|(_, a), (_, b)| {
            a.pos
                .distance_squared(pos)
                .total_cmp(&b.pos.distance_squared(pos))
        })
    else {
        return;
    };
    kiosk.progress = 1.;
    abandon(g);
    g.dispatch.saved = Some(i);
    g.dispatch.bridged = index;
    g.dispatch.handoff = pos;
    g.dispatch.notice = 4.;
    g.score = g.score.saturating_add(500);
    if i == 0 {
        g.hp = (g.hp + 35.).min(g.max_hp);
    } else {
        g.reserve = (g.reserve + 12).min(36);
        for (j, (stock, n)) in g.stocks.iter_mut().zip([24, 6, 34, 5]).enumerate() {
            if g.armory.owned[j + 2] {
                *stock = (*stock + n).min([72, 18, 102, 15][j]);
            }
        }
    }
    g.events.push(Event::Power { pos });
    g.spawn_cd = g.spawn_cd.max(3.2);
    g.repel(pos, 6.);
    // Keep the district's featured encounter even on the shortcut.
    g.featured_encounter();
}

#[cfg(test)]
mod tests;
