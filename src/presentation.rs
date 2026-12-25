//! Desktop play can present multiple times between 60 Hz simulation ticks.
//! Only the actor state is buffered. Keep aim, fire, weapon selection, events,
//! projectiles, pickups and the rest of the world on the latest tick.
use crate::{
    Mode, Session,
    game::{Enemy, Game},
    motion::Motion,
};
use sapphire_math::{Vec3, det};
use std::f32::consts::TAU;

#[derive(Default)]
pub(crate) struct History {
    previous: Option<Player>,
    actors: Vec<Enemy>,
    scratch: Vec<Enemy>,
}

#[derive(Clone, Copy)]
struct Player {
    world: (u64, u8, u32),
    pos: Vec3,
    movement: Motion,
    time: f32,
    speed: f32,
    stride: f32,
    reload: f32,
    dash: f32,
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn angle(a: f32, b: f32, t: f32) -> f32 {
    det::wrap_angle(a + det::wrap_angle(b - a) * t)
}

// A cancelled attack, a second pounce and a reload reset are discontinuities.
// Never replay the intervening action backwards.
fn progress(a: f32, b: f32, t: f32) -> f32 {
    if (a - b).abs() < 0.16 {
        lerp(a, b, t)
    } else {
        b
    }
}

impl Player {
    fn read(g: &Game) -> Self {
        Self {
            world: (g.map.seed, g.map.id, g.night),
            pos: g.pos,
            movement: g.movement,
            time: g.time,
            speed: g.speed,
            stride: g.stride,
            reload: g.reload,
            dash: g.dash,
        }
    }

    fn write(self, g: &mut Game) {
        g.pos = self.pos;
        g.movement = self.movement;
        g.time = self.time;
        g.speed = self.speed;
        g.stride = self.stride;
        g.reload = self.reload;
        g.dash = self.dash;
    }

    fn blend(mut self, old: Self, t: f32) -> Self {
        self.pos = old.pos.lerp(self.pos, t);
        self.time = lerp(old.time, self.time, t);
        self.speed = lerp(old.speed, self.speed, t);
        self.stride = angle(old.stride, self.stride, t).rem_euclid(TAU);
        self.reload = progress(old.reload, self.reload, t);
        self.dash = progress(old.dash, self.dash, t);
        let a = old.movement;
        let b = &mut self.movement;
        b.travel = a.travel.lerp(b.travel, t);
        b.cadence = lerp(a.cadence, b.cadence, t);
        b.wall_pose = lerp(a.wall_pose, b.wall_pose, t);
        b.vault_pose = lerp(a.vault_pose, b.vault_pose, t);
        b.flight = lerp(a.flight, b.flight, t);
        b.sprint = lerp(a.sprint, b.sprint, t);
        b.stance = lerp(a.stance, b.stance, t);
        b.landing = lerp(a.landing, b.landing, t);
        b.velocity_y = lerp(a.velocity_y, b.velocity_y, t);
        b.draw = progress(a.draw, b.draw, t);
        b.body_turn = angle(a.body_turn, b.body_turn, t);
        // Camera collision still performs its normal sweep. Snap in toward
        // the shoulder immediately on obstruction, ease back out on clearance.
        b.shoulder = lerp(a.shoulder.min(b.shoulder), b.shoulder, t);
        b.arm = lerp(a.arm.min(b.arm), b.arm, t);
        if b.draw > 0.5 && a.draw > 0.5 {
            // The old weapon remains in hand until the sampled arm reaches
            // the holster, even if this tick already selected the new one.
            b.follow.previous_weapon = a.follow.previous_weapon;
            b.follow.previous_reload = a.follow.previous_reload;
        }
        let a = a.follow;
        let b = &mut b.follow;
        b.pace = a.pace.lerp(b.pace, t);
        b.trail = a.trail.lerp(b.trail, t);
        b.hem = a.hem.lerp(b.hem, t);
        b.turn = lerp(a.turn, b.turn, t);
        b.load = lerp(a.load, b.load, t);
        b.lift = lerp(a.lift, b.lift, t);
        b.ready = lerp(a.ready, b.ready, t);
        b.loading = lerp(a.loading, b.loading, t);
        b.kick = lerp(a.kick, b.kick, t);
        b.compression = lerp(a.compression, b.compression, t);
        for (left, right) in a.feet.iter().zip(&mut b.feet) {
            right.adjust = left.adjust.lerp(right.adjust, t);
            right.pivot = lerp(left.pivot, right.pivot, t);
        }
        self
    }
}

fn blend_enemy(a: &Enemy, b: &mut Enemy, t: f32) {
    // The fastest charge covers 0.36 m/tick. Blinks must never sweep a
    // hunter through a wall or interpolate a disconnected length of tail.
    if a.pos.distance_squared(b.pos) > 0.75 * 0.75 {
        return;
    }
    b.pos = a.pos.lerp(b.pos, t);
    b.vy = lerp(a.vy, b.vy, t);
    b.attack = progress(a.attack, b.attack, t);
    b.dead = lerp(a.dead, b.dead, t);
    if b.dead > 0. {
        b.ragdoll.interpolate(&a.ragdoll, t);
    }
    b.aim = a.aim.lerp(b.aim, t);
    if a.target.distance_squared(b.target) < 1. {
        b.target = a.target.lerp(b.target, t);
    }
    for (left, right) in a.train.iter().zip(&mut b.train) {
        if left.distance_squared(*right) < 1. {
            *right = left.lerp(*right, t);
        }
    }
    let facing = angle(
        a.gait.facing.unwrap_or(a.yaw),
        b.gait.facing.unwrap_or(b.yaw),
        t,
    );
    b.yaw = angle(a.yaw, b.yaw, t);
    let (a, b) = (&a.gait, &mut b.gait);
    b.facing = Some(facing);
    b.stride = angle(a.stride, b.stride, t).rem_euclid(TAU);
    if a.span > 0. {
        b.span = lerp(a.span, b.span, t);
    }
    b.travel = a.travel.lerp(b.travel, t);
    b.blend = lerp(a.blend, b.blend, t);
    b.reach = lerp(a.reach, b.reach, t);
    b.flinch = lerp(a.flinch, b.flinch, t);
    let (a, b) = (&a.motion, &mut b.motion);
    if let (Some(u), Some(v)) = (a.attack, b.attack) {
        b.attack = Some(progress(u, v, t));
    }
    b.turn = lerp(a.turn, b.turn, t);
    b.air = lerp(a.air, b.air, t);
    b.land = lerp(a.land, b.land, t);
    b.descent = lerp(a.descent, b.descent, t);
    b.limp = lerp(a.limp, b.limp, t);
    for i in 0..2 {
        b.feet[i] = a.feet[i].lerp(b.feet[i], t);
        b.pivot[i] = lerp(a.pivot[i], b.pivot[i], t);
    }
}

impl History {
    /// Called once before the last tick of a catch-up batch. A frame with
    /// zero ticks keeps the same previous endpoint as its predecessor.
    pub(crate) fn remember(&mut self, game: Option<&Game>) {
        self.previous = game.map(Player::read);
        if let Some(g) = game {
            self.actors.clone_from(&g.enemies);
        }
    }

    fn sample(&mut self, g: &mut Game, alpha: f32) -> Option<Player> {
        let old = self.previous?;
        let now = Player::read(g);
        if old.world != now.world
            || old.pos.distance_squared(now.pos) > 1.
            || now.time < old.time
            || now.time - old.time > 0.025
        {
            return None;
        }
        self.scratch.clone_from(&g.enemies);
        for (i, e) in self.scratch.iter_mut().enumerate() {
            // Most ticks keep order. A death can compact the array, so
            // look up displaced survivors by spawn id and skip new arrivals.
            let same =
                |prev: &&Enemy| prev.id == e.id && prev.kind == e.kind && prev.bound == e.bound;
            if let Some(a) = self
                .actors
                .get(i)
                .filter(same)
                .or_else(|| self.actors.iter().find(same))
            {
                blend_enemy(a, e, alpha);
            }
        }
        std::mem::swap(&mut self.scratch, &mut g.enemies);
        now.blend(old, alpha).write(g);
        Some(now)
    }

    fn restore(&mut self, now: Player, g: &mut Game) {
        now.write(g);
        std::mem::swap(&mut self.scratch, &mut g.enemies);
    }

    pub(crate) fn present(
        &mut self,
        session: &mut Session,
        alpha: f32,
        draw: impl FnOnce(&mut Session, f32),
    ) {
        if session.mode == Mode::Play
            && let Some(now) = self.sample(&mut session.game, alpha)
        {
            let frame = Frame {
                history: self,
                session,
                now,
            };
            draw(frame.session, alpha - 1.);
        } else {
            draw(session, 0.);
        }
    }
}

// Restore even if a render exits early. No interpolation accumulates across
// presentations, and no simulated position or timer sees the sampled pose.
struct Frame<'a> {
    history: &'a mut History,
    session: &'a mut Session,
    now: Player,
}
impl Drop for Frame<'_> {
    fn drop(&mut self) {
        self.history.restore(self.now, &mut self.session.game);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::DT;
    use std::f32::consts::PI;

    #[test]
    fn frame_pacing_handles_120_hz_and_catchup_without_repeated_poses() {
        let mut driver = sapphire_time::FixedStepDriver::default();
        let mut frames = History::default();
        let mut game = Game::new(25);
        game.enemies.clear();
        game.pos = Vec3::ZERO;
        let mut seconds = 0.;
        // Warm up for one tick, then present half steps around a 40 ms stall.
        for dt in [DT, DT / 2., DT / 2., 0.040, DT / 2., DT / 2.] {
            seconds += dt;
            let steps = driver.advance(std::time::Duration::from_secs_f32(dt));
            for i in 0..steps.count {
                if i + 1 == steps.count {
                    frames.remember(Some(&game));
                }
                game.pos.x += 6. * DT;
                game.time += DT;
            }
            let tick = frames.sample(&mut game, steps.alpha).unwrap();
            assert!((game.pos.x - 6. * (seconds - DT)).abs() < 0.0001);
            frames.restore(tick, &mut game);
        }
    }

    #[test]
    fn repeated_subframes_wrap_cycles_and_restore_the_authoritative_tick() {
        let mut g = Game::new(55);
        g.pos = Vec3::ZERO;
        g.stride = TAU - 0.10;
        g.enemies.clear();
        g.spawn(1, Vec3::Z);
        let e = &mut g.enemies[0];
        e.gait.stride = TAU - 0.05;
        e.gait.facing = Some(PI - 0.05);
        let mut history = History::default();
        history.remember(Some(&g));

        g.time += DT;
        g.pos.x = 0.12;
        g.stride = 0.10;
        g.yaw = 1.67;
        g.pitch = 0.77;
        g.aim = 1.;
        g.recoil = 1.;
        g.movement.follow.feet[0].adjust.x = 60.;
        let e = &mut g.enemies[0];
        e.gait.stride = 0.05;
        e.gait.facing = Some(-PI + 0.05);
        e.pos.y = 0.16;
        let authoritative = format!("{:?} {:?}", g.movement, g.enemies);
        let allocation = g.enemies.as_ptr();
        for alpha in [0., 0.25, 0.5, 0.75, 0.99] {
            let tick = history.sample(&mut g, alpha).unwrap();
            assert!((g.pos.x - 0.12 * alpha).abs() < 1e-6);
            assert!((g.movement.follow.feet[0].adjust.x - 60. * alpha).abs() < 1e-6);
            assert_eq!((g.yaw, g.pitch, g.aim, g.recoil), (1.67, 0.77, 1., 1.));
            assert!(det::wrap_angle(g.stride).abs() < 0.101);
            let e = &g.enemies[0];
            assert!((e.pos.y - 0.16 * alpha).abs() < 1e-6);
            assert!(det::wrap_angle(e.gait.stride).abs() < 0.051);
            assert!(e.gait.facing.unwrap().abs() > PI - 0.051);
            history.restore(tick, &mut g);
            assert_eq!(g.pos.x, 0.12);
            assert_eq!(g.stride, 0.10);
            assert_eq!(g.enemies.as_ptr(), allocation);
            assert_eq!(authoritative, format!("{:?} {:?}", g.movement, g.enemies));
        }
    }

    #[test]
    fn compaction_preserves_identity_and_discontinuities_snap() {
        let mut g = Game::new(93);
        g.enemies.clear();
        g.spawn(0, Vec3::ZERO);
        g.spawn(0, Vec3::X * 0.1);
        g.spawn(13, Vec3::Z);
        let mut history = History::default();
        history.remember(Some(&g));
        g.enemies.remove(0);
        g.enemies[0].pos.x = 0.3;
        g.enemies[1].pos.z = 18.;
        g.spawn(0, Vec3::X * 0.52);
        let now = history.sample(&mut g, 0.5).unwrap();
        assert!((g.enemies[0].pos.x - 0.2).abs() < 1e-6);
        assert_eq!(g.enemies[1].pos.z, 18.);
        assert_eq!(g.enemies[2].pos.x, 0.52);
        history.restore(now, &mut g);
        g.pos.x += 4.;
        assert!(history.sample(&mut g, 0.5).is_none());
        history.remember(None);
        assert!(history.sample(&mut g, 0.5).is_none());
    }
}
