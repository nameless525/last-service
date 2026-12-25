//! A and B are the same green radio signs on the street and on both charts.
//! Gold numbers always refer to terminals, including during a delivery.
use super::*;
use crate::dispatch::{self, COLOR, available, prompt};

const BADGES: [&str; 2] = ["A", "B"];
const CREWS: [&str; 2] = ["MEDIC", "AMMO"];

fn radio(ui: &mut Ui, p: Vec2, i: usize, r: f32, alpha: f32) {
    ui.rect(
        p.x - r - 2.,
        p.y - r - 2.,
        r * 2. + 4.,
        r * 2. + 4.,
        INK,
        alpha,
    );
    ui.rect(p.x - r, p.y - r, r * 2., r * 2., COLOR, alpha);
    ui.text(p.x, p.y, r * 1.6, BADGES[i], 0, INK, alpha, 0.5);
}

pub(super) fn row(ui: &mut Ui, g: &Game) {
    let text = "OPTIONAL   /   RESCUE A OR B   +1 TERMINAL";
    let w = text.len() as f32 * 10.29 + 26.;
    // Show the rule before loading. During aim, leave just the reward.
    let preview = g.aim < 0.4 && g.dispatch.hold == 0. && g.dispatch.notice == 0.;
    ui.rect(64., 186., w, if preview { 62. } else { 33. }, INK, 0.82);
    label(ui, 76., 202., 21., text, COLOR, 1., 0.);
    if preview {
        label(ui, 76., 230., 21., dispatch::rule(g.map.id), PAPER, 1., 0.);
    }
}

pub(super) fn status(ui: &mut Ui, g: &Game) -> bool {
    let Some((primary, detail)) = prompt(g) else {
        return false;
    };
    if g.dispatch.active.is_none()
        && g.phase == Phase::Power
        && g.pos.distance(g.target()) <= CHARGE_RANGE
    {
        return false;
    }
    let failed = g.dispatch.notice > 0. && g.dispatch.saved.is_none();
    let color = if failed { RED } else { COLOR };
    let w = (primary.len() as f32 * 13.72)
        .max(detail.len() as f32 * 11.27)
        .max(400.)
        + 44.;
    let x = MID.x - w * 0.5;
    ui.rect(x, 915., w, 89., INK, 0.86);
    ui.rect(x, 915., 5., 89., color, 1.);
    label(ui, 960., 942., 28., &primary, color, 1., 0.5);
    label(ui, 960., 979., 23., &detail, PAPER, 1., 0.5);
    if g.dispatch.hold > 0. {
        ui.rect(x, 1001., w * g.dispatch.hold, 4., color, 1.);
    }
    true
}

pub(super) fn markers(ui: &mut Ui, g: &Game, vp: Mat4, goal: Vec2) {
    let mut previous = None;
    for (i, route) in g.dispatch.routes.iter().enumerate() {
        let (mut p, edge) = bearing(vp, route.pickup + Vec3::Y * 1.65, 44.);
        let free = |candidate: Vec2| {
            candidate.distance(goal) >= 85.
                && previous.is_none_or(|other| candidate.distance(other) >= 80.)
                && candidate.distance(MID) >= 125.
                && (candidate.y >= 422. || !(495. ..1425.).contains(&candidate.x))
        };
        if !free(p) {
            if let Some(d) = edge {
                // Two pickups and the terminal may all call for a right turn.
                let Some(open) = [96., -96., 192., -192.]
                    .into_iter()
                    .map(|offset| p + d.perp() * offset)
                    .find(|q| {
                        (90. ..1830.).contains(&q.x) && (425. ..842.).contains(&q.y) && free(*q)
                    })
                else {
                    continue;
                };
                p = open;
            } else {
                // A radio can lie directly in front of its terminal for the
                // entire approach. Offset its sign, keeping the reticle clear.
                let Some(open) = [-132., 132., -212., 212.]
                    .into_iter()
                    .map(|x| Vec2::new(p.x + x, p.y.max(435.)))
                    .find(|q| (104. ..1816.).contains(&q.x) && free(*q))
                else {
                    continue;
                };
                let end = open + (p - open).normalize_or_zero() * 70.;
                ui.line(open.x, open.y, end.x, end.y, 3., INK, 0.85);
                ui.line(open.x, open.y, end.x, end.y, 1.5, COLOR, 0.85);
                p = open;
            }
        }
        previous = Some(p);
        let a = if edge.is_some() { 0.75 } else { 0.95 };
        radio(ui, p, i, 14., a);
        if let Some(d) = edge {
            pointer(ui, p, d, g.time, COLOR, a);
        } else {
            let text = format!("{}  {:.0} M", CREWS[i], g.pos.distance(route.pickup));
            let w = text.len() as f32 * 10.29 + 14.;
            ui.rect(p.x - w / 2., p.y - 51., w, 30., INK, 0.84);
            label(ui, p.x, p.y - 36., 21., &text, COLOR, 1., 0.5);
        }
    }
}

pub(super) fn destination(ui: &mut Ui, g: &Game, p: Vec2, edge: Option<Vec2>, i: usize) {
    let a = (p.distance(MID) / 90.).clamp(0.15, 1.);
    radio(ui, p, i, 21., a);
    pointer(ui, p, edge.unwrap_or(Vec2::Y), g.time, COLOR, a);
}

fn separate_pin(chart: &Chart, sign: Vec2, goal: Vec2, other: Option<Vec2>) -> Vec2 {
    let free = |p: Vec2| {
        chart.inside(p, 12.)
            && p.distance(goal) >= 24.
            && other.is_none_or(|q| p.distance(q) >= 29.)
    };
    if free(sign) {
        return sign;
    }
    let relative = (sign - chart.center).abs();
    let along = if relative.x > relative.y {
        Vec2::Y
    } else {
        Vec2::X
    };
    [30., -30., 60., -60.]
        .into_iter()
        .map(|k| sign + along * k)
        .find(|&p| free(p))
        .unwrap_or(sign)
}

pub(super) fn chart(ui: &mut Ui, g: &Game, chart: &Chart) {
    if !available(g) {
        return;
    }
    let mut previous = None;
    let radius = if chart.full { 14. } else { 10. };
    for (i, r) in g.dispatch.routes.iter().enumerate() {
        let active = g.dispatch.active == Some(i);
        if !active && g.dispatch.active.is_some() {
            continue;
        }
        let target = if active { g.target() } else { r.pickup };
        let mut sign = chart.pin(target, radius + 3.);
        if !chart.full && !active && !chart.inside(chart.point(target), radius + 3.) {
            sign = separate_pin(chart, sign, chart.pin(g.target(), 9.), previous);
        }
        previous = Some(sign);
        // Every verified delivery lane is straight. Only trace the lane,
        // never an arbitrary shortcut from the player through buildings.
        if chart.full || active {
            let start = chart.point(r.pickup);
            let end = chart.point(if g.map.id == 5 && active {
                target
            } else {
                r.drop
            });
            let steps = (start.distance(end) / 10.).ceil().max(1.) as usize;
            for j in 0..steps {
                let a = start.lerp(end, j as f32 / steps as f32);
                let b = start.lerp(end, (j as f32 + 0.55) / steps as f32);
                if chart.inside(a, 2.) && chart.inside(b, 2.) {
                    ui.line(a.x, a.y, b.x, b.y, 3., COLOR, 0.85);
                }
            }
            if chart.inside(end, 8.) {
                diamond(ui, end, 7., COLOR, 1.);
            }
        }
        radio(ui, sign, i, radius, 1.);
    }
}

pub(super) fn panel(ui: &mut Ui, g: &Game, x: f32, right: f32) {
    let d = &g.dispatch;
    let y = 524.;
    ui.rect(x, y, right - x, 116., COLOR, 0.065);
    ui.rect(x, y, 4., 116., COLOR, 1.);
    let x = x + 16.;
    let title = if let Some(i) = d.saved {
        format!("CREW {} SAFE   /   TERMINAL ONLINE", BADGES[i])
    } else if g.phase != Phase::Power {
        "RESCUE CLOSED   /   ALL TERMINALS ONLINE".into()
    } else if let Some(i) = d.active {
        format!(
            "DELIVER {}   /   {}    {:.0} M",
            BADGES[i],
            grid(g.target()),
            g.pos.distance(g.target())
        )
    } else if g.powered() == 0 {
        "OPTIONAL RESCUE   /   POWER ONE TERMINAL TO OPEN".into()
    } else if g.defense.is_some() {
        "OPTIONAL RESCUE   /   FINISH THE DEFENSE FIRST".into()
    } else {
        "OPTIONAL   /   ONE DELIVERY POWERS ONE TERMINAL".into()
    };
    label(ui, x, y + 19., 22., &title, COLOR, 1., 0.);
    let rule = if d.active.is_some() {
        prompt(g).map(|(_, detail)| detail).unwrap_or_default()
    } else {
        dispatch::rule(g.map.id).into()
    };
    label(ui, x, y + 52., 22., &rule, PAPER, 1., 0.);
    for (i, route) in d.routes.iter().enumerate() {
        let left = x + i as f32 * 236.;
        let a = if d.active.or(d.saved).is_some_and(|selected| selected != i) {
            0.42
        } else {
            1.
        };
        radio(ui, Vec2::new(left + 13., y + 90.), i, 13., a);
        let pickup = if available(g) && d.active.is_none() {
            format!("{}  ", grid(route.pickup))
        } else {
            String::new()
        };
        let item = if i == 0 {
            "MEDIC   +35 HP"
        } else {
            "AMMO  +12 SHELLS + STOCK"
        };
        label(
            ui,
            left + 36.,
            y + 90.,
            20.,
            &format!("{pickup}{item}"),
            PAPER,
            a,
            0.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_edge_bearings_keep_both_radio_letters_visible() {
        let chart = Chart {
            center: Vec2::ZERO,
            origin: Vec2::ZERO,
            half: 102.,
            scale: 3.,
            full: false,
        };
        for pin in [
            Vec2::new(89., 0.),
            Vec2::new(-89., 89.),
            Vec2::new(0., -89.),
        ] {
            let a = separate_pin(&chart, pin, pin, None);
            let b = separate_pin(&chart, pin, pin, Some(a));
            assert!(a.distance(b) >= 29.);
            for p in [a, b] {
                assert!(p.distance(pin) >= 24. && chart.inside(p, 12.));
            }
        }
    }

    #[test]
    fn mission_key_and_pickup_to_delivery_transition_fit_every_district() {
        let mut ui = Ui::default();
        for id in 0..6 {
            for i in 0..2 {
                let mut g = Game::at(379, id, false);
                assert!(!available(&g));
                g.kiosks[0].progress = 1.;
                assert!(available(&g));
                let route = g.dispatch.routes[i];
                g.pos = route.pickup;
                dispatch::tick(&mut g);
                assert!(status(&mut ui, &g));
                for _ in 0..40 {
                    dispatch::tick(&mut g);
                    if g.dispatch.active.is_some() {
                        break;
                    }
                }
                assert_eq!(g.dispatch.active, Some(i));
                assert_eq!(Some(g.target()), dispatch::target(&g));
                let camera = sapphire_render::CameraData::look_at(
                    g.camera(),
                    g.camera() + g.forward(),
                    Vec3::Y,
                    57_f32.to_radians(),
                    16. / 9.,
                    0.045,
                );
                for passed in [false, true] {
                    g.dispatch.passed = passed;
                    assert!(status(&mut ui, &g));
                    draw(&mut ui, &g, camera.proj * camera.view);
                    map(&mut ui, &g);
                    assert!(
                        ui.vertices
                            .iter()
                            .all(|v| v.pos.iter().all(|x| x.is_finite() && x.abs() <= 1.))
                    );
                    ui.vertices.clear();
                }
                g.dispatch.active = None;
                g.dispatch.saved = Some(i);
                ui.vertices.clear();
                minimap(&mut ui, &g);
                assert!(
                    !ui.vertices
                        .iter()
                        .any(|v| v.rgba == crate::geo::rgba(COLOR, 1.))
                );
            }
        }
    }
}
