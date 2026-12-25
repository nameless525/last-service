//! Kinematic player controller. Positions are at the soles, distances in meters.
use crate::game::{DT, Event, Game, Input};
use sapphire_math::{Vec3, det};

const RADIUS: f32 = 0.36;
const HEIGHT: f32 = 1.8;
const DRUM_RADIUS: f32 = 0.41;
const DRUM_HEIGHT: f32 = 1.18;
const KIOSK: f32 = 0.325;
const GRAVITY: f32 = 32.;
const RUN: f32 = 8.6;

/// Fixed-step animation history. These values never feed back into movement,
/// the camera sweep or the weapon trace. Store velocities in world space so
/// that a camera turn and a genuine change of momentum are distinguishable.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Follow {
    pub pace: Vec3,
    pub trail: Vec3,
    pub hem: Vec3,
    pub turn: f32,
    pub lift: f32,
    pub load: f32,
    pub kick: f32,
    pub kick_velocity: f32,
    pub ready: f32,
    pub loading: f32,
    pub previous_weapon: u8,
    pub previous_reload: f32,
    pub compression: f32,
    pub rebound: f32,
    pub feet: [crate::hero::Plant; 2],
}

impl Follow {
    fn advance(&mut self, g: &Game, input: &Input, actual: Vec3, landed: f32) {
        let velocity = actual.clamp_length_max(1.65 * RUN) / RUN;
        self.pace = self.pace.lerp(velocity, 0.34);
        self.trail = self.trail.lerp(self.pace, 0.16);
        self.hem = self.hem.lerp(self.trail, 0.14);
        self.turn += ((input.look.x / (DT * 5.)).clamp(-1., 1.) - self.turn) * 0.26;
        self.lift += ((input.look.y / (DT * 4.)).clamp(-1., 1.) - self.lift) * 0.26;
        // The stock loads the shoulder later than the muzzle rises. Hold the
        // rifle up between shots instead of dropping it every firing cycle.
        self.load += (g.recoil - self.load) * 0.32;
        self.kick_velocity -= (865. * self.kick + 31. * self.kick_velocity) * DT;
        // Weapon fire occurs after motion. The following tick sees one
        // decay step on the shot clock. Keep the velocity of repeated shots.
        if g.recoil > 1. - 7.5 * DT {
            self.kick_velocity += 48. * (1. - self.kick.max(0.));
        }
        self.kick += self.kick_velocity * DT;
        let ready = f32::from(input.fire || input.aim || g.recoil > 0.);
        self.ready += (ready - self.ready) * if ready > self.ready { 0.46 } else { 0.14 };
        // Keep the loading port exposed across successive shell inserts.
        // The simulation resets reload progress for every individual shell.
        let loading = g.weapon_id() == 0
            && g.reload > 0.
            && (g.reload < 0.73 || (g.magazine() + 1 < g.mag_capacity() && g.stock() > 1));
        self.loading += (f32::from(loading) - self.loading).clamp(-DT * 9., DT * 10.);
        if g.movement.draw <= 0.5 {
            self.previous_weapon = g.weapon_id();
            self.previous_reload = g.reload;
        }
        // A damped knee spring compresses on contact, then extends through
        // neutral once. A second landing supplies another impulse.
        self.rebound += 38. * landed;
        self.rebound -= (370. * self.compression + 23. * self.rebound) * DT;
        self.compression = (self.compression + self.rebound * DT).clamp(-0.13, 1.);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub grounded: bool,
    pub vy: f32,
    /// 1 when scaling a wall, 0.5 vaulting, 0 otherwise.
    pub climb: f32,
    pub land: f32,
    pub air: f32,
    velocity: Vec3,
    pub travel: Vec3,
    pub cadence: f32,
    pub wall_pose: f32,
    pub vault_pose: f32,
    pub flight: f32,
    pub plant: f32,
    pub sprint: f32,
    pub stance: f32,
    pub landing: f32,
    pub velocity_y: f32,
    pub draw: f32,
    pub(crate) follow: Follow,
    jump_held: bool,
    jump_buffer: f32,
    dash_buffer: f32,
    coyote: f32,
    pad_lock: bool,
    mantle: f32,
    wall_yaw: f32,
    pub(crate) body_turn: f32,
    pub(crate) shoulder: f32,
    pub(crate) arm: f32,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            grounded: true,
            vy: 0.,
            climb: 0.,
            land: 0.,
            air: 0.,
            velocity: Vec3::ZERO,
            travel: Vec3::ZERO,
            cadence: 0.,
            wall_pose: 0.,
            vault_pose: 0.,
            flight: 0.,
            plant: 0.,
            sprint: 0.,
            stance: 0.,
            landing: 0.,
            velocity_y: 0.,
            draw: 0.,
            follow: Follow::default(),
            jump_held: false,
            jump_buffer: 0.,
            dash_buffer: 0.,
            coyote: 0.,
            pad_lock: false,
            mantle: 0.,
            wall_yaw: 0.,
            body_turn: 0.,
            shoulder: 0.62,
            arm: 2.6,
        }
    }
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0., v.z)
}

fn right(yaw: f32) -> Vec3 {
    Vec3::new(det::cos(yaw), 0., det::sin(yaw))
}

fn dodge(g: &mut Game, dir: Vec3) {
    g.dash_dir = dir;
    g.dash = 1.;
    g.dash_cd = g.dash_delay;
    g.invulnerable = g.invulnerable.max(0.35);
    g.events.push(Event::Dash);
    let perfect = g.enemies.iter().any(|e| {
        e.dead == 0.
            && (0.49..0.79).contains(&e.attack)
            && e.pos.distance(g.pos)
                < if e.is_boss() || e.is_elite() {
                    4.5
                } else {
                    2.4
                }
            && g.map.clear(e.pos + Vec3::Y, g.pos + Vec3::Y)
    });
    if perfect {
        g.slow = 1.6;
        g.score = g.score.saturating_add(100);
        g.charge = (g.charge + 30).min(100);
        g.events.push(Event::Perfect);
    }
    if g.blast_dash {
        g.repel(g.pos, 4.5);
    }
}

// Test the two facing planes of each nearby block. A grazing input should
// slide along the building instead of catching the player on every corner.
fn wall(g: &Game, dir: Vec3) -> Option<(f32, Vec3, f32)> {
    let mut nearest = if g.movement.climb == 1. { 0.85 } else { 0.21 };
    let mut hit = None;
    let mut face = |x: f32, z: f32, w: f32, d: f32, h: f32, building: bool| {
        let rise = h - g.pos.y;
        if rise <= 0.01 {
            return;
        }
        let center = Vec3::new(x, 0., z);
        for (normal, half, tangent, width) in [
            (Vec3::X, w * 0.5, Vec3::Z, d * 0.5),
            (Vec3::Z, d * 0.5, Vec3::X, w * 0.5),
        ] {
            let inward = normal * dir.dot(normal).signum();
            let speed = dir.dot(inward);
            if speed < 0.22 {
                continue;
            }
            let gap = (center - g.pos).dot(inward) - half - RADIUS;
            if !(-0.01..=1.).contains(&gap)
                || (g.pos - center).dot(tangent).abs() > width + RADIUS + 0.22
            {
                continue;
            }
            // A shallow projecting sign is a handhold. Move out to its front
            // edge while climbing, leaving deep overhangs as genuine ceilings.
            let mut lip = 0_f32;
            if building {
                for s in g.map.near_extras(g.pos) {
                    let offset = Vec3::new(s.x, 0., s.z) - g.pos;
                    let extent = Vec3::new(s.w, 0., s.d) * 0.5;
                    let depth = extent.dot(normal);
                    let front = gap + RADIUS - offset.dot(inward) + depth;
                    if s.h > g.pos.y + 0.01
                        && s.bottom < h
                        && (0.01..=0.8).contains(&front)
                        && (front - depth * 2.).abs() < 0.2
                        && offset.dot(tangent).abs() < extent.dot(tangent) + RADIUS
                    {
                        lip = lip.max(front + 0.002);
                    }
                }
            }
            let edge = gap - lip;
            let distance = edge / speed;
            if distance > nearest + 0.001
                || (g.pos + dir * distance.max(0.) - center).dot(tangent).abs()
                    > width + RADIUS + 0.001
            {
                continue;
            }
            let outside = g.pos + inward * edge.min(0.);
            if h + HEIGHT > g.map.ceiling(outside, RADIUS - 0.001) + 0.001 {
                continue;
            }
            // Stacked pieces meeting on the same face form a continuous wall.
            if distance < nearest - 0.001 || hit.is_none_or(|(old, _, _)| rise > old) {
                nearest = distance;
                hit = Some((rise, inward, if lip > 0. { edge } else { 1. }));
            }
        }
    };
    for b in g.map.near(g.pos) {
        face(b.x, b.z, b.w, b.d, b.h, true);
    }
    for b in g.map.near_extras(g.pos) {
        // Grab a bridge edge only when the jump actually reaches its side.
        if g.pos.y + HEIGHT > b.bottom + 0.005 {
            face(b.x, b.z, b.w, b.d, b.h, false);
        }
    }
    hit
}

fn floor(g: &Game, p: Vec3) -> f32 {
    // Brushing a vertical face should never count as landing.
    let foot = RADIUS - 0.005;
    let mut height = g.map.floor(p, foot);
    for k in &g.kiosks {
        let d = (p - k.pos).abs();
        let top = k.pos.y + 1.25;
        if d.x.max(d.z) < KIOSK + foot && p.y >= top - 0.02 {
            height = height.max(top);
        }
    }
    for &base in &g.barrels {
        let top = base.y + DRUM_HEIGHT;
        if p.y >= top - 0.002 && flat(p - base).length_squared() < (DRUM_RADIUS + foot).powi(2) {
            height = height.max(top);
        }
    }
    height
}

pub(crate) fn collide(g: &Game, mut p: Vec3) -> Vec3 {
    let start = g.pos.with_y(p.y);
    let max_travel = p.distance(start) + 0.004;
    // Stop penetration, but don't let a packed crowd shove the player between
    // competing contacts. Existing overlap never prevents moving out.
    if g.dash == 0. {
        for e in &g.enemies {
            let offset = flat(p - e.pos);
            let radius = e.radius() + RADIUS;
            if e.dead > 0.
                || offset.length_squared() >= radius * radius
                || p.y + 1.62 < e.pos.y
                || p.y > e.head_center().y + 0.06
            {
                continue;
            }
            let before = flat(g.pos - e.pos);
            let n = before.normalize_or_zero();
            let allowed = before.length().min(radius);
            p += n * (allowed - n.dot(offset)).max(0.);
        }
    }
    for &base in &g.barrels {
        let d = p - base;
        let radius = DRUM_RADIUS + RADIUS;
        if (-HEIGHT..DRUM_HEIGHT - 0.001).contains(&d.y)
            && flat(d).length_squared() < radius * radius
        {
            let prior = flat(g.pos - base);
            let allowed = radius.min(prior.length());
            if flat(d).length_squared() < allowed * allowed {
                let normal = flat(d).normalize_or(prior.normalize_or(Vec3::X));
                p += normal * allowed - flat(d);
            }
        }
    }
    for k in &g.kiosks {
        let d = p - k.pos;
        let prior = (g.pos - k.pos).abs();
        let depth = (KIOSK + RADIUS).min(prior.x.max(prior.z)) - d.x.abs().max(d.z.abs());
        if depth > 0. && (-HEIGHT..1.249).contains(&d.y) {
            if d.x.abs() > d.z.abs() {
                p.x += depth * d.x.signum();
            } else {
                p.z += depth * d.z.signum();
            }
        }
    }
    let solved = g.map.resolve(p, RADIUS);
    // In a concave corner, resolving one solid may force us through the
    // other. Keep the last valid horizontal position in a blocked passage.
    if solved.distance_squared(start) > max_travel * max_travel
        || (solved != p && g.map.resolve(solved, RADIUS).distance_squared(solved) > 1e-6)
    {
        return start;
    }
    solved
}

fn parkour(g: &mut Game, m: &mut Motion, dir: Vec3) {
    let climbing = m.climb == 1.;
    m.climb = 0.;
    if m.mantle > 0. && dir.dot(m.velocity) < -4. {
        m.mantle = 0.;
        m.velocity = dir * 3.;
    }
    if m.mantle > 0. {
        m.climb = 0.5;
        return;
    }
    if !m.jump_held || dir == Vec3::ZERO {
        return;
    }
    let Some((rise, inward, edge)) = wall(g, dir) else {
        return;
    };
    let clearance = m.vy.max(0.).powi(2) / (2. * GRAVITY) - rise;
    // Don't rob a pad launch of its height when passing low obstacles.
    if !climbing && m.vy > 12. && clearance > 0. {
        return;
    }
    if !climbing {
        g.events.push(Event::Climb);
    }
    m.jump_buffer = 0.;
    m.coyote = 0.;
    m.wall_yaw = det::atan2(inward.x, -inward.z);
    let along = dir - inward * dir.dot(inward);
    m.velocity = inward * 7.6 + along * 3.2;
    if rise < 0.72 || (!climbing && clearance > 0.1) {
        // Arc over the lip. Carry the player far enough onto the roof to
        // stand even when they let go as the top appears.
        m.climb = 0.5;
        m.vy = (2. * GRAVITY * (rise + 0.16)).sqrt();
        m.mantle = m.vy / GRAVITY + 0.025;
    } else {
        m.climb = 1.;
        m.velocity = inward * (edge / DT).clamp(-6., 7.6) + along * 3.2;
        m.vy = m.vy.max(7.6);
    }
}

pub fn tick(g: &mut Game, input: &Input) {
    let side = right(g.yaw);
    let forward = Vec3::Y.cross(side);
    let wish = (side * input.movement.x + forward * input.movement.y).clamp_length_max(1.);
    let dir = wish.normalize_or_zero();
    let mut m = g.movement;
    m.land = (m.land - DT * 5.).max(0.);
    m.mantle = (m.mantle - DT).max(0.);
    m.jump_buffer = if input.jump && !m.jump_held {
        0.15
    } else {
        (m.jump_buffer - DT).max(0.)
    };
    m.jump_held = input.jump;
    m.grounded = m.vy <= 0. && g.pos.y <= floor(g, g.pos) + 0.001;
    m.coyote = if m.grounded {
        0.12
    } else {
        (m.coyote - DT).max(0.)
    };

    let target = wish
        * (RUN - (if g.weapon_id() == 4 { 2.35 } else { 4.25 }) * g.aim)
        * (1. - 0.47 * g.drowsy);
    let accel = if m.grounded {
        if wish.dot(m.velocity) < 0. {
            180.
        } else {
            128.
        }
    } else if wish == Vec3::ZERO {
        18.
    } else {
        44.
    };
    if m.mantle == 0. {
        m.velocity += (target - m.velocity).clamp_length_max(accel * DT);
    }
    m.dash_buffer = if input.dash {
        0.1
    } else {
        (m.dash_buffer - DT).max(0.)
    };
    if m.dash_buffer > 0. && g.dash_cd <= 0. {
        m.dash_buffer = 0.;
        dodge(g, wish.try_normalize().unwrap_or(forward));
        m.mantle = 0.;
        if !m.grounded {
            m.vy = m.vy.max(2.4);
        }
    }
    if g.dash > 0. {
        m.velocity = g.dash_dir * (10. + 12. * g.dash);
    }

    let over_pad = g
        .map
        .pads
        .iter()
        .find(|&&p| flat(p - g.pos).length_squared() <= 1.45 * 1.45);
    if over_pad.is_none() {
        m.pad_lock = false;
    }
    if m.grounded && !m.pad_lock && over_pad.is_some_and(|p| (p.y - g.pos.y).abs() < 0.2) {
        m.pad_lock = true;
        m.vy = 26.6;
        m.velocity = wish.try_normalize().unwrap_or(forward) * 13.;
        m.jump_buffer = 0.;
        m.coyote = 0.;
        g.events.push(Event::Pad);
    } else if m.jump_buffer > 0. && m.coyote > 0. {
        m.vy = 11.9;
        m.coyote = 0.;
        m.jump_buffer = 0.;
        g.events.push(Event::Jump);
    }
    parkour(g, &mut m, dir);

    // Resolve horizontal contact at the higher end of this step so a descent
    // through a rooftop lands on it instead of being expelled sideways.
    let mut y = g.pos.y + (m.vy - 0.5 * GRAVITY * DT) * DT;
    m.vy = (m.vy - GRAVITY * DT).max(-32.);
    if y > g.pos.y {
        // Sweep from the current head before moving laterally. Resolving a
        // jump under a span as a side hit would push us all the way outside.
        let limit = g.map.ceiling(g.pos, RADIUS - 0.001) - HEIGHT - 0.003;
        if y > limit {
            y = limit.max(g.pos.y);
            m.vy = 0.;
            m.mantle = 0.;
            if m.climb != 1. {
                m.climb = 0.;
            }
        }
    }
    let mut p = g.pos + m.velocity * DT;
    p.y = p.y.max(y);
    // Clear shallow lips at bridge joints without another jump. Check both
    // ends for headroom so a curb cannot push the player through an awning.
    if m.grounded && m.vy <= 0. {
        let step = g.map.floor(p + Vec3::Y * 0.24, RADIUS);
        if step > p.y
            && step + HEIGHT < g.map.ceiling(g.pos, RADIUS)
            && step + HEIGHT < g.map.ceiling(p.with_y(step), RADIUS)
        {
            p.y = step;
        }
    }
    p = collide(g, p);
    let support = floor(g, p);
    p.y = y.max(support);
    m.grounded = y <= support && m.vy <= 0.;
    let mut landed = 0.;
    if m.grounded {
        if m.air > 0.1 {
            m.land = (-m.vy / 15.).clamp(0.35, 1.);
            landed = m.land;
            g.events.push(Event::Land);
        }
        m.vy = 0.;
        m.air = 0.;
        m.climb = 0.;
        m.mantle = 0.;
    } else {
        m.air += DT;
    }
    let actual = flat(p - g.pos) / DT;
    g.speed = actual.length();
    // Drop blocked ground velocity when reversing away from cover. In the air
    // keep driving forward until the feet clear the obstacle or enemy.
    if m.grounded && g.dash == 0. && g.speed < m.velocity.length() {
        m.velocity = actual;
    }
    // Separate visual weights from inputs. Braking and a change of weapon
    // should not switch every joint to an unrelated pose in one tick.
    let mix =
        |value: f32, target: f32, rate: f32| value + (target - value).clamp(-rate * DT, rate * DT);
    let rate = g.speed.min(RUN);
    let lane = if m.grounded || m.climb > 0. {
        rate
    } else {
        m.cadence
    };
    m.cadence += (lane - m.cadence) * 0.38;
    m.sprint = mix(m.sprint, (m.cadence / 2.6).min(1.), 8.5);
    m.velocity_y += (m.vy - m.velocity_y) * 0.46;
    m.wall_pose = mix(m.wall_pose, f32::from(m.climb == 1.), 9.);
    m.vault_pose = mix(m.vault_pose, f32::from(m.climb == 0.5), 10.);
    m.flight = mix(m.flight, f32::from(!m.grounded), 12.);
    m.follow.advance(g, input, actual, landed);
    m.landing = m.follow.compression;
    m.stance = mix(m.stance, (g.dash * 1.6).min(1.), 16.);
    m.draw = (m.draw - DT * 8.).max(0.);
    if actual.length_squared() > 0.02 {
        m.travel = m.travel.lerp(actual.normalize(), 0.42);
    }
    m.plant = 0.;
    let old = g.stride;
    let length = crate::gait::length(m.cadence);
    if m.climb == 1. {
        g.stride += m.vy.abs().min(9.) * DT * 1.78;
    } else if m.grounded {
        g.stride += rate * DT * std::f32::consts::TAU / length;
        if (old / std::f32::consts::PI).floor() != (g.stride / std::f32::consts::PI).floor()
            && g.dash == 0.
            && m.land < 0.2
        {
            m.plant = if g.stride >= std::f32::consts::TAU {
                1.
            } else {
                -1.
            };
        }
    }
    g.stride = g.stride.rem_euclid(std::f32::consts::TAU);
    g.pos = p;
    // Turn into side-on vaults without forcing the camera to follow the hands.
    // Keep the turn continuous as the view crosses the -pi/pi boundary.
    let contact = m.climb > 0. && !input.aim && !input.fire && g.recoil == 0.;
    let turn = if contact {
        det::wrap_angle(m.wall_yaw - g.yaw)
    } else {
        0.
    };
    let arc = det::wrap_angle(turn - m.body_turn);
    m.body_turn = if arc.abs() < DT * 19. {
        turn
    } else {
        det::wrap_angle(m.body_turn + arc.signum() * DT * 19.)
    };
    // Shorten immediately for safety. Ease back out over several ticks when
    // the camera clears a corner. Never filter the look direction itself.
    let recover = |value: f32, goal: f32| value + ((goal - value) * 0.38).clamp(1.5 * DT, 12. * DT);
    let (_, shoulder, arm) = sweep_camera(g, recover(m.shoulder, 0.62), recover(m.arm, 3.54));
    m.shoulder = shoulder;
    m.arm = arm;
    g.movement = m;
    crate::hero::plant_feet(g);
}

// Weapon traces handle destructible barrels separately. Include their rims in
// the camera sweep too, particularly when looking up on a crowded street.
fn clearance(g: &Game, p: Vec3, dir: Vec3, length: f32) -> f32 {
    const PAD: f32 = 0.16;
    let mut dist = g.trace_world(p, dir, PAD).min(length + 0.025);
    let inv = dir.abs().max(Vec3::splat(1e-8)).recip() * dir.signum();
    let extent = Vec3::new(
        DRUM_RADIUS + PAD,
        DRUM_HEIGHT * 0.5 + PAD,
        DRUM_RADIUS + PAD,
    ) * inv.abs();
    for &base in &g.barrels {
        if flat(base - p).length_squared() > (length + DRUM_RADIUS + PAD + 0.3).powi(2) {
            continue;
        }
        let t = (base + Vec3::Y * (0.5 * DRUM_HEIGHT) - p) * inv;
        let near = (t - extent).max_element().max(0.);
        if near < dist && near <= (t + extent).min_element() {
            dist = near;
        }
    }
    (dist - 0.025).max(0.)
}

fn sweep_camera(g: &Game, shoulder: f32, arm: f32) -> (Vec3, f32, f32) {
    let eye = g.pos + Vec3::Y * 1.6;
    let side = right(g.yaw);
    let back = -g.forward();
    // Ease the zoom along the sightline without changing reticle direction.
    let zoom = g.aim * g.aim * (3. - 2. * g.aim);
    let shoulder = clearance(g, eye, side, shoulder.min(0.62 - 0.16 * g.aim));
    let pivot = eye + side * shoulder;
    let arm = clearance(
        g,
        pivot,
        back,
        arm.min(2.6 + 0.94 * (g.movement.cadence / RUN) * (1. - zoom) - 1.35 * zoom),
    );
    // Even when the shoulder and boom swept clear, the direct sightline can
    // cut a corner. Compress both axes together in that case.
    let offset = pivot + back * arm - eye;
    let len = offset.length();
    let scale = if len > 0.001 {
        (clearance(g, eye, offset / len, len) / len).min(1.)
    } else {
        1.
    };
    (eye + offset * scale, shoulder * scale, arm * scale)
}

pub fn camera(g: &Game) -> Vec3 {
    sweep_camera(g, g.movement.shoulder, g.movement.arm).0
}

pub fn body_yaw(g: &Game) -> f32 {
    let ready = g.aim.max((g.recoil * 4.).min(1.));
    g.yaw + g.movement.body_turn * (1. - ready)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sapphire_math::Vec2;

    fn plaza() -> Game {
        let mut g = Game::new(7);
        g.enemies.clear();
        g.map.pads.clear();
        for k in &mut g.kiosks {
            k.pos = Vec3::splat(90.);
        }
        g
    }

    fn run(g: &mut Game, movement: Vec2, jump: bool) {
        tick(
            g,
            &Input {
                movement,
                jump,
                ..Default::default()
            },
        );
    }

    #[test]
    fn drowsiness_scales_running_only_for_its_duration() {
        let mut g = plaza();
        for load in [0., 0.5, 1., 0.] {
            g.drowsy = load;
            for _ in 0..8 {
                run(&mut g, Vec2::Y, false);
            }
            assert!((g.speed - RUN * (1. - 0.47 * load)).abs() < 0.001);
        }
    }

    #[test]
    fn shot_and_landing_springs_follow_the_impulse_then_settle() {
        let mut g = plaza();
        let mut f = Follow::default();
        let mut peak = 0_f32;
        let mut undershoot = false;
        for frame in 0..60 {
            g.recoil = (1. - (frame + 1) as f32 * DT * 5.).max(0.);
            f.advance(&g, &Input::default(), Vec3::ZERO, f32::from(frame == 0));
            if frame == 0 {
                assert!(f.kick > 0.5 && f.kick > f.load);
            }
            peak = peak.max(f.compression);
            undershoot |= f.compression < 0.;
            assert!(f.kick.abs() < 1.1);
        }
        assert!((0.6..0.75).contains(&peak) && undershoot);
        assert!(f.compression.abs() < 0.001 && f.kick.abs() < 0.001);
    }

    fn bridge() -> Game {
        let mut g = plaza();
        g.map.add_extra(crate::district::Solid {
            x: 0.,
            z: 10.,
            w: 6.,
            d: 4.,
            bottom: 2.5,
            h: 2.86,
        });
        g
    }

    #[test]
    fn bridge_stops_heads_without_ejecting_a_running_player() {
        let mut g = bridge();
        let mut apex = 0f32;
        for _ in 0..30 {
            let start = g.pos;
            run(&mut g, Vec2::Y, true);
            assert!(flat(g.pos - start).length() <= RUN * DT + 0.001);
            apex = apex.max(g.pos.y);
        }
        assert!((apex - 0.7).abs() < 0.01);
        assert!(g.movement.grounded && g.pos.z < 7.);
        assert!(!g.events.contains(&Event::Climb));
    }

    #[test]
    fn grab_deck_from_the_side_then_jump_on_top() {
        let mut g = bridge();
        g.pos.z = 14.;
        for _ in 0..60 {
            run(&mut g, Vec2::Y, true);
            if g.movement.grounded && g.pos.y > 2. {
                break;
            }
        }
        assert_eq!(g.pos.y, 2.86);
        assert!(g.events.contains(&Event::Climb));
        for i in 0..55 {
            run(&mut g, Vec2::ZERO, i == 6);
        }
        assert_eq!(g.pos.y, 2.86);
        assert_eq!(g.events.iter().filter(|&&e| e == Event::Jump).count(), 2);
    }

    #[test]
    fn climbs_around_shallow_signs_without_passing_through_them() {
        let mut g = plaza();
        g.pos.z = -18.1;
        for bottom in [2.45, 6.2, 9.1] {
            g.map.add_extra(crate::district::Solid {
                x: 0.,
                z: -18.25,
                w: 4.,
                d: 0.5,
                bottom,
                h: bottom + 0.4,
            });
        }
        for _ in 0..165 {
            let start = g.pos;
            run(&mut g, Vec2::Y, true);
            assert!(g.pos.distance(start) < 0.3);
            assert!(
                g.map
                    .near_extras(g.pos)
                    .all(|s| !s.contains(g.pos, RADIUS - 0.005)
                        || g.pos.y + HEIGHT <= s.bottom + 0.001
                        || g.pos.y >= s.h - 0.02)
            );
            if g.movement.grounded && g.pos.y > 10. {
                break;
            }
        }
        assert_eq!(g.pos.y, 15.);
    }

    #[test]
    fn buffered_dash_fires_once_after_cooldown() {
        let mut g = plaza();
        g.dash_cd = 4. * DT;
        tick(
            &mut g,
            &Input {
                dash: true,
                ..Default::default()
            },
        );
        assert_eq!(g.dash, 0.);
        for i in (0..4).rev() {
            g.dash_cd = i as f32 * DT;
            run(&mut g, Vec2::X, false);
        }
        assert!(g.dash_dir.x > 0.99);
        assert_eq!(g.events, [Event::Dash]);
    }

    #[test]
    fn barrel_has_solid_sides_and_a_removable_top() {
        let mut g = plaza();
        let base = g.pos - Vec3::Z * 1.5;
        g.barrels = vec![base];
        for _ in 0..20 {
            run(&mut g, Vec2::Y, false);
        }
        assert!((g.pos.distance(base) - (DRUM_RADIUS + RADIUS)).abs() < 0.001);
        g.pos = base + Vec3::Y * 2.;
        for _ in 0..20 {
            run(&mut g, Vec2::ZERO, false);
        }
        assert_eq!(g.pos.y, DRUM_HEIGHT);
        g.barrels.clear();
        for _ in 0..20 {
            run(&mut g, Vec2::ZERO, false);
        }
        assert_eq!(g.pos.y, 0.);
    }

    #[test]
    fn camera_preserves_the_reticle_when_aiming_and_avoids_drums() {
        let mut g = plaza();
        g.aim = 1.;
        assert!(camera(&g).distance(Vec3::new(0.46, 1.6, 11.25)) < 0.0001);
        g.aim = 0.;
        g.pitch = 0.5;
        g.barrels = vec![g.pos + Vec3::new(0.62, 0., 1.65)];
        let view = g.forward();
        run(&mut g, Vec2::ZERO, false);
        assert!(camera(&g).z < 11.2);
        assert_eq!(g.forward(), view);
    }

    #[test]
    fn jump_has_fixed_apex_and_requires_release_to_repeat() {
        let mut g = plaza();
        let mut apex = 0f32;
        for _ in 0..64 {
            run(&mut g, Vec2::ZERO, true);
            apex = apex.max(g.pos.y);
        }
        assert!((apex - 2.2).abs() < 0.04);
        assert!(g.movement.grounded);
        assert_eq!(g.events, [Event::Jump, Event::Land]);
        for i in 0..48 {
            run(&mut g, Vec2::ZERO, i == 1 || i == 41);
        }
        assert!(g.movement.vy > 0., "early landing press should be buffered");
    }

    #[test]
    fn climb_station_mantle_and_jump_after_leaving_the_edge() {
        let mut g = plaza();
        g.pos.z = -15.;
        let mut committed = false;
        for _ in 0..180 {
            committed |= g.movement.climb == 0.5;
            run(
                &mut g,
                if committed { Vec2::ZERO } else { Vec2::Y },
                !committed,
            );
            if g.movement.grounded && g.pos.y > 10. {
                break;
            }
        }
        assert!(g.movement.grounded && g.pos.z < -18.5);
        assert_eq!(g.pos.y, 15.);
        assert_eq!(g.events, [Event::Jump, Event::Climb, Event::Land]);
        for _ in 0..60 {
            run(&mut g, Vec2::NEG_Y, false);
            if !g.movement.grounded {
                break;
            }
        }
        for _ in 0..4 {
            run(&mut g, Vec2::NEG_Y, false);
        }
        assert!(g.pos.y < 15. && g.movement.vy < 0.);
        run(&mut g, Vec2::NEG_Y, true);
        assert!(g.movement.vy > 10.);
    }

    #[test]
    fn side_climb_turns_body_without_moving_reticle() {
        let mut g = plaza();
        g.pos.z = -18.;
        g.yaw = std::f32::consts::FRAC_PI_2;
        let view = g.forward();
        for _ in 0..26 {
            run(&mut g, Vec2::NEG_X, true);
        }
        assert_eq!(g.movement.climb, 1.);
        assert!(body_yaw(&g).abs() < 0.001);
        assert_eq!(g.forward(), view);
        g.recoil = 1.;
        assert_eq!(body_yaw(&g), g.yaw);
        g.recoil = 0.;
        for _ in 0..15 {
            run(&mut g, Vec2::ZERO, false);
        }
        assert_eq!(body_yaw(&g), g.yaw);
    }

    #[test]
    fn vault_from_rest_clears_a_vehicle() {
        let mut g = plaza();
        g.pos = Vec3::new(-7., 0., 7.9);
        run(&mut g, Vec2::Y, true);
        assert_eq!(g.movement.climb, 0.5);
        for _ in 0..32 {
            run(&mut g, Vec2::Y, false);
        }
        assert!(g.pos.z < 7.3 && g.movement.grounded);
        assert_eq!(g.pos.y, 1.5);
    }

    #[test]
    fn pad_obeys_direction_and_reaches_eleven_meters() {
        let mut g = plaza();
        g.map.pads.push(g.pos);
        let mut apex = 0f32;
        for _ in 0..112 {
            run(&mut g, Vec2::Y, false);
            apex = apex.max(g.pos.y);
        }
        assert!((apex - 11.).abs() < 0.1);
        assert!(g.movement.grounded && g.pos.z < -4.);
        assert_eq!(g.events, [Event::Pad, Event::Land]);
    }

    #[test]
    fn enemy_blocks_running_but_can_be_jumped_or_dodged() {
        let mut g = plaza();
        g.spawn(0, g.pos - Vec3::Z * 1.5);
        for _ in 0..25 {
            run(&mut g, Vec2::Y, false);
        }
        assert!(g.pos.z > 9.1);
        let mut dodge = g.clone();
        for _ in 0..36 {
            run(&mut g, Vec2::Y, true);
        }
        assert!(g.pos.z < 6.);
        dodge.enemies[0].attack = 0.6;
        tick(
            &mut dodge,
            &Input {
                dash: true,
                ..Default::default()
            },
        );
        assert!(dodge.slow > 0. && dodge.events.contains(&Event::Perfect));
        for _ in 0..12 {
            dodge.dash -= DT / 0.24;
            run(&mut dodge, Vec2::Y, false);
        }
        assert!(dodge.pos.z < 6.);
    }

    #[test]
    fn camera_extends_gradually_after_clearing_a_wall() {
        let mut g = plaza();
        assert!(camera(&g).distance(Vec3::new(0.62, 1.6, 12.6)) < 0.0001);
        g.pos.z = -18.;
        g.yaw = std::f32::consts::PI;
        run(&mut g, Vec2::ZERO, false);
        assert!(camera(&g).z > -18.5);
        g.yaw = 0.;
        run(&mut g, Vec2::ZERO, false);
        assert!(camera(&g).z < -17.);
        for _ in 0..20 {
            run(&mut g, Vec2::ZERO, false);
        }
        assert!((camera(&g).z + 15.4).abs() < 0.01);
    }
}
