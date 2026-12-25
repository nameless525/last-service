//! Combat overlay in the renderer's 1920 x 1080 reference frame.
mod hunters;
mod rescue;
use crate::{
    dispatch,
    district::{LIMIT, NAMES},
    game::{EXIT, Enemy, Game, Phase, boss_name},
    ui::Ui,
};
use sapphire_math::{Mat4, Vec2, Vec3};

const PAPER: u32 = 0xfff8e9;
const INK: u32 = 0x050810;
const GOLD: u32 = 0xffc453;
const RED: u32 = 0xff4253;
const MINT: u32 = 0x8cf9df;
const CASE: u32 = 0x88d6ff;
const MID: Vec2 = Vec2::new(960., 540.);
const CHARGE_RANGE: f32 = 2.35;
const DEFENSE_RANGE: f32 = 14.;
const HUNTERS: std::ops::RangeInclusive<u8> = 25..=56;

pub fn draw(ui: &mut Ui, g: &Game, vp: Mat4) {
    if matches!(g.phase, Phase::Upgrade | Phase::Dead) {
        return;
    }
    // Feather the edges into the picture, leaving the sightline clear.
    for i in 0..36 {
        let t = i as f32 / 36.;
        let a = (1. - t).powi(2);
        ui.rect(0., t * 180., 1920., 5., INK, 0.58 * a);
        ui.rect(0., 1074. - t * 216., 1920., 6., INK, 0.67 * a);
    }
    let (hunter, warning) = hunter_focus(g);
    objective(ui, g, hunter);
    score(ui, g);
    minimap(ui, g);
    vitals(ui, g);
    weapon(ui, g);
    if g.weapon_id() == 3 && g.aim > 0. {
        scope(ui, g);
    }
    let dispatch_prompt = g.defense.is_none() && rescue::status(ui, g);
    if warning.is_none() && !dispatch::available(g) {
        nearby_case(ui, g, vp);
    }
    navigation(ui, g, vp, warning.is_some());
    threat(ui, g);
    let listening = g
        .enemies
        .iter()
        .any(|e| e.dead == 0. && e.kind == 31 && e.stage == 0 && (0.3..0.7).contains(&e.attack));
    sight(ui, g, vp, listening);
    // A second hunter can take the main cue while Hush is still listening.
    if listening && hunter.is_none_or(|e| e.kind != 31) {
        ui.rect(896., 597., 128., 30., INK, 0.85);
        label(ui, 960., 612., 22., "HOLD FIRE", RED, 1., 0.5);
    }
    if let Some(warning) = &warning {
        warning.draw(ui);
    }
    if warning.is_none() && !dispatch_prompt {
        hint(ui, g);
    }
}

#[allow(clippy::too_many_arguments)]
fn label(ui: &mut Ui, x: f32, y: f32, h: f32, text: &str, rgb: u32, a: f32, align: f32) {
    ui.text(x + 1., y + 2., h, text, 0, INK, a * 0.85, align);
    ui.text(x, y, h, text, 0, rgb, a, align);
}

fn pressure(ui: &mut Ui, g: &Game, x: f32, y: f32) {
    let seconds = g.elapsed as u32;
    // The rising pulse ties the threat readout to the ambient dread.
    let beat = (g.time * 5.5).sin().max(0.).powi(3) * g.terror;
    if beat > 0. {
        ui.rect(x - 7., y - 14., 4., 28., RED, beat);
    }
    let color = if g.threat < 2. {
        GOLD
    } else if g.threat < 4. {
        0xff924a
    } else {
        RED
    };
    let clock = format!("{:02}:{:02}", seconds / 60, seconds % 60);
    label(ui, x, y, 24., &clock, PAPER, 1., 0.);
    let tx = x + 12. * clock.len() as f32 + 18.;
    ui.rect(tx, y - 9., 2., 18., PAPER, 0.4);
    for i in 0..4 {
        let h = 6. + i as f32 * 4.;
        let fill = (g.threat - i as f32).clamp(0., 1.);
        ui.rect(
            tx + 19. + 7. * i as f32,
            y + 9. - h,
            4.,
            h,
            color,
            0.28 + 0.72 * fill,
        );
    }
    label(
        ui,
        tx + 55.,
        y,
        22.,
        &format!("THREAT {:.2}", g.threat),
        color,
        1.,
        0.,
    );
}

fn objective(ui: &mut Ui, g: &Game, hunter: Option<&Enemy>) {
    let color = crate::district::COLORS[g.map.id as usize];
    // Night number is set like a platform sign, with a cut end.
    ui.rect(64., 55., 106., 31., color, 1.);
    ui.tri(170., 55., 181., 55., 170., 86., color, 1.);
    ui.line(181., 86., 192., 55., 4., color, 1.);
    ui.text(
        119.,
        70.,
        20.,
        &format!("NIGHT {:02}", g.night),
        0,
        INK,
        1.,
        0.5,
    );
    ui.spaced(
        207.,
        70.,
        24.,
        NAMES[g.map.id as usize],
        0,
        PAPER,
        1.,
        0.,
        1.5,
    );
    let variant = match (g.horde, g.variant) {
        (true, _) => "HORDE",
        (_, 1) => "SWARM",
        (_, 2) => "RUNNERS",
        _ => "",
    };
    // A single row of three stops encodes the route, independent of the
    // order in which the numbered terminals are brought online.
    if g.phase == Phase::Power {
        label(ui, 64., 115., 32., "POWER TERMINALS", PAPER, 1., 0.);
        ui.rect(340., 113., 92., 4., PAPER, 0.44);
        for (i, k) in g.kiosks.iter().enumerate() {
            let p = Vec2::new(341. + 45. * i as f32, 115.);
            let active = k.pos == g.target();
            let on = k.progress >= 1.;
            let c = if on {
                MINT
            } else if active {
                GOLD
            } else {
                0xb6c8d4
            };
            terminal(ui, p, i, c);
        }
        label(
            ui,
            468.,
            115.,
            27.,
            &format!("{}/3", g.powered()),
            GOLD,
            1.,
            0.,
        );
    } else {
        let c = if g.phase == Phase::Boss { RED } else { MINT };
        label(ui, 64., 115., 32., g.objective(), c, 1., 0.);
    }
    let w = if variant.is_empty() { 285. } else { 392. }
        + if g.elapsed >= 6000. { 12. } else { 0. }
        + if g.threat >= 10. { 11. } else { 0. };
    ui.rect(64., 144., w, 36., INK, 0.74);
    pressure(ui, g, 76., 162.);
    if !variant.is_empty() {
        label(ui, 64. + w - 12., 162., 21., variant, GOLD, 1., 1.);
    }
    if dispatch::available(g)
        && g.dispatch.active.is_none()
        && !(g.challenge_notice > 0. && g.challenge == g.bonus().1)
    {
        rescue::row(ui, g);
    } else {
        challenge(ui, g);
    }
    if let Some(boss) = g.boss() {
        let hp = (boss.hp / boss.max_hp).clamp(0., 1.);
        label(ui, 960., 65., 24., boss_name(boss.kind), PAPER, 1., 0.5);
        if hp <= 0.5 {
            label(ui, 1244., 65., 19., "ENRAGED", RED, 1., 1.);
        }
        ui.rect(674., 86., 572., 16., INK, 0.78);
        ui.rect(676., 88., 568., 12., 0x92172b, 0.55);
        ui.rect(676., 88., 568. * hp, 12., RED, 1.);
        ui.rect(676., 88., 568. * hp, 12., PAPER, boss.hurt * 0.8);
        for i in 1..4 {
            ui.rect(675. + 142. * i as f32, 88., 2., 12., INK, 0.75);
        }
    } else if let Some(e) = hunter
        .filter(|e| e.casting)
        .or_else(|| g.marked())
        .or(hunter)
        .or_else(|| {
            g.enemies
                .iter()
                .filter(|e| {
                    e.dead == 0. && e.is_elite() && e.pos.distance_squared(g.pos) < 24. * 24.
                })
                .min_by(|a, b| {
                    g.pos
                        .distance_squared(a.pos)
                        .total_cmp(&g.pos.distance_squared(b.pos))
                })
        })
    {
        if HUNTERS.contains(&e.kind) {
            let (name, color) = hunter_style(e.kind);
            let hp = (e.hp / e.max_hp).clamp(0., 1.);
            ui.rect(765., 45., 390., 57., INK, 0.78);
            hunter_symbol(ui, Vec2::new(791., 66.), color);
            label(ui, 815., 66., 28., name, color, 1., 0.);
            label(
                ui,
                1139.,
                66.,
                22.,
                &format!("{:.0} M", e.pos.distance(g.pos)),
                PAPER,
                1.,
                1.,
            );
            ui.rect(767., 90., 386., 10., color, 0.22);
            ui.rect(767., 90., 386. * hp, 10., color, 1.);
            ui.rect(767., 90., 386. * hp, 10., PAPER, e.hurt);
            return;
        }
        let (title, color) = if e.bound {
            let name = if e.is_elite() {
                boss_name(e.kind)
            } else {
                "HOUND"
            };
            let distance = g.pos.distance(e.pos);
            (format!("MARKED   /   {name}   /   {distance:.0} M"), RED)
        } else {
            (format!("ELITE   /   {}", boss_name(e.kind)), GOLD)
        };
        let text = if e.bound { PAPER } else { GOLD };
        label(ui, 960., 67., 22., &title, text, 1., 0.5);
        ui.rect(810., 86., 300., 9., INK, 0.8);
        ui.rect(
            812.,
            88.,
            296. * (e.hp / e.max_hp).clamp(0., 1.),
            5.,
            color,
            1.,
        );
    }
}

fn merit(g: &Game) -> String {
    if g.bounty.paid {
        "RUN BONUS EARNED".into()
    } else {
        format!("MERIT  {:02} / 12", g.bounty.merit.min(12))
    }
}

fn score(ui: &mut Ui, g: &Game) {
    let digits = format!("{:06}", g.score);
    let x = 1856. - digits.len() as f32 * 0.49 * 41.;
    label(ui, x - 17., 77., 20., "SCORE", PAPER, 0.85, 1.);
    label(ui, 1856., 71., 41., &digits, PAPER, 1., 1.);
    if g.combo >= 2 {
        let a = (g.combo_time * 4.).min(1.);
        let right = x - 104.;
        label(
            ui,
            right,
            75.,
            32.,
            &format!("{}X COMBO", g.combo.min(8)),
            GOLD,
            a,
            1.,
        );
        ui.rect(right - 128., 97., 128., 3., INK, a);
        let w = 128. * (g.combo_time / 3.5).min(1.);
        ui.rect(right - w, 97., w, 3., GOLD, a);
    }
    // Retire the meter after paying out. TAB retains the awarded perk.
    let right = 1634.;
    if !g.bounty.paid {
        ui.rect(right - 172., 108., 172., 45., INK, 0.74);
        label(ui, right - 86., 124., 21., &merit(g), GOLD, 1., 0.5);
        for i in 0..12 {
            ui.rect(
                right - 162. + i as f32 * 13.,
                140.,
                10.,
                5.,
                GOLD,
                if i < g.bounty.merit { 1. } else { 0.25 },
            );
        }
    } else if g.bounty.notice > 0. && !g.bounty.message.is_empty() {
        let a = (g.bounty.notice * 4.).min(1.);
        let msg = g.bounty.message;
        let w = 22. * 0.49 * msg.len() as f32 + 26.;
        ui.rect(right - w, 108., w, 35., INK, a * 0.85);
        label(ui, right - 13., 125., 22., msg, MINT, a, 1.);
    }
}

fn challenge(ui: &mut Ui, g: &Game) {
    if g.challenge_notice <= 0. {
        return;
    }
    let (goal, count, perk) = g.bonus();
    let a = (g.challenge_notice * 3.).min(1.);
    let text = if g.challenge == count {
        format!("BONUS   /   {perk}")
    } else {
        format!("BONUS    {goal}   {} / {count}", g.challenge)
    };
    ui.rect(
        64.,
        186.,
        text.len() as f32 * 10.3 + 26.,
        33.,
        INK,
        a * 0.78,
    );
    label(ui, 76., 202., 21., &text, MINT, a, 0.);
}

fn vitals(ui: &mut Ui, g: &Game) {
    if g.charge > 0 {
        let ready = g.charge == 100;
        let a = if ready { 1. } else { 0.77 };
        let c = if ready { MINT } else { GOLD };
        ui.rect(63., 899., 312., 34., INK, 0.64);
        label(
            ui,
            75.,
            916.,
            22.,
            if ready { "[X]   DISCHARGE" } else { "CHARGE" },
            c,
            a,
            0.,
        );
        for i in 0..10 {
            ui.rect(
                266. + i as f32 * 10.,
                909.,
                7.,
                14.,
                c,
                if i * 10 < g.charge { a } else { 0.2 },
            );
        }
    }
    let hp = (g.hp / g.max_hp).clamp(0., 1.);
    let critical = hp <= 0.3;
    let color = if critical || g.hurt > 0.45 {
        RED
    } else {
        PAPER
    };
    let pulse = if critical {
        0.84 + 0.16 * (g.time * 7.).sin()
    } else {
        1.
    };
    ui.rect(64., 962., 26., 8., color, pulse);
    ui.rect(73., 953., 8., 26., color, pulse);
    ui.rect(103., 956., 271., 20., INK, 0.74);
    for i in 0..10 {
        let x = 105. + i as f32 * 27.;
        let fill = (hp * 10. - i as f32).clamp(0., 1.);
        ui.rect(x, 958., 24., 16., PAPER, 0.21);
        if fill > 0. {
            ui.rect(x, 958., 24. * fill, 16., color, pulse);
        }
    }
    label(
        ui,
        386.,
        965.,
        34.,
        &format!("{:.0}", g.hp.ceil()),
        color,
        1.,
        0.,
    );

    let ready = (1. - g.dash_cd / g.dash_delay).clamp(0., 1.);
    let a = if ready == 1. { 1. } else { 0.5 };
    for x in [65., 77.] {
        ui.line(x, 994., x + 9., 1003., 4., MINT, a);
        ui.line(x + 9., 1003., x, 1012., 4., MINT, a);
    }
    ui.rect(103., 998., 271., 10., INK, 0.74);
    ui.rect(105., 1000., 267., 6., MINT, 0.21);
    ui.rect(105., 1000., 267. * ready, 6., MINT, 1.);
    label(ui, 386., 1003., 20., "DASH", MINT, a, 0.);
}

/// Shared silhouettes for the active weapon and the field guide.
/// Local frame 184 x 56, muzzle to the left.
pub(crate) fn weapon_icon(ui: &mut Ui, id: u8, x: f32, y: f32, c: u32) {
    let bar = |u: &mut Ui, a: f32, b: f32, w: f32, h: f32| u.rect(x + a, y + b, w, h, c, 1.);
    let line = |u: &mut Ui, a: f32, b: f32, d: f32, e: f32, w: f32| {
        u.line(x + a, y + b, x + d, y + e, w, c, 1.)
    };
    let slot = |u: &mut Ui, a: f32, b: f32, w: f32, h: f32| u.rect(x + a, y + b, w, h, INK, 0.88);
    match id {
        0 => {
            bar(ui, 1., 12., 127., 6.);
            bar(ui, 8., 8., 5., 4.);
            bar(ui, 11., 20., 84., 5.);
            bar(ui, 37., 18., 38., 11.);
            for i in 0..6 {
                slot(ui, 41. + i as f32 * 6., 20., 2., 7.);
            }
            bar(ui, 86., 12., 43., 15.);
            slot(ui, 96., 16., 15., 4.);
            line(ui, 100., 26., 104., 37., 3.);
            line(ui, 103., 37., 123., 37., 3.);
            line(ui, 124., 23., 117., 40., 9.);
            line(ui, 126., 19., 146., 26., 12.);
            bar(ui, 145., 20., 32., 21.);
            ui.tri(
                x + 133.,
                y + 30.,
                x + 145.,
                y + 30.,
                x + 145.,
                y + 41.,
                c,
                1.,
            );
            bar(ui, 179., 20., 4., 22.);
        }
        1 | 5 => {
            let heavy = id == 5;
            if heavy {
                bar(ui, 37., 7., 108., 17.);
                bar(ui, 37., 23., 75., 8.);
                slot(ui, 44., 12., 39., 3.);
                for i in 0..3 {
                    slot(ui, 53. + i as f32 * 7., 24., 3., 6.);
                }
            } else {
                bar(ui, 61., 10., 81., 14.);
                bar(ui, 65., 24., 64., 4.);
            }
            bar(ui, if heavy { 42. } else { 67. }, 5., 6., 6.);
            bar(ui, 129., 4., 10., 7.);
            line(ui, 123., 22., 133., 51., 21.);
            line(ui, 90., 26., 96., 37., 3.);
            line(ui, 95., 37., 119., 37., 3.);
            line(ui, 107., 26., 103., 34., 3.);
            for i in 0..4 {
                let d = i as f32 * 5.;
                ui.line(x + 118. + d, y + 12., x + 115. + d, y + 20., 2., INK, 0.62);
            }
            slot(ui, 126., 41., 6., 4.);
        }
        _ => {
            let short = id == 4;
            let scope = id == 3;
            let muzzle = if short { 26. } else { 0. };
            bar(ui, muzzle, 19., 13., 8.);
            bar(ui, muzzle + 12., 21., 72. - muzzle, 5.);
            let fore = if short {
                48.
            } else if scope {
                59.
            } else {
                30.
            };
            bar(ui, fore, 16., 111. - fore, 14.);
            bar(ui, 79., 13., 50., 20.);
            slot(ui, 95., 18., 17., 4.);
            for i in 0..4 {
                slot(ui, fore + 4. + i as f32 * 5., 20., 3., 5.);
            }
            if scope {
                bar(ui, 65., 2., 49., 7.);
                bar(ui, 60., 0., 12., 11.);
                bar(ui, 113., 1., 8., 9.);
                for px in [78., 103.] {
                    bar(ui, px, 8., 5., 8.);
                }
                bar(ui, 83., 31., 16., 9.);
                line(ui, 121., 23., 150., 31., 13.);
                bar(ui, 141., 20., 41., 20.);
            } else {
                bar(ui, 94., 5., 17., 9.);
                slot(ui, 98., 7., 8., 5.);
                line(
                    ui,
                    89.,
                    30.,
                    if short { 88. } else { 80. },
                    53.,
                    if short { 10. } else { 15. },
                );
                bar(ui, 124., 17., if short { 32. } else { 50. }, 6.);
                if short {
                    line(ui, 128., 29., 155., 37., 4.);
                    bar(ui, 153., 16., 5., 24.);
                } else {
                    bar(ui, 145., 16., 31., 17.);
                    bar(ui, 175., 15., 7., 27.);
                    slot(ui, 149., 24., 16., 5.);
                }
            }
            line(ui, 115., 30., 123., 50., 12.);
            line(ui, 98., 31., 101., 39., 2.);
            line(ui, 101., 39., 115., 39., 2.);
        }
    }
}

fn case_name(id: u8) -> &'static str {
    ["CARBINE", "MARKSMAN", "SMG", "HAND CANNON"][id as usize - 2]
}

fn case_color(g: &Game, id: u8) -> u32 {
    if g.armory.owned[id as usize] {
        MINT
    } else if g.locked > 0. && g.wanted == id {
        GOLD
    } else {
        CASE
    }
}

// Match the case handle and slot number on the street, chart and key strip.
fn case_symbol(ui: &mut Ui, p: Vec2, gun: u8, scale: f32, color: u32, a: f32) {
    let mut rect = |x: f32, y: f32, w: f32, h: f32, c| {
        ui.rect(p.x + x * scale, p.y + y * scale, w * scale, h * scale, c, a);
    };
    rect(-8., -17., 16., 7., INK);
    rect(-15., -12., 30., 25., INK);
    rect(-6., -15., 12., 6., color);
    rect(-4., -13., 8., 4., INK);
    rect(-13., -10., 26., 21., color);
    ui.text(
        p.x,
        p.y,
        19. * scale,
        &(gun + 1).to_string(),
        0,
        INK,
        a,
        0.5,
    );
}

fn armory_notice(ui: &mut Ui, g: &Game) {
    let (id, caption, color, time) = if g.locked > 0. && !g.armory.owned[g.wanted as usize] {
        (g.wanted, "FIND CASE ON [TAB] MAP", GOLD, g.locked)
    } else if let Some(id) = g.armory.announced.filter(|_| g.armory.notice > 0.) {
        (id, "ACQUIRED", MINT, g.armory.notice)
    } else {
        return;
    };
    let line = format!("{}   /   {caption}", case_name(id));
    let w = line.len() as f32 * 10.78 + 66.;
    let x = 1856. - w;
    let a = (time * 4.).min(1.);
    ui.rect(x, 840., w, 44., INK, 0.87 * a);
    case_symbol(ui, Vec2::new(x + 25., 863.), id, 1., color, a);
    label(ui, x + 51., 862., 22., &line, color, a, 0.);
}

fn weapon(ui: &mut Ui, g: &Game) {
    let id = g.weapon_id();
    let name = g.weapon_name();
    let ammo = g.magazine();
    armory_notice(ui, g);
    for (i, &owned) in g.armory.owned.iter().enumerate() {
        let x = 1514. + 32. * i as f32;
        if owned {
            let color = if i == id as usize { GOLD } else { PAPER };
            ui.rect(x, 899., 26., 26., color, 1.);
            ui.text(x + 13., 912., 20., &(i + 1).to_string(), 0, INK, 1., 0.5);
        } else {
            let selected = g.locked > 0. && g.wanted == i as u8;
            let color = if selected { GOLD } else { 0x648196 };
            case_symbol(ui, Vec2::new(x + 13., 914.), i as u8, 1., color, 1.);
        }
    }
    label(ui, 1856., 912., 24., name, PAPER, 1., 1.);
    weapon_icon(ui, id, 1515., 932., PAPER);
    if id == 1 {
        let point = |t: f32| (1773. + 39. * t.cos(), 966. + 18. * (2. * t).sin());
        let mut p = point(0.);
        for i in 1..=40 {
            let q = point(i as f32 * std::f32::consts::TAU / 40.);
            ui.line(p.0, p.1, q.0, q.1, 6., PAPER, 1.);
            p = q;
        }
        return;
    }
    let capacity = g.mag_capacity().max(1);
    let step = 186. / capacity as f32;
    let color = if ammo == 0 {
        RED
    } else if ammo <= capacity.div_ceil(4) {
        GOLD
    } else {
        PAPER
    };
    ui.rect(1514., 993., 186., 14., INK, 0.78);
    for i in 0..capacity {
        let x = 1516. + i as f32 * step;
        let width = step - (step * 0.24).min(3.);
        ui.rect(
            x,
            995.,
            width,
            10.,
            if i < ammo { color } else { PAPER },
            if i < ammo { 1. } else { 0.22 },
        );
    }
    if g.reload > 0. {
        let start = if id == 0 { ammo as f32 * step } else { 0. };
        let length = if id == 0 { step } else { 184. };
        ui.rect(1516. + start, 995., length * g.reload, 10., GOLD, 1.);
    }
    label(ui, 1718., 976., 73., &format!("{:02}", ammo), color, 1., 0.);
    ui.line(1799., 1006., 1812., 969., 2.5, PAPER, 0.65);
    let reserve = format!("{:02}", g.stock());
    label(
        ui,
        1856.,
        991.,
        (90. / reserve.len() as f32).min(35.),
        &reserve,
        PAPER,
        0.88,
        1.,
    );
}

/// Project the marker or pin it to the margin with a bearing to the target.
/// Points behind the player prompt a horizontal turn, even if looking down.
fn project(vp: Mat4, pos: Vec3, lift: f32) -> (Vec2, Option<Vec2>) {
    let p = vp * pos.extend(1.);
    let limit = Vec2::new(838., 325.);
    if p.w <= 0. {
        let turn = Vec2::X * p.x.signum();
        return (MID + turn * limit, Some(turn));
    }
    let offset = Vec2::new(p.x, -p.y) * MID / p.w.max(0.0001) - Vec2::Y * lift;
    let excess = (offset.abs() / limit).max_element();
    if excess > 1. {
        (MID + offset / excess, Some(offset.normalize()))
    } else {
        (MID + offset, None)
    }
}

fn bearing(vp: Mat4, anchor: Vec3, lift: f32) -> (Vec2, Option<Vec2>) {
    let (mut at, mut edge) = project(vp, anchor, lift);
    // Keep compass bearings out of the minimap and objective header.
    if at.x > 1550. && at.y < 423. {
        edge = Some((at - MID).normalize());
        at.y = 423.;
    } else if at.x < 580. && at.y < 314. {
        edge = Some((at - MID).normalize());
        at.y = 314.;
    }
    (at, edge)
}

// Only one physical case gets a label. The chart remains available through
// walls and while aiming, when a floating caption could obscure a target.
fn nearby_case(ui: &mut Ui, g: &Game, vp: Mat4) {
    if g.aim > 0.8 || g.armory.cases.is_empty() || g.defense.is_some() {
        return;
    }
    let goal = bearing(vp, g.target() + Vec3::Y * 1.4, 75.).0;
    let candidate = g
        .armory
        .cases
        .iter()
        .filter_map(|case| {
            let d = case.pos.distance(g.pos);
            if d > 23. || g.armory.owned[case.gun as usize] {
                return None;
            }
            let anchor = case.pos + Vec3::Y * if g.first_person { 1.68 } else { 1.15 };
            let (p, edge) = project(vp, anchor, 20.);
            if edge.is_some()
                || p.y < 410.
                || p.y > 805.
                || p.distance(goal) < 140.
                || p.distance(MID) < 80.
                || (g.hit > 0. && p.y < 540. && (1040.0..1230.0).contains(&p.x))
                || !g.map.clear(g.camera(), anchor)
            {
                return None;
            }
            Some((case.gun, p, d))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2));
    let Some((id, p, d)) = candidate else { return };
    let a = ((23. - d) / 4.).min(1.) * (1. - g.aim / 0.8);
    let color = case_color(g, id);
    if d < 13. && p.distance(MID) > 100. && g.aim < 0.2 {
        let text = format!("{}  {:.0} M", case_name(id), d);
        let w = text.len() as f32 * 10.78 + 56.;
        // Open the label away from the reticle as the player approaches.
        let right = p.x >= MID.x;
        let x = (p.x - if right { 21. } else { w - 21. }).clamp(60., 1860. - w);
        let key_x = x + if right { 21. } else { w - 21. };
        let text_x = x + if right { 43. } else { 13. };
        ui.rect(x, p.y - 19., w, 38., INK, 0.84 * a);
        case_symbol(ui, Vec2::new(key_x, p.y + 1.), id, 1., color, a);
        label(ui, text_x, p.y, 22., &text, PAPER, a, 0.);
    } else {
        case_symbol(ui, p, id, 1., color, a);
    }
    ui.tri(
        p.x - 6.,
        p.y + 20.,
        p.x + 6.,
        p.y + 20.,
        p.x,
        p.y + 27.,
        color,
        a,
    );
}

// The order of activation determines the fight, independently of map numbers.
fn defense_prompt(g: &Game) -> (String, &'static str, u32) {
    let Some(d) = g.defense else {
        let next = match g.powered() {
            0 => "Stay within 14 m and kill three infected.",
            1 => "Hunt the marked Hound next.",
            _ => "Hunt the marked elite next.",
        };
        return ("STAND BY A TERMINAL TO START".into(), next, GOLD);
    };
    let distance = g.pos.distance(g.kiosks[d.site].pos);
    let site = d.site + 1;
    if d.remaining == 0 {
        let climb = g.kiosks[d.site].pos.y - g.pos.y > 1.5 && distance < 23.;
        return if distance <= CHARGE_RANGE {
            (
                format!("RESTORING TERMINAL {site}"),
                "Stay close until power returns.",
                MINT,
            )
        } else {
            (
                format!("RETURN TO TERMINAL {site}"),
                if climb {
                    "Hold SPACE against a wall to climb."
                } else {
                    "Stand beside it to finish charging."
                },
                MINT,
            )
        };
    }
    if d.wave == 0 {
        let title = format!("TERMINAL {site}   /   KILLS  {} / 3", 3 - d.remaining);
        if distance > DEFENSE_RANGE {
            (title, "Return within 14 m for kills to count.", RED)
        } else {
            (title, "Stay within 14 m and kill any infected.", GOLD)
        }
    } else {
        let name = if d.wave == 1 { "HOUND" } else { "ELITE" };
        (
            format!("TERMINAL {site}   /   KILL THE {name}"),
            "Follow the red diamond to your target.",
            GOLD,
        )
    }
}

fn defense_status(ui: &mut Ui, g: &Game) {
    let (title, detail, color) = defense_prompt(g);
    ui.rect(690., 909., 540., 100., INK, 0.8);
    ui.rect(690., 909., 5., 100., color, 1.);
    label(ui, 960., 940., 29., &title, color, 1., 0.5);
    ui.text(960., 978., 22., detail, 1, PAPER, 1., 0.5);
}

fn marked_symbol(ui: &mut Ui, p: Vec2, r: f32, a: f32) {
    diamond(ui, p, r + 2., INK, a);
    diamond(ui, p, r, PAPER, a);
    diamond(ui, p, r * 0.8, RED, a);
    diamond(ui, p, r * 0.38, INK, a);
}

fn navigation(ui: &mut Ui, g: &Game, vp: Mat4, warning: bool) {
    let (target, height, lift) = match g.phase {
        Phase::Exit => (EXIT, 1.6, 88.),
        Phase::Boss => (g.target(), 1.8, 0.),
        _ => (g.target(), 1.4, 75.),
    };
    let (mut at, mut edge) = bearing(vp, target + Vec3::Y * height, lift);
    // Leave room for the radio subtitle and the attack strip below it.
    let top = if warning { 434. } else { 338. };
    if (490. ..1430.).contains(&at.x) && at.y < top {
        edge = Some((at - MID).normalize());
        at.y = top;
    }
    let distance = g.pos.distance(target);
    if g.phase == Phase::Power {
        if let Some(i) = g.dispatch.active {
            rescue::destination(ui, g, at, edge, i);
            return;
        }
        if g.defense.is_some() {
            defense_status(ui, g);
            if let Some(e) = g.marked() {
                let lift = if e.is_elite() { 0.82 } else { 0.48 };
                let (p, dir) = bearing(vp, e.head_center() + Vec3::Y * lift, 36.);
                let a = (p.distance(MID) / 80.).clamp(0.2, 1.);
                marked_symbol(ui, p, 18., a);
                pointer(ui, p, dir.unwrap_or(Vec2::Y), g.time, RED, a);
                return;
            }
        }
        let choices = dispatch::available(g);
        if choices && g.aim < 0.4 && distance > CHARGE_RANGE && g.dispatch.hold == 0. {
            rescue::markers(ui, g, vp, at);
        }
        for k in &g.kiosks {
            if choices || g.defense.is_some() || k.progress >= 1. || k.pos == target {
                continue;
            }
            let (p, d) = project(vp, k.pos + Vec3::Y * height, lift);
            if d.is_some()
                || p.distance(at) < 95.
                || p.distance(MID) < 105.
                || (p.x > 1610. && p.y < 380.)
            {
                continue;
            }
            diamond(ui, p, 13., INK, 0.75);
            diamond(ui, p, 10., GOLD, 0.85 - 0.55 * g.aim);
            diamond(ui, p, 6., INK, 0.92);
        }
        // Once inside the circle, replace the bearing with progress. This
        // remains legible when facing away from a kiosk to hold off attackers.
        if distance <= CHARGE_RANGE {
            if g.defense.is_some_and(|d| d.remaining > 0) {
                return;
            }
            if let Some(k) = g.kiosks.iter().find(|k| k.pos == target) {
                let (y, c) = if g.defense.is_some() {
                    (1001., MINT)
                } else {
                    label(ui, 960., 912., 27., "STARTING DEFENSE", GOLD, 1., 0.5);
                    (935., GOLD)
                };
                ui.rect(820., y, 280., 12., INK, 0.8);
                ui.rect(822., y + 2., 276., 8., PAPER, 0.25);
                ui.rect(822., y + 2., 276. * k.progress, 8., c, 1.);
            }
            return;
        }
    }
    // Show a bearing through buildings, but leave the boss's head clear
    // when there is a direct line of sight for a precision shot.
    if g.phase == Phase::Boss
        && edge.is_none()
        && g.map
            .clear(g.pos + Vec3::Y * 1.6, target + Vec3::Y * height)
    {
        return;
    }
    let color = match g.phase {
        Phase::Boss => RED,
        Phase::Exit => MINT,
        _ => GOLD,
    };
    let Vec2 { x, y } = at;
    let a = (0.3 + 0.7 * ((at.distance(MID) - 48.) / 60.).clamp(0., 1.)) * (1. - 0.32 * g.aim);
    diamond(ui, at, 27., INK, 0.82 * a);
    diamond(ui, at, 24., color, a);
    diamond(ui, at, 20., INK, 0.95 * a);
    if g.phase == Phase::Power {
        if let Some(i) = g.kiosks.iter().position(|k| k.pos == target) {
            ui.text(x, y, 24., ["1", "2", "3"][i], 0, color, a, 0.5);
        }
    } else if g.phase == Phase::Exit {
        ui.line(x - 8., y, x + 8., y, 3., color, a);
        ui.line(x, y - 9., x + 9., y + 1., 3., color, a);
        ui.line(x, y + 9., x + 9., y - 1., 3., color, a);
    } else {
        ui.rect(x - 2., y - 10., 4., 13., color, a);
        ui.rect(x - 2., y + 6., 4., 4., color, a);
    }
    let d = edge.unwrap_or(Vec2::Y);
    pointer(ui, at, d, g.time, color, a);
    let label_y = if d.y < -0.5 { y + 43. } else { y - 43. };
    let roof = g.phase == Phase::Power && target.y > 1.5;
    let readout = if roof {
        format!("ROOF  {:.0} M", distance)
    } else {
        format!("{:.0} M", distance)
    };
    let w = readout.len() as f32 * 11. + 14.;
    ui.rect(x - w * 0.5, label_y - 15., w, 30., INK, a * 0.75);
    label(
        ui,
        x,
        label_y,
        22.,
        &readout,
        if roof { GOLD } else { PAPER },
        a,
        0.5,
    );
}

fn pointer(ui: &mut Ui, at: Vec2, d: Vec2, t: f32, color: u32, a: f32) {
    let tip = at + d * (38. + 2. * (t * 4.).sin());
    let base = tip - d * 9.;
    let l = base + d.perp() * 10.;
    let r = base - d.perp() * 10.;
    ui.tri(tip.x, tip.y, l.x, l.y, r.x, r.y, color, a);
}

fn diamond(ui: &mut Ui, p: Vec2, r: f32, color: u32, a: f32) {
    ui.tri(p.x, p.y - r, p.x + r, p.y, p.x - r, p.y, color, a);
    ui.tri(p.x, p.y + r, p.x + r, p.y, p.x - r, p.y, color, a);
}

fn hunter_style(kind: u8) -> (&'static str, u32) {
    let color = match kind {
        25 => 0xffe290,
        26 => 0xff889f,
        27 => 0xd2a1ff,
        28 => 0xffe2cd,
        29 => 0xeaf265,
        30 => 0xffa5e5,
        31 => 0xff9478,
        32 => 0x74eaff,
        33 => 0xaafbd4,
        34 => 0xffac4e,
        35 => 0xfeb2e9,
        36 => 0xd5f98c,
        37 => 0xff967c,
        38 => 0xffceac,
        39 => 0xf698ca,
        40 => 0xb8e991,
        41 => 0xffb08f,
        42 => 0xd1bdff,
        43 => 0xffe5d9,
        44 => 0x83d3f3,
        45 => 0xff997b,
        46 => 0xffdc68,
        47 => 0xffcd82,
        48 => 0xffae7a,
        49 => 0xff8796,
        50 => 0xb6edff,
        51 => 0x91ffcd,
        52 => 0x90caff,
        53 => 0xe6ceff,
        54 => 0xffbdde,
        55 => 0xf5ae88,
        56 => 0xd5df87,
        _ => unreachable!(),
    };
    // Case 25 is the bound Mantis. Every hunter follows it in roster order.
    (crate::archive::Archive::label(kind as usize + 1).0, color)
}

fn hunter_symbol(ui: &mut Ui, p: Vec2, color: u32) {
    diamond(ui, p, 12., INK, 1.);
    diamond(ui, p, 10., color, 1.);
    ui.rect(p.x - 1.5, p.y - 5., 3., 6., INK, 1.);
    ui.rect(p.x - 1.5, p.y + 3., 3., 2., INK, 1.);
}

struct Warning {
    attack: &'static str,
    action: &'static str,
    progress: f32,
    color: u32,
}

impl Warning {
    fn draw(&self, ui: &mut Ui) {
        let tag = 22. + self.attack.len() as f32 * 12.25;
        let w = tag + 34. + self.action.len() as f32 * 13.72;
        let x = MID.x - w * 0.5;
        ui.rect(x, 326., w, 48., INK, 0.92);
        ui.rect(x, 326., tag, 42., self.color, 1.);
        ui.text(x + tag * 0.5, 347., 25., self.attack, 0, INK, 1., 0.5);
        label(ui, x + tag + 17., 347., 28., self.action, PAPER, 1., 0.);
        ui.rect(x, 370., w * self.progress, 4., self.color, 1.);
    }
}

// A first-terminal hunter can still be alive at the second. Pair the most
// urgent cue with its owner, falling back to the nearest idle hunter.
fn hunter_focus(g: &Game) -> (Option<&Enemy>, Option<Warning>) {
    let rank = |warning: &Option<Warning>| match warning {
        Some(w) if w.color == RED => 3,
        Some(w) if w.color == GOLD => 2,
        Some(_) => 1,
        None => 0,
    };
    let mut focus = None;
    let mut warning = [wave_warning(g), hunters::hazard(g)]
        .into_iter()
        .max_by_key(rank)
        .flatten();
    let mut distance = f32::INFINITY;
    for e in g
        .enemies
        .iter()
        .filter(|e| e.dead == 0. && HUNTERS.contains(&e.kind))
    {
        let d = e.pos.distance_squared(g.pos);
        if e.attack == 0. && d >= 30. * 30. {
            continue;
        }
        let cue = hunter_warning(g, e);
        let order = rank(&cue)
            .cmp(&rank(&warning))
            .then_with(|| {
                cue.as_ref()
                    .map_or(0., |w| w.progress)
                    .total_cmp(&warning.as_ref().map_or(0., |w| w.progress))
            })
            .then_with(|| distance.total_cmp(&d));
        if order.is_gt() {
            focus = Some(e);
            distance = d;
            warning = cue;
        } else if focus.is_none() && e.kind == 27 {
            focus = Some(e);
        }
    }
    (focus, warning)
}

// Choir's rings travel at 20 m/s, one second apart. Time the prompts
// to arrival at the player's feet, even while running in or out.
fn choir_warning(g: &Game, e: &Enemy) -> Option<Warning> {
    let range = (g.pos - e.target).with_y(0.).length();
    if range > 15.3 || e.stage & 2 != 0 || e.attack >= 0.98 {
        return None;
    }
    let clock = (e.attack - 0.7)
        * if e.attack < 0.7 {
            1.16 / 0.7
        } else {
            1.875 / 0.3
        };
    let second = e.stage & 1 != 0 || e.attack >= 0.82;
    let travel = (range - 0.3).max(0.) / 20.;
    let eta = travel + if second { 1. } else { 0. } - clock;
    let urgent = eta <= 0.5;
    let action = if !urgent {
        "PREPARE TO JUMP"
    } else if g.dash_cd <= 0. {
        "JUMP OR DODGE"
    } else {
        "JUMP NOW"
    };
    Some(Warning {
        attack: if second { "WAVE 2/2" } else { "WAVE 1/2" },
        action,
        progress: (1. - eta / if second { 1. } else { 1.16 + travel }).clamp(0., 1.),
        color: if urgent { RED } else { GOLD },
    })
}

fn wave_warning(g: &Game) -> Option<Warning> {
    // The delayed wave can outlive the Procession itself. Only call for
    // the jump once the player's airtime will cover the impact.
    for h in g.hazards.iter().filter(|h| h.kind == 31) {
        let delta = g.pos - h.pos;
        if delta.y.abs() < 2.5 && delta.with_y(0.).length() <= h.radius + 0.5 {
            let jump = h.life <= 0.55;
            return Some(Warning {
                attack: "WAVE",
                action: if jump { "JUMP NOW" } else { "PREPARE TO JUMP" },
                progress: (1. - h.life / h.ttl).clamp(0., 1.),
                color: if jump { RED } else { GOLD },
            });
        }
    }
    None
}

// Side bolts can be clipped by a roof or a wall. Only warn about circles
// which can actually be struck, ignoring each one as soon as it discharges.
fn storm_warning(g: &Game, e: &Enemy) -> Option<Warning> {
    let mut clear = None;
    let roof = g.map.ceiling(g.pos, 0.08).is_finite();
    for (i, (start, release)) in [(0., 0.7), (0.7, 0.8), (0.8, 0.9)].into_iter().enumerate() {
        if e.attack >= release {
            continue;
        }
        let Some(p) = crate::horde::storm_point(g, e, i) else {
            continue;
        };
        let offset = (g.pos - p).with_y(0.);
        let (action, color) = if roof {
            ("STAY UNDER COVER", MINT)
        } else if e.attack < 0.24 {
            ("KEEP MOVING", GOLD)
        } else if (p.y - g.pos.y).abs() < 4.5 && offset.length_squared() <= 2.35 * 2.35 {
            ("LEAVE THE CIRCLE", RED)
        } else {
            ("STAY CLEAR", MINT)
        };
        let cue = Warning {
            attack: "LIGHTNING",
            action,
            color,
            progress: ((e.attack - start) / (release - start)).clamp(0., 1.),
        };
        if color != MINT {
            return Some(cue);
        }
        clear.get_or_insert(cue);
    }
    clear
}

// The front of the swarm is already 1.5 m ahead of its center. Accounting
// for it leaves enough airtime for the tail to pass before the player lands.
fn lane_warning(g: &Game, e: &Enemy) -> Option<Warning> {
    let swarm = e.kind == 34;
    // A blocked swarm (1) and one which already made contact (2) are harmless.
    if e.attack >= 0.94 || (swarm && e.stage != 0) {
        return None;
    }
    let (attack, wind, lock, speed, width, front) = if swarm {
        ("SWARM", 1.3, 0.25, 16., 1.9, 1.5)
    } else {
        ("LOW RUSH", 1., 0.28, 21., 1.25, 1.25)
    };
    let origin = if swarm && e.attack >= 0.7 {
        e.target
    } else {
        e.pos
    };
    let delta = (g.pos - origin).with_y(0.);
    let along = delta.dot(e.heading);
    let rear = if swarm { 1.5 } else { 0.1 };
    if e.attack >= 0.7 && along < -rear {
        return None;
    }
    let remaining = if swarm {
        (0.94 - e.attack.max(0.7)) * 5. * speed
    } else {
        (e.target - e.pos).dot(e.heading) + 3.
    };
    let outside = along < -rear
        || along > remaining + front
        || (delta - along * e.heading).length_squared() > width * width;
    let travel = (along - front).max(0.) / speed;
    let eta = (1. - e.attack / 0.7).max(0.) * wind + travel;
    let jump_window = if swarm { 0.4 } else { 0.48 };
    let (action, color) = if e.attack >= lock && outside {
        ("STAY CLEAR", MINT)
    } else if eta <= jump_window {
        ("JUMP NOW", RED)
    } else {
        ("SIDESTEP OR PREPARE TO JUMP", GOLD)
    };
    Some(Warning {
        attack,
        action,
        color,
        progress: (1. - eta / (wind + travel)).clamp(0., 1.),
    })
}

fn hunter_warning(g: &Game, e: &Enemy) -> Option<Warning> {
    if e.attack <= 0. {
        return None;
    }
    let (attack, action, color) = match e.kind {
        25 if e.attack < 0.7 => {
            // Match the line of sight and gaze cone at eclipse release.
            let eye = g.pos + Vec3::Y * 1.58;
            let gaze = e.head_center() - eye;
            if g.forward().dot(gaze.normalize_or_zero()) <= 0.42 {
                ("ECLIPSE", "KEEP LOOKING AWAY", MINT)
            } else if gaze.length_squared() >= 23. * 23. || !g.map.clear(e.head_center(), eye) {
                ("ECLIPSE", "STAY CLEAR", MINT)
            } else {
                ("ECLIPSE", "TURN AWAY OR TAKE COVER", RED)
            }
        }
        26 if e.attack < 0.7 => ("TONGUE", "SIDESTEP", RED),
        26 if e.stage == 1 && g.dash_cd <= 0. => ("SNARED", "DASH TO BREAK FREE", RED),
        27 if e.attack < 0.92 => ("RUSH", "SIDESTEP", RED),
        28 if e.attack < 0.7 => {
            let offset = (g.pos - e.target).with_y(0.);
            if offset.length_squared() <= 2.65 * 2.65 {
                ("HANDS", "MOVE OUT OF THE CIRCLE", RED)
            } else {
                ("HANDS", "STAY CLEAR", MINT)
            }
        }
        29 if e.attack < 0.7 => {
            let offset = (g.pos - e.pos).with_y(0.);
            let range = offset.length();
            let outside = range > 12. || offset.dot(e.heading) < 0.87462 * range;
            if e.attack >= 0.18 && outside {
                ("SUCTION", "STAY CLEAR", MINT)
            } else {
                ("SUCTION", "SIDESTEP THE BITE", RED)
            }
        }
        30 => return choir_warning(g, e),
        31 if e.attack < 0.7 => {
            let chest = Vec3::Y * 0.98;
            if !g.map.clear(e.pos + chest, g.pos + chest) {
                ("HUSH", "STAY IN COVER", MINT)
            } else if e.stage == 1 {
                if g.dash_cd <= 0. && e.attack >= 0.56 {
                    ("HEARD", "TAKE COVER OR DODGE", RED)
                } else {
                    ("HEARD", "TAKE COVER", RED)
                }
            } else if e.attack < 0.3 {
                ("HUSH", "STOP FIRING", GOLD)
            } else {
                ("LISTENING", "HOLD FIRE", RED)
            }
        }
        32 => return storm_warning(g, e),
        33 | 34 => return lane_warning(g, e),
        35..=56 => return hunters::warning(g, e),
        _ => return None,
    };
    Some(Warning {
        attack,
        action,
        progress: (e.attack / 0.7).min(1.),
        color,
    })
}

/// A single flanking warning, timed to the attacker's windup. The point
/// faces the threat, with the bottom of the screen indicating the rear.
fn threat(ui: &mut Ui, g: &Game) {
    if g.invulnerable > 0. {
        return;
    }
    let (s, c) = g.yaw.sin_cos();
    let bearing = g
        .enemies
        .iter()
        // A rear bearing would invite the player to turn into an eclipse.
        // Ground traps and sound waves also require no turn to the caster.
        .filter(|e| {
            e.dead == 0.
                && !matches!(e.kind, 25 | 28 | 30..=32 | 34 | 36 | 38 | 40 | 42 | 45..=47 | 50 | 53 | 54 | 56)
                && (0.1..0.91).contains(&e.attack)
        })
        .filter_map(|e| {
            let d = e.pos - g.pos;
            let dir = Vec2::new(c * d.x + s * d.z, c * d.z - s * d.x).normalize_or_zero();
            (dir.y > -0.5
                && d.length()
                    < if e.bound || e.kind == 39 {
                        16.
                    } else if e.is_boss() || e.is_elite() {
                        5.5
                    } else {
                        2.5
                    })
            .then_some((e.attack, dir))
        })
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let Some((attack, dir)) = bearing else { return };
    let tip = MID + dir * 204.;
    let base = tip - dir * 16.;
    for side in [-1., 1.] {
        let wing = base + dir.perp() * (side * 30.);
        ui.line(tip.x, tip.y, wing.x, wing.y, 9., INK, 0.65);
        ui.line(tip.x, tip.y, wing.x, wing.y, 6., RED, (attack * 2.).min(1.));
    }
}

fn scope(ui: &mut Ui, g: &Game) {
    // Keep peripheral motion visible beyond the glass, even during a dash.
    let a = g.aim * g.aim * (1. - g.dash * 0.85);
    let radius = 302. + 66. * (1. - g.aim);
    let radial = |i: usize| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 120.).sin_cos();
        Vec2::new(c, s)
    };
    let stroke = |ui: &mut Ui, p: Vec2, q: Vec2, w: f32, c: u32, alpha: f32| {
        ui.line(p.x, p.y, q.x, q.y, w, c, a * alpha);
    };
    for i in 0..120 {
        let dir = radial(i);
        let edge = MID + dir * radius;
        let next = MID + radial(i + 1) * radius;
        stroke(ui, edge, next, 9., INK, 0.6);
        stroke(ui, edge, next, 1.7, PAPER, 0.42);
        if i % 5 == 0 {
            let n = if i % 15 == 0 { 24. } else { 12. };
            stroke(ui, edge, edge - dir * n, 2.5, PAPER, 0.82);
        }
    }
    for d in [Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y] {
        let start = MID + d * 30.;
        let end = MID + d * (radius - 25.);
        stroke(ui, start, end, 2.5, INK, 0.82);
        stroke(ui, start, end, 1.2, PAPER, 0.60);
        for tick in 1..=6 {
            let p = MID + d * (30. + tick as f32 * 32.);
            let w = d.perp() * if tick % 2 == 0 { 8. } else { 4. };
            stroke(ui, p - w, p + w, 2., PAPER, 0.84);
        }
    }
}

fn sight(ui: &mut Ui, g: &Game, vp: Mat4, listening: bool) {
    // The outer pellet lies three radial steps from the center ray. Extract
    // focal length from the VP matrix so zoom and the cone tighten together.
    let focal = vp.row(1).truncate().length() * MID.y;
    let radius = match g.weapon_id() {
        0 => focal * 3. * (0.0225 - 0.013 * g.aim),
        2 => 18. - 9. * g.aim,
        3 => 16. - 10. * g.aim,
        4 => 24. - 10. * g.aim,
        5 => 20. - 8. * g.aim,
        _ => 10. + 5. * (1. - g.aim),
    };
    let radius = radius + g.recoil * 19. + g.dash * 20.;
    let a = (1. - g.dash * 0.78) * (if g.reload > 0. { 0.48 } else { 0.96 });
    let color = if listening {
        RED
    } else if g.slow > 0. {
        MINT
    } else {
        PAPER
    };
    let (hit_text, hue) = match g.hit_zone {
        1 => ("LEG HIT", MINT),
        2 => ("HEADSHOT", RED),
        3 => ("WEAK POINT", GOLD),
        4 => ("ARMOR", 0xaccde7),
        5 => ("BLAST", 0xff9140),
        _ => ("", PAPER),
    };
    for d in [Vec2::X, Vec2::Y, -Vec2::X, -Vec2::Y] {
        let p = MID + d * radius;
        let q = p + d * if g.weapon_id() == 3 { 19. } else { 10. };
        ui.line(p.x, p.y, q.x, q.y, 5., INK, a * 0.85);
        ui.line(p.x, p.y, q.x, q.y, 2.5, color, a);
        if g.weapon_id() == 0 {
            let span = d.perp() * (radius * 0.26);
            let l = p + span;
            let r = p - span;
            ui.line(l.x, l.y, r.x, r.y, 4.5, INK, a * 0.75);
            ui.line(l.x, l.y, r.x, r.y, 2., color, a);
        }
        if g.hit > 0. {
            let dir = d + d.perp();
            let start = MID + dir * (7. + 5. * g.hit);
            let end = start + dir * if matches!(g.hit_zone, 2 | 3) { 14. } else { 9. };
            ui.line(start.x, start.y, end.x, end.y, 6., INK, g.hit * 0.75);
            ui.line(start.x, start.y, end.x, end.y, 3.5, hue, g.hit.sqrt());
        }
    }
    ui.rect(956., 536., 8., 8., INK, 0.7);
    ui.rect(
        957.5,
        537.5,
        5.,
        5.,
        if g.weapon_id() == 3 && g.aim > 0.5 {
            RED
        } else {
            color
        },
        1.,
    );
    if g.hit > 0. && !hit_text.is_empty() {
        let a = (g.hit * 3.).min(1.);
        let y = 488. + 8. * g.hit;
        let w = hit_text.len() as f32 * 11. + 16.;
        ui.rect(1068., y - 15., w, 30., INK, 0.8 * a);
        label(ui, 1076., y, 22., hit_text, hue, a, 0.);
    }
    if g.reload > 0. {
        ui.rect(900., 635., 120., 33., INK, 0.70);
        label(ui, 960., 651., 20., "RELOADING", GOLD, 1., 0.5);
        ui.rect(906., 668., 108., 5., INK, 0.75);
        ui.rect(906., 668., 108. * g.reload, 5., GOLD, 1.);
    }
    if g.slow > 0. {
        ui.rect(864., 386., 192., 40., INK, 0.66 * (g.slow * 4.).min(1.));
        label(
            ui,
            960.,
            406.,
            26.,
            "PERFECT DODGE",
            MINT,
            (g.slow * 4.).min(1.),
            0.5,
        );
    } else if g.drowsy > 0. {
        let fade = (g.drowsy * 6.).min(1.);
        let tint = hunter_style(53).1;
        ui.rect(864., 386., 192., 40., INK, 0.72 * fade);
        label(ui, 960., 406., 24., "SLOWED", tint, fade, 0.5);
        ui.rect(864., 426., 192. * g.drowsy, 3., tint, fade);
    }
}

fn hint(ui: &mut Ui, g: &Game) {
    if g.phase != Phase::Power || g.defense.is_some() {
        return;
    }
    let distance = g.pos.distance(g.target());
    if distance <= CHARGE_RANGE {
        return;
    }
    let tips: &[(&str, &str)] = if g.target().y - g.pos.y > 1.5 && distance < 23. {
        &[("HOLD SPACE", "CLIMB THE WALL")]
    } else if g.night != 1 || g.powered() > 0 || g.aim > 0.5 {
        return;
    } else if distance < 5. && g.powered() == 0 {
        &[("", "STAY CLOSE TO START THE DEFENSE")]
    } else if g.time < 5. {
        &[
            ("WASD", "MOVE"),
            ("RMB", "AIM"),
            ("LMB", "FIRE"),
            ("C", "VIEW"),
        ]
    } else if g.time < 10. {
        &[
            ("SHIFT", "DODGE"),
            ("SPACE", "JUMP"),
            ("HOLD SPACE", "CLIMB"),
        ]
    } else if g.time < 13. {
        &[("", "STAND BY A NUMBERED TERMINAL TO START")]
    } else if g.time < 17. && g.weapon_id() == 1 {
        &[
            ("2", "PISTOL / UNLIMITED"),
            ("Q", "CYCLE"),
            ("1 - 6", "SELECT WEAPON"),
        ]
    } else if g.time < 17. {
        &[("R", "RELOAD"), ("Q", "CYCLE"), ("1 - 6", "SELECT WEAPON")]
    } else if g.time < 21. && !g.armory.cases.is_empty() {
        &[("TAB", "LOCATE WEAPON CASES")]
    } else {
        return;
    };
    let key_width = |key: &str| {
        if key.is_empty() {
            0.
        } else {
            key.len() as f32 * 11. + 22.
        }
    };
    let width = tips
        .iter()
        .map(|(key, action)| key_width(key) + action.len() as f32 * 11. + 36.)
        .sum::<f32>();
    let mut x = 960. - width * 0.5;
    ui.rect(x, 961., width, 48., INK, 0.62);
    for &(key, action) in tips {
        x += 18.;
        let w = key_width(key);
        if w > 0. {
            ui.rect(x, 970., w - 10., 30., PAPER, 0.92);
            ui.text(x + (w - 10.) * 0.5, 985., 19., key, 0, INK, 1., 0.5);
        }
        x += w;
        label(
            ui,
            x,
            985.,
            22.,
            action,
            if key.is_empty() { GOLD } else { PAPER },
            1.,
            0.,
        );
        x += action.len() as f32 * 11. + 18.;
    }
}

// The local chart and district chart both keep north up. One world-to-map
// transform also clips geometry at the edge of the moving minimap.
struct Chart {
    center: Vec2,
    origin: Vec2,
    half: f32,
    scale: f32,
    full: bool,
}

const PAD: u32 = 0x65dbff;
const AMMO: u32 = 0xffce80;

impl Chart {
    fn point(&self, p: Vec3) -> Vec2 {
        self.center + (Vec2::new(p.x, p.z) - self.origin) * self.scale
    }

    fn inside(&self, p: Vec2, margin: f32) -> bool {
        (p - self.center).abs().max_element() <= self.half - margin
    }

    fn pin(&self, pos: Vec3, margin: f32) -> Vec2 {
        let delta = self.point(pos) - self.center;
        let limit = self.half - margin;
        self.center + delta * (limit / delta.abs().max_element().max(limit))
    }

    // Cases often sit right beside a terminal. Shift a crowded symbol and
    // leave a short leader to the actual pickup, keeping both numbers visible.
    fn cases(&self, ui: &mut Ui, g: &Game) {
        let s = if self.full { 1. } else { 0.72 };
        let gap = 36. * s;
        let player = self.point(g.pos);
        let goal = self.pin(g.target(), 9.);
        for case in &g.armory.cases {
            let point = self.point(case.pos);
            if !self.inside(point, 2.) || g.armory.owned[case.gun as usize] {
                continue;
            }
            let free = |p: Vec2| {
                self.inside(p, 17. * s)
                    && p.distance(player) > gap
                    && p.distance(goal) > gap
                    && (!dispatch::available(g)
                        || g.dispatch.active.is_some()
                        || g.dispatch
                            .routes
                            .iter()
                            .all(|r| p.distance(self.point(r.pickup)) > gap))
                    && g.kiosks.iter().all(|k| p.distance(self.point(k.pos)) > gap)
                    && g.map
                        .pads
                        .iter()
                        .all(|&pad| p.distance(self.point(pad)) > 24. * s)
            };
            let mut badge = point;
            let color = case_color(g, case.gun);
            if !free(point) {
                'closest: for offset in [0.55, 1.1, 1.65] {
                    for i in 0..8 {
                        let (y, x) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                        let candidate = point + Vec2::new(x, y) * gap * offset;
                        if free(candidate) {
                            badge = candidate;
                            break 'closest;
                        }
                    }
                }
                ui.line(badge.x, badge.y, point.x, point.y, 4., INK, 1.);
                ui.line(badge.x, badge.y, point.x, point.y, 1.8, color, 1.);
                ui.rect(point.x - 2., point.y - 2., 4., 4., color, 1.);
            }
            case_symbol(ui, badge, case.gun, s, color, 1.);
        }
    }

    fn footprint(&self, ui: &mut Ui, p: Vec2, size: Vec2, color: u32, alpha: f32) {
        let lo = (p - size * 0.5).max(self.center - Vec2::splat(self.half));
        let hi = (p + size * 0.5).min(self.center + Vec2::splat(self.half));
        if hi.x > lo.x && hi.y > lo.y {
            ui.rect(lo.x, lo.y, hi.x - lo.x, hi.y - lo.y, color, alpha);
        }
    }

    fn streets(&self, ui: &mut Ui, g: &Game) {
        let lo = self.center - Vec2::splat(self.half);
        let width = self.half * 2.;
        ui.rect(lo.x - 3., lo.y - 3., width + 6., width + 6., INK, 0.90);
        let zero = self.point(Vec3::ZERO);
        let ext = LIMIT * self.scale * 2.;
        self.footprint(ui, zero, Vec2::splat(ext), 0x101e29, 0.94);
        let steps = if self.full { 6 } else { 24 };
        for n in 0..=steps {
            let k = ext * (n as f32 / steps as f32 - 0.5);
            self.footprint(ui, zero + Vec2::X * k, Vec2::new(1.5, ext), 0x5d99ae, 0.23);
            self.footprint(ui, zero + Vec2::Y * k, Vec2::new(ext, 1.5), 0x5d99ae, 0.23);
        }
        for b in &g.map.blocks {
            let p = self.point(Vec3::new(b.x, 0., b.z));
            let size = Vec2::new(b.w, b.d) * self.scale;
            if ((p - self.center).abs() - size * 0.5).max_element() > self.half {
                continue;
            }
            let c = match b.kind {
                6 => 0x776443,
                4 => 0x46506a,
                0 if b.h > 9. => 0x597387,
                0 => 0x425d70,
                _ => 0x32495b,
            };
            self.footprint(ui, p, size, c, 1.);
            if self.full && matches!(b.kind, 0 | 4 | 6) {
                self.footprint(
                    ui,
                    p - Vec2::Y * (size.y * 0.5 - 1.),
                    Vec2::new(size.x, 2.),
                    PAPER,
                    0.28,
                );
            }
        }
        // Brackets mark the four corners without a thick enclosing frame.
        for i in [-1., 1.] {
            for j in [-1., 1.] {
                let corner = self.center + Vec2::new(i, j) * self.half;
                let size = if self.full { 32. } else { 12. };
                ui.line(
                    corner.x,
                    corner.y,
                    corner.x - i * size,
                    corner.y,
                    2.,
                    PAPER,
                    0.85,
                );
                ui.line(
                    corner.x,
                    corner.y,
                    corner.x,
                    corner.y - j * size,
                    2.,
                    PAPER,
                    0.85,
                );
            }
        }
    }

    fn markers(&self, ui: &mut Ui, g: &Game) {
        let goal = g.target();
        if g.defense.is_some_and(|d| d.wave == 0 && d.remaining > 0) {
            let center = self.point(goal);
            // Intersect the 3D kill radius with the player's current elevation.
            let height = g.pos.y - goal.y;
            let radius = (DEFENSE_RANGE.powi(2) - height * height).max(0.).sqrt() * self.scale;
            let color = if g.pos.distance(goal) <= DEFENSE_RANGE {
                GOLD
            } else {
                RED
            };
            let mut p = center + Vec2::X * radius;
            for i in 1..=48 {
                let (sin, cos) = (i as f32 * std::f32::consts::TAU / 48.).sin_cos();
                let q = center + Vec2::new(cos, sin) * radius;
                if self.inside(p, 1.) && self.inside(q, 1.) {
                    ui.line(p.x, p.y, q.x, q.y, 2., color, 0.85);
                }
                p = q;
            }
        }
        let s = if self.full { 1. } else { 0.74 };
        for &pad in &g.map.pads {
            let p = self.point(pad);
            if self.inside(p, 6.) {
                pad_symbol(ui, p, s);
            }
        }
        for pickup in &g.pickups {
            let p = self.point(pickup.pos);
            if self.inside(p, 6.) {
                if pickup.health {
                    aid_symbol(ui, p, s);
                } else {
                    shell_symbol(ui, p, s);
                }
            }
        }
        for e in &g.enemies {
            if e.dead > 0. || e.is_boss() || e.bound {
                continue;
            }
            let p = self.point(e.pos);
            if HUNTERS.contains(&e.kind) && self.inside(p, 12.) {
                hunter_symbol(ui, p, hunter_style(e.kind).1);
            } else if e.is_elite() && self.inside(p, 8.) {
                diamond(ui, p, 8., INK, 1.);
                diamond(ui, p, 6., RED, 1.);
                diamond(ui, p, 3., PAPER, 1.);
            } else if self.inside(p, 3.) {
                ui.rect(p.x - 3.5, p.y - 3.5, 7., 7., INK, 0.85);
                ui.rect(p.x - 2.5, p.y - 2.5, 5., 5., RED, 1.);
            }
        }
        self.cases(ui, g);
        // Keep the active site on the minimap while chasing a marked target.
        for (i, k) in g.kiosks.iter().enumerate() {
            let p = self.point(k.pos);
            let color = terminal_color(g, i);
            if self.full {
                terminal(ui, p, i, color);
            } else if self.inside(p, 8.) && color == GOLD && goal != k.pos {
                diamond(ui, p, 7., INK, 1.);
                diamond(ui, p, 5., GOLD, 1.);
            }
        }
        rescue::chart(ui, g, self);
        if g.phase != Phase::Power || (!self.full && g.dispatch.active.is_none()) {
            let c = match g.phase {
                Phase::Exit => MINT,
                Phase::Boss => RED,
                _ => GOLD,
            };
            let r = if self.full { 15. } else { 9. };
            let p = self.pin(goal, r);
            diamond(ui, p, r + 2., INK, 1.);
            diamond(ui, p, r, c, 1.);
            diamond(ui, p, r * 0.6, INK, 1.);
            diamond(ui, p, r * 0.27, c, 1.);
        }
        if let Some(e) = g.marked() {
            let r = if self.full { 15. } else { 11. };
            marked_symbol(ui, self.pin(e.pos, r), r, 1.);
        }
        let you = self.point(g.pos);
        let (sin, cos) = g.yaw.sin_cos();
        let dir = Vec2::new(sin, -cos);
        let far = you + dir * 42.;
        if !self.full {
            let left = far - dir.perp() * 26.;
            let right = far + dir.perp() * 26.;
            ui.tri(you.x, you.y, left.x, left.y, right.x, right.y, PAPER, 0.12);
        }
        player_symbol(ui, you, dir, if self.full { 1.2 } else { 1. });
    }
}

fn terminal_color(g: &Game, i: usize) -> u32 {
    if g.kiosks[i].progress >= 1. {
        MINT
    } else if g.defense.is_some_and(|d| d.site != i) {
        0x84929e
    } else {
        GOLD
    }
}

fn terminal(ui: &mut Ui, p: Vec2, i: usize, color: u32) {
    diamond(ui, p, 20., INK, 1.);
    diamond(ui, p, 17., color, 1.);
    ui.text(p.x, p.y, 19., ["1", "2", "3"][i], 0, INK, 1., 0.5);
}

fn player_symbol(ui: &mut Ui, p: Vec2, dir: Vec2, s: f32) {
    for (r, c) in [(13., INK), (10., PAPER)] {
        let tip = p + dir * r * s;
        let end = p - dir * r * s * 0.72;
        for sign in [-1., 1.] {
            let wing = end + dir.perp() * sign * r * s * 0.75;
            let mid = p - dir * r * s * 0.33;
            ui.tri(tip.x, tip.y, wing.x, wing.y, mid.x, mid.y, c, 1.);
        }
    }
}

fn pad_symbol(ui: &mut Ui, p: Vec2, s: f32) {
    for j in [0., 6.] {
        let y = p.y + (j - 6.) * s;
        for sign in [-1., 1.] {
            ui.line(p.x, y, p.x + sign * 6. * s, y + 5. * s, 2.8 * s, PAD, 1.);
        }
    }
}

fn aid_symbol(ui: &mut Ui, p: Vec2, s: f32) {
    ui.rect(p.x - 6. * s, p.y - 2. * s, 12. * s, 4. * s, MINT, 1.);
    ui.rect(p.x - 2. * s, p.y - 6. * s, 4. * s, 12. * s, MINT, 1.);
}

fn shell_symbol(ui: &mut Ui, p: Vec2, s: f32) {
    for j in [-3., 3.] {
        ui.rect(
            p.x + (j - 1.8) * s,
            p.y - 5. * s,
            3.6 * s,
            10. * s,
            AMMO,
            1.,
        );
    }
}

fn minimap(ui: &mut Ui, g: &Game) {
    let chart = Chart {
        center: Vec2::new(1754., 210.),
        origin: Vec2::new(g.pos.x, g.pos.z),
        half: 102.,
        scale: 3.,
        full: false,
    };
    chart.streets(ui, g);
    chart.markers(ui, g);
    ui.rect(1650., 315., 208., 32., INK, 0.78);
    ui.rect(1659., 320., 42., 22., PAPER, 0.95);
    ui.text(1680., 331., 17., "TAB", 0, INK, 1., 0.5);
    label(ui, 1710., 331., 18., "MAP", PAPER, 1., 0.);
    ui.tri(1820., 325., 1825., 336., 1815., 336., PAPER, 1.);
    label(ui, 1832., 331., 18., "N", PAPER, 1., 0.);
}

fn grid(pos: Vec3) -> String {
    let cell = |axis: f32| ((axis / LIMIT + 1.) * 3.).clamp(0., 5.) as u8;
    format!("{}{}", (b'A' + cell(pos.x)) as char, cell(pos.z) + 1)
}

fn map_cases(ui: &mut Ui, g: &Game, x: f32, right: f32) {
    let owned = g.armory.owned.iter().filter(|&&v| v).count();
    label(ui, x, 819., 23., "WEAPON CASES", CASE, 1., 0.);
    label(
        ui,
        right,
        819.,
        21.,
        &format!("{owned} / 6 WEAPONS"),
        PAPER,
        0.85,
        1.,
    );
    for id in 2..6u8 {
        let left = x + 302. * f32::from((id - 2) % 2);
        let y = 858. + 44. * f32::from((id - 2) / 2);
        let color = case_color(g, id);
        let status = if g.armory.owned[id as usize] {
            "OWNED".into()
        } else if let Some(case) = g.armory.cases.iter().find(|c| c.gun == id) {
            let level = if case.pos.y > 1.5 { "ROOF " } else { "" };
            format!("{level}{}", grid(case.pos))
        } else {
            "-".into()
        };
        ui.rect(left, y - 20., 278., 40., color, 0.08);
        case_symbol(ui, Vec2::new(left + 21., y + 1.), id, 1., color, 1.);
        label(ui, left + 47., y, 22., case_name(id), PAPER, 1., 0.);
        label(ui, left + 267., y, 21., &status, color, 1., 1.);
    }
}

/// Full district view while Tab is held. The numbers correspond to the
/// terminal list even after activating one or changing the closest target.
pub fn map(ui: &mut Ui, g: &Game) {
    let accent = crate::district::COLORS[g.map.id as usize];
    ui.rect(0., 0., 1920., 1080., INK, 1.);
    let chart = Chart {
        center: Vec2::new(640., 540.),
        origin: Vec2::ZERO,
        half: 420.,
        scale: 420. / LIMIT,
        full: true,
    };
    chart.streets(ui, g);
    chart.markers(ui, g);
    for i in 0..6 {
        let x = 290. + 140. * i as f32;
        let y = 190. + 140. * i as f32;
        label(
            ui,
            x,
            95.,
            20.,
            ["A", "B", "C", "D", "E", "F"][i],
            PAPER,
            0.7,
            0.5,
        );
        label(ui, 194., y, 20., &(i + 1).to_string(), PAPER, 0.7, 0.5);
    }
    ui.tri(190., 97., 198., 113., 182., 113., accent, 1.);
    label(ui, 190., 77., 20., "N", accent, 1., 0.5);
    ui.rect(220., 989., 140., 3., PAPER, 0.84);
    for x in [220., 290., 358.] {
        ui.rect(x, 981., 2., 10., PAPER, 0.84);
    }
    label(ui, 379., 988., 19., "40 M", PAPER, 0.85, 0.);
    let hp = if g.hp / g.max_hp < 0.3 { RED } else { PAPER };
    label(
        ui,
        1060.,
        988.,
        22.,
        &format!("{:.0} HP", g.hp.ceil()),
        hp,
        1.,
        1.,
    );

    let x = 1134.;
    let right = 1714.;
    ui.rect(x, 120., 6., 92., accent, 1.);
    ui.spaced(
        x + 25.,
        132.,
        22.,
        &format!("NIGHT {:02}   /   DISTRICT MAP", g.night),
        0,
        accent,
        1.,
        0.,
        2.,
    );
    ui.spaced(
        x + 24.,
        185.,
        59.,
        NAMES[g.map.id as usize],
        0,
        PAPER,
        1.,
        0.,
        1.,
    );
    pressure(ui, g, x, 241.);
    label(
        ui,
        right,
        241.,
        21.,
        "THREAT RISES OVER TIME",
        PAPER,
        0.72,
        1.,
    );
    ui.rect(x, 268., right - x, 2., PAPER, 0.28);
    label(
        ui,
        x,
        301.,
        32.,
        if g.phase == Phase::Power {
            "POWER TERMINALS"
        } else {
            g.objective()
        },
        PAPER,
        1.,
        0.,
    );
    if g.phase == Phase::Power {
        label(
            ui,
            right,
            301.,
            33.,
            &format!("{} / 3", g.powered()),
            GOLD,
            1.,
            1.,
        );
        for (i, k) in g.kiosks.iter().enumerate() {
            let y = 349. + 43. * i as f32;
            let on = k.progress >= 1.;
            let position = if k.pos.y > 1.5 { "ROOFTOP" } else { "STREET" };
            let status = if on {
                "ONLINE".to_owned()
            } else if g.defense.is_some_and(|d| d.site != i) {
                "LOCKED".to_owned()
            } else if k.progress > 0. {
                format!(
                    "{}%   {:.0} M",
                    (k.progress * 100.) as u32,
                    g.pos.distance(k.pos)
                )
            } else {
                format!("{:.0} M", g.pos.distance(k.pos))
            };
            let color = terminal_color(g, i);
            ui.rect(
                x,
                y - 19.,
                right - x,
                38.,
                color,
                if k.pos == g.target() { 0.11 } else { 0.03 },
            );
            terminal(ui, Vec2::new(x + 26., y), i, color);
            label(ui, x + 71., y, 24., &grid(k.pos), PAPER, 0.72, 0.);
            label(ui, x + 145., y, 24., position, PAPER, 1., 0.);
            label(ui, right - 18., y, 24., &status, color, 1., 1.);
        }
        let (title, detail, color) = if g.dispatch.active.is_some() {
            (
                "CARGO ON BOARD".into(),
                "Starting a defense returns the cargo.",
                dispatch::COLOR,
            )
        } else if dispatch::available(g) {
            (
                "TERMINAL OR RESCUE".into(),
                "Stand by a terminal or a green radio.",
                GOLD,
            )
        } else {
            defense_prompt(g)
        };
        label(ui, x, 474., 24., &title, color, 1., 0.);
        if let Some(e) = g.marked() {
            marked_symbol(ui, Vec2::new(right - 159., 474.), 12., 1.);
            let hp = (e.hp / e.max_hp).clamp(0., 1.);
            ui.rect(right - 134., 469., 134., 10., RED, 0.25);
            ui.rect(right - 134., 469., 134. * hp, 10., RED, 1.);
        }
        ui.text(x, 503., 22., detail, 1, PAPER, 0.9, 0.);
    } else {
        let (name, color) = if g.phase == Phase::Boss {
            (g.boss().map_or("BOSS", |e| boss_name(e.kind)), RED)
        } else {
            ("EXIT", MINT)
        };
        diamond(ui, Vec2::new(x + 16., 357.), 15., color, 1.);
        diamond(ui, Vec2::new(x + 16., 357.), 9., INK, 1.);
        diamond(ui, Vec2::new(x + 16., 357.), 4., color, 1.);
        label(ui, x + 54., 357., 26., name, color, 1., 0.);
        label(
            ui,
            right,
            357.,
            26.,
            &format!("{:.0} M", g.pos.distance(g.target())),
            color,
            1.,
            1.,
        );
        if let Some(boss) = g.boss() {
            ui.rect(x, 389., right - x, 12., RED, 0.25);
            ui.rect(
                x,
                389.,
                (right - x) * (boss.hp / boss.max_hp).clamp(0., 1.),
                12.,
                RED,
                1.,
            );
        }
        ui.text(
            x,
            454.,
            23.,
            "All three terminals are online.",
            1,
            PAPER,
            0.9,
            0.,
        );
    }
    rescue::panel(ui, g, x, right);
    let (goal, count, perk) = g.bonus();
    label(
        ui,
        x,
        669.,
        21.,
        &format!("{}   {}/{}   /   {perk}", goal, g.challenge, count),
        MINT,
        1.,
        0.,
    );
    ui.rect(x, 701., right - x, 2., PAPER, 0.28);
    let legend = [
        "YOU",
        "INFECTED",
        "POWERED",
        "FIRST AID",
        "AMMO",
        "JUMP PAD",
    ];
    for (i, name) in legend.into_iter().enumerate() {
        let p = Vec2::new(x + 15. + 202. * (i % 3) as f32, 729. + 36. * (i / 3) as f32);
        match i {
            0 => player_symbol(ui, p, -Vec2::Y, 1.2),
            1 => ui.rect(p.x - 5., p.y - 5., 10., 10., RED, 1.),
            2 => diamond(ui, p, 12., MINT, 1.),
            3 => aid_symbol(ui, p, 1.65),
            4 => shell_symbol(ui, p, 1.65),
            _ => pad_symbol(ui, p, 1.55),
        }
        label(ui, p.x + 28., p.y, 22., name, PAPER, 0.92, 0.);
    }
    ui.rect(x, 790., right - x, 2., PAPER, 0.28);
    map_cases(ui, g, x, right);
    ui.rect(x, 943., right - x, 2., PAPER, 0.28);
    ui.rect(x, 964., 56., 32., PAPER, 1.);
    ui.text(x + 28., 980., 21., "TAB", 0, INK, 1., 0.5);
    label(ui, x + 73., 980., 23., "RELEASE TO CLOSE", PAPER, 1., 0.);
    let progress = if !g.bounty.paid {
        format!("RUN BONUS   /   {}", merit(g))
    } else if !g.bounty.message.is_empty() {
        g.bounty.message.to_owned()
    } else {
        merit(g)
    };
    label(ui, right, 980., 21., &progress, MINT, 1., 1.);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::defense::Defense;

    #[test]
    fn hunter_warnings_follow_release_and_recovery() {
        let mut g = Game::new(53);
        g.yaw = 0.;
        g.pitch = 0.;
        let mut e = Enemy::new(25, g.pos - Vec3::Z * 4.);
        assert!(hunter_warning(&g, &e).is_none());
        e.attack = 0.4;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, RED);
        g.yaw = std::f32::consts::PI;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, MINT);
        e.kind = 26;
        assert_eq!(hunter_warning(&g, &e).unwrap().attack, "TONGUE");
        e.attack = 0.7;
        assert!(hunter_warning(&g, &e).is_none());
        e.kind = 27;
        assert_eq!(hunter_warning(&g, &e).unwrap().attack, "RUSH");
        e.attack = 0.92;
        assert!(hunter_warning(&g, &e).is_none());
        g.hazards.push(crate::game::Hazard {
            kind: 31,
            pos: g.pos,
            radius: 3.35,
            life: 0.96,
            ttl: 0.96,
        });
        assert_eq!(wave_warning(&g).unwrap().action, "PREPARE TO JUMP");
        g.hazards[0].life = 0.4;
        assert_eq!(wave_warning(&g).unwrap().action, "JUMP NOW");
        g.pos.x += 4.;
        assert!(wave_warning(&g).is_none());
    }

    #[test]
    fn second_hunter_attack_takes_priority_over_the_first_safe_cue() {
        let mut g = Game::new(53);
        let mut hart = Enemy::new(28, g.pos + Vec3::Z * 3.);
        hart.attack = 0.6;
        hart.target = g.pos + Vec3::X * 4.;
        let mut seraph = Enemy::new(25, g.pos - Vec3::Z * 5.);
        seraph.attack = 0.25;
        g.enemies = vec![hart, seraph];
        let (owner, cue) = hunter_focus(&g);
        assert_eq!(owner.unwrap().kind, 25);
        assert_eq!(cue.unwrap().attack, "ECLIPSE");
        g.enemies[1].dead = 0.2;
        assert_eq!(hunter_focus(&g).0.unwrap().kind, 28);
    }

    #[test]
    fn hart_and_lure_show_when_the_player_clears_the_attack() {
        let g = Game::new(53);
        let mut e = Enemy::new(28, g.pos - Vec3::Z * 8.);
        e.attack = 0.4;
        e.target = g.pos;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, RED);
        e.target += Vec3::X * 3.;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, MINT);
        e.kind = 29;
        e.heading = Vec3::Z;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, RED);
        e.heading = Vec3::X;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, MINT);
        e.attack = 0.7;
        assert!(hunter_warning(&g, &e).is_none());
    }

    #[test]
    fn choir_warnings_time_both_crossings_at_the_player() {
        let mut g = Game::new(53);
        let mut e = Enemy::new(30, g.pos - Vec3::Z * 14.);
        e.target = e.pos;
        e.attack = 0.7;
        let first = hunter_warning(&g, &e).unwrap();
        assert_eq!(first.attack, "WAVE 1/2");
        assert_eq!(first.color, GOLD);
        e.attack = 0.76;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, RED);
        e.attack = 0.82;
        e.stage = 1;
        let second = hunter_warning(&g, &e).unwrap();
        assert_eq!(second.attack, "WAVE 2/2");
        assert_eq!(second.color, GOLD);
        e.attack = 0.93;
        g.dash_cd = 0.9;
        assert_eq!(hunter_warning(&g, &e).unwrap().action, "JUMP NOW");
        e.stage = 3;
        assert!(hunter_warning(&g, &e).is_none());
    }

    #[test]
    fn hush_changes_from_silence_to_cover_only_when_a_shot_is_heard() {
        let mut g = Game::new(53);
        let mut e = Enemy::new(31, g.pos - Vec3::Z * 10.);
        e.attack = 0.28;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, GOLD);
        e.attack = 0.3;
        assert_eq!(hunter_warning(&g, &e).unwrap().action, "HOLD FIRE");
        e.stage = 1;
        assert_eq!(hunter_warning(&g, &e).unwrap().attack, "HEARD");
        g.dash_cd = 1.;
        assert_eq!(hunter_warning(&g, &e).unwrap().action, "TAKE COVER");
        e.attack = 0.7;
        assert!(hunter_warning(&g, &e).is_none());
    }

    #[test]
    fn storm_checks_only_remaining_strikes_at_the_players_position() {
        let mut g = Game::new(87);
        g.enemies.clear();
        g.barrels.clear();
        g.pos = Vec3::Z * 8.;
        let mut e = Enemy::new(32, Vec3::Y * 5.);
        e.target = g.pos;
        e.heading = Vec3::Z;
        e.attack = 0.1;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, GOLD);
        e.attack = 0.5;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, RED);
        e.attack = 0.74;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, MINT);
        g.pos = crate::horde::storm_point(&g, &e, 1).unwrap();
        assert_eq!(hunter_warning(&g, &e).unwrap().color, RED);
        e.attack = 0.84;
        assert_eq!(hunter_warning(&g, &e).unwrap().color, MINT);
        g.pos = crate::horde::storm_point(&g, &e, 2).unwrap();
        assert_eq!(hunter_warning(&g, &e).unwrap().color, RED);
        e.attack = 0.9;
        assert!(hunter_warning(&g, &e).is_none());
    }

    #[test]
    fn ground_attacks_wait_for_jump_range_and_stop_when_the_lane_is_clear() {
        for kind in [33, 34] {
            let mut g = Game::new(53);
            let mut e = Enemy::new(kind, g.pos - Vec3::Z * 12.);
            e.attack = 0.48;
            e.target = g.pos;
            e.heading = Vec3::Z;
            assert_eq!(hunter_warning(&g, &e).unwrap().color, GOLD);
            e.attack = 0.8;
            let front = g.pos - Vec3::Z * 4.;
            if kind == 34 {
                e.target = front;
            } else {
                e.pos = front;
            }
            assert_eq!(hunter_warning(&g, &e).unwrap().action, "JUMP NOW");
            g.pos.x += 2.1;
            assert_eq!(hunter_warning(&g, &e).unwrap().color, MINT);
            if kind == 34 {
                for stage in [1, 2] {
                    e.stage = stage;
                    assert!(hunter_warning(&g, &e).is_none());
                }
            }
            e.attack = 0.94;
            assert!(hunter_warning(&g, &e).is_none());
        }
    }

    #[test]
    fn starting_case_is_visible_until_aiming_or_collecting() {
        let mut g = Game::new(53);
        let mut ui = Ui::default();
        let camera = sapphire_render::CameraData::look_at(
            g.camera(),
            g.camera() + g.forward(),
            Vec3::Y,
            57_f32.to_radians(),
            16. / 9.,
            0.045,
        );
        let vp = camera.proj * camera.view;
        nearby_case(&mut ui, &g, vp);
        assert!(!ui.vertices.is_empty());
        ui.vertices.clear();
        g.aim = 1.;
        nearby_case(&mut ui, &g, vp);
        assert!(ui.vertices.is_empty());
        g.aim = 0.;
        g.armory.owned.fill(true);
        nearby_case(&mut ui, &g, vp);
        assert!(ui.vertices.is_empty());
    }

    #[test]
    fn case_key_and_map_cover_each_starting_district() {
        assert_eq!(grid(Vec3::splat(-LIMIT)), "A1");
        assert_eq!(grid(Vec3::splat(LIMIT)), "F6");
        for district in 0..6 {
            let mut g = Game::at(53, district, false);
            let mut ui = Ui::default();
            for gun in 2..6 {
                let case = g.armory.cases.iter().find(|c| c.gun == gun).unwrap();
                assert_eq!(grid(case.pos).len(), 2);
                g.wanted = gun;
                g.locked = 1.;
                weapon(&mut ui, &g);
                map(&mut ui, &g);
                g.locked = 0.;
                g.armory.owned[gun as usize] = true;
                g.armory.announced = Some(gun);
                g.armory.notice = 1.;
                weapon(&mut ui, &g);
            }
            assert!(
                ui.vertices
                    .iter()
                    .all(|v| v.pos.iter().all(|x| x.is_finite() && x.abs() <= 1.))
            );
        }
    }

    #[test]
    fn defense_tracks_activation_order_and_player_range() {
        let mut g = Game::new(53);
        let site = 2;
        let terminal = g.kiosks[site].pos;
        g.defense = Some(Defense {
            timer: 0.,
            site,
            wave: 0,
            remaining: 2,
        });
        g.pos = terminal + Vec3::X * 14.;
        let (title, _, color) = defense_prompt(&g);
        assert!(title.contains("TERMINAL 3") && title.contains("1 / 3"));
        assert_eq!(color, GOLD);
        assert_ne!(terminal_color(&g, 0), GOLD);
        g.pos.y += 1.;
        assert_eq!(defense_prompt(&g).2, RED);
        for (wave, target) in [(1, "HOUND"), (2, "ELITE")] {
            g.defense = Some(Defense {
                timer: 0.,
                site,
                wave,
                remaining: 1,
            });
            assert!(defense_prompt(&g).0.contains(target));
        }
        g.defense.as_mut().unwrap().remaining = 0;
        assert!(defense_prompt(&g).0.starts_with("RETURN"));
        g.pos = terminal;
        assert!(defense_prompt(&g).0.starts_with("RESTORING"));
    }

    #[test]
    fn target_bearing_stays_above_head_or_points_to_turn() {
        let vp = sapphire_math::projection::perspective_reverse_z_infinite(1., 16. / 9., 0.1);
        let (p, d) = bearing(vp, Vec3::new(0., 1., -8.), 36.);
        assert!(p.y < MID.y && d.is_none());
        for sign in [-1., 1.] {
            let (p, d) = bearing(vp, Vec3::new(sign, 1., 8.), 36.);
            assert!(p.x > 0. && p.x < 1920.);
            assert_eq!(d, Some(Vec2::X * sign));
        }
    }
}
