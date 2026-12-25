//! Both signal hunters carry half the station key. Count only the two
//! contacts selected for this night. Roamers and marked elites never count.
use crate::{
    encounters::contact_roster,
    game::{DT, Event, Game, Phase, front},
    geo::{Mat, Mesh, v},
    ui::Ui,
};
use sapphire_math::{Mat4, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

const REACH: f32 = 1.4;
const INK: u32 = 0x100d17;
const BRASS: u32 = 0xffd983;
const RED: u32 = 0xfa384b;

#[derive(Clone, Debug, Default)]
pub struct Intercept {
    down: [bool; 2],
    pub key: Option<Vec3>,
    pub used: bool,
    pub leave: bool,
    pub delay: f32,
    pub hold: f32,
}

fn open(g: &Game) -> bool {
    g.phase == Phase::Power && g.powered() == 2 && g.defense.is_none() && !g.intercept.used
}

// Search around the body, not the shooter. Ground flying contacts and
// keep rooftop drops on accessible floors with space for a player to stand.
fn landing(g: &Game, body: Vec3) -> Vec3 {
    for radius in [0., 1.8, 3.5, 5., 7., 10., 15., 20.] {
        let count = if radius == 0. { 1 } else { 24 };
        for i in 0..count {
            let p = body + front(TAU * i as f32 / count as f32) * radius;
            let p = p.with_y(g.map.floor(p + Vec3::Y * 0.25, 0.));
            if p.y > 12.
                || g.map.resolve_tall(p, 0.84, 2.05) != p
                || g.kiosks.iter().any(|k| k.pos.distance(p) < 4.4)
                || g.map
                    .pads
                    .iter()
                    .chain(&g.map.traps)
                    .chain(&g.barrels)
                    .any(|q| q.distance(p) < 2.2)
                || g.armory.cases.iter().any(|q| q.pos.distance(p) < 2.4)
                || g.dispatch
                    .routes
                    .iter()
                    .any(|r| r.pickup.distance(p) < 3.7 || r.drop.distance(p) < 4.)
                || g.hazards.iter().any(|h| h.pos.distance(p) < h.radius + 0.8)
            {
                continue;
            }
            if p.y > 0.
                && [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z]
                    .iter()
                    .any(|dir| (g.map.floor(p + *dir * 0.7, 0.) - p.y).abs() > 0.15)
            {
                continue;
            }
            if p.y == 0. && !g.map.free(p, 0.84) {
                continue;
            }
            return p;
        }
    }
    Vec3::Z * 10.
}

pub fn kill(g: &mut Game, kind: u8, pos: Vec3) {
    if !matches!(kind,25..=30 | 35..)
        || g.phase != Phase::Power
        || g.powered() == 0
        || g.intercept.used
        || g.intercept.key.is_some()
    {
        return;
    }
    let roster = contact_roster(g.map.seed, g.map.id);
    let Some(slot) = roster.iter().position(|&k| k == kind) else {
        return;
    };
    if ![g.first_contact, g.featured][slot] || g.intercept.down[slot] {
        return;
    }
    g.intercept.down[slot] = true;
    if open(g) && g.intercept.down == [true; 2] {
        let key = landing(g, pos);
        g.intercept.key = Some(key);
        g.intercept.delay = 1.;
        g.intercept.leave = key.distance(g.pos) <= REACH;
    }
}

pub fn tick(g: &mut Game) {
    let Some(key) = g.intercept.key else {
        return;
    };
    if !open(g) {
        g.intercept.key = None;
        g.intercept.hold = 0.;
        return;
    }
    let distance = key.distance(g.pos);
    let state = &mut g.intercept;
    if distance > REACH + 0.25 {
        state.leave = false;
    }
    state.delay = (state.delay - DT).max(0.);
    // Running across a body or looting on the opposite side of a wall
    // must not end a defense route or spring a surprise boss encounter.
    if state.leave
        || state.delay > 0.
        || distance > REACH
        || g.speed > 2.5
        || !g.movement.grounded
        || !g.map.clear(g.pos + Vec3::Y, key + Vec3::Y)
    {
        state.hold = 0.;
        return;
    }
    state.hold = (state.hold + DT / 0.45).min(1.);
    if state.hold < 1. {
        return;
    }
    if let Some(k) = g.kiosks.iter_mut().find(|k| k.progress < 1.) {
        k.progress = 1.;
        state.used = true;
        state.key = None;
        g.events.push(Event::Power { pos: key });
        g.repel(key, 6.);
        // Game::objectives sees three lit sites this tick and owns the
        // boss transition, including the fallback spawn near the station.
    }
}

pub fn draw(m: &mut Mesh, g: &Game) {
    let Some(key) = g.intercept.key.filter(|_| open(g)) else {
        return;
    };
    let t = g.time;
    let pulse = 0.5 + 0.5 * (t * 4.).sin();
    let brass = Mat::eye(0xf4b858, 0.97);
    let ruby = Mat::eye(RED, 0.94);
    let dark = Mat::metal(0x7b4324);
    let up = Vec3::Y;
    let high = g.map.ceiling(key, 0.32).min(8. + key.y) - key.y;
    m.tube(
        key + up * 0.05,
        key + up * high,
        0.44,
        0.11,
        12,
        Mat::eye(BRASS, 0.66).alpha(0.092),
    );
    m.light(key + up * 1.25, BRASS, 1.48 + pulse, 3.3);
    m.glow(key + up * 1.23, 1.1, BRASS, 0.32 + 0.2 * pulse);
    for i in 0..20 {
        let a = TAU * i as f32 / 20.;
        let p = key + front(a) * REACH + up * 0.057;
        m.obox(p, v(0.24, 0.035, 0.066), Quat::from_rotation_y(-a), brass);
        let life = (t * 0.34 + i as f32 * 0.17).fract();
        m.glow(
            key + up * (0.27 + life * (high - 0.38)) + front(a + t) * 0.32,
            0.09,
            BRASS,
            life * (1. - life) * 4.,
        );
    }
    let view = m.eye - key;
    let yaw = view.x.atan2(view.z) + (t * 2.1).sin() * 0.47;
    m.push(
        key + up * (1.15 + 0.11 * pulse),
        Quat::from_rotation_y(yaw) * Quat::from_rotation_z(-0.47),
        1.,
    );
    // Trefoil bow, turned shaft collars and a cut bit on a brass stem.
    for (center, r) in [
        (up * 0.38, 0.205),
        (v(-0.17, 0.26, 0.), 0.099),
        (v(0.17, 0.26, 0.), 0.099),
    ] {
        let at = |i: usize| {
            let (s, c) = (TAU * i as f32 / 16.).sin_cos();
            center + v(s, c, 0.) * r
        };
        for i in 0..16 {
            let (a, b) = (at(i), at(i + 1));
            let overlap = (b - a).normalize() * 0.008;
            m.tube(a - overlap, b + overlap, 0.033, 0.033, 6, brass);
        }
    }
    m.tube(up * -0.58, up * 0.18, 0.052, 0.046, 9, brass);
    for y in [-0.54, -0.28, 0.075, 0.14] {
        m.tube(up * y, up * (y + 0.046), 0.083, 0.083, 9, dark);
        m.tube(up * y, up * (y + 0.019), 0.086, 0.086, 9, brass);
    }
    for (y, w) in [(-0.48, 0.24), (-0.42, 0.13), (-0.36, 0.21)] {
        m.cuboid(v(w * 0.5, y, 0.), v(w, 0.064, 0.074), brass);
    }
    // Railway enamel number tag on a short leather loop.
    m.push(
        up * 0.55,
        Quat::from_rotation_z(1.25 + 0.16 * (t * 3.).sin()),
        1.,
    );
    m.beam(Vec3::ZERO, -up * 0.24, 0.039, 0.042, dark);
    m.cuboid(-up * 0.452, v(0.285, 0.475, 0.05), brass);
    m.cuboid(-up * 0.452, v(0.254, 0.444, 0.062), ruby);
    m.text(
        v(0., -0.47, 0.035),
        Vec3::X,
        up,
        "03",
        0.162,
        Mat::lit(0xfff4e3, 1.25),
    );
    m.pop();
    m.pop();
}

fn emblem(ui: &mut Ui, p: Vec2, s: f32) {
    let (x, y) = (p.x, p.y);
    ui.rect(x - 14. * s, y - 14. * s, 28. * s, 28. * s, INK, 1.);
    ui.rect(x - 12. * s, y - 12. * s, 24. * s, 24. * s, RED, 1.);
    ui.rect(x - 9. * s, y - 6. * s, 11. * s, 11. * s, BRASS, 1.);
    ui.rect(x - 6. * s, y - 3. * s, 5. * s, 5. * s, RED, 1.);
    ui.rect(x, y - 2. * s, 9. * s, 3. * s, BRASS, 1.);
    ui.rect(x + 6. * s, y, 3. * s, 6. * s, BRASS, 1.);
}

pub fn hud(ui: &mut Ui, g: &Game, vp: Mat4, show_map: bool) {
    if g.phase != Phase::Power || g.intercept.used || g.defense.is_some_and(|d| d.wave == 2) {
        return;
    }
    let state = &g.intercept;
    let count = state.down.iter().filter(|&&v| v).count();
    let key = state.key.filter(|_| open(g));
    if show_map {
        emblem(ui, Vec2::new(475., 988.), 0.9);
        let note = if key.is_some() {
            "SIGNAL KEY   /   STAND BY KEY TO START BOSS".into()
        } else {
            format!("HUNTERS {count}/2   /   SIGNAL KEY SKIPS FINAL DEFENSE")
        };
        ui.text(500., 988., 19., &note, 0, BRASS, 1., 0.);
        if let Some(p) = key {
            emblem(ui, Vec2::new(640., 540.) + Vec2::new(p.x, p.z) * 3.5, 1.04);
        }
        return;
    }
    if g.powered() == 0 {
        return;
    }
    ui.rect(1650., 350., 208., 34., INK, 0.84);
    emblem(ui, Vec2::new(1669., 367.), 0.86);
    if let Some(p) = key {
        let distance = g.pos.distance(p);
        ui.text(
            1690.,
            367.,
            19.,
            &format!("SIGNAL KEY  {distance:.0}M"),
            0,
            BRASS,
            1.,
            0.,
        );
        let d = Vec2::new(p.x - g.pos.x, p.z - g.pos.z) * 3.;
        if d.length() > 16. {
            emblem(
                ui,
                Vec2::new(1754., 210.) + d / (d.abs().max_element() / 91.).max(1.),
                0.71,
            );
        }
        let q = vp * (p + Vec3::Y * 1.8).extend(1.);
        let offset = if q.w <= 0. {
            Vec2::X * q.x.signum() * 1000.
        } else {
            Vec2::new(q.x * 960., -q.y * 540.) / q.w.max(0.001)
        };
        let center = Vec2::new(960., 540.);
        let side = (offset.abs() / Vec2::new(744., 269.)).max_element();
        let mut at = center + offset / side.max(1.);
        at.y = at.y.max(440.);
        if at.distance(center) < 145. {
            at.y = 726.;
        }
        let label = if state.leave {
            "STEP BACK AND RETURN"
        } else if distance <= REACH {
            "STAND STILL FOR BOSS"
        } else {
            "KEY / SKIP DEFENSE"
        };
        let x = at.x - 122.;
        ui.rect(x, at.y - 20., 244., 40., INK, 0.9);
        emblem(ui, Vec2::new(x + 20., at.y), 1.);
        ui.text(x + 42., at.y, 19., label, 0, BRASS, 1., 0.);
        if state.hold > 0. {
            ui.rect(x, at.y + 17., 244. * state.hold, 4., BRASS, 1.);
        }
        if side > 1. {
            let sign = offset.normalize_or_zero();
            let tip = at + Vec2::new(sign.x * 140., sign.y * 38.);
            let a = tip - sign * 15.;
            let b = sign.perp() * 8.;
            ui.tri(
                tip.x,
                tip.y,
                a.x + b.x,
                a.y + b.y,
                a.x - b.x,
                a.y - b.y,
                BRASS,
                1.,
            );
        }
    } else {
        ui.text(
            1690.,
            367.,
            19.,
            &format!("SIGNAL KEY  {count}/2"),
            0,
            BRASS,
            0.9,
            0.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Input;

    #[test]
    fn alternate_contacts_drop_a_signal_key_in_both_modes() {
        let pairs = [[47, 55], [48, 52], [35, 49], [51, 53], [50, 56], [54, 27]];
        for horde in [false, true] {
            for (district, pair) in pairs.into_iter().enumerate() {
                let mut g = Game::at(23, district as u8, horde);
                g.enemies.clear();
                for (slot, expected) in pair.into_iter().enumerate() {
                    g.kiosks[slot].progress = 1.;
                    g.wave_spawn();
                    let enemy = g.enemies.pop().unwrap();
                    assert_eq!(enemy.kind, expected);
                    kill(&mut g, enemy.kind, enemy.pos);
                    assert_eq!(g.intercept.key.is_some(), slot == 1);
                }
            }
        }
    }

    #[test]
    fn simultaneous_hunter_kills_drop_one_key_and_reset_next_night() {
        let mut g = Game::at(379, 1, false);
        g.enemies.clear();
        g.kiosks[0].progress = 1.;
        g.kiosks[1].progress = 1.;
        g.first_contact = true;
        g.featured = true;
        let kinds = contact_roster(g.map.seed, g.map.id);
        for (kind, x) in kinds.into_iter().zip([-1., 1.]) {
            g.spawn(kind, g.pos + v(x, 0., -4.));
            g.enemies.last_mut().unwrap().hp = 1.;
        }
        g.charge = 100;
        g.tick(Input {
            burst: true,
            ..Input::default()
        });
        assert_eq!(g.kills, 2);
        assert_eq!(g.intercept.down, [true; 2]);
        assert!(g.intercept.key.is_some());
        g.phase = Phase::Upgrade;
        g.choose(0);
        assert_eq!(g.intercept.down, [false; 2]);
        assert!(g.intercept.key.is_none());
    }

    #[test]
    fn only_two_distinct_district_contacts_unlock_the_key() {
        for id in 0..6 {
            for seed in 0..12 {
                let mut g = Game::at(seed, id, false);
                let [a, b] = contact_roster(g.map.seed, id);
                let p = Vec3::new(0., 0., 4.);
                kill(&mut g, a, p);
                g.kiosks[0].progress = 1.;
                kill(&mut g, b, p);
                assert_eq!(g.intercept.down, [false; 2]);
                g.first_contact = true;
                g.kiosks[1].progress = 1.;
                g.featured = true;
                for kind in [20, 24, 31, 32, 33, 34, b, b] {
                    kill(&mut g, kind, p);
                    assert!(g.intercept.key.is_none());
                }
                kill(&mut g, a, p + Vec3::Y * 1.9);
                let point = g.intercept.key.unwrap();
                assert_eq!(point, p);
                let mut ui = Ui::default();
                hud(&mut ui, &g, Mat4::IDENTITY, true);
                hud(&mut ui, &g, Mat4::IDENTITY, false);
                assert!(
                    ui.vertices
                        .iter()
                        .all(|v| v.pos.iter().all(|n| n.abs() <= 1.))
                );
                let mut mesh = Mesh::default();
                draw(&mut mesh, &g);
                assert!(!mesh.lights.is_empty() && mesh.vertices.len() > 300);
            }
        }
    }

    #[test]
    fn a_close_kill_requires_a_return_and_starts_one_boss() {
        let mut g = Game::new(727);
        let [a, b] = contact_roster(g.map.seed, g.map.id);
        g.kiosks[0].progress = 1.;
        g.kiosks[1].progress = 1.;
        g.first_contact = true;
        g.featured = true;
        g.enemies.clear();
        let p = g.pos;
        kill(&mut g, a, p);
        kill(&mut g, b, p);
        assert!(g.intercept.leave);
        for _ in 0..100 {
            tick(&mut g);
        }
        assert_eq!(g.powered(), 2);
        g.pos += Vec3::Z * 3.;
        tick(&mut g);
        g.pos = p;
        g.speed = 8.;
        for _ in 0..33 {
            tick(&mut g);
        }
        assert_eq!(g.intercept.hold, 0.);
        for _ in 0..44 {
            g.tick(Input::default());
        }
        assert!(g.intercept.used);
        assert!(g.intercept.key.is_none());
        assert_eq!(g.phase, Phase::Boss);
        assert_eq!(g.enemies.iter().filter(|e| e.is_boss()).count(), 1);
    }

    #[test]
    fn a_started_defense_closes_the_option_even_during_the_delay() {
        let mut g = Game::new(13);
        let [a, b] = contact_roster(g.map.seed, g.map.id);
        g.kiosks[0].progress = 1.;
        g.kiosks[1].progress = 1.;
        g.first_contact = true;
        g.featured = true;
        let p = Vec3::new(0., 0., 4.);
        kill(&mut g, a, p);
        kill(&mut g, b, p);
        g.pos = g.intercept.key.unwrap();
        for _ in 0..59 {
            tick(&mut g);
        }
        assert_eq!(g.intercept.hold, 0.);
        g.pos = g.kiosks[2].pos;
        g.kiosks[2].progress = 0.31;
        crate::defense::tick(&mut g);
        tick(&mut g);
        assert!(g.intercept.key.is_none());
        assert_eq!(g.powered(), 2);
        assert!(g.marked().is_some());
    }
}
