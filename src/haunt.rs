//! The last passengers. These figures live only in the scene. No colliders,
//! damage, aiming assistance, or draws from the gameplay random streams.
mod figures;
use crate::{
    game::{DT, Event, Game, Phase, front},
    geo::{Mesh, v},
};
use sapphire_math::{Pcg32, Vec3};
use sapphire_render::CameraData;

#[derive(Clone, Debug, Default)]
pub struct Haunt {
    pub reduced: bool,
    scene: Option<Sighting>,
    next: f32,
    serial: u32,
    quiet: f32,
    danger_until: f32,
}

#[derive(Clone, Copy, Debug)]
struct Sighting {
    age: f32,
    side: f32,
    act: Act,
}
#[derive(Clone, Copy, Debug)]
enum Act {
    Queue {
        places: [Option<Vec3>; 5],
        facing: Vec3,
    },
    Double {
        feet: Vec3,
        walked: f32,
        hidden: f32,
    },
    Behind {
        feet: Vec3,
    },
    Rush {
        origin: Option<Vec3>,
        inverted: bool,
    },
}

pub fn reset(g: &mut Game) {
    g.haunt = Haunt {
        reduced: g.haunt.reduced,
        next: 1. + 0.13 * g.map.id as f32,
        ..Default::default()
    };
}

fn ease(t: f32) -> f32 {
    let k = t.clamp(0., 1.);
    k * k * (3. - 2. * k)
}

fn cue(g: &mut Game, pos: Vec3, cue: u8) {
    g.events.push(Event::Haunt { pos, cue });
}

fn quiet(g: &Game) -> bool {
    g.time >= g.haunt.danger_until
        && g.movement.grounded
        && g.dash == 0.
        && g.hurt == 0.
        && g.aim < 0.05
        && !g.fire_held
        && g.recoil == 0.
        && g.slow == 0.
        && g.hp > g.max_hp * 0.22
        && g.defense.is_none()
        && g.dispatch.active.is_none()
        && g.kiosks
            .iter()
            .all(|k| k.progress >= 1. || k.pos.distance_squared(g.pos) > 9.)
        && g.hazards
            .iter()
            .all(|h| h.pos.distance(g.pos) > h.radius + 6.)
        && g.enemies.iter().filter(|e| e.dead == 0.).all(|e| {
            let d = e.pos.distance_squared(g.pos);
            d > 36. && !(d < 400. && (e.attack > 0. || e.casting || e.bound))
        })
}

// Sample a reachable floor and a clear view of the face. Check actual
// geometry so a line of commuters breaks naturally at doors and pillars.
fn place(g: &Game, at: Vec3, eye: Vec3) -> Option<Vec3> {
    let p = at.with_y(g.map.floor(at + Vec3::Y * 0.65, 0.12));
    let head = p + Vec3::Y * 1.56;
    let to = head - eye;
    ((p.y - g.pos.y).abs() < 1.2
        && g.map.resolve_tall(p, 0.33, 1.98).distance_squared(p) < 0.0001
        && g.kiosks.iter().all(|k| k.pos.distance_squared(p) > 2.)
        && g.barrels.iter().all(|b| b.distance_squared(p) > 1.)
        && g.enemies
            .iter()
            .all(|e| e.dead > 0. || e.pos.distance_squared(p) > 2.5)
        && g.trace_world(eye, to.normalize_or_zero(), 0.1) > to.length())
    .then_some(p)
}

fn start(g: &mut Game, mut side: f32) -> Option<Sighting> {
    let f = front(g.yaw);
    let r = f.cross(Vec3::Y);
    let eye = g.camera();
    let step = if g.haunt.reduced {
        0
    } else {
        g.haunt.serial % 3
    };
    if step == 2 {
        // Knock where the player just was. Turning around finds the missing
        // passenger. Ignoring it lets it climb up beside the camera.
        for offset in [1., -1., 0.] {
            for d in [4.8, 3., 1.6] {
                let point = g.pos - f * d + r * (offset * side);
                if let Some(feet) = place(g, point, g.pos + Vec3::Y * 1.6) {
                    cue(g, feet + Vec3::Y * 1.5, 1);
                    return Some(Sighting {
                        age: 0.,
                        side,
                        act: Act::Behind { feet },
                    });
                }
            }
        }
        return None;
    }
    for reach in [7.4, 5.2, 9.8, 3.8] {
        for _ in 0..2 {
            side = -side;
            let line = f + r * (side * if step == 0 { 0.69 } else { 0.45 });
            let at = g.pos + line * reach;
            let Some(feet) = place(g, at, eye) else {
                continue;
            };
            if step == 0 {
                let places =
                    std::array::from_fn(|i| place(g, at + f * ((i as f32 - 2.) * 0.96), eye));
                if places.iter().flatten().count() < 2 {
                    continue;
                }
                cue(g, feet + Vec3::Y, 0);
                return Some(Sighting {
                    age: 0.,
                    side,
                    act: Act::Queue { places, facing: f },
                });
            }
            cue(g, feet + Vec3::Y, 3);
            return Some(Sighting {
                age: 0.,
                side,
                act: Act::Double {
                    feet,
                    walked: 0.,
                    hidden: 0.,
                },
            });
        }
    }
    None
}

fn advance(g: &mut Game, s: &mut Sighting) -> bool {
    s.age += DT;
    let eye = g.camera();
    let f = g.forward();
    let sight = |feet: Vec3| (feet + Vec3::Y * 1.57 - eye).normalize_or_zero().dot(f);
    match &mut s.act {
        Act::Queue { places, .. } => {
            s.age < 3.75 && places.iter().flatten().any(|&p| sight(p) > 0.69)
        }
        Act::Double {
            feet,
            walked,
            hidden,
        } => {
            let watched = sight(*feet) > 0.98;
            if sight(*feet) < 0.77 {
                *hidden += DT;
            } else {
                *hidden = 0.;
            }
            if !watched {
                let delta =
                    (g.pos - *feet).with_y(0.).normalize_or_zero() * DT * (2.4 + 1.8 * s.age);
                if let Some(p) = place(g, *feet + delta, eye) {
                    *feet = p;
                    *walked += delta.length();
                }
            }
            // Break eye contact and it can cross to the other side.
            s.age < 4.2 && *hidden < 0.24 && feet.distance_squared(g.pos) > 4.
        }
        Act::Behind { feet } => {
            // A returning threat can leave the breath unanswered. Wait for
            // another quiet gap, then abandon the scare altogether.
            if g.haunt.quiet < 0.12 {
                return s.age < 3.5;
            }
            let turned = (*feet - g.pos).dot(f) > 0.2
                && sight(*feet) > 0.91
                && g.map.clear(eye, *feet + Vec3::Y * 1.6);
            let pause = if g.reload > 0. {
                0.26
            } else if g.speed > 1. {
                0.39
            } else {
                1.18
            };
            if turned || s.age > pause {
                let inverted = (g.haunt.serial / 3 + g.map.id as u32) % 3 == 1;
                let origin = turned.then_some(*feet + Vec3::Y * 1.61);
                s.age = 0.;
                s.act = Act::Rush { origin, inverted };
            }
            true
        }
        Act::Rush { .. } => {
            if g.haunt.quiet == 0. {
                return false;
            }
            if s.age >= 0.18 && s.age - DT < 0.18 {
                cue(g, eye + f * 0.6, 2);
            }
            s.age < 0.43
        }
    }
}

pub fn tick(g: &mut Game) {
    if g.phase != Phase::Power {
        g.haunt.scene = None;
        return;
    }
    // The longest moving incident (waltz) ends before nine seconds.
    if g.events.contains(&Event::District) {
        g.haunt.danger_until = g.time + 9.;
    }
    g.haunt.quiet = if quiet(g) { g.haunt.quiet + DT } else { 0. };
    if let Some(mut s) = g.haunt.scene.take() {
        if (!g.haunt.reduced || matches!(s.act, Act::Queue { .. })) && advance(g, &mut s) {
            g.haunt.scene = Some(s);
            return;
        }
        let delay = match s.act {
            Act::Queue { .. } if g.haunt.reduced => 22.,
            Act::Queue { .. } => 3.4,
            Act::Double { .. } => 1.8,
            Act::Behind { .. } => 3.,
            Act::Rush { .. } => 13.,
        };
        g.haunt.next = g.time + delay;
        g.haunt.serial += 1;
    }
    if g.time < g.haunt.next
        || g.time < g.haunt.danger_until
        || !g.movement.grounded
        || g.hurt > 0.
        || g.aim > 0.1
        || g.dash > 0.
        || g.defense.is_some()
    {
        return;
    }
    if !g.haunt.reduced && g.haunt.serial % 3 == 2 && g.haunt.quiet < 0.15 {
        return;
    }
    let mut rng = Pcg32::new(g.map.seed, 196 + g.haunt.serial as u64);
    let side = if rng.below(2) == 0 { 1. } else { -1. };
    g.haunt.scene = start(g, side);
    g.haunt.next = g.time + 0.35;
}

pub fn draw(m: &mut Mesh, g: &Game, cam: &CameraData) {
    let Some(s) = g.haunt.scene else { return };
    if g.phase != Phase::Power
        || cam.position.distance_squared(g.camera()) > 0.0001
        || g.aim > 0.1
        || g.hurt > 0.
        || g.dash > 0.
    {
        return;
    }
    let eye = cam.position;
    // Never draw over a real attacker, the reticle, or a close escape lane.
    let visible = |p: Vec3| {
        let d = p + Vec3::Y * 1.5 - eye;
        let ray = d.normalize_or_zero();
        let dot = ray.dot(g.forward());
        (0.68..0.988).contains(&dot)
            && d.length_squared() > 8.
            && g.enemies.iter().all(|e| {
                e.dead > 0. || (e.pos + Vec3::Y - eye).normalize_or_zero().dot(ray) < 0.978
            })
    };
    if let Act::Queue { places, facing } = s.act {
        for (i, p) in places.into_iter().enumerate() {
            if let Some(p) = p
                && visible(p)
            {
                figures::passenger(m, g, p, facing, i, s.age);
            }
        }
        return;
    }
    if g.haunt.reduced {
        return;
    }
    match s.act {
        Act::Double { feet, walked, .. } if visible(feet) => {
            figures::double(m, g, feet, walked, s.age)
        }
        Act::Behind { feet } if g.haunt.quiet > 0. && visible(feet) => {
            figures::double(m, g, feet, 0., s.age + 1.)
        }
        Act::Rush { origin, inverted } => {
            // An unseen passenger clings to the camera arm. Keep its arc
            // relative to the moving shoulder so a sprint cannot overtake it.
            // One caught in the act lunges from its actual spot on the street.
            let start = origin.unwrap_or_else(|| {
                let inv = cam.view.transpose();
                eye - inv.z_axis.truncate() * 1.04
                    + if inverted {
                        inv.y_axis.truncate() * 0.94
                    } else {
                        inv.x_axis.truncate() * s.side * 1.24 - inv.y_axis.truncate() * 0.21
                    }
            });
            figures::rush(m, cam, start, s.side, s.age, inverted)
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
