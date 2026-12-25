//! District hunters use the same release frames as the combat simulation.
use super::*;
use crate::horde::{
    charge_end, eye_contact, finger_lane, hunter_lock, mine_point, phone_lane, slam_end,
    wind_seconds,
};

fn cue(attack: &'static str, action: &'static str, color: u32, progress: f32) -> Warning {
    Warning {
        attack,
        action,
        color,
        progress: progress.clamp(0., 1.),
    }
}

fn on_line(point: Vec3, start: Vec3, end: Vec3, radius: f32) -> bool {
    let axis = end - start;
    let t = (point - start).dot(axis) / axis.length_squared().max(0.0001);
    point.distance_squared(start + axis * t.clamp(0., 1.)) <= radius * radius
}

// Mines, rings and acid can outlive their owner. Prefer the next impact even if
// several hazards overlap or appear out of order.
pub(super) fn hazard(g: &Game) -> Option<Warning> {
    g.hazards
        .iter()
        .filter_map(|h| {
            let offset = g.pos - h.pos;
            if h.life <= 0. || !matches!(h.kind, 41 | 43 | 61) {
                return None;
            }
            let distance = offset.with_y(0.).length();
            if distance > h.radius {
                return None;
            }
            let (name, action) = match h.kind {
                41 if offset.y.abs() < 0.75 => ("ACID", "MOVE OFF THE POOL"),
                43 if offset.y.abs() < 1.6 => ("DOLL MINE", "LEAVE THE CIRCLE"),
                61 if offset.y.abs() < 0.78 && distance >= h.radius - 2.3 => {
                    let action = if h.life > 0.44 {
                        "LEAVE THE RING"
                    } else {
                        "JUMP NOW"
                    };
                    ("AFTERSHOCK", action)
                }
                _ => return None,
            };
            let active = h.kind == 41 && h.ttl > 2.;
            let eta = if active { 0. } else { h.life };
            Some((eta, cue(name, action, RED, 1. - eta / h.ttl)))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, w)| w)
}

// Time the jump to the lane beneath the player, even if a neighbouring
// finger has already struck.
fn fingers(g: &Game, e: &Enemy) -> Option<Warning> {
    if e.attack >= 0.9 {
        return None;
    }
    let progress = e.attack / 0.7;
    if e.attack < 0.22 {
        return Some(cue("FINGERS", "MOVE SIDEWAYS", GOLD, progress));
    }
    for (i, release) in [0.7, 0.75, 0.8, 0.85, 0.9].into_iter().enumerate() {
        if e.attack >= release {
            continue;
        }
        let Some((a, b)) = finger_lane(g, e, i) else {
            continue;
        };
        let along = (g.pos - a).dot(e.heading);
        if !(0. ..=a.distance(b)).contains(&along)
            || !on_line(g.pos.with_y(0.), a.with_y(0.), b.with_y(0.), 0.97)
        {
            continue;
        }
        let eta =
            (0.7 - e.attack).max(0.) * 1.17 / 0.7 + (release - e.attack.max(0.7)) * 1.54 / 0.3;
        let (action, color) = if eta <= 0.44 {
            ("JUMP NOW", RED)
        } else {
            ("PREPARE TO JUMP", GOLD)
        };
        return Some(cue("FINGERS", action, color, 1. - eta / 1.17));
    }
    Some(cue("FINGERS", "STAY CLEAR", MINT, progress))
}

fn rush(g: &Game, e: &Enemy) -> Option<Warning> {
    if e.attack >= 0.92 {
        return None;
    }
    let progress = e.attack / 0.7;
    let (name, lock, width, extra) = match e.kind {
        37 => ("POUNCE", 0.43, 1.44, 1.9),
        39 => ("LUNGE", 0.31, 1.5, 1.4),
        _ => ("SKIM", 0.29, 1.4, 2.8),
    };
    let delta = (g.pos - e.pos).with_y(0.);
    let along = delta.dot(e.heading);
    let end = (e.target - e.pos).dot(e.heading) + extra;
    if e.attack >= lock
        && (along < -0.2
            || along > end + width
            || (delta - along * e.heading).length_squared() > width * width)
    {
        return Some(cue(name, "STAY CLEAR", MINT, progress));
    }
    let (action, color) = match e.kind {
        37 if e.attack < lock => ("WAIT FOR THE LUNGE", GOLD),
        39 if e.attack < 0.7 && g.reload <= 0. => ("FACE HER", RED),
        44 => {
            let eta = (0.7 - e.attack).max(0.) * 0.93 / 0.7 + (along - width).max(0.) / 22.;
            if eta > 0.46 {
                ("PREPARE TO JUMP", GOLD)
            } else {
                ("JUMP NOW", RED)
            }
        }
        _ if g.dash_cd <= 0. => ("DODGE SIDEWAYS", RED),
        _ => ("SIDESTEP", RED),
    };
    Some(cue(name, action, color, progress))
}

// The warning follows the live charge down the lane and clears as soon
// as it hits a wall, reaches its end or connects with the player.
fn charge(g: &Game, e: &Enemy) -> Option<Warning> {
    if e.stage != 0 || e.attack >= 0.92 {
        return None;
    }
    let (name, width) = if e.kind == 48 {
        ("SCUTTLE", 1.2)
    } else {
        ("ROLLING BITE", 1.9)
    };
    let progress = e.attack / 0.7;
    if e.attack < hunter_lock(e.kind) {
        return Some(cue(name, "KEEP MOVING", GOLD, progress));
    }
    let delta = (g.pos - e.pos).with_y(0.);
    let along = delta.dot(e.heading);
    if along < -0.05
        || (delta - along * e.heading).length_squared() > width * width
        || along > e.pos.distance(charge_end(g, e))
    {
        return Some(cue(name, "STAY CLEAR", MINT, progress));
    }
    if e.kind == 48 {
        return Some(cue(name, "SIDESTEP", RED, progress));
    }
    // The roll starts at a quarter of top speed and accelerates into the bite.
    let eta = wind_seconds(e) + (along - 1.24).max(0.) / 15.8;
    Some(jump(name, eta, progress))
}

fn jump(name: &'static str, eta: f32, progress: f32) -> Warning {
    if eta > 0.44 {
        cue(name, "PREPARE TO JUMP", GOLD, progress)
    } else {
        cue(name, "JUMP NOW", RED, progress)
    }
}

// Once a pair of handsets fires, the lane it covered is safe to re-enter.
fn phones(g: &Game, e: &Enemy) -> Option<Warning> {
    if e.attack >= 0.86 {
        return None;
    }
    if e.attack < hunter_lock(e.kind) {
        return Some(cue("VOLLEY", "KEEP MOVING", GOLD, e.attack / 0.7));
    }
    for (i, release) in [0.7, 0.78, 0.86].into_iter().enumerate() {
        if e.attack >= release {
            continue;
        }
        let Some((a, b)) = phone_lane(g, e, i) else {
            continue;
        };
        let delta = g.pos - a;
        let along = delta.dot(e.heading);
        if delta.y.abs() < 2.1
            && (0. ..=a.distance(b)).contains(&along)
            && (delta.with_y(0.) - along * e.heading).length_squared() <= 0.85 * 0.85
        {
            let action = if e.attack < 0.7 {
                "LEAVE THE LANE"
            } else {
                "MOVE TO THE CENTER"
            };
            let name = ["VOLLEY 1/3", "VOLLEY 2/3", "VOLLEY 3/3"][i];
            return Some(cue(name, action, RED, e.attack / release));
        }
    }
    Some(cue("VOLLEY", "STAY CLEAR", MINT, e.attack / 0.86))
}

pub(super) fn warning(g: &Game, e: &Enemy) -> Option<Warning> {
    if !e.casting || e.attack <= 0. {
        return None;
    }
    let wind = e.attack < 0.7;
    let mut progress = e.attack / 0.7;
    let in_circle =
        |p: Vec3, radius: f32| (g.pos - p).with_y(0.).length_squared() <= radius * radius;
    let (name, action, color) = match e.kind {
        35 | 41 | 52 if wind => {
            let (name, radius) = match e.kind {
                35 => ("BEAM", 0.76),
                41 => ("HARPOON", 0.7),
                _ => ("HAIR", 0.82),
            };
            let head = e.head_center();
            let chest = g.pos + Vec3::Y * 0.98;
            if e.attack < hunter_lock(e.kind) {
                (name, "KEEP MOVING", GOLD)
            } else if !g.map.clear(head, chest) || !on_line(chest, head, e.target, radius) {
                (name, "STAY CLEAR", MINT)
            } else if e.kind == 41 {
                (name, "TAKE COVER", RED)
            } else {
                (name, "SIDESTEP", RED)
            }
        }
        36 if wind => {
            if e.attack < 0.34 {
                ("ACID", "KEEP MOVING", GOLD)
            } else if in_circle(e.target, 2.5) {
                ("ACID", "LEAVE THE CIRCLE", RED)
            } else {
                ("ACID", "SHOOT THE FACE", MINT)
            }
        }
        37 | 39 | 44 => return rush(g, e),
        38 if wind => {
            if e.attack < 0.24 {
                ("DOLL MINES", "KEEP MOVING", GOLD)
            } else if (0..3)
                .filter_map(|i| mine_point(g, e, i))
                .any(|p| in_circle(p, 2.05))
            {
                ("DOLL MINES", "CLEAR THE CIRCLES", RED)
            } else {
                ("DOLL MINES", "STAY CLEAR", MINT)
            }
        }
        40 if wind => ("HATCHING", "SHOOT THE HEAD", GOLD),
        41 | 42 | 52 if !wind && e.stage == 1 => {
            let end = match e.kind {
                41 => 0.94,
                52 => 0.905,
                _ => 0.88,
            };
            if e.attack >= end {
                return None;
            }
            progress = (e.attack - 0.7) / (end - 0.7);
            if g.dash_cd <= 0. {
                ("SNARED", "DASH TO BREAK FREE", RED)
            } else if e.kind != 42 {
                ("SNARED", "BREAK LINE OF SIGHT", RED)
            } else {
                ("SNARED", "SHOOT LOW", RED)
            }
        }
        42 if wind => {
            if in_circle(e.target, 4.1) {
                ("SNARE", "LEAVE THE CIRCLE", RED)
            } else {
                ("SNARE", "SHOOT LOW", MINT)
            }
        }
        43 if e.attack < 0.7 + 0.48 * 0.3 / 0.95 => {
            let name = if e.stage == 0 { "LEAP 1/2" } else { "LEAP 2/2" };
            if e.attack >= 0.3 && !in_circle(e.target, 1.95) {
                (name, "STAY CLEAR", MINT)
            } else if e.stage == 0 {
                (name, "SIDESTEP", RED)
            } else {
                (name, "REVERSE DIRECTION", RED)
            }
        }
        45 => return fingers(g, e),
        46 if wind => {
            if e.attack < 0.28 {
                ("DECOY", "KEEP MOVING", GOLD)
            } else if in_circle(e.target, 2.85) {
                ("BLAST", "LEAVE THE CIRCLE", RED)
            } else {
                ("BLAST", "STAY CLEAR", MINT)
            }
        }
        47 if wind => {
            if e.attack < hunter_lock(e.kind) {
                ("KEY", "KEEP MOVING", GOLD)
            } else if in_circle(e.target, 2.25) && (g.pos.y - e.target.y).abs() < 2.5 {
                ("KEY", "LEAVE THE MARK", RED)
            } else {
                ("KEY", "STAY CLEAR", MINT)
            }
        }
        48 | 49 => return charge(g, e),
        50 if wind => {
            if eye_contact(g, e) {
                ("FLASH", "TURN AWAY OR TAKE COVER", RED)
            } else {
                ("FLASH", "KEEP LOOKING AWAY", MINT)
            }
        }
        51 if wind && e.stage == 1 => ("HEALING", "SHOOT THE HEAD", GOLD),
        51 if wind => {
            let offset = (g.pos - e.pos).with_y(0.);
            if in_circle(e.pos, 2.1) && offset.dot(e.heading) > 0.4 * offset.length() {
                ("SWIPE", "BACK AWAY", RED)
            } else {
                ("SWIPE", "STAY CLEAR", MINT)
            }
        }
        53 if wind => {
            if in_circle(e.pos, 8.5) {
                return Some(jump("SLEEP", wind_seconds(e), progress));
            }
            ("SLEEP", "STAY CLEAR", MINT)
        }
        54 => return phones(g, e),
        55 if wind => {
            let delta = (g.pos - e.pos).with_y(0.);
            let dir = delta.normalize_or_zero();
            if e.attack < hunter_lock(e.kind) {
                ("DOOR SLAM", "CIRCLE BEHIND", GOLD)
            } else if dir.dot(e.heading) >= 0.66_f32.cos()
                && (g.pos.y - e.pos.y).abs() < 2.15
                && delta.length() <= e.pos.distance(slam_end(g, e, dir))
            {
                ("DOOR SLAM", "LEAVE THE ARC", RED)
            } else {
                ("DOOR SLAM", "STAY CLEAR", MINT)
            }
        }
        56 if wind => {
            if in_circle(e.pos, 2.7) {
                ("BITE", "LEAVE THE CENTER", RED)
            } else {
                ("BITE", "WATCH FOR RINGS", GOLD)
            }
        }
        _ => return None,
    };
    Some(cue(name, action, color, progress))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Hazard;

    fn casting(g: &Game, kind: u8) -> Enemy {
        let mut e = Enemy::new(kind, g.pos - Vec3::Z * 6.);
        e.attack = 0.14;
        e.casting = true;
        e.heading = Vec3::Z;
        e.target = if matches!(kind, 35 | 41 | 52) {
            g.pos + Vec3::Y * 0.98
        } else {
            g.pos
        };
        e
    }

    #[test]
    fn each_district_attack_gets_one_cue_then_clears() {
        let mut g = Game::new(379);
        g.hazards.clear();
        let mut ui = Ui::default();
        for kind in 35..=56 {
            let e = casting(&g, kind);
            g.enemies = vec![e];
            let (owner, cue) = hunter_focus(&g);
            let w = cue.unwrap();
            assert_eq!(owner.unwrap().kind, kind);
            assert!(!hunter_style(kind).0.is_empty());
            assert!((0. ..=1.).contains(&w.progress));
            w.draw(&mut ui);
            g.enemies[0].attack = 0.97;
            assert!(hunter_focus(&g).1.is_none());
            g.enemies[0].attack = 0.14;
            g.enemies[0].casting = false;
            assert!(hunter_focus(&g).1.is_none());
        }
        assert!(
            ui.vertices
                .iter()
                .all(|v| v.pos.iter().all(|x| x.is_finite() && x.abs() <= 1.))
        );
    }

    #[test]
    fn false_blink_and_paired_leaps_change_counters() {
        let mut g = Game::new(53);
        let mut e = casting(&g, 46);
        assert_eq!(warning(&g, &e).unwrap().attack, "DECOY");
        e.attack = 0.28;
        assert_eq!(warning(&g, &e).unwrap().color, RED);
        g.pos.x += 3.;
        assert_eq!(warning(&g, &e).unwrap().color, MINT);
        let mut e = casting(&g, 43);
        assert_eq!(warning(&g, &e).unwrap().attack, "LEAP 1/2");
        e.stage = 1;
        assert_eq!(warning(&g, &e).unwrap().action, "REVERSE DIRECTION");
    }

    #[test]
    fn face_auntie_unless_reloading_and_dodge_only_after_muzzle_feints() {
        let mut g = Game::new(53);
        let mut e = casting(&g, 39);
        assert_eq!(warning(&g, &e).unwrap().action, "FACE HER");
        g.reload = 0.4;
        assert_ne!(warning(&g, &e).unwrap().action, "FACE HER");
        e.kind = 37;
        assert_eq!(warning(&g, &e).unwrap().color, GOLD);
        e.attack = 0.44;
        assert_eq!(warning(&g, &e).unwrap().color, RED);
        g.pos.x += 2.;
        assert_eq!(warning(&g, &e).unwrap().color, MINT);
    }

    #[test]
    fn only_live_tethers_advise_a_dash() {
        let mut g = Game::new(53);
        for kind in [41, 42, 52] {
            let mut e = casting(&g, kind);
            e.attack = 0.75;
            assert!(warning(&g, &e).is_none());
            e.stage = 1;
            g.dash_cd = 0.;
            assert_eq!(warning(&g, &e).unwrap().action, "DASH TO BREAK FREE");
            g.dash_cd = 1.;
            assert!(!warning(&g, &e).unwrap().action.contains("DASH"));
        }
    }

    #[test]
    fn knell_times_the_middle_lane_and_skim_waits_until_jump_range() {
        let mut g = Game::new(379);
        g.enemies.clear();
        g.barrels.clear();
        g.pos = Vec3::Z * 7.;
        let mut e = casting(&g, 45);
        e.attack = 0.68;
        assert_eq!(warning(&g, &e).unwrap().color, GOLD);
        e.attack = 0.75;
        assert_eq!(warning(&g, &e).unwrap().action, "JUMP NOW");
        e.attack = 0.8;
        assert_eq!(warning(&g, &e).unwrap().color, MINT);
        let mut e = casting(&g, 44);
        e.attack = 0.35;
        assert_eq!(warning(&g, &e).unwrap().color, GOLD);
        e.attack = 0.67;
        assert_eq!(warning(&g, &e).unwrap().action, "JUMP NOW");
        g.pos.x += 1.8;
        assert_eq!(warning(&g, &e).unwrap().color, MINT);
    }

    #[test]
    fn visitor_counters_follow_the_actual_hit_window() {
        let mut g = Game::new(379);
        g.enemies.clear();
        g.barrels.clear();
        g.yaw = 0.;
        g.pos = Vec3::Z * 7.;
        let eye = casting(&g, 50);
        assert_eq!(warning(&g, &eye).unwrap().color, RED);
        g.yaw = std::f32::consts::PI;
        assert_eq!(warning(&g, &eye).unwrap().color, MINT);

        for kind in [49, 53] {
            let mut e = casting(&g, kind);
            e.attack = 0.35;
            assert_eq!(warning(&g, &e).unwrap().color, GOLD);
            e.attack = 0.69;
            assert_eq!(warning(&g, &e).unwrap().action, "JUMP NOW");
        }

        let mut e = casting(&g, 54);
        e.attack = 0.66;
        assert_eq!(warning(&g, &e).unwrap().attack, "VOLLEY 1/3");
        e.attack = 0.71;
        assert_eq!(warning(&g, &e).unwrap().color, MINT);
        g.pos.x += 2.55;
        assert_eq!(warning(&g, &e).unwrap().attack, "VOLLEY 2/3");
        e.attack = 0.79;
        assert_eq!(warning(&g, &e).unwrap().color, MINT);
        g.pos.x -= 5.1;
        assert_eq!(warning(&g, &e).unwrap().attack, "VOLLEY 3/3");
    }

    #[test]
    fn aftershock_spares_the_center_and_gap_between_rings() {
        let mut g = Game::new(379);
        g.hazards = [5.8, 9.2]
            .into_iter()
            .map(|radius| Hazard {
                kind: 61,
                pos: Vec3::ZERO,
                radius,
                life: 0.22,
                ttl: 0.57,
            })
            .collect();
        for (distance, danger) in [
            (1., false),
            (4., true),
            (6., false),
            (8., true),
            (10., false),
        ] {
            g.pos = Vec3::Z * distance;
            assert_eq!(hazard(&g).is_some(), danger);
        }
    }

    #[test]
    fn mine_and_acid_warnings_outlast_their_caster() {
        let mut g = Game::new(53);
        g.enemies.clear();
        g.hazards = vec![Hazard {
            kind: 43,
            pos: g.pos,
            radius: 2.05,
            life: 0.65,
            ttl: 1.1,
        }];
        assert_eq!(hunter_focus(&g).1.unwrap().attack, "DOLL MINE");
        g.hazards.push(Hazard {
            kind: 41,
            pos: g.pos,
            radius: 1.25,
            life: 2.5,
            ttl: 3.,
        });
        assert_eq!(hunter_focus(&g).1.unwrap().attack, "ACID");
        g.pos.x += 1.5;
        assert_eq!(hunter_focus(&g).1.unwrap().attack, "DOLL MINE");
        g.pos.x += 1.;
        assert!(hunter_focus(&g).1.is_none());
    }
}
