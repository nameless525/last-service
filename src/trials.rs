//! Repeatable end-to-end balance exercises. These send only player controls.
//!
//! Run with `cargo test --locked trials -- --include-ignored --nocapture --test-threads=1`.
//! The debug capture flags `--play --capture --exercise --district 0` replay
//! seed 727 at 0.92 aim skill. Add `--horde` to replay the paired Horde run.
//! Add `--rescue --seed 379` for the medic after terminal one (Escape)
//! or ammo after terminal two (Horde). Seed 23 draws all ten alternate
//! contacts across the six opening districts. Each unopposed flag tracks a
//! separate replay from the hunter's arrival without return fire.
//! Each contact array lists the first and second terminal hunters, then the
//! optional roamer. Times are in seconds since entering this district.
//! The view time estimates a centered shot with clear sight of the head.
//! Case values and shot indices are zero-based weapon IDs. Reserves list
//! shells followed by carbine, marksman, SMG and hand cannon rounds.
//!
//! The controller knows the objective, checks sight lines and reads enemy
//! attack progress. These runs measure route feasibility and ammo usage.
//! Human difficulty and the legibility of the warnings need manual play.
use crate::{
    dispatch,
    game::{Enemy, Game, Input, Phase},
};
#[cfg(test)]
use crate::{district::NAMES, game::Event};
use sapphire_math::{Vec2, Vec3, det};

fn flat(v: Vec3) -> Vec3 {
    v.with_y(0.)
}

// Keep the rifle for priority targets and reload it at a safe distance.
// The sidearm is always available if every owned magazine runs dry.
fn weapon(g: &Game, priority: bool, distance: f32) -> u8 {
    let order = if priority && distance > 4. {
        [3, 2, 5, 4, 0]
    } else if distance < 6. {
        [0, 4, 2, 5, 3]
    } else if distance < 10. {
        [4, 2, 5, 0, 3]
    } else {
        [2, 5, 4, 3, 0]
    };
    order
        .into_iter()
        .find(|&id| {
            g.armory.owned[id as usize]
                && match id {
                    0 => g.ammo > 0 && distance < 14.,
                    3 => g.clips[1] > 0 || priority && distance > 7. && g.stocks[1] > 0,
                    _ => g.clips[id as usize - 2] > 0,
                }
        })
        .unwrap_or(1)
}

// Read a visible attack and combine it with any other hazards this tick.
// Prefer the side of a lane that leads toward the route's next waypoint.
#[derive(Default)]
struct Evasion {
    direction: Option<Vec3>,
    jump: bool,
    hold_fire: bool,
    break_free: bool,
    avert_gaze: bool,
}

impl Evasion {
    fn observe(&mut self, e: &Enemy, pos: Vec3, goal: Vec3, right: Vec3) {
        let toward_goal = |v: Vec3| if v.dot(goal) > 0. { v } else { -v };
        let offset = pos - e.pos;
        let side = e.heading.cross(Vec3::Y);
        let lateral = offset.dot(side);
        let sidestep = || {
            if lateral.abs() < 0.25 {
                toward_goal(side)
            } else {
                side * lateral.signum()
            }
        };
        let mark = flat(pos - e.target);
        match e.kind {
            // Ignore the false Slicker mark behind us. Retarget on each
            // Pelt landing. Dash to escape the Pall's snare if caught.
            28 | 36 | 38 | 42 | 43 | 46 | 47 => {
                let (start, end, reach) = match e.kind {
                    36 => (0.34, 0.7, 3.),
                    38 => (0.24, 0.7, 3.),
                    42 => (0., 0.88, 4.6),
                    43 => (0.30, 0.88, 2.6),
                    46 => (0.28, 0.7, 3.4),
                    47 => (0.31, 0.7, 3.1),
                    _ => (0., 0.7, 3.2),
                };
                self.break_free |= e.kind == 42 && e.stage == 1;
                if !(start..end).contains(&e.attack) || mark.length() > reach {
                    return;
                }
                let out = mark.normalize_or(toward_goal(right));
                self.direction =
                    Some((out + flat(goal).normalize_or_zero() * 0.7).normalize_or_zero());
            }
            // Peel out of the Lure's cone.
            29 if (0.18..0.7).contains(&e.attack)
                && e.heading.dot(offset) > 0.8 * offset.length() =>
            {
                self.direction = Some(toward_goal(side));
            }
            30 => {
                for start in [0.7, 0.86] {
                    let edge = (e.attack - start) * 125.;
                    let gap = flat(e.target - pos).length() - edge;
                    self.jump |= (0. ..15.).contains(&edge) && (0. ..5.).contains(&gap);
                }
            }
            // Release the trigger before the Hush listens, even when
            // shooting a different enemy. Give buffered taps time to clear.
            31 if (0.2..0.7).contains(&e.attack) => self.hold_fire = true,
            // Run perpendicular to the Medusa's line of three strikes.
            32 if (0.24..0.9).contains(&e.attack) => {
                let along = (pos - e.target).dot(e.heading);
                if along.abs() < 3. && (pos - e.target).dot(side).abs() < 6. {
                    self.direction = Some(if along.abs() < 0.25 {
                        toward_goal(e.heading)
                    } else {
                        e.heading * along.signum()
                    });
                }
            }
            // Jump as the Crooked closes in. Step out of the Rat King's
            // lane while it winds up and vault a swarm that reaches us.
            33 if (0.56..0.94).contains(&e.attack) => {
                self.jump |=
                    offset.dot(side).abs() < 1.7 && (0. ..6.).contains(&offset.dot(e.heading));
            }
            34 if (0.25..0.94).contains(&e.attack) && e.stage == 0 => {
                if lateral.abs() < 2.4 && offset.dot(e.heading) > 0. {
                    self.direction = Some(sidestep());
                    self.jump |= e.attack >= 0.7 && mark.length() < 5.;
                }
            }
            // Sidestep the beam, pounce or tongue after the tell locks.
            35 | 37 | 41 | 48 | 52 => {
                let lock = match e.kind {
                    35 => 0.39,
                    37 => 0.43,
                    48 => 0.35,
                    52 => 0.39,
                    _ => 0.32,
                };
                self.break_free |= matches!(e.kind, 41 | 52) && e.stage == 1;
                let end = if matches!(e.kind, 37 | 48) { 0.92 } else { 0.7 };
                if (lock..end).contains(&e.attack)
                    && lateral.abs() < 2.2
                    && offset.dot(e.heading) > 0.
                {
                    self.direction = Some(sidestep());
                }
            }
            // Vault the Skim at contact. Head for the nearest edge of
            // Knell's five lanes and jump just before the first impact.
            44 | 49 if (0.57..0.92).contains(&e.attack) => {
                self.jump |= lateral.abs() < 2. && (0. ..7.).contains(&offset.dot(e.heading));
            }
            45 if (0.22..0.91).contains(&e.attack)
                && lateral.abs() < 5.
                && (0. ..16.).contains(&offset.dot(e.heading)) =>
            {
                self.direction = Some(sidestep());
                self.jump |= e.attack >= 0.59;
            }
            50 if (0.50..0.7).contains(&e.attack) => self.avert_gaze = true,
            53 | 56 if (0.58..0.7).contains(&e.attack) => {
                self.jump |= flat(offset).length() <= if e.kind == 53 { 8.5 } else { 2.7 };
            }
            54 if (0.29..0.91).contains(&e.attack) && lateral.abs() < 3.6 => {
                self.direction = Some(sidestep());
            }
            55 if (0.23..0.7).contains(&e.attack) && offset.dot(e.heading) > 0. => {
                self.direction = Some(sidestep());
            }
            _ => {}
        }
    }
}

// A straight run can end against a pier or on the deck directly above
// a street-level kiosk. After two seconds in place, try an open side lane.
#[derive(Default)]
pub(crate) struct Runner {
    rescue: bool,
    hunt: bool,
    anchor: Vec3,
    stopped: u32,
    detour: Vec3,
    detour_ticks: u32,
    skip_loot_until: u32,
    tracking: Option<u32>,
    ready_to_fire: u32,
}

impl Runner {
    pub(crate) fn hunt() -> Self {
        Self {
            hunt: true,
            ..Self::rescue()
        }
    }

    pub(crate) fn rescue() -> Self {
        Self {
            rescue: true,
            ..Self::default()
        }
    }

    // Divert only to visible cases or nearby supplies on this floor. Stay
    // with a terminal once its defense starts, even if a health pack appears.
    fn waypoint(&self, g: &Game, t: u32, target: Vec3) -> Vec3 {
        if t < self.skip_loot_until || g.defense.is_some() || g.phase != Phase::Power {
            return target;
        }
        let nearby = |p: Vec3, reach: f32| {
            let d = p - g.pos;
            d.y.abs() < 1.1
                && d.length_squared() < reach * reach
                && g.map.clear(g.pos + Vec3::Y, p + Vec3::Y)
        };
        let cost = |p: Vec3| g.pos.distance(p) + 0.5 * p.distance(target);
        if let Some(case) = g
            .armory
            .cases
            .iter()
            .filter(|c| nearby(c.pos, 12.5))
            .min_by(|a, b| cost(a.pos).total_cmp(&cost(b.pos)))
        {
            return case.pos;
        }
        g.pickups
            .iter()
            .filter(|p| {
                if p.health {
                    g.hp + 18. < g.max_hp && nearby(p.pos, 8.)
                } else {
                    g.reserve < 10 && nearby(p.pos, 5.)
                }
            })
            .min_by(|a, b| cost(a.pos).total_cmp(&cost(b.pos)))
            .map_or(target, |p| p.pos)
    }

    fn steer(&mut self, g: &Game, drive: Vec3, t: u32) -> Vec3 {
        if self.detour_ticks > 0 {
            self.detour_ticks -= 1;
            return self.detour;
        }
        let delta = g.pos - self.anchor;
        // Hopping up and down on top of a bridge isn't forward progress.
        if flat(delta).length() > 1.6 || delta.y.abs() > 3. || g.defense.is_some() {
            self.anchor = g.pos;
            self.stopped = 0;
        }
        self.stopped += 1;
        if self.stopped < 120 {
            return drive;
        }
        self.stopped = 0;
        self.skip_loot_until = t + 300;
        let mut best = f32::NEG_INFINITY;
        let previous = self.detour;
        for n in 0..8 {
            let (x, z) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            let dir = Vec3::new(x, 0., z);
            let room = g.map.trace(g.pos + Vec3::Y, dir, 0.32).min(7.);
            let edge = g.pos + dir * room;
            let street = edge.with_y(g.map.floor(edge, 0.36));
            let clear = g.map.clear(street + Vec3::Y, g.target() + Vec3::Y);
            let score =
                room + dir.dot(drive) * 2. - dir.dot(previous) * 1.5 + if clear { 5. } else { 0. };
            if score > best {
                best = score;
                self.detour = dir;
            }
        }
        self.detour_ticks = 54;
        self.detour
    }

    pub(crate) fn controller(&mut self, g: &Game, t: u32, skill: f32) -> Input {
        let carrying = g.dispatch.active.is_some();
        // Rescue the medic to skip the marked Hound. In Horde, save the
        // ammo crew for the third terminal to skip the marked elite.
        let crew = usize::from(g.horde);
        let on_call = self.rescue && g.powered() > crew && dispatch::available(g);
        let hunt = self.hunt && g.powered() == 2 && g.phase == Phase::Power && g.defense.is_none();
        let visitor = |e: &Enemy| matches!(e.kind,25..=30|35..);
        let objective = if hunt {
            if let Some(p) = g.intercept.key {
                if g.intercept.leave {
                    p + flat(g.pos - p).normalize_or(Vec3::Z) * 4.
                } else {
                    p
                }
            } else {
                g.enemies
                    .iter()
                    .find(|e| e.dead == 0. && visitor(e))
                    .map_or(g.target(), |e| e.pos)
            }
        } else {
            g.target()
        };
        let waypoint = if on_call && !carrying {
            g.dispatch.routes[crew].pickup
        } else if carrying || hunt {
            objective
        } else {
            self.waypoint(g, t, objective)
        };
        let getting_loot = !on_call && waypoint != objective;
        let goal = waypoint - g.pos;
        let range = flat(goal).length();
        let (s, c) = g.yaw.sin_cos();
        let forward = Vec3::new(s, 0., -c);
        let right = Vec3::new(c, 0., s);
        let eye = g.pos + Vec3::Y * 1.6;
        let defending = g.defense.is_some_and(|d| d.remaining > 0);
        let boss = g.phase == Phase::Boss;
        let mut close = 0;
        let mut danger = g
            .hazards
            .iter()
            .any(|h| h.pos.distance(g.pos) < h.radius + 0.5 && h.life < 0.24);
        let mut target = None;
        let mut evade = Evasion::default();
        let mut best = f32::INFINITY;
        for e in g.enemies.iter().filter(|e| e.dead == 0.) {
            let delta = e.pos - g.pos;
            let d = delta.length();
            let priority = e.is_boss() || e.bound || hunt && visitor(e);
            // Only threats in hearing range or with a marker can draw a
            // turnaround. Distant enemies behind us do not get a free lock.
            if !priority && d > 4. && delta.dot(forward) < d * 0.35 {
                continue;
            }
            let reach = if priority {
                55.
            } else if defending || e.kind >= 28 {
                24.
            } else {
                12.
            };
            if d > reach {
                continue;
            }
            let point = e.head_center();
            if !g.map.clear(eye, point) {
                continue;
            }
            if e.attack > 0. && delta.dot(forward) > 0. {
                evade.observe(e, g.pos, goal, right);
            }
            if d < 5. {
                close += 1;
                danger |= delta.dot(forward) > 0.
                    && (0.56..0.78).contains(&e.attack)
                    && d < if e.is_boss() || e.is_elite() {
                        4.5
                    } else {
                        2.6
                    };
            }
            // Looking straight at Auntie stops her lunge. A critical
            // hit interrupts Brood before the hatchlings can emerge.
            let cost = if priority {
                -1.
            } else if e.kind == 39 && d < 10.
                || matches!(e.kind, 40 | 51) && (0.01..0.7).contains(&e.attack)
            {
                0.
            } else {
                d + 2. * (1. - delta.normalize_or_zero().dot(forward))
                    - if e.kind >= 25 { 2. } else { 0. }
            };
            if cost < best {
                best = cost;
                target = Some((point, priority, d, e.id));
            }
        }

        // Turning to track a new target takes time. Give the trigger and
        // dodge decisions a reaction delay even with very accurate aim.
        let reaction = (12. - 6. * skill).round() as u32;
        let tracking = target.map(|(_, _, _, id)| id);
        if self.tracking != tracking {
            self.tracking = tracking;
            self.ready_to_fire = t + reaction;
        }
        let mut drive = flat(goal).normalize_or_zero();
        // Mine and acid warnings persist even when the caster dies.
        // Cross live acid in the air and run clear of delayed charges.
        for h in &g.hazards {
            let offset = g.pos - h.pos;
            if h.kind == 61 {
                if h.life < 0.23 && (h.radius - 2.3..=h.radius).contains(&flat(offset).length()) {
                    evade.jump = true;
                }
                continue;
            }
            if !matches!(h.kind, 41 | 43)
                || offset.y.abs() > 2.
                || flat(offset).length() > h.radius + 0.5
            {
                continue;
            }
            if h.kind == 41 && h.ttl > 2. {
                evade.jump = true;
            } else {
                evade.direction = Some(flat(offset).normalize_or(right));
            }
        }
        if let Some(escape) = evade.direction {
            drive = escape;
        } else if boss && range < 14. && target.is_some_and(|(_, priority, ..)| priority) {
            // Backpedal and strafe across the boss's line of attack.
            drive = (drive.cross(Vec3::Y) + drive * ((range - 11.) * 0.5)).normalize_or_zero();
        } else if defending && range < 7. {
            // Peek around cover for the marked enemy. Circle the kiosk while
            // fighting, then come back inside the activation radius to finish.
            if let Some(mark) = g.marked()
                && best >= 0.
            {
                drive = flat(mark.pos - g.pos).normalize_or_zero();
            } else {
                drive = (drive.cross(Vec3::Y) + drive * ((range - 3.5) * 0.6)).normalize_or_zero();
            }
        } else if hunt && g.intercept.key.is_none() && best < 0. && range < 8. {
            drive = (drive.cross(Vec3::Y) + drive * ((range - 6.) * 0.7)).normalize_or_zero();
        } else if range < (if hunt { 0.99 } else { 1.43 }) && goal.y.abs() < 1.6 && !getting_loot {
            drive = Vec3::ZERO;
        }
        let mut i = Input::default();
        let focus = if evade.avert_gaze {
            target = None;
            eye + right * 6.
        } else {
            target.map_or(waypoint + Vec3::Y, |(p, ..)| p)
        };
        let d = focus - eye;
        let side = (g.camera() - eye).dot(right).max(0.);
        let yaw = d.x.atan2(-d.z) - (side / flat(d).length().max(0.01)).clamp(0., 1.).asin();
        let pitch =
            d.y.atan2((flat(d).length_squared() - side * side).max(0.2).sqrt());
        let jitter = (1. - skill) * (t as f32 * 0.173).sin();
        let off = Vec2::new(
            det::wrap_angle(yaw - g.yaw) + jitter * 0.065,
            pitch - g.pitch + 0.05 * jitter,
        );
        i.look = off.clamp_length_max(0.05 + skill * 0.105);
        if let Some((_, priority, distance, _)) = target {
            let gun = weapon(g, priority, distance);
            i.aim = (priority || defending || gun == 3 || distance < 6.) && off.length() < 0.25;
            i.fire = !evade.hold_fire
                && t >= self.ready_to_fire
                && off.length() < 0.068
                && (gun != 3 || g.aim > 0.8);
            if g.weapon_id() != gun && (priority || t.is_multiple_of(25) || g.magazine() == 0) {
                i.select = gun + 1;
            }
        } else if g.magazine() < g.mag_capacity() && g.stock() > 0 {
            i.reload = true;
        } else if g.reload == 0. && t.is_multiple_of(30) {
            if g.ammo == 0 && g.reserve > 0 {
                i.select = 1;
            } else if let Some(index) =
                (0..4).find(|&i| g.armory.owned[i + 2] && g.clips[i] == 0 && g.stocks[i] > 0)
            {
                i.select = index as u8 + 3;
            }
        }
        i.burst = t.is_multiple_of(reaction)
            && g.charge == 100
            && (close >= 3 || danger || boss && range < 7.);
        i.dash = t.is_multiple_of(reaction)
            && g.dash_cd <= 0.
            && (!i.burst || evade.break_free)
            && (evade.break_free
                || danger
                || evade.jump && !g.movement.grounded
                || close >= 4
                || range > 12. && g.movement.climb == 0. && !boss);
        i.jump = evade.jump
            || drive != Vec3::ZERO
                && (g.movement.climb > 0.
                    || g.map.trace(g.pos + Vec3::Y * 0.68, drive, 0.38) < 1.5
                    || g.speed < 2. && !getting_loot
                    || close > 2
                    || danger
                    || goal.y > 2. && range < 6.);
        if g.movement.climb == 0. && !g.movement.grounded && goal.y > 2. && range < 1. {
            drive = Vec3::ZERO;
        }
        // Stop shooting early enough to clear any buffered Higan tap.
        if g.map.id == 2 && (carrying || on_call && g.dispatch.hold > 0.4) {
            i.fire = false;
        }
        // Crossing a radio while aiming can be slow enough to accept a
        // delivery by accident. Veer around it on the direct route.
        if !on_call && g.dispatch.hold > 0.15 {
            i.aim = false;
            let side = flat(goal).normalize_or(forward).cross(Vec3::Y);
            for r in g.dispatch.routes {
                let offset = g.pos - r.pickup;
                if offset.length() <= 2. {
                    drive = if offset.dot(side) > 0. { side } else { -side };
                }
            }
        }
        if carrying {
            // Run at full speed. Reserve the dash at the Works gate,
            // and release jump before approaching the Docks checkpoint.
            i.aim = false;
            if !g.dispatch.passed && matches!(g.map.id, 1 | 4) {
                drive = flat(goal).normalize_or(forward);
                i.dash = g.map.id == 4 && range < 3.5;
                i.jump = g.map.id == 1 && range < 3.5 && t.is_multiple_of(reaction);
            }
        }
        drive = self.steer(g, drive, t);
        i.movement = Vec2::new(drive.dot(right), drive.dot(forward));
        i
    }
}

#[test]
#[ignore = "play the one-terminal route, saving a crew and hunting the pair"]
fn signal_key_routes() {
    for id in 0..6 {
        let mut g = Game::at(379, id, false);
        let mut runner = Runner::hunt();
        let mut alarms = 0;
        let mut drop = None;
        let mut boss = None;
        for tick in 0..60 * 135 {
            let before = g.defense.is_some();
            g.tick(runner.controller(&g, tick, 0.92));
            if !before && g.defense.is_some() {
                alarms += 1;
            }
            if drop.is_none() && g.intercept.key.is_some() {
                drop = Some(g.time);
            }
            if boss.is_none() && g.phase == Phase::Boss {
                boss = Some(g.time);
            }
            if matches!(g.phase, Phase::Upgrade | Phase::Dead) {
                break;
            }
        }
        println!(
            "Key {} {:?} alarms={alarms} crew={:?} drop={drop:.2?} boss={boss:.2?} used={} t={:.2}",
            NAMES[id as usize], g.phase, g.dispatch.saved, g.intercept.used, g.time
        );
        assert!(
            g.phase == Phase::Upgrade
                && g.intercept.used
                && g.dispatch.saved.is_some()
                && alarms == 1
        );
    }
}

#[test]
fn rushing_without_attacking_cannot_power_a_terminal() {
    for id in 0..6 {
        let mut g = Game::at(727, id, false);
        let mut runner = Runner::default();
        let mut held = 0;
        let mut locked = None;
        for t in 0..60 * 40 {
            let mut input = runner.controller(&g, t, 0.92);
            input.fire = false;
            input.burst = false;
            if g.defense.is_some() {
                input = Input::default();
            }
            g.tick(input);
            assert_eq!(g.powered(), 0);
            assert_eq!(g.kills, 0);
            if let Some(d) = g.defense {
                assert_eq!(d.remaining, 3);
                let progress = g.kiosks[d.site].progress;
                assert!((0.28..0.30).contains(&progress));
                assert_eq!(*locked.get_or_insert(progress), progress);
                if g.pos.distance(g.target()) <= 2.35 {
                    held += 1;
                }
            }
            if held >= 120 || g.phase == Phase::Dead {
                break;
            }
        }
        assert!(
            held >= 120,
            "failed to hold the locked terminal in district {id}, {held} ticks"
        );
    }
}

#[test]
fn opening_cases_unlock_the_first_field_weapon_in_play() {
    for id in 0..6 {
        let mut g = Game::at(727, id, false);
        let mut runner = Runner::default();
        assert_eq!(g.armory.owned, [true, true, false, false, false, false]);
        assert_eq!((g.clips, g.stocks), ([0; 4], [0; 4]));
        let case = g.armory.cases[0];
        let mut sidearm = false;
        let mut fired = false;
        for t in 0..120 {
            let input = if g.armory.owned[case.gun as usize] {
                Input {
                    select: case.gun + 1,
                    fire: true,
                    ..Input::default()
                }
            } else {
                Input {
                    select: 2,
                    fire: true,
                    ..runner.controller(&g, t, 0.92)
                }
            };
            g.tick(input);
            assert_eq!(g.locked, 0.);
            sidearm |= g
                .events
                .iter()
                .any(|e| matches!(e, Event::Shot { pistol: true, .. }));
            if g.events
                .iter()
                .any(|e| matches!(e, Event::Shot { weapon, .. } if *weapon == case.gun))
            {
                fired = true;
                break;
            }
        }
        assert!(sidearm, "sidearm did not fire in district {id}");
        assert!(fired, "opening pickup not fired in district {id}");
        assert_eq!(g.armory.cases.len(), 3);
        assert_eq!(g.magazine() + 1, g.mag_capacity());
    }
}

// Replay the actual arrival without firing back. The main run can kill
// the hunter during windup. Give it time to approach and finish a cast on
// this branch, turning away so that Auntie has a chance to move.
#[cfg(test)]
fn unopposed_release(g: &Game, kind: u8) -> bool {
    let mut branch = g.clone();
    let mut warned = false;
    let mut released = false;
    for _ in 0..60 * 12 {
        let Some(e) = branch
            .enemies
            .iter()
            .find(|e| e.kind == kind && e.dead == 0.)
        else {
            break;
        };
        if branch.phase == Phase::Dead {
            break;
        }
        let away = branch.pos - e.pos;
        // A jumping runner can land on the terminal when inputs stop.
        // Step off the cabinet so a street-level tell has a valid mark.
        let movement = if kind >= 47
            && branch
                .kiosks
                .iter()
                .any(|k| branch.pos.y > k.pos.y + 1.1 && flat(branch.pos - k.pos).length() < 1.35)
        {
            let forward = crate::game::front(branch.yaw);
            let dir = -flat(away).normalize_or(forward);
            Vec2::new(dir.dot(forward.cross(Vec3::Y)), dir.dot(forward))
        } else {
            Vec2::ZERO
        };
        let turn = if kind == 39 {
            det::wrap_angle(away.x.atan2(-away.z) - branch.yaw).clamp(-0.13, 0.13)
        } else {
            0.
        };
        branch.tick(Input {
            movement,
            look: Vec2::new(turn, 0.),
            // A tap buffered just before this encounter could otherwise
            // fire after the branch starts. Switching guns cancels it.
            swap: branch.buffer > 0.,
            ..Input::default()
        });
        // Acid, doll mines and the second Pelt hop can land well after
        // release. Confirm an actual impact follows the warning.
        released |= branch
            .enemies
            .iter()
            .any(|e| e.kind == kind && e.casting && e.attack >= 0.7);
        for event in &branch.events {
            match *event {
                Event::Shot { .. } => panic!("unexpected return fire against hunter {kind}"),
                Event::Warning { kind: cue, .. } if cue == kind + 5 => warned = true,
                Event::Blast { kind: cue, .. } if cue == kind + 5 && warned && released => {
                    return true;
                }
                _ => {}
            }
        }
    }
    false
}

#[cfg(test)]
struct NightReport {
    shots: [u32; 6],
    contacts: [Option<u8>; 3],
    unopposed: [bool; 2],
}

// Play through a whole district, tracking acquisitions separately from
// inventory so a free unlock, locked swap or unearned shot fails the test.
#[cfg(test)]
fn run_night(g: &mut Game, skill: f32, mut runner: Runner) -> NightReport {
    let mut owned = g.armory.owned;
    let cases = g.armory.cases.clone();
    let mut acquired = Vec::new();
    let mut shots = [0; 6];
    let mut hits = 0;
    let mut marks = [None; 3];
    let mut power = [0.; 3];
    let mut loads = Vec::new();
    let mut bridged = None;
    let mut first_kills = 0;
    // All three hunters may overlap. Distinguish a spawn from a visible
    // encounter, and an interrupted attack from one that actually fired.
    let expected = crate::encounters::contact_roster(g.map.seed, g.map.id);
    let mut contacts = [None; 3];
    let mut arrival = [None; 3];
    let mut injured = [None; 3];
    let mut windup = [None; 3];
    let mut released = [false; 3];
    let mut unopposed = [false; 2];
    let mut view = [None; 3];
    let mut view_cost = [f32::INFINITY; 3];
    let mut defeated = [false; 3];
    let mut roster = [false; crate::game::KIND_COUNT];
    let mut discharges = 0;
    let mut boss = None;
    let mut peak = 0f32;
    let start_kills = g.kills;

    for t in 0..60 * 150 {
        let threat = g.threat;
        let kills = g.kills;
        let cargo = g.dispatch.active;
        let local_pack = g.defense.is_some_and(|d| d.wave == 0 && d.remaining > 0);
        let input = runner.controller(g, t, skill);
        assert!(input.select == 0 || owned[input.select as usize - 1]);
        g.tick(input);
        assert!(g.threat > threat, "pressure stopped at {threat}");
        assert!(g.pos.is_finite() && g.camera().is_finite());
        if cargo.is_none() && g.dispatch.active.is_some() {
            loads.push(g.time);
        }
        if local_pack && g.pos.distance(g.target()) <= 14. {
            first_kills += g.kills - kills;
        }
        if let Some(d) = g.defense {
            assert_eq!(g.target(), g.kiosks[d.site].pos);
            if d.wave == 0 {
                assert_eq!(u32::from(d.remaining), 3u32.saturating_sub(first_kills));
            }
        }
        peak = peak.max(g.pos.y);
        if let Some(e) = g.marked() {
            marks[g.powered()] = Some(e.kind);
        }
        for e in &g.enemies {
            roster[e.kind as usize] = true;
            let slot = match e.kind {
                k if k == expected[0] && g.first_contact => 0,
                k if k == expected[1] && g.featured => 1,
                31..=34 => 2,
                25..=30 | 35.. => {
                    panic!("unexpected species {} in district {}", e.kind, g.map.id)
                }
                _ => continue,
            };
            if runner.rescue && slot < 2 && contacts[slot].is_none() {
                unopposed[slot] = unopposed_release(g, e.kind);
            }
            assert_eq!(*contacts[slot].get_or_insert(e.kind), e.kind);
            arrival[slot].get_or_insert(g.time);
            if e.hp < e.max_hp {
                injured[slot].get_or_insert(g.time);
            }
            if e.attack > 0. {
                windup[slot].get_or_insert(g.time);
            }
            // A Hush that heard no gunfire completes its listening pose
            // without firing a rebuke.
            released[slot] |= e.attack >= 0.7 && (e.kind != 31 || e.stage == 1);
            defeated[slot] |= e.hp == 0.;
            // A windup may start behind the camera. Find a separate replay
            // time to inspect each contact, favoring its visible attack.
            let eye = g.camera();
            let sight = e.head_center() - eye;
            let alignment = sight.normalize_or_zero().dot(g.forward());
            let cost = (sight.length() - 7.).abs()
                + 90. * (1. - alignment)
                + if e.attack > 0. { 0. } else { 3. };
            if e.dead == 0.
                && alignment > 0.94
                && cost < view_cost[slot]
                && g.map.clear(eye, e.head_center())
            {
                view[slot] = Some(g.time);
                view_cost[slot] = cost;
            }
        }
        for &event in &g.events {
            match event {
                Event::Hurt { .. } => hits += 1,
                Event::Discharge => discharges += 1,
                Event::Power { pos } => {
                    let slot = g.powered() - 1;
                    assert_eq!(power[slot], 0.);
                    if g.dispatch.saved.is_some() && bridged.is_none() {
                        assert_eq!(cargo, g.dispatch.saved);
                        assert_eq!(slot, 1 + usize::from(g.horde));
                        assert!(g.pos.distance(pos) <= 2.5);
                        bridged = Some(slot);
                    } else {
                        assert!(g.pos.distance(pos) <= 2.35);
                    }
                    power[slot] = g.time;
                }
                Event::Boss { .. } => boss = Some(g.boss().unwrap().kind),
                Event::Pickup { pos, health: false } => {
                    if let Some(case) = cases
                        .iter()
                        .find(|c| c.pos == pos && !owned[c.gun as usize])
                    {
                        let slot = case.gun as usize;
                        assert!(g.pos.distance(pos) <= 1.7);
                        assert_eq!(g.armory.announced, Some(case.gun));
                        owned[slot] = true;
                        acquired.push(case.gun);
                    }
                }
                Event::Shot { weapon, .. } => {
                    assert!(owned[weapon as usize]);
                    shots[weapon as usize] += 1;
                }
                _ => {}
            }
        }
        assert_eq!(owned, g.armory.owned);
        assert!(g.bounty.merit <= 12);
        assert!(g.ammo <= g.capacity && g.reserve <= 36);
        for (j, capacity) in [24, 6, 34, 5].into_iter().enumerate() {
            let max = if owned[j + 2] { capacity } else { 0 };
            assert!(g.clips[j] <= max && g.stocks[j] <= 3 * max);
        }
        if matches!(g.phase, Phase::Dead | Phase::Upgrade) {
            break;
        }
    }
    let species: Vec<_> = (0..roster.len()).filter(|&k| roster[k]).collect();
    println!(
        "seed={} {} {} n{} {:?} skill={skill:.2} t={:.1}s terminals={:.1?} marks={marks:?} contacts={contacts:?} arrival={arrival:.2?} windup={windup:.2?} view={view:.2?} injured={injured:.2?} released={released:?} defeated={defeated:?} boss={boss:?} hp={:.0} hits={hits} kills={} discharges={discharges} threat={:.1} top={peak:.1} cases={acquired:?} shots={shots:?} reserves={}/{:?} species={species:?} loads={loads:.2?} rescued={:?} unopposed={:?}",
        g.seed,
        if g.horde { "Horde" } else { "Escape" },
        NAMES[g.map.id as usize],
        g.night,
        g.phase,
        g.time,
        power,
        g.hp,
        g.kills - start_kills,
        g.threat,
        g.reserve,
        g.stocks,
        g.dispatch.saved,
        runner.rescue.then_some(unopposed)
    );
    assert!(
        matches!(g.phase, Phase::Upgrade | Phase::Dead),
        "stalled at {:?} -> {:?} defense {:?}",
        g.pos,
        g.target(),
        g.defense
    );
    assert_eq!(contacts[2].is_some(), g.roamer);
    assert_eq!(bridged.is_some(), g.dispatch.saved.is_some());
    if !runner.rescue {
        assert!(bridged.is_none(), "standard route skipped a defense");
    }
    if g.powered() == 3 {
        assert!(first_kills >= 3);
        assert!(matches!(
            (bridged, marks),
            (None, [None, Some(20), Some(22..=24)])
                | (Some(1), [None, None, Some(22..=24)])
                | (Some(2), [None, Some(20), None])
        ));
        assert_eq!(&contacts[..2], &expected.map(Some));
        assert_eq!(boss, Some(crate::game::boss_kind(g.map.id)));
    }
    if g.phase == Phase::Upgrade {
        assert_eq!(g.powered(), 3);
        assert!(g.bounty.paid);
        assert!(g.boss().is_none());
    }
    NightReport {
        shots,
        contacts,
        unopposed,
    }
}

// Pair each starting district and aim setting across both modes. The
// weakest run is free to die early without skipping the rest of the sweep.
#[cfg(test)]
const OPENINGS: [(u64, f32); 3] = [(727, 0.92), (1995, 0.50), (4103, 0.25)];

#[test]
#[ignore = "balance sweep over full districts, run with --ignored --nocapture"]
fn escape_routes() {
    let mut escaped = [false; 6];
    let mut field_weapons = [false; 4];
    for (seed, skill) in OPENINGS {
        for id in 0..6 {
            let mut g = Game::at(seed, id, false);
            let shots = run_night(&mut g, skill, Runner::default()).shots;
            for (used, &count) in field_weapons.iter_mut().zip(&shots[2..]) {
                *used |= count > 0;
            }
            assert!(shots[2..].iter().sum::<u32>() > 0, "no field weapon fired");
            escaped[id as usize] |= g.phase == Phase::Upgrade;
        }
    }
    for (name, done) in NAMES.into_iter().zip(escaped) {
        assert!(done, "no seed escaped {name}");
    }
    assert_eq!(field_weapons, [true; 4]);
}

#[test]
#[ignore = "compare the increased opening pressure with the same maps in Escape"]
fn horde_routes() {
    let mut escaped = [false; 6];
    for (seed, skill) in OPENINGS {
        for id in 0..6 {
            let mut g = Game::at(seed, id, true);
            run_night(&mut g, skill, Runner::default());
            escaped[id as usize] |= g.phase == Phase::Upgrade;
        }
    }
    for (name, done) in NAMES.into_iter().zip(escaped) {
        assert!(done, "no seed escaped {name} in Horde");
    }
}

#[test]
#[ignore = "paired rescue paths, with unopposed replays of all twelve district hunters"]
fn rescue_routes() {
    let mut cleared = [0; 2];
    let mut released = [false; 12];
    let mut saved = [[false; 6]; 2];
    for horde in [false, true] {
        for id in 0..6 {
            let mut g = Game::at(379, id, horde);
            let report = run_night(&mut g, 0.92, Runner::rescue());
            let crew = usize::from(horde);
            saved[crew][id as usize] = g.dispatch.saved == Some(crew);
            for (contact, cast) in report.contacts.into_iter().zip(report.unopposed) {
                if let Some(kind) = contact {
                    assert!((35..=46).contains(&kind));
                    released[usize::from(kind - 35)] |= cast;
                }
            }
            if g.phase == Phase::Upgrade {
                cleared[crew] += 1;
            }
        }
    }
    assert_eq!(saved, [[true; 6]; 2], "a rescue route failed");
    for (index, cast) in released.into_iter().enumerate() {
        assert!(
            cast,
            "no release without return fire for hunter {}",
            index + 35
        );
    }
    assert!(
        cleared.into_iter().all(|n| n >= 4),
        "rescue clears {cleared:?}"
    );
}

#[test]
#[ignore = "follow the alternate hunters through both modes in first person"]
fn alternate_hunter_routes() {
    let mut released = [false; 10];
    for horde in [false, true] {
        let mut seen = [false; 10];
        for id in 0..6 {
            let mut g = Game::at(23, id, horde);
            g.first_person = true;
            let report = run_night(&mut g, 0.92, Runner::rescue());
            for (kind, cast) in report.contacts.into_iter().zip(report.unopposed) {
                if let Some(kind @ 47..=56) = kind {
                    let index = usize::from(kind - 47);
                    seen[index] = true;
                    released[index] |= cast;
                }
            }
        }
        assert_eq!(
            seen, [true; 10],
            "missing alternate contact in Horde={horde}"
        );
    }
    assert_eq!(
        released, [true; 10],
        "an unopposed alternate failed to attack"
    );
}

#[test]
#[ignore = "compare two inputs at the same naturally occurring Hush encounter"]
fn hush_listens_for_a_real_shot() {
    let mut g = Game::at(727, 3, false);
    let mut runner = Runner::default();
    for t in 0..60 * 90 {
        g.tick(runner.controller(&g, t, 0.92));
        let Some(hush) = g
            .enemies
            .iter()
            .find(|e| e.kind == 31 && e.dead == 0. && e.attack > 0.)
        else {
            continue;
        };
        let id = hush.id;
        // Replay the same windup twice. Aim above the Hush so the sound
        // of the pistol is the only difference, even at low enemy health.
        for audible in [false, true] {
            let mut branch = g.clone();
            let mut shots = 0;
            let mut rebukes = 0;
            for tick in 0..120 {
                let actor = branch.enemies.iter().find(|e| e.id == id).unwrap();
                if actor.attack == 0. || actor.attack > 0.75 {
                    break;
                }
                branch.tick(Input {
                    select: 2,
                    look: Vec2::new(0., if tick < 18 { 0.12 } else { 0. }),
                    fire: audible && shots == 0 && actor.attack > 0.35,
                    ..Input::default()
                });
                for event in &branch.events {
                    match event {
                        Event::Shot { pistol: true, .. } => shots += 1,
                        Event::Blast { kind: 35, .. } => rebukes += 1,
                        _ => {}
                    }
                }
            }
            println!(
                "Hush at {:.2}s, pistol shots {shots}, rebukes {rebukes}",
                g.time
            );
            assert_eq!((shots, rebukes), (u32::from(audible), u32::from(audible)));
        }
        return;
    }
    panic!("no Hush windup in Shirogane");
}

#[test]
#[ignore = "allow Medusa, Crooked and Rat King attacks to finish in live districts"]
fn roamer_attacks_without_return_fire() {
    // The normal runner often kills a roamer before its windup completes.
    // Hold fire from arrival while continuing to move and dodge.
    for (district, kind, effect) in [(2, 32, 36), (4, 33, 37), (1, 34, 38)] {
        let mut g = Game::at(727, district, true);
        let mut runner = Runner::default();
        let mut released = false;
        for t in 0..60 * 90 {
            let mut input = runner.controller(&g, t, 0.92);
            if g.roamer {
                input.fire = false;
                input.burst = false;
            }
            g.tick(input);
            if g.events
                .iter()
                .any(|ev| matches!(ev, Event::Blast { kind, .. } if *kind == effect))
            {
                assert!(g.enemies.iter().any(|e| e.kind == kind && e.attack >= 0.7));
                println!(
                    "Roamer {kind} released at {:.2}s in {}",
                    g.time, NAMES[district as usize]
                );
                released = true;
                break;
            }
            if g.phase != Phase::Power {
                break;
            }
        }
        assert!(released, "missing attack {kind} in district {district}");
    }
}

#[test]
#[ignore = "continuous late-night pressure and held ground tests"]
fn pressure() {
    let mut last_nights = [0; 6];
    let mut finished = 0;
    // Rotate the same six-map itinerary so each district falls on each
    // night once. These seeds use the game's ordinary itinerary shuffle.
    for (id, seed) in [3137, 3243, 3176, 3189, 3232, 3156].into_iter().enumerate() {
        let mut g = Game::at(seed, id as u8, false);
        let mut last_threat = 0.;
        for night in 1..=6 {
            assert!(g.threat > last_threat);
            run_night(&mut g, 0.86, Runner::default());
            last_threat = g.threat;
            last_nights[id] = g.night;
            if night == 6 && g.phase == Phase::Upgrade {
                finished += 1;
            }
            if g.phase != Phase::Upgrade || night == 6 {
                break;
            }
            let index = g
                .choices
                .iter()
                .enumerate()
                .min_by_key(|(_, c)| match c.id {
                    5 => 0,
                    0 | 10 => 1,
                    3 | 6 => 2,
                    _ => 3,
                })
                .unwrap()
                .0;
            let owned = g.armory.owned;
            g.choose(index);
            assert_eq!(g.armory.owned, owned);
            assert_eq!(g.night, night + 1);
        }
    }
    println!("Last night reached by starting district {last_nights:?}");
    assert!(finished > 0, "no completed six-night itinerary");
}
