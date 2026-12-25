//! The first terminal draws a local pack. The next two bind a specific
//! pursuer. Carry its wounds along if it loses the player across a rooftop.
use crate::game::{DT, Enemy, Event, Game};
use sapphire_math::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Defense {
    pub site: usize,
    pub wave: u8,
    pub remaining: u8,
    pub timer: f32,
}
impl Game {
    pub fn marked(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.bound && e.dead == 0.)
    }
}

// Search a fan around the player's view. Prefer open same-level approaches,
// then a climbing route from below. Never put an enemy inside a wall.
fn approach(g: &Game, angle: f32) -> Option<Vec3> {
    let mut best = None;
    let mut cost = f32::MAX;
    for r in [8.5, 6., 10.5, 4.2, 13., 16.] {
        for n in 0..24 {
            let a = angle
                + if n % 2 == 0 { 1. } else { -1. } * ((n + 1) / 2) as f32 * std::f32::consts::PI
                    / 12.;
            let mut p = g.pos + Vec3::new(a.sin() * r, 0., -a.cos() * r);
            p.y = g.map.floor(p + Vec3::Y * 1.1, 0.25);
            if !g.map.free(p, 0.72)
                || g.map.ceiling(p, 0.72) - p.y < 3.
                || g.map.resolve_tall(p, 0.72, 3.).distance(p) > 0.01
                || g.enemies
                    .iter()
                    .any(|e| e.dead == 0. && e.pos.distance_squared(p) < 2.4)
                || g.barrels.iter().any(|b| b.distance_squared(p) < 2.)
                || g.kiosks.iter().any(|k| k.pos.distance_squared(p) < 2.)
            {
                continue;
            }
            let score = (p.y - g.pos.y).abs() * 1.3
                + (r - 8.5).abs() * 0.42
                + n as f32 * 0.18
                + if g.map.clear(g.pos + Vec3::Y * 1.45, p + Vec3::Y * 1.4) {
                    0.
                } else {
                    15.
                };
            if score < cost {
                if score < 0.6 {
                    return Some(p);
                }
                cost = score;
                best = Some(p);
            }
        }
    }
    best
}

fn call(g: &mut Game, kind: u8, angle: f32, marked: bool) -> bool {
    let Some(pos) = approach(g, angle) else {
        return false;
    };
    if g.at_enemy_cap(64)
        && let Some((i, _)) = g
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.dead == 0. && !e.bound && !e.is_boss())
            .max_by(|(_, a), (_, b)| {
                a.pos
                    .distance_squared(g.pos)
                    .total_cmp(&b.pos.distance_squared(g.pos))
            })
    {
        g.enemies.swap_remove(i);
    }
    let n = g.enemies.len();
    g.spawn(kind, pos);
    let Some(e) = g.enemies.get_mut(n) else {
        return false;
    };
    if marked {
        e.bound = true;
        // A clean marksman hit (314.5) or a close shotgun pattern (360.5)
        // can stagger the Hound, but should not erase its entire first hunt.
        e.max_hp *= if kind == 20 { 2.95 } else { 1.18 };
        e.hp = e.max_hp;
        e.cooldown = 0.95;
        e.special = 1.35;
        g.events.push(Event::Warning { pos, kind });
    }
    true
}

pub fn tick(g: &mut Game) {
    if g.defense.is_none() {
        let Some(site) = g
            .kiosks
            .iter()
            .position(|k| (0.28..1.).contains(&k.progress) && k.pos.distance(g.pos) <= 2.35)
        else {
            return;
        };
        // Committing to a defense releases a carried supply run on this
        // frame. Neither branch may power the other's active terminal.
        crate::dispatch::abandon(g);
        let wave = g.powered() as u8;
        g.defense = Some(Defense {
            site,
            wave,
            remaining: if wave == 0 { 3 } else { 1 },
            timer: 0.,
        });
        g.spawn_cd = g.spawn_cd.max(4.);
        g.events.push(Event::Warning {
            pos: g.kiosks[site].pos,
            kind: 27,
        });
    }
    let mut d = g.defense.unwrap();
    if d.remaining == 0 {
        return;
    }
    d.timer = (d.timer - DT).max(0.);
    if d.wave == 0 {
        if d.timer == 0. && g.pos.distance(g.kiosks[d.site].pos) < 14. {
            let nearby = g
                .enemies
                .iter()
                .filter(|e| {
                    e.dead == 0.
                        && e.pos.distance(g.pos) < 12.
                        && g.map.clear(g.pos + Vec3::Y * 1.5, e.head_center())
                })
                .count();
            let want = if d.remaining == 3 {
                4
            } else {
                d.remaining as usize
            };
            for i in nearby..want {
                let kind = if g.pos.y > 2. && i == 2 {
                    3
                } else {
                    [0, 1, 0, 1][i]
                };
                call(g, kind, g.yaw + [-0.28, 0.38, 1., -1.45][i], false);
            }
            d.timer = 5.5;
        }
    } else if let Some(h) = g.marked() {
        if h.pos.distance(g.pos) < 26. && g.map.clear(g.pos + Vec3::Y * 1.5, h.head_center()) {
            d.timer = 6.;
        } else if d.timer == 0.
            && let Some(pos) = approach(g, g.yaw + 0.38)
        {
            let h = g
                .enemies
                .iter_mut()
                .find(|e| e.bound && e.dead == 0.)
                .unwrap();
            h.pos = pos;
            h.vy = 0.;
            h.push = Vec3::ZERO;
            h.attack = 0.;
            h.casting = false;
            h.climb = 0.;
            h.cooldown = 1.05;
            h.special = 1.4;
            h.gait = Default::default();
            g.events.push(Event::Warning { pos, kind: h.kind });
            d.timer = 7.;
        }
    } else if d.timer == 0. {
        let kind = if d.wave == 1 {
            20
        } else {
            22 + g.rng.below(3) as u8
        };
        d.timer = if call(g, kind, g.yaw + 0.14, true) {
            6.
        } else {
            0.5
        };
    }
    g.defense = Some(d);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marked_hound_survives_one_opening_critical_and_keeps_wounds() {
        for id in 0..6 {
            let mut g = Game::at(727, id, false);
            g.enemies.clear();
            g.kiosks[0].progress = 1.;
            g.kiosks[1].progress = 0.29;
            g.pos = g.kiosks[1].pos;
            tick(&mut g);
            let h = g.marked().unwrap();
            assert_eq!(h.kind, 20);
            assert!(h.hp > 361. && h.hp < 629.);
            let old_id = h.id;
            let old_pos = h.pos;
            let w = g.enemies[0].hp - 314.5;
            g.enemies[0].hp = w;
            g.pos = Vec3::Z * 10.;
            if g.pos.distance(old_pos) < 26. {
                g.pos = Vec3::new(46., 0., 10.);
            }
            for _ in 0..400 {
                tick(&mut g);
            }
            let relocated = g.marked().unwrap();
            assert_eq!((relocated.id, relocated.hp), (old_id, w));
            assert!(relocated.pos.distance(old_pos) > 2.);
            assert!(relocated.pos.distance(g.pos) > 4.);
        }
    }
}
