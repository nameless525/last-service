use super::*;
use crate::district::{COLORS, NAMES};
mod guide;
mod input;
use guide::{GUIDE, TAB_START, TAB_WIDTH};
use input::rows;
pub use input::{State, tick};

const INK: u32 = 0x050813;
const WHITE: u32 = 0xfff8e9;
const RED: u32 = 0xf33748;
const GOLD: u32 = 0xffc577;
const LEFT: f32 = 120.;
const MARK_START: f32 = 658.;
const MARK_STEP: f32 = 16.;
const SOUND: f32 = 369.;
const EFFECTS: f32 = 629.;

fn ease(age: u32, frames: f32) -> f32 {
    1. - (1. - (age as f32 / frames).min(1.)).powi(3)
}
fn reveal(u: &mut Ui, start: usize, progress: f32, distance: f32) {
    if progress >= 1. {
        return;
    }
    for v in &mut u.vertices[start..] {
        v.pos[1] -= (1. - progress) * distance / 540.;
        v.rgba[3] = (v.rgba[3] as f32 * (0.35 + progress * 0.65)) as u8;
    }
}

// Feather the ink at the leading edge of each sign directly in vertex color.
fn shade(u: &mut Ui, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
    let start = u.vertices.len();
    u.rect(x, y, w, h, c, a);
    for i in [1, 2, 3] {
        u.vertices[start + i].rgba[3] = 0;
    }
}
fn disc(u: &mut Ui, x: f32, y: f32, r: f32, c: u32, a: f32) {
    let mut last = (x + r, y);
    for n in 1..=24 {
        let (sin, cos) = (n as f32 * std::f32::consts::TAU / 24.).sin_cos();
        let next = (x + cos * r, y + sin * r);
        u.tri(x, y, last.0, last.1, next.0, next.1, c, a);
        last = next;
    }
}
fn station(u: &mut Ui, x: f32, y: f32, r: f32, c: u32, active: bool) {
    disc(u, x, y, r, c, 1.);
    disc(u, x, y, r - 3., INK, 1.);
    if active {
        disc(u, x, y, r - 5., c, 1.);
    }
}
fn arrow(u: &mut Ui, x: f32, y: f32, dir: f32, c: u32, a: f32) {
    for dy in [-9., 9.] {
        u.line(
            x - 4. * dir,
            y + dy,
            x + 5. * dir,
            y - dy.signum() * 0.8,
            3.,
            c,
            a,
        );
    }
}
fn keycap(u: &mut Ui, x: f32, y: f32, key: &str, c: u32) -> f32 {
    let width = 25. + key.len() as f32 * 14.;
    u.rect(x, y - 17., width, 34., c, 0.89);
    u.spaced(x + width * 0.5, y, 21., key, 0, INK, 1., 0.5, 1.6);
    x + width + 16.
}
fn footer(s: &mut Session) {
    let u = &mut s.ui;
    let mouse = s.last_cursor * Vec2::new(1920., 1080.);
    let mut control = |x, w, key, label: &str| {
        let c = if input::on_footer(mouse, x, w) {
            GOLD
        } else {
            WHITE
        };
        let tx = keycap(u, x, 1003., key, c);
        u.spaced(tx, 1003., 18., label, 1, c, 0.93, 0., 1.);
    };
    if s.mode == Mode::Brief {
        control(LEFT, 175., "ESC", "BACK");
    } else {
        control(LEFT, 215., "ENTER", "SELECT");
    }
    if !s.menu_state.confirming {
        control(
            SOUND,
            235.,
            "M",
            if s.mute { "SOUND OFF" } else { "SOUND ON" },
        );
        control(
            EFFECTS,
            370.,
            "V",
            if s.flash {
                "FULL EFFECTS"
            } else {
                "REDUCED EFFECTS"
            },
        );
    }
}
fn options(s: &mut Session, opts: &[&str]) {
    let u = &mut s.ui;
    let list = rows(s.mode, s.menu_state.confirming);
    debug_assert_eq!(list.count, opts.len());
    let x = 134.;
    u.rect(
        x - 1.5,
        list.first,
        3.,
        list.gap * (list.count - 1) as f32,
        WHITE,
        0.47,
    );
    let progress = ease(s.frame.saturating_sub(s.menu_state.selection), 10.);
    for (i, label) in opts.iter().enumerate() {
        let y = list.y(i);
        let hot = i == s.choice;
        let alpha = if hot { 1. } else { 0.76 };
        if hot {
            shade(
                u,
                x + 24.,
                y - 27.,
                500. + progress * 70.,
                54.,
                0xb31728,
                0.68,
            );
            u.rect(x + 24., y - 27., 4., 54., RED, 1.);
            disc(
                u,
                x,
                y,
                19.,
                RED,
                0.12 + 0.09 * (s.age as f32 * 0.064).sin(),
            );
        }
        station(
            u,
            x,
            y,
            if hot { 13. } else { 7. },
            if hot { RED } else { 0xb7b9ba },
            hot,
        );
        let tx = if hot { 178. + 8. * progress } else { 176. };
        u.spaced(tx + 1., y + 2., 29., label, 1, INK, 0.93, 0., 1.8);
        u.spaced(tx, y, 29., label, 1, WHITE, alpha, 0., 1.8);
    }
}
fn title(s: &mut Session) {
    let daily = s.choice == 1;
    let idx = if daily {
        (s.day % 6) as usize
    } else {
        s.district as usize
    };
    let c = COLORS[idx];
    let u = &mut s.ui;
    shade(u, 0., 0., 970., 1080., 0x01040b, 0.36);
    shade(u, 0., 944., 1200., 136., INK, 0.61);
    let start = u.vertices.len();
    u.spaced(111., 161., 144., "LAST", 2, WHITE, 1., 0., 2.);
    u.spaced(110., 300., 144., "SERVICE", 2, WHITE, 1., 0., -2.);
    u.rect(120., 404., 115., 2., RED, 1.);
    u.spaced(257., 405., 34., "終電", 1, RED, 1., 0., 10.);
    u.rect(355., 404., 400., 2., RED, 1.);
    reveal(u, start, ease(s.age + 4, 29.), 15.);
    let start = u.vertices.len();
    u.spaced(
        121.,
        482.,
        19.,
        if daily { "DAILY LINE" } else { "START AT" },
        1,
        WHITE,
        0.85,
        0.,
        1.6,
    );
    let line = u.vertices.len();
    u.spaced(458., 482., 30., NAMES[idx], 0, c, 1., 0.5, 2.1);
    reveal(
        u,
        line,
        ease(s.frame.saturating_sub(s.menu_state.line), 10.),
        10.,
    );
    if !daily {
        for (x, dir) in [(297., -1.), (624., 1.)] {
            arrow(u, x, 482., dir, c, 1.);
        }
    }
    let mouse = s.last_cursor * Vec2::new(1920., 1080.);
    for k in 0..6 {
        let x = MARK_START + k as f32 * MARK_STEP;
        let hover =
            !daily && (x..x + MARK_STEP).contains(&mouse.x) && (435.0..533.).contains(&mouse.y);
        u.rect(
            x + 3.,
            if k == idx { 470. } else { 475. },
            9.,
            if k == idx { 24. } else { 14. },
            if k == idx { c } else { WHITE },
            if k == idx || hover { 1. } else { 0.38 },
        );
    }
    options(
        s,
        &["NEW RUN", "DAILY RUN", "HORDE RUN", "FIELD GUIDE", "QUIT"],
    );
    let u = &mut s.ui;
    let info = match s.choice {
        0 => "Six districts. Find your sister's train.".to_string(),
        1 => format!(
            "{}   /   Resets at midnight UTC.",
            if s.day.is_multiple_of(2) {
                "SWARM"
            } else {
                "RUNNERS"
            }
        ),
        2 => "21 infected. Press X to discharge.".to_string(),
        3 => "Controls, rescue routes and case files.".to_string(),
        _ => "Return to the desktop.".to_string(),
    };
    u.text(121., 921., 22., &info, 1, WHITE, 0.82, 0.);
    let best = match s.choice {
        1 => s.daily_best,
        2 => s.horde_best,
        _ => s.best,
    };
    if best > 0 && s.choice < 3 {
        let y = rows(Mode::Title, false).y(s.choice);
        u.spaced(
            745.,
            y,
            23.,
            &format!("BEST   {best:06}"),
            0,
            GOLD,
            1.,
            1.,
            2.,
        );
    }
    reveal(u, start, ease(s.age + 1, 21.), 9.);
}

fn report(s: &mut Session) {
    let g = &s.game;
    let u = &mut s.ui;
    let idx = g.map.id as usize;
    let c = COLORS[idx];
    let dead = s.mode == Mode::Death;
    let mode = if g.horde {
        "HORDE RUN"
    } else if s.daily {
        "DAILY RUN"
    } else {
        "NEW RUN"
    };
    let x = 1030.;
    let width = 768.;
    let y = if dead { 277. } else { 232. };
    u.spaced(
        x,
        y,
        23.,
        &format!("{mode}    /    NIGHT {:02}", g.night),
        0,
        WHITE,
        0.8,
        0.,
        2.7,
    );
    u.spaced(x - 3., y + 70., 56., NAMES[idx], 0, c, 1., 0., 2.);
    let stop = (g.night as usize - 1) % 6;
    u.rect(x + 12., y + 140., width - 24., 3., WHITE, 0.37);
    for (i, id) in g.itinerary.iter().enumerate() {
        let px = x + 12. + (width - 24.) * i as f32 / 5.;
        let col = if i <= stop {
            COLORS[*id as usize]
        } else {
            0x838992
        };
        station(
            u,
            px,
            y + 141.,
            if i == stop { 14. } else { 9. },
            col,
            i <= stop,
        );
    }
    let elapsed = g.elapsed as u32;
    let best = if g.horde {
        s.horde_best
    } else if s.daily {
        s.daily_best
    } else {
        s.best
    };
    let stats = [
        ("SCORE", format!("{:06}", g.score)),
        ("KILLS", g.kills.to_string()),
        (
            "RUN TIME",
            format!("{:02}:{:02}", elapsed / 60, elapsed % 60),
        ),
        ("TERMINALS", format!("{} / 3", g.powered())),
        (
            "RESCUE",
            match g.dispatch.saved {
                Some(0) => "MEDIC",
                Some(_) => "AMMO",
                None => {
                    if g.dispatch.active.is_some() {
                        "IN TRANSIT"
                    } else {
                        "--"
                    }
                }
            }
            .to_string(),
        ),
        if dead {
            ("BEST", format!("{best:06}"))
        } else {
            ("THREAT", format!("{:.1}", g.threat))
        },
    ];
    for (n, (key, value)) in stats.iter().enumerate() {
        let py = y + 213. + n as f32 * 57.;
        u.spaced(x, py, 21., key, 1, WHITE, 0.78, 0., 1.);
        u.spaced(x + width, py, 29., value, 0, WHITE, 1., 1., 2.);
        u.rect(x, py + 29., width, 1.5, WHITE, 0.17);
    }
    if !dead {
        let objective = if g.dispatch.active.is_some() {
            crate::dispatch::rule(g.map.id)
        } else {
            g.objective()
        };
        u.spaced(x, y + 570., 26., objective, 0, c, 1., 0., 1.9);
    }
}
fn pause(s: &mut Session) {
    let u = &mut s.ui;
    if s.menu_state.confirming {
        u.spaced(122., 181., 25., "運転見合せ", 1, RED, 1., 0., 6.);
        u.spaced(113., 286., 97., "END RUN?", 2, WHITE, 1., 0., -1.);
        u.text(
            121.,
            402.,
            25.,
            "Your score will be recorded.",
            1,
            WHITE,
            1.,
            0.,
        );
        u.text(
            121.,
            446.,
            25.,
            "You cannot resume this run.",
            1,
            WHITE,
            0.84,
            0.,
        );
        options(s, &["CANCEL", "END RUN"]);
    } else {
        u.spaced(122., 157., 25., "運転見合せ", 1, RED, 1., 0., 6.);
        u.spaced(113., 266., 105., "PAUSED", 2, WHITE, 1., 0., 1.);
        options(
            s,
            &[
                "RESUME",
                "FIELD GUIDE",
                "SIGNAL LOG",
                "MOUSE SPEED",
                "END RUN",
            ],
        );
        let u = &mut s.ui;
        let list = rows(Mode::Pause, false);
        keycap(
            u,
            567.,
            list.y(2),
            "C",
            if s.choice == 2 { GOLD } else { WHITE },
        );
        let y = list.y(3);
        let c = if s.choice == 3 { GOLD } else { WHITE };
        arrow(u, 511., y, -1., c, if s.sen <= 0.301 { 0.24 } else { 1. });
        arrow(u, 655., y, 1., c, if s.sen >= 2.499 { 0.24 } else { 1. });
        u.spaced(583., y, 30., &format!("{:.1}", s.sen), 0, c, 1., 0.5, 1.5);
        u.text(
            121.,
            852.,
            22.,
            match s.choice {
                1 => "Review controls and local threats.",
                2 => "Read the signals received on this run.",
                3 => "Use A / D or the arrows to adjust sensitivity.",
                4 => "Record your score and return to the title.",
                _ => "Press Esc to return to the district.",
            },
            1,
            WHITE,
            0.81,
            0.,
        );
    }
    report(s);
}
fn death(s: &mut Session) {
    let u = &mut s.ui;
    u.spaced(122., 268., 24., "SERVICE SUSPENDED", 1, RED, 1., 0., 4.);
    u.spaced(111., 384., 107., "YOU DIED", 2, WHITE, 1., 0., -2.);
    let start = u.vertices.len();
    options(s, &["RETRY", "TITLE"]);
    let first = if s.daily {
        (s.day % 6) as usize
    } else {
        s.district as usize
    };
    let u = &mut s.ui;
    let hint = if s.choice == 0 {
        format!("RESTART    /    {}", NAMES[first])
    } else {
        "RETURN TO TITLE".to_string()
    };
    u.spaced(121., 801., 23., &hint, 0, WHITE, 0.85, 0., 2.);
    reveal(u, start, ease(s.age.saturating_sub(19), 16.), 10.);
    report(s);
}

fn upgrade(s: &mut Session) {
    let g = &s.game;
    let u = &mut s.ui;
    let id = g.map.id as usize;
    u.spaced(
        122.,
        126.,
        23.,
        &format!("NIGHT {:02}   /   {} CLEARED", g.night, NAMES[id]),
        1,
        COLORS[id],
        1.,
        0.,
        2.,
    );
    u.spaced(113., 233., 90., "NEXT DEPARTURE", 2, WHITE, 1., 0., -1.5);
    u.text(
        122.,
        320.,
        24.,
        "Choose one upgrade to keep for the rest of this run.",
        1,
        WHITE,
        0.91,
        0.,
    );
    u.spaced(
        1798.,
        143.,
        26.,
        &format!("{:06} PTS", g.score),
        0,
        WHITE,
        1.,
        1.,
        2.,
    );
    u.spaced(
        1798.,
        191.,
        24.,
        &format!("{} KILLS", g.kills),
        0,
        WHITE,
        0.76,
        1.,
        2.,
    );
    let list = rows(Mode::Upgrade, false);
    for (n, p) in g.choices.iter().enumerate() {
        let y = list.y(n);
        let hot = n == s.choice;
        let c = if hot { GOLD } else { WHITE };
        let a = if hot { 1. } else { 0.77 };
        u.rect(LEFT, y - 63., 1680., 126., WHITE, 0.045);
        if hot {
            let width = 1310. + 370. * ease(s.frame.saturating_sub(s.menu_state.selection), 12.);
            shade(u, LEFT, y - 63., width, 126., 0x99192e, 0.67);
            u.rect(LEFT, y - 63., 6., 126., RED, 1.);
            arrow(u, 1745., y, 1., GOLD, 1.);
        }
        keycap(u, 171., y, &(n + 1).to_string(), c);
        u.spaced(266., y, 43., p.name, 0, WHITE, a, 0., 2.);
        u.spaced(735., y, 24., p.desc, 1, c, a, 0., 0.9);
    }
    let slot = g.night as usize % 6;
    if slot > 0 {
        let next = g.itinerary[slot] as usize;
        u.spaced(
            122.,
            885.,
            24.,
            &format!("NEXT STOP    /    {}", NAMES[next]),
            0,
            COLORS[next],
            1.,
            0.,
            2.,
        );
        u.spaced(
            1798.,
            885.,
            23.,
            &format!("RESCUE    /    {}", crate::dispatch::rule(next as u8)),
            0,
            WHITE,
            0.78,
            1.,
            2.,
        );
    } else {
        u.spaced(
            122.,
            885.,
            24.,
            "SIX STOPS CLEARED    /    NEW ROUTE",
            0,
            GOLD,
            1.,
            0.,
            2.,
        );
    }
}
pub fn draw(s: &mut Session) {
    let t = s.age as f32 / 60.;
    let m = s.mode;
    let g = &s.game;
    let u = &mut s.ui;
    if m == Mode::Brief && s.archive.open {
        s.archive.ui(u);
        return;
    }
    if m == Mode::Play {
        return;
    }
    if m == Mode::Film {
        if (53.0..57.8).contains(&t) {
            let q = t - 53.;
            let a = ((4.44 - q) * 1.65).clamp(0., 1.);
            u.spaced(
                960.,
                467.,
                189. + q * 1.35,
                "LAST SERVICE",
                2,
                0xede5d6,
                a,
                0.5,
                6.,
            );
            u.spaced(960., 643., 52., "終電", 1, 0xc53229, a, 0.5, 16.);
            u.spaced(
                960.,
                905.,
                23.,
                "MADE WITH SAPPHIRE",
                1,
                0xc2b6a8,
                a * ((q - 0.68) * 1.42).clamp(0., 1.),
                0.5,
                7.,
            );
            for vertex in &mut u.vertices {
                vertex.pos[0] *= 0.74;
            }
        }
        return;
    }
    if matches!(m, Mode::Intro | Mode::Boss | Mode::Depart) {
        u.rect(0., 0., 1920., 92., 0, 1.);
        u.rect(0., 988., 1920., 92., 0, 1.);
        u.spaced(1828., 1031., 20., "SPACE   SKIP", 1, WHITE, 0.65, 1., 1.);
        if m == Mode::Boss
            && let Some(e) = g.boss()
        {
            let a = ((t - 0.10) * 4.).min((1.70 - t) * 5.).clamp(0., 1.);
            let c = crate::district::COLORS[g.map.id as usize];
            u.spaced(
                103.,
                806.,
                21.,
                crate::district::NAMES[g.map.id as usize],
                1,
                c,
                a,
                0.,
                4.,
            );
            u.rect(104., 838., 78., 4., c, a);
            u.spaced(
                99.,
                899.,
                75.,
                crate::game::boss_name(e.kind),
                0,
                WHITE,
                a,
                0.,
                3.,
            );
        }
        return;
    }
    if m != Mode::Title {
        let opacity = match m {
            Mode::Brief => 0.945,
            Mode::Upgrade => 0.945,
            Mode::Pause => 0.905,
            _ => 0.77,
        };
        u.rect(0., 0., 1920., 1080., INK, opacity);
        if matches!(m, Mode::Pause | Mode::Death) {
            shade(u, 0., 0., 1040., 1080., INK, 0.84);
            if m == Mode::Death {
                shade(u, 0., 0., 1080., 1080., 0x650713, 0.35);
            }
        }
        u.rect(LEFT, 941., 1680., 2., WHITE, 0.2);
    }
    let start = u.vertices.len();
    match m {
        Mode::Title => title(s),
        Mode::Pause => pause(s),
        Mode::Death => death(s),
        Mode::Upgrade => upgrade(s),
        Mode::Brief => guide::draw(s),
        _ => return,
    }
    footer(s);
    if m != Mode::Title {
        reveal(
            &mut s.ui,
            start,
            ease(s.age + 2, if m == Mode::Death { 30. } else { 13. }),
            12.,
        );
    }
}
