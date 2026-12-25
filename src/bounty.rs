//! Combat pay is finite, including when reinforcements are endless.
use crate::game::{Event, Game, Pickup};
#[derive(Default, Clone, Debug)]
pub struct Bounty {
    pub merit: u32,
    pub paid: bool,
    pub notice: f32,
    pub message: &'static str,
    heal_spent: f32,
    shells: u32,
    boxes: u32,
    kits: u32,
}
pub fn settle(g: &mut Game, idx: usize, zone: u8) {
    let e = &g.enemies[idx];
    let b = &mut g.bounty;
    let specialist = e.is_elite() || e.kind >= 25 || e.bound;
    if !b.paid {
        let value = if e.is_boss() || e.kind >= 25 {
            6
        } else if specialist {
            4
        } else if e.kind <= 1 {
            1
        } else {
            2
        };
        b.merit = (b.merit + value).min(12);
        if b.merit == 12 {
            b.paid = true;
            b.notice = 3.2;
            b.message = match (g.night - 1) % 3 {
                0 => {
                    g.damage *= 1.06;
                    "MERIT   +6% DAMAGE"
                }
                1 => {
                    g.reload_delay *= 0.92;
                    "MERIT   -8% RELOAD TIME"
                }
                _ => {
                    g.precision *= 1.10;
                    "MERIT   +10% PRECISION"
                }
            };
            g.events.push(Event::Pickup {
                pos: g.pos,
                health: false,
            });
        }
    }
    let lily = if g.blood_lily && matches!(zone, 2 | 3) {
        3.
    } else {
        0.
    };
    let heal = (g.leech + lily)
        .min(30. - b.heal_spent)
        .min(g.max_hp - g.hp)
        .max(0.);
    g.hp += heal;
    b.heal_spent += heal;
    if zone == 2 && g.refund && g.ammo < g.capacity && b.shells < 8 {
        g.ammo += 1;
        b.shells += 1;
        g.events.push(Event::Shell);
    }
    let roll = g.loot_rng.below(100);
    if !(roll < 17 || specialist || e.is_boss()) {
        return;
    }
    let kit = if g.hp < g.max_hp * 0.35 { 10 } else { 4 };
    let health = b.kits < 2 && (roll < kit || e.is_boss());
    if health {
        b.kits += 1;
    } else if b.boxes < 4 {
        b.boxes += 1;
    } else {
        return;
    }
    let mut pos = e.pos;
    pos.y = g.map.floor(pos, 0.);
    g.pickups.push(Pickup {
        pos,
        health,
        life: 24.,
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endless_infected_cannot_supply_endless_kits_shells_or_upgrades() {
        let mut g = Game::new(5);
        g.hp = 1.;
        g.ammo = 0;
        g.blood_lily = true;
        g.refund = true;
        g.leech = 1.;
        let initial = g.damage;
        g.pickups.clear();
        let mut free = 0;
        for _ in 0..1000 {
            settle(&mut g, 0, 2);
            free += g.ammo;
            g.ammo = 0;
        }
        assert_eq!(g.pickups.len(), 6);
        assert_eq!(g.pickups.iter().filter(|p| p.health).count(), 2);
        assert_eq!(free, 8);
        assert_eq!(g.hp, 31.);
        assert_eq!(g.damage, initial * 1.06);
        assert_eq!(g.bounty.merit, 12);
    }
}
