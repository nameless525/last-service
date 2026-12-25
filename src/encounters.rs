//! The threat clock only rises. Adapt the next pack and its arrival time
//! to the fight on the street, leaving existing enemies' stats alone.
use crate::game::{Event, Game, Phase, front};
use sapphire_math::{Pcg32, Vec3};
use std::f32::consts::TAU;

struct DistrictPack {
    leaders: [u8; 3],
    escorts: [u8; 3],
    // Visitors after terminals one and two, respectively.
    contacts: [u8; 2],
    // One stalker and one heavy exclusive to these streets.
    residents: [u8; 2],
    // Alternate terminal contacts. None keeps the original draw.
    alternates: [Option<u8>; 2],
    // Pick one local species to intercept the route between terminals.
    roamers: [u8; 2],
}

const PACKS: [DistrictPack; 6] = [
    // Station: shield wall with leapers breaking through the line.
    DistrictPack {
        leaders: [7, 4, 10],
        escorts: [1, 7, 4],
        contacts: [28, 25],
        residents: [37, 45],
        alternates: [Some(47), Some(55)],
        roamers: [31, 34],
    },
    // Docks: acid and explosive area denial.
    DistrictPack {
        leaders: [5, 8, 4],
        escorts: [3, 8, 1],
        contacts: [29, 26],
        residents: [46, 41],
        alternates: [Some(48), Some(52)],
        roamers: [32, 34],
    },
    // Shrine: vanishing flankers and roof climbers.
    DistrictPack {
        leaders: [13, 3, 9],
        escorts: [3, 13, 3],
        contacts: [28, 25],
        residents: [35, 42],
        alternates: [None, Some(49)],
        roamers: [31, 32],
    },
    // Hospital: reinforcements with a protected medic.
    DistrictPack {
        leaders: [11, 6, 7],
        escorts: [7, 1, 5],
        contacts: [30, 26],
        residents: [39, 40],
        alternates: [Some(51), Some(53)],
        roamers: [31, 33],
    },
    // Works: slow, heavy front ranks.
    DistrictPack {
        leaders: [12, 7, 8],
        escorts: [0, 8, 12],
        contacts: [29, 27],
        residents: [44, 36],
        alternates: [Some(50), Some(56)],
        roamers: [33, 34],
    },
    // Midway: fast pursuit around ranged wardens.
    DistrictPack {
        leaders: [9, 10, 6],
        escorts: [1, 9, 4],
        contacts: [30, 27],
        residents: [43, 38],
        alternates: [Some(54), None],
        roamers: [32, 33],
    },
];

// The journal can replay these two draws even after the player has left
// the district. Each resident replaces a visitor instead of adding a fight.
pub(crate) fn contact_roster(map_seed: u64, district: u8) -> [u8; 2] {
    let pack = &PACKS[district as usize];
    let mut rng = Pcg32::new(map_seed, 118 + u64::from(district));
    // Roll the two substitutions on a separate nightly stream. A change
    // at the first terminal cannot reroll the second or consume wave RNG.
    let mut nightly = Pcg32::new(map_seed, 132);
    std::array::from_fn(|i| {
        let original = if rng.below(3) == 0 {
            pack.contacts[i]
        } else {
            pack.residents[i]
        };
        if nightly.below(3) == 0 {
            pack.alternates[i].unwrap_or(original)
        } else {
            original
        }
    })
}

impl Game {
    pub(crate) fn difficulty(&self) -> f32 {
        let raw = 1. + 0.68 * (self.night - 1) as f32 + self.elapsed / 165.;
        raw.min(4.) + (raw - 4.).max(0.) * 0.62 + if self.horde { 0.6 } else { 0. }
    }

    // Pick the pack on a separate stream so rerolling a blocked spawn
    // doesn't make the next district specialist disappear from the roster.
    fn pack_kind(&self, rng: &mut Pcg32, i: usize, lead: u8) -> u8 {
        let pack = &PACKS[self.map.id as usize];
        match i {
            0 => return lead,
            1 => {
                return match lead {
                    7 | 12 if self.threat > 1.65 => 11,
                    5 | 10 | 11 => 7,
                    4 | 9 | 13 => 3,
                    _ => pack.escorts[rng.below(3) as usize],
                };
            }
            2 if self.threat >= 4. && (self.wave.is_multiple_of(2) || self.threat >= 7.) => {
                return 19 + rng.below(3) as u8;
            }
            _ => {}
        }
        let roll = rng.below(100);
        if self.pos.y > 2. && roll < 20 {
            return if i == 2 { 19 } else { 3 };
        }
        if self.variant == 2 && roll < 58 {
            return 1;
        }
        if roll < (9. + self.threat * 3.5).min(38.) as u32 {
            pack.escorts[rng.below(3) as usize]
        } else if roll < 38 {
            1
        } else {
            0
        }
    }

    fn open_approach(&self, p: Vec3, radius: f32, height: f32) -> bool {
        self.map.resolve_tall(p, radius, height).distance_squared(p) < 0.0001
            && self
                .enemies
                .iter()
                .all(|e| e.dead > 0. || e.pos.distance_squared(p) > 3.)
            && self.kiosks.iter().all(|k| k.pos.distance_squared(p) > 5.)
            && self.barrels.iter().all(|b| b.distance_squared(p) > 2.)
    }

    fn spawn_point(&mut self, angle: f32, kind: u8) -> Option<Vec3> {
        for attempt in 0..24 {
            let yaw = angle + (self.rng.unit_f32() - 0.5) * (0.85 + attempt as f32 * 0.32);
            let dir = front(yaw);
            let facing = front(self.yaw).dot(dir) > 0.62;
            let range = if facing { 22. } else { 15.5 } + self.rng.unit_f32() * 8.;
            let mut p = self.pos.with_y(0.) + dir * range;
            if matches!(kind, 3 | 4 | 5 | 10 | 13 | 19..=21) {
                p.y = self.map.floor(p.with_y(14.), 0.);
            }
            if self.open_approach(p, 0.7, if kind >= 22 { 3. } else { 1.85 }) {
                return Some(p);
            }
        }
        None
    }

    // Use a visible, open approach from the player's current view or the
    // route out of the terminal. Search both sides of walls and
    // under bridges. A flyer needs room for the wings above the street.
    fn featured_point(&self, kind: u8) -> Option<Vec3> {
        let stream = if kind >= 28 { 86 } else { 92 };
        let mut rng = Pcg32::new(self.map.seed, stream + self.map.id as u64);
        let turn = if rng.below(2) == 0 { -1. } else { 1. };
        let bias = turn * (0.15 + rng.unit_f32() * 0.36);
        let exit = (self.target() - self.pos).with_y(0.).normalize_or_zero();
        let facing = front(self.yaw);
        let eye = self.pos + Vec3::Y * 1.55;
        // From the roof the only visible ground can be behind the player.
        // In that case, meet them on the street they'll descend into.
        let descending = !matches!(kind, 25 | 30 | 35) && self.pos.y > 2.;
        let preferred = match kind {
            28 | 35 | 36 | 38 | 40 | 46 | 47 | 50 | 54 => 15.,
            29 | 37 | 39 | 51 | 53 | 55 | 56 => 8.5,
            41 | 43 | 48 | 49 => 10.5,
            _ => 12.,
        };
        let mut best = None;
        let mut cost = f32::INFINITY;
        for distance in [12., 15., 10.5, 8.5, 18., 7.] {
            for i in 0..32 {
                let dir = front(self.yaw + bias + turn * i as f32 * TAU / 32.);
                let mut p = self.pos.with_y(0.) + dir * distance;
                let (radius, height) = match kind {
                    25 => {
                        p.y = self.pos.y + 6.;
                        (1.85, 4.)
                    }
                    30 => {
                        p.y = self.pos.y + 2.;
                        (1.25, 3.6)
                    }
                    35 => {
                        p.y = self.pos.y + 4.5;
                        (2., 3.)
                    }
                    28 => (1.15, 3.8),
                    36.. => {
                        // Try the player's roof first. If there's no room,
                        // let the creature climb from the street below.
                        if descending {
                            p.y = self.map.floor(p.with_y(self.pos.y + 0.3), 0.);
                        }
                        let radius = match kind {
                            36 | 38 | 41 | 45 => 1.75,
                            37 | 40 | 42 | 44 | 48 | 49 | 52..=56 => 1.4,
                            _ => 1.,
                        };
                        (radius, 3.)
                    }
                    _ => (0.95, 3.),
                };
                if !self.open_approach(p, radius, height) {
                    continue;
                }
                // The terminal itself can screen a chest-high attack. Prefer
                // an open lane, leaving space for the Hart to circle.
                // A Hart circles after climbing onto the roof. Check its
                // eventual approach on the player's level there.
                let delta = if kind == 28 && descending {
                    (p - self.pos).with_y(0.)
                } else {
                    p - self.pos
                };
                let visible = if matches!(kind, 37 | 39 | 41 | 43..=45 | 47..=49 | 51..=56) {
                    // A clear view over a railing is useless for a rush.
                    delta.y.abs() < 0.56
                        && [0.28, 0.98].into_iter().all(|h| {
                            self.trace_world(self.pos + Vec3::Y * h, delta.normalize_or_zero(), 0.1)
                                >= delta.length()
                        })
                } else if kind >= 28 || kind == 26 && !descending {
                    let pad = if kind == 28 { 0.3 } else { 0.1 };
                    self.trace_world(self.pos + Vec3::Y * 0.98, delta.normalize_or_zero(), pad)
                        >= delta.length()
                } else {
                    self.map.clear(eye, p + Vec3::Y)
                };
                // A grounded pursuer needs a run-up to the facade.
                let blocked = descending && self.map.trace(p + Vec3::Y, -dir, 0.5) < distance - 7.;
                // Leave room to strafe during the first windup. A heavy
                // perched on the lip can step straight off the roof.
                let ledge = kind >= 36
                    && p.y > 0.
                    && [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]
                        .into_iter()
                        .any(|axis| self.map.floor(p + axis * 1.1, 0.) < p.y - 0.5);
                let beyond_slam = kind == 45 && distance > 13.;
                // Leave space behind the spawn for the entire train or rug.
                let short_tail = match kind {
                    27 => self.map.trace(p + Vec3::Y * 0.5, dir, 0.34) < 5.7,
                    49 => self.map.trace(p + Vec3::Y * 0.4, dir, 0.67) < 3.61,
                    _ => false,
                };
                let score = (distance - preferred).abs() * 0.28
                    + if descending && kind >= 35 {
                        (p.y - self.pos.y).abs().min(6.)
                    } else {
                        0.
                    }
                    + (1. - facing.dot(dir)) * 2.5
                    + (1. - exit.dot(dir)) * if descending { 7. } else { 4. }
                    + if short_tail { 1.8 } else { 0. }
                    + if ledge { 12. } else { 0. }
                    + if beyond_slam { 5. } else { 0. }
                    + if blocked { 4. } else { 0. }
                    + if visible {
                        0.
                    } else if descending && kind < 35 && kind != 28 {
                        3.
                    } else {
                        25.
                    };
                if score < cost {
                    cost = score;
                    best = Some(p);
                }
            }
        }
        best
    }

    // Return true if this slot belongs to a contact. A failed spawn retries
    // without consuming the contact or sending a second pack in its place.
    pub(crate) fn featured_encounter(&mut self) -> bool {
        if self.phase != Phase::Power || self.defense.is_some() {
            return false;
        }
        let first = match self.powered() {
            1 if !self.first_contact => true,
            2 if !self.featured => false,
            _ => return false,
        };
        let kind = contact_roster(self.map.seed, self.map.id)[usize::from(!first)];
        self.spawn_cd = self.spawn_cd.max(0.65);
        let Some(pos) = self.featured_point(kind) else {
            return true;
        };
        let pressured = self.hp < self.max_hp * 0.4
            || self.hurt > 0.25
            || self.enemies.iter().any(|e| {
                e.kind >= 25 && e.dead == 0. && e.pos.distance_squared(self.pos) < 24. * 24.
            });
        let before = self.enemies.len();
        self.spawn(kind, pos);
        if let Some(e) = self.enemies.get_mut(before) {
            if first {
                self.first_contact = true;
            } else {
                self.featured = true;
            }
            // Give the ground hunters time to enter their own windup while
            // still in sight. Their attack tells always run at full length.
            e.cooldown = if pressured {
                2.1
            } else if kind >= 35 {
                0.25
            } else if kind == 25 {
                1.35
            } else if kind == 29 {
                0.6
            } else if first {
                0.9
            } else {
                0.75
            };
            e.special = if kind >= 35 {
                e.cooldown
            } else {
                e.cooldown + 0.12 * (e.special - 0.8)
            };
            if matches!(kind, 26..=30) {
                self.events.push(Event::Warning { pos, kind: 28 });
            }
            self.spawn_cd = self.spawn_cd.max(if pressured {
                7.
            } else if first {
                5.8
            } else {
                5.
            });
        }
        true
    }

    // Intercept the player's actual line of travel, including detours to
    // supply cases. Prefer the seeded flank but let walls switch sides.
    fn roamer_point(&self, kind: u8, side: f32) -> Option<Vec3> {
        let facing = front(self.yaw);
        let goal = (self.target() - self.pos).with_y(0.).normalize_or_zero();
        let course = (goal + self.movement.travel.with_y(0.) + facing * 0.75).normalize_or(facing);
        let lateral = course.cross(Vec3::Y);
        let floor = self.map.floor(self.pos, 0.25);
        let eye = self.pos + Vec3::Y * 1.55;
        let mut best = None;
        let mut cost = f32::INFINITY;
        for distance in [14., 11., 17., 20.] {
            for i in 0..32 {
                let offset = front(TAU * i as f32 / 32.);
                let dir = lateral * offset.x - course * offset.z;
                let mut p = self.pos + dir * distance;
                let penalty = if kind == 32 {
                    p.y += 4.5;
                    if !self.open_approach(p, 1.45, 3.5) {
                        continue;
                    }
                    if self.map.ceiling(p, 1.45).is_finite() {
                        6.
                    } else {
                        0.
                    }
                } else {
                    p.y = self.map.floor(p.with_y(floor + 0.8), 0.);
                    if !self.open_approach(p, 1., 3.) {
                        continue;
                    }
                    (p.y - floor).abs().min(4.)
                };
                // Low attacks need a lane at ankle height. A sightline
                // over a car hood would still leave the charge blocked.
                let blocked = matches!(kind, 33 | 34)
                    && !self
                        .map
                        .clear(self.pos + Vec3::Y * 0.25, p + Vec3::Y * 0.25);
                let score = penalty
                    + if blocked { 4. } else { 0. }
                    + (distance - 14.).abs() * 0.38
                    + (offset.x - side).abs() * 4.
                    + (1. + offset.z) * 3.
                    + (1. - facing.dot(dir)) * 2.
                    + if self.map.clear(eye, p + Vec3::Y) {
                        0.
                    } else {
                        8.
                    };
                if score < cost {
                    cost = score;
                    best = Some(p);
                }
            }
        }
        best
    }

    // Spend one wave on a single unmarked visitor. Retry if the previous
    // contact is attacking, or if the next defense has already started.
    fn roaming_wave(&mut self, hurt: bool) -> bool {
        if self.roamer
            || self.phase != Phase::Power
            || self.defense.is_some()
            || !(1..=2).contains(&self.powered())
        {
            return false;
        }
        self.spawn_cd = 0.9;
        // The wall beneath a climbing player is a poor estimate of the
        // route they will take once they reach the lip.
        if self.movement.climb > 0. {
            return true;
        }
        if self.enemies.iter().any(|e| {
            e.dead == 0.
                && e.kind >= 25
                && e.attack > 0.
                && e.pos.distance_squared(self.pos) < 24. * 24.
        }) {
            return true;
        }
        let mut rng = Pcg32::new(self.map.seed, 108 + u64::from(self.map.id));
        let kind = PACKS[self.map.id as usize].roamers[rng.below(2) as usize];
        let flank = if rng.below(2) == 0 { 0.44 } else { -0.44 };
        let Some(pos) = self.roamer_point(kind, flank) else {
            return true;
        };
        let before = self.enemies.len();
        self.spawn(kind, pos);
        let Some(e) = self.enemies.get_mut(before) else {
            return true;
        };
        // Start the warning while the roamer is still on the flank. The
        // attack itself always gets its full windup.
        e.cooldown = if hurt { 1.8 } else { 0.24 };
        e.special = e.cooldown + rng.unit_f32() * 0.16;
        self.roamer = true;
        self.wave += 1;
        self.spawn_cd = if hurt { 6. } else { 4.5 };
        true
    }

    pub(crate) fn wave_spawn(&mut self) {
        let eye = self.pos + Vec3::Y * 1.6;
        let forward = self.forward();
        self.enemies.retain(|e| {
            e.is_boss()
                || e.bound
                || matches!(e.kind, 25..=30 | 35..)
                || e.pos.distance_squared(self.pos) < 48. * 48.
                || ((e.pos - eye).normalize_or_zero().dot(forward) > 0.5
                    && self.map.clear(eye, e.pos + Vec3::Y))
        });
        if self.featured_encounter() {
            return;
        }

        let mut alive = 0;
        let mut pressure = 0;
        let mut elites = 0;
        for e in self.enemies.iter().filter(|e| e.dead == 0.) {
            alive += 1;
            let heavy = e.is_elite() || e.kind >= 25;
            elites += usize::from(heavy);
            let distance_sq = e.pos.distance_squared(self.pos);
            let striking = e.attack > 0. && distance_sq < 21. * 21.;
            if distance_sq < 12. * 12. || striking {
                pressure += if heavy || e.is_boss() {
                    3
                } else if e.bound || striking {
                    2
                } else {
                    1
                };
            } else if distance_sq < 20. * 20. && e.speed > 3.5 {
                // Count fast pursuers before they land on top of the player.
                pressure += 1;
            }
        }
        let heat = (self.threat - 1.).clamp(0., 7.5);
        let defending = self.defense.is_some() && self.pos.distance(self.target()) < 14.;
        let hurt = self.hp < self.max_hp * 0.33 || self.hurt > 0.25;
        let threshold = 5 + (heat * 0.6) as usize;
        let crowded = pressure >= threshold;
        // Leave slots for scripted encounters and summoners. Do not advance
        // past a scheduled pack while the player is still pinned in place.
        let cap: usize = if self.phase == Phase::Power { 60 } else { 65 };
        if alive >= cap || pressure >= threshold + 3 || (hurt || defending) && crowded {
            self.spawn_cd = 1.8;
            return;
        }
        if self.roaming_wave(hurt || crowded) {
            return;
        }
        let mut rng = Pcg32::new(
            self.map.seed,
            200 + u64::from(self.map.id) + 6 * u64::from(self.wave),
        );
        let relief = hurt || crowded || defending;
        let boss = self.phase == Phase::Boss;
        // A short patrol per four waves. Shift it by a beat each block
        // so the break doesn't always swallow the same hunters or elites.
        let mut rhythm = Pcg32::new(
            self.map.seed ^ u64::from(self.wave / 4),
            126 + u64::from(self.map.id),
        );
        let patrol = self.wave % 4 == 2 + rhythm.below(2);
        let mut count = 3
            + rng.below(3) as usize
            + self.powered() / 2
            + (heat * 1.12) as usize
            + if self.horde { 2 } else { 0 }
            + if self.variant == 1 { 2 } else { 0 };
        if relief {
            count = count.div_ceil(2).min(3);
        } else if patrol || boss {
            count = count.div_ceil(2).clamp(2, 6);
        }
        let pack = &PACKS[self.map.id as usize];
        let lead = if relief || patrol || (self.wave == 0 && !self.horde) {
            1
        } else if !boss && self.wave % 6 == 4 && elites < if heat >= 3. { 2 } else { 1 } {
            22 + rng.below(3) as u8
        } else if self.wave % 3 == 2 || (heat >= 3. && self.wave.is_multiple_of(3)) {
            19 + rng.below(3) as u8
        } else {
            pack.leaders[rng.below(3) as usize]
        };
        // A single approach leaves a clear side to sprint through. Reserve
        // the second approach for full waves away from a boss or defense.
        let sign = if rng.below(2) == 0 { -1. } else { 1. };
        let angle = self.yaw
            + if self.wave.is_multiple_of(3) {
                0.
            } else {
                sign * (0.5 + rng.unit_f32() * 0.95)
            };
        let split = !relief && !patrol && !boss && self.wave > 0 && rng.below(3) != 0;
        let flank = -sign * (1.4 + rng.unit_f32() * 0.8);
        count = count.min(cap - alive);
        for i in 0..count {
            let kind = if relief || patrol {
                u8::from(i == 0)
            } else {
                self.pack_kind(&mut rng, i, lead)
            };
            let direction = if !split || i < (count * 2).div_ceil(3) {
                angle
            } else {
                angle + flank
            };
            if let Some(p) = self.spawn_point(direction, kind) {
                self.spawn(kind, p);
            }
        }
        self.wave += 1;
        let interval =
            4.1 - heat * 0.39 - self.powered() as f32 * 0.16 - if self.horde { 0.5 } else { 0. };
        self.spawn_cd = interval.max(2.15)
            + rng.unit_f32() * 0.55
            + if relief {
                2.2
            } else if patrol {
                1.6
            } else if matches!(lead, 22..=24) {
                1.
            } else {
                0.
            }
            + if boss { 0.8 } else { 0. };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_nights_can_draw_every_visitor_without_crossing_districts() {
        let residents = [[37, 45], [46, 41], [35, 42], [39, 40], [44, 36], [43, 38]];
        let visitors = [[28, 25], [29, 26], [28, 25], [30, 26], [29, 27], [30, 27]];
        for (district, local) in residents.into_iter().enumerate() {
            assert_eq!(contact_roster(379, district as u8), local);
            let mut counts = [[0usize; 3]; 2];
            let alternate = PACKS[district].alternates;
            for seed in 0..512 {
                let pair = contact_roster(seed, district as u8);
                for slot in 0..2 {
                    let category = if pair[slot] == local[slot] {
                        0
                    } else if pair[slot] == visitors[district][slot] {
                        1
                    } else {
                        assert_eq!(Some(pair[slot]), alternate[slot]);
                        2
                    };
                    counts[slot][category] += 1;
                }
            }
            for ([residents, guests, new], alt) in counts.into_iter().zip(alternate) {
                assert!((80..=218).contains(&guests), "{counts:?}");
                if alt.is_some() {
                    assert!((125..=215).contains(&new), "{counts:?}");
                    assert!((172..=285).contains(&residents), "{counts:?}");
                } else {
                    assert_eq!(new, 0);
                    assert!((280..=400).contains(&residents), "{counts:?}");
                }
            }
        }
    }

    #[test]
    fn terminal_visitors_can_attack_on_streets_and_rooftops() {
        for district in 0..6 {
            // Include both residents and a complete legacy pair in each district.
            let legacy = [12, 31, 46, 50, 29, 11][district];
            for seed in [0, 23, 37, 727, 1995, 379, legacy] {
                let kinds = contact_roster(seed, district as u8);
                let mut g = Game::at(seed, district as u8, false);
                g.enemies.clear();
                g.map.traps.clear();
                assert!(!g.featured_encounter());
                for (stage, expected) in kinds.into_iter().enumerate() {
                    for site in [1, 2] {
                        let mut g = g.clone();
                        g.pos = g.kiosks[site].pos + Vec3::X * 0.95;
                        g.map.navigate(g.pos);
                        g.kiosks[0].progress = stage as f32;
                        g.kiosks[site].progress = 1.;
                        assert!(g.featured_encounter());
                        assert!(!g.featured_encounter());
                        assert_eq!(g.enemies.len(), 1);
                        assert_eq!(g.featured, stage == 1);
                        assert_eq!(g.first_contact, stage == 0);
                        let e = &g.enemies[0];
                        assert_eq!(e.kind, expected);
                        assert!(e.pos.distance(g.pos) > 6.9 && e.cooldown >= 0.25);
                        assert_eq!(
                            e.pos.y,
                            match expected {
                                25 => g.pos.y + 6.,
                                30 => g.pos.y + 2.,
                                35 => g.pos.y + 4.5,
                                36.. => g.map.floor(e.pos, 0.),
                                _ => 0.,
                            }
                        );
                        assert_eq!(g.map.resolve_tall(e.pos, e.radius(), 3.), e.pos);
                        assert!(g.spawn_cd >= 5.);
                        // Auntie waits until we look away.
                        if expected == 39 {
                            g.yaw = e.yaw;
                        }
                        // A valid spawn must also be able to reach the player.
                        assert!(
                            (0..600).any(|_| {
                                g.time += crate::game::DT;
                                crate::horde::chase(&mut g, crate::game::DT);
                                g.enemies[0].attack >= 0.7
                            }),
                            "district {district}, seed {seed}, site {site}, kind {expected}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn consecutive_contacts_delay_reinforcements_and_preserve_wounds() {
        let mut g = Game::at(727, 4, false);
        g.enemies.clear();
        g.kiosks[0].progress = 1.;
        g.wave_spawn();
        assert_eq!((g.wave, g.enemies.len()), (0, 1));
        g.enemies[0].hp = 5.;
        let id = g.enemies[0].id;
        g.kiosks[1].progress = 1.;
        g.wave_spawn();
        assert_eq!((g.wave, g.enemies.len()), (0, 2));
        assert_eq!((g.enemies[0].id, g.enemies[0].hp), (id, 5.));
        assert_eq!((g.enemies[0].kind, g.enemies[1].kind), (44, 36));
        assert!(g.enemies[1].cooldown >= 2. && g.spawn_cd >= 7.);
    }

    #[test]
    fn one_unmarked_roamer_replaces_a_pack_and_can_be_bypassed() {
        for (id, pack) in PACKS.iter().enumerate() {
            let mut kinds = [false; 2];
            for seed in 0..16 {
                let mut g = Game::at(seed, id as u8, false);
                g.enemies.clear();
                g.kiosks[0].progress = 1.;
                g.first_contact = true;
                let goal = g.target();
                g.wave_spawn();
                assert!(g.roamer && g.enemies.len() == 1);
                assert_eq!(g.wave, 1);
                let e = &g.enemies[0];
                kinds[pack.roamers.iter().position(|&k| k == e.kind).unwrap()] = true;
                assert_eq!(g.target(), goal);
                assert!(g.marked().is_none() && g.defense.is_none());
                assert_eq!(g.map.resolve_tall(e.pos, e.radius(), 3.), e.pos);
                assert!(e.pos.distance(g.pos) >= 10.9);
                if e.kind == 32 {
                    assert_eq!(e.pos.y, g.pos.y + 4.5);
                }
                g.kiosks[1].progress = 1.;
                assert!(g.featured_encounter());
                g.wave_spawn();
                assert_eq!(
                    g.enemies
                        .iter()
                        .filter(|e| matches!(e.kind, 31..=34))
                        .count(),
                    1
                );
            }
            assert_eq!(kinds, [true; 2]);
        }
    }

    #[test]
    fn roaming_wave_waits_out_a_contact_attack() {
        let mut g = Game::new(727);
        g.enemies.clear();
        g.kiosks[0].progress = 1.;
        g.featured_encounter();
        g.enemies[0].attack = 0.55;
        g.wave_spawn();
        assert!(!g.roamer && g.wave == 0 && g.enemies.len() == 1);
        g.enemies[0].attack = 0.;
        g.wave_spawn();
        assert!(g.roamer && g.wave == 1 && g.enemies.len() == 2);
    }

    #[test]
    fn seeded_district_leaders_ignore_spawn_retries() {
        for (id, pack) in PACKS.iter().enumerate() {
            let mut seen = [false; 3];
            for seed in 0..12 {
                let mut g = Game::at(seed, id as u8, false);
                g.enemies.clear();
                g.wave = 1;
                let mut retry = g.clone();
                retry.rng.next_u32();
                g.wave_spawn();
                retry.wave_spawn();
                assert!(
                    g.enemies
                        .iter()
                        .map(|e| e.kind)
                        .eq(retry.enemies.iter().map(|e| e.kind))
                );
                let lead = g.enemies[0].kind;
                let rank = pack.leaders.iter().position(|&kind| kind == lead).unwrap();
                seen[rank] = true;
            }
            assert!(seen.iter().filter(|&&used| used).count() > 1);
        }
    }

    #[test]
    fn wave_cleanup_keeps_wounded_mandatory_targets() {
        let mut g = Game::new(727);
        g.enemies.clear();
        for kind in [20, 2, 0] {
            g.spawn(kind, g.pos + Vec3::Z * 80.);
        }
        g.enemies[0].bound = true;
        g.enemies[0].hp = 9.;
        g.wave_spawn();
        assert!(g.enemies[0].bound && g.enemies[0].hp == 9.);
        assert!(g.enemies[1].is_boss());
        assert!(g.enemies[2..].iter().all(|e| e.pos.distance(g.pos) < 40.));
    }

    #[test]
    fn late_waves_keep_a_short_patrol_between_full_packs() {
        let mut g = Game::new(727);
        g.threat = 10.;
        for _ in 0..4 {
            let mut patrols = 0;
            for _ in 0..4 {
                g.enemies.clear();
                g.wave_spawn();
                assert!(g.spawn_cd >= 2.15);
                if g.enemies.len() <= 6 {
                    patrols += 1;
                    assert!(g.spawn_cd >= 3.75);
                    assert!(g.enemies.iter().all(|e| e.kind <= 1));
                } else {
                    assert!(g.enemies.len() <= 13);
                }
            }
            assert_eq!(patrols, 1);
        }
    }

    #[test]
    fn a_ranged_attack_and_closing_runners_can_defer_a_pack() {
        let mut g = Game::new(727);
        g.enemies.clear();
        g.spawn(45, g.pos + Vec3::X * 13.);
        g.enemies[0].attack = 0.5;
        for i in 0..5 {
            g.spawn(1, g.pos + Vec3::Z * 16. + Vec3::X * i as f32);
            g.enemies.last_mut().unwrap().speed = 4.;
        }
        g.wave_spawn();
        assert_eq!((g.wave, g.enemies.len()), (0, 6));
        g.enemies[0].attack = 0.;
        g.wave_spawn();
        assert_eq!(g.wave, 1);
        assert!(g.enemies[6..].len() <= 3 && g.spawn_cd >= 6.);
    }

    #[test]
    fn respite_reduces_reinforcements_without_rewinding_threat() {
        let mut g = Game::new(727);
        let mut previous = 0.;
        for seconds in 0..1200 {
            g.elapsed = seconds as f32;
            g.threat = g.difficulty();
            assert!(g.threat > previous);
            previous = g.threat;
        }
        g.enemies.clear();
        let mut hurt = g.clone();
        hurt.hp = 10.;
        g.wave_spawn();
        hurt.wave_spawn();
        assert!(hurt.enemies.len() < g.enemies.len());
        assert!(hurt.spawn_cd > g.spawn_cd);
        assert_eq!(g.threat, hurt.difficulty());
        for i in 0..15 {
            hurt.spawn(0, hurt.pos + Vec3::X * (i as f32 - 7.));
        }
        let wave = hurt.wave;
        hurt.wave_spawn();
        assert_eq!(hurt.wave, wave);
    }
}
