//! Rin's field book. The train's route is shuffled, but the sisters' story
//! follows the nights. Each entry keeps the two contacts and the crew that answered.
use crate::{
    Game, Mode, Phase, Ui,
    district::{COLORS, NAMES},
};

const INK: u32 = 0x070912;
const PAPER: u32 = 0xfff8e9;
const GOLD: u32 = 0xffc577;
const VERMILION: u32 = 0xff4351;
const MINT: u32 = 0x95efdd;
const RIN: &str = "RIN";
const NAO: &str = "NAO";

mod script;
use script::{INTRO, NIGHTS, SPEAKERS, sighting};

#[derive(Clone, Debug, PartialEq)]
struct Stop {
    district: u8,
    contacts: [u8; 2],
    // Crew and one-based bypass number.
    rescue: Option<(usize, usize)>,
}

#[derive(Default, Clone, Debug)]
pub struct Story {
    stops: Vec<Stop>,
    page: usize,
    received: usize,
    arrival: f32,
}

pub fn reset(g: &mut Game) {
    let s = &mut g.story;
    s.page = g.night.saturating_sub(1) as usize;
    s.stops.truncate(s.page);
    s.stops.push(Stop {
        district: g.map.id,
        contacts: crate::encounters::contact_roster(g.map.seed, g.map.id),
        rescue: None,
    });
    s.received = 0;
    s.arrival = 0.;
}

pub fn turn_page(g: &mut Game, direction: i32) {
    let s = &mut g.story;
    s.page = (s.page as i32 + direction).rem_euclid(s.stops.len().max(1) as i32) as usize;
}

pub fn tick(g: &mut Game) {
    let powered = g.powered();
    if powered > g.story.received {
        g.story.received = powered;
        if let Some(stop) = g.story.stops.last_mut()
            && let Some(team) = g.dispatch.saved
            && stop.rescue.is_none()
        {
            stop.rescue = Some((team, powered));
        }
        // The boss shot advances the scene clock, but not the combat clock.
        g.story.arrival = g.elapsed;
    }
}

type Lines = [&'static str; 2];
struct Chapter {
    title: &'static str,
    journal: Lines,
    // The middle signal is local to the district.
    signals: Lines,
    departure: &'static [&'static str],
}

const GUARDIANS: [&str; 6] = [
    "The Brute pounds the platform. The shock runs along the rails.",
    "Undertow drags the tide up both sides of the quay.",
    "The Widow drops through a shower of petals.",
    "The Director sweeps the ward with a second beam.",
    "Furnace leaves a strip of burning oil behind each charge.",
    "The Ringmaster spins the seats. One always goes by empty.",
];

// After the hospital train, the sisters run a relief shuttle. Each stop
// stands alone so any district can start or finish a relief circuit.
const RELIEF: [Chapter; 6] = [
    Chapter {
        title: "Lost property",
        journal: [
            "Lost property has a steel shutter and a tap in the back.",
            "The station master has been sleeping there with his dog.",
        ],
        signals: [
            "Two passengers under the concourse.",
            "One needs a bowl of water.",
        ],
        departure: &[
            "The station master offers to pay two fares.",
            "His dog gets the warmest seat for free.",
        ],
    },
    Chapter {
        title: "Low tide",
        journal: [
            "A tug crew has painted a departure time on the hull.",
            "They put it a little later every morning.",
        ],
        signals: [
            "Twelve deckhands at the east pier.",
            "They've brought the ship's bell.",
        ],
        departure: &[
            "The crew lash the bell to the rear step.",
            "At the bend it rings for the empty harbour.",
        ],
    },
    Chapter {
        title: "Visiting hours",
        journal: [
            "The temple kitchen has fed the hillside since the first night.",
            "This morning the last bag of rice ran out.",
        ],
        signals: [
            "The cooks are coming down the steps.",
            "Save them the carriage with tables.",
        ],
        departure: &[
            "The cooks sit down at a table.",
            "For once, somebody else brings them supper.",
        ],
    },
    Chapter {
        title: "Night staff",
        journal: [
            "The laundry crew slept below the isolation ward.",
            "Nobody had put their names on the hospital list.",
        ],
        signals: [
            "Six laundry workers at the service lift.",
            "They've got the clean sheets with them.",
        ],
        departure: &[
            "We string a sheet across the aisle.",
            "In ten minutes everyone behind it is asleep.",
        ],
    },
    Chapter {
        title: "Shift change",
        journal: [
            "A line of welders' masks hangs on the factory gate.",
            "Each day they turn one round to show they're alive.",
        ],
        signals: [
            "I counted nine masks this morning.",
            "Nine aboard. Close the doors.",
        ],
        departure: &[
            "The welders fix the latch on our window.",
            "Tonight the wind stays outside.",
        ],
    },
    Chapter {
        title: "The birthday party",
        journal: [
            "A birthday party took shelter in the arcade photo booth.",
            "The strip they left on the steps shows seven raised hands.",
        ],
        signals: [
            "Seven under the wheel. All waving.",
            "Rin, do we have any candles?",
        ],
        departure: &[
            "We stick a penlight in a bun.",
            "When she blows, Nao clicks it off.",
        ],
    },
];

fn chapter(index: usize, district: usize) -> &'static Chapter {
    NIGHTS.get(index).unwrap_or(&RELIEF[district])
}

fn signal(index: usize, stop: &Stop, terminal: usize) -> (&'static str, &'static str) {
    let chapter = chapter(index, stop.district as usize);
    match terminal {
        0 => (if index == 0 { RIN } else { NAO }, chapter.signals[0]),
        1 => match stop.rescue {
            Some((0, 2)) => ("MEDIC", "The fever's down. We've bridged your terminal."),
            Some((_, 2)) => ("AMMO", "We're holding the stairs. Sending power now."),
            _ => (RIN, sighting(stop.contacts[1])),
        },
        _ => (NAO, chapter.signals[1]),
    }
}

fn outcome(g: &Game) -> String {
    let rescued = g
        .story
        .stops
        .iter()
        .take(6)
        .filter(|stop| stop.rescue.is_some())
        .count();
    format!("40 PATIENTS EVACUATED    /    {rescued} OF 6 CREWS SAFE")
}

fn dialogue(index: usize, beat: usize) -> &'static str {
    SPEAKERS
        .get(index)
        .and_then(|s| s.get(beat))
        .copied()
        .unwrap_or(RIN)
}

fn fade(age: f32, start: f32, end: f32) -> f32 {
    ((age - start) * 5.).min((end - age) * 5.).clamp(0., 1.)
}

fn departure(g: &Game, index: usize, beat: usize, c: &Chapter) -> &'static str {
    // The log reconstructs each exchange using the crew saved on that run.
    let team = g.story.stops.get(index).and_then(|s| s.rescue).map(|r| r.0);
    match (index, beat, team) {
        (1, 0, Some(0)) => "The medics swept the platform, Dad.",
        (1, 0, Some(_)) => "Your guards checked the platform, Dad.",
        (2, 1, Some(0)) => "The medics say he still knows your name.",
        (2, 1, Some(_)) => "Your guards chained the door. He's bending it.",
        (3, 0, Some(0)) => "The nurse asked him to knock if he knew me.",
        (3, 0, Some(_)) => "Your guards heard him knock first.",
        (4, 0, Some(0)) => "The medics say one bite seals the gate.",
        (4, 0, Some(_)) => "Your guards can't get him past quarantine.",
        (5, 3, _) => {
            let mut crews = [0; 2];
            for (team, _) in g.story.stops.iter().take(6).filter_map(|s| s.rescue) {
                crews[team] += 1;
            }
            match crews {
                [a, b] if a + b == 6 => "At dawn all six crews walk the platform twice.",
                [0, 0] => c.departure[beat],
                [0, _] => "At dawn the guards walk the platform twice.",
                [_, 0] => "At dawn the medics walk the platform twice.",
                _ => "At dawn we all walk the platform twice.",
            }
        }
        _ => c.departure[beat],
    }
}

fn caption(g: &Game, mode: Mode, t: f32) -> (&'static str, &'static str, f32) {
    let n = g.night as usize - 1;
    let c = chapter(n, g.map.id as usize);
    let end = duration(mode, g) as f32 / 60.;
    let intro = mode == Mode::Intro;
    if intro {
        let times = [0.18, 3., 6., 9.2, end];
        let i = times[1..4].partition_point(|&x| x <= t);
        let (name, line) = INTRO[i];
        (name, line, fade(t, times[i], times[i + 1]))
    } else {
        let count = c.departure.len();
        let span = (end - 0.1) / count as f32;
        let i = (((t - 0.1) / span) as usize).min(count - 1);
        let start = 0.1 + i as f32 * span;
        (
            dialogue(n, i),
            departure(g, n, i, c),
            fade(t, start, start + span),
        )
    }
}

fn cinematic(ui: &mut Ui, g: &Game, mode: Mode, t: f32) {
    let n = g.night as usize - 1;
    let district = g.map.id as usize;
    let c = chapter(n, district);
    let end = duration(mode, g) as f32 / 60.;
    let intro = mode == Mode::Intro;
    let a = fade(t, 0., end);
    let location = if intro {
        format!("23:59    /    {}    /    EVACUATION ORDER", NAMES[district])
    } else {
        format!(
            "NIGHT {:02}    /    {}    /    {}",
            n + 1,
            NAMES[district],
            c.title.to_ascii_uppercase()
        )
    };
    ui.rect(93., 45., 34., 3., VERMILION, a);
    ui.spaced(149., 45., 21., &location, 1, PAPER, a, 0., 2.6);
    if !intro && let Some((team, _)) = g.story.stops.get(n).and_then(|p| p.rescue) {
        ui.spaced(
            1828.,
            45.,
            21.,
            if team == 0 {
                "MEDIC CREW SAFE"
            } else {
                "AMMO CREW SAFE"
            },
            1,
            MINT,
            a,
            1.,
            2.,
        );
    }
    let (sender, line, a) = caption(g, mode, t);
    for i in 0..38 {
        let f = i as f32 / 38.;
        ui.rect(0., 722. + 7. * i as f32, 1920., 7., INK, 0.96 * f);
    }
    let color = match sender {
        RIN => GOLD,
        NAO => MINT,
        "DAD" => 0xffab96,
        _ => VERMILION,
    };
    ui.spaced(960., 851., 23., sender, 1, color, a, 0.5, 5.);
    ui.text(960., 916., 43., line, 1, INK, a, 0.5);
    ui.text(960., 913., 43., line, 1, PAPER, a, 0.5);
    if intro && t > 9.2 {
        ui.spaced(
            100.,
            1031.,
            21.,
            "BYPASS THREE TERMINALS IN EACH DISTRICT",
            1,
            GOLD,
            a,
            0.,
            2.,
        );
    } else if !intro && n == 5 && t >= 10.4 {
        ui.spaced(100., 1031., 22., &outcome(g), 1, MINT, a, 0., 2.);
    }
}

fn receipt(ui: &mut Ui, g: &Game, t: f32) {
    if g.story.received == 0 {
        return;
    }
    let a = fade(g.elapsed - g.story.arrival, 0., 4.1);
    if a <= 0. {
        return;
    }
    let (sender, line) = signal(
        g.night as usize - 1,
        g.story.stops.last().unwrap(),
        g.story.received - 1,
    );
    let color = if sender == RIN { GOLD } else { MINT };
    let w = 146. + line.len() as f32 * (0.49 * 28.);
    let x = 960. - 0.5 * w;
    ui.rect(x, 225., w, 53., INK, 0.83 * a);
    ui.rect(x, 225., 4., 53., color, a * (0.8 + 0.2 * (t * 6.).cos()));
    ui.spaced(x + 22., 251., 22., sender, 1, color, a, 0., 2.);
    ui.text(x + 123., 251., 28., line, 0, PAPER, a, 0.);
}

pub fn draw(ui: &mut Ui, g: &Game, mode: Mode, t: f32, age: f32) {
    match mode {
        Mode::Intro | Mode::Depart => cinematic(ui, g, mode, age),
        Mode::Play => receipt(ui, g, t),
        _ => {}
    }
}

// Each page reconstructs just the signals already received. A skipped
// cinematic is still readable after the train leaves.
pub fn log(ui: &mut Ui, g: &Game) {
    let index = g.story.page;
    let Some(stop) = g.story.stops.get(index) else {
        return;
    };
    let district = stop.district as usize;
    let c = chapter(index, district);
    let current = index + 1 == g.night as usize;
    let cleared = !current || g.phase == Phase::Upgrade;
    let color = COLORS[district];
    ui.rect(0., 0., 1920., 1080., INK, 1.);
    ui.spaced(
        109.,
        84.,
        19.,
        "RAIL RESCUE    /    RIN AKIYAMA",
        1,
        GOLD,
        1.,
        0.,
        2.,
    );
    ui.text(102., 165., 59., "SIGNAL LOG", 2, PAPER, 1., 0.);
    ui.rect(574., 72., 2., 846., PAPER, 0.16);
    let start = index / 6 * 6;
    let route = if start == 0 {
        "HOSPITAL TRAIN".to_owned()
    } else {
        format!("RELIEF LINE {:02}", start / 6)
    };
    ui.spaced(109., 291., 23., &route, 1, MINT, 1., 0., 3.);
    ui.rect(122., 386., 2., 455., PAPER, 0.25);
    for i in 0..6 {
        let row = start + i;
        let y = 386. + 91. * i as f32;
        let hot = row == index;
        let (name, col) = match g.story.stops.get(row) {
            Some(d) => (NAMES[d.district as usize], COLORS[d.district as usize]),
            None => ("", PAPER),
        };
        let alpha = if hot {
            1.
        } else if name.is_empty() {
            0.28
        } else {
            0.65
        };
        if hot {
            ui.rect(108., y - 15., 30., 30., col, 0.28);
        }
        ui.rect(116., y - 7., 14., 14., col, alpha);
        ui.text(164., y, 30., &format!("{:02}", row + 1), 0, col, alpha, 0.);
        ui.spaced(238., y, 26., name, 0, PAPER, alpha, 0., 1.);
    }

    let x = 650.;
    let heading = format!("NIGHT {:02}    /    {}", index + 1, NAMES[district]);
    ui.spaced(x, 84., 22., &heading, 1, color, 1., 0., 3.);
    ui.text(
        x - 3.,
        162.,
        57.,
        &c.title.to_ascii_uppercase(),
        2,
        PAPER,
        1.,
        0.,
    );
    let mut y = 241.;
    if index == 0 {
        for (sender, line) in INTRO {
            ui.text(
                x,
                y,
                22.,
                &format!("{sender}    {line}"),
                1,
                PAPER,
                0.86,
                0.,
            );
            y += 29.;
        }
    }
    for line in c.journal {
        ui.text(x, y, 26., line, 1, PAPER, 1., 0.);
        y += 37.;
    }
    y += 28.;
    ui.spaced(
        x,
        y,
        21.,
        "TRACK SIGNALS    /    FIELD NOTES",
        1,
        MINT,
        1.,
        0.,
        3.,
    );
    let entry = |ui: &mut Ui, y, (name, line): (&str, &str)| {
        let color = if name == RIN { GOLD } else { MINT };
        ui.spaced(x, y, 21., name, 1, color, 1., 0., 2.);
        ui.text(x + 116., y, 26., line, 1, PAPER, 1., 0.);
    };
    for i in 0..3 {
        y += 42.;
        if current && i >= g.story.received {
            ui.text(
                x,
                y,
                23.,
                &format!("BYPASS 0{}    /    OFFLINE", i + 1),
                0,
                PAPER,
                0.48,
                0.,
            );
        } else {
            entry(ui, y, signal(index, stop, i));
            if i == 0 || (i == 1 && stop.rescue.is_some_and(|(_, b)| b == 2)) {
                y += 42.;
                entry(ui, y, (RIN, sighting(stop.contacts[i])));
            }
        }
    }
    y += 53.;
    ui.spaced(x, y, 21., "STATION GATE", 1, GOLD, 1., 0., 3.);
    if !current || g.story.received >= 3 {
        ui.text(x, y + 43., 25., GUARDIANS[district], 1, PAPER, 1., 0.);
    } else {
        ui.text(
            x,
            y + 43.,
            25.,
            "Restore all three bypasses to cut the tower feed.",
            1,
            PAPER,
            0.8,
            0.,
        );
    }
    if cleared {
        for i in 0..c.departure.len() {
            entry(
                ui,
                y + 95. + i as f32 * 36.,
                (dialogue(index, i), departure(g, index, i, c)),
            );
        }
        if index == 5 {
            ui.spaced(x, y + 251., 21., &outcome(g), 1, MINT, 1., 0., 2.);
        }
    } else if g.phase == Phase::Exit {
        ui.text(
            x,
            y + 109.,
            27.,
            "Gate open. Board the train.",
            1,
            MINT,
            1.,
            0.,
        );
    }
    ui.rect(108., 951., 1704., 2., PAPER, 0.22);
    if let Some((team, bypass)) = stop.rescue {
        let team = if team == 0 { "MEDIC" } else { "AMMO" };
        ui.spaced(
            110.,
            899.,
            20.,
            &format!("{team} CREW    /    BYPASS 0{bypass}"),
            1,
            MINT,
            1.,
            0.,
            1.,
        );
    }
    if g.story.stops.len() > 1 {
        for (x, label) in [(108., "A   PREV"), (303., "D   NEXT")] {
            ui.rect(x, 970., 179., 70., GOLD, 0.09);
            ui.spaced(x + 89., 1003., 22., label, 1, GOLD, 1., 0.5, 2.);
        }
    }
    ui.rect(1640., 970., 172., 70., PAPER, 0.09);
    ui.spaced(1726., 1003., 22., "C   BACK", 1, PAPER, 1., 0.5, 2.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_keep_the_set_and_captions_in_frame() {
        let mut game = Game::new(379);
        let mut mesh = crate::Mesh::default();
        let mut ui = Ui::default();
        for n in 0..=7 {
            let mode = if n == 0 { Mode::Intro } else { Mode::Depart };
            game.night = n.max(1);
            for frame in (30..duration(mode, &game)).step_by(90) {
                let t = frame as f32 / 60.;
                let camera = shot(mode, &game, t, 16. / 9.);
                assert!(camera.focus > 0. && camera.focus.is_finite());
                stage(&mut mesh, &camera.cam, mode, &game, t);
                let vp = camera.cam.proj * camera.cam.view;
                assert!(
                    mesh.vertices.iter().any(|vertex| {
                        let p = vp.project_point3(crate::Vec3::from_array(vertex.pos));
                        p.x.abs() < 0.95 && p.y.abs() < 0.82 && (0.0..1.0).contains(&p.z)
                    }),
                    "night {n}, time {t}"
                );
                ui.vertices.clear();
                draw(&mut ui, &game, mode, t, t);
                assert!(
                    ui.vertices
                        .iter()
                        .all(|v| v.pos.iter().all(|f| f.abs() <= 1.))
                );
            }
        }
    }

    #[test]
    fn field_notes_match_both_terminal_visitors_in_every_district() {
        for seed in [379, 727, 1995, 4103] {
            for district in 0..6 {
                let mut g = Game::at(seed, district, false);
                g.enemies.clear();
                for n in 0..2 {
                    g.kiosks[n].progress = 1.;
                    assert!(g.featured_encounter());
                    let kind = g.enemies[n].kind;
                    assert_eq!(kind, g.story.stops[0].contacts[n]);
                    assert_ne!(sighting(kind), sighting(255));
                }
            }
        }
    }

    #[test]
    fn rescue_persists_past_the_stop_and_changes_the_last_line() {
        for team in 0..2 {
            let mut g = Game::new(379);
            g.dispatch.saved = Some(team);
            g.kiosks[0].progress = 1.;
            g.kiosks[1].progress = 1.;
            tick(&mut g);
            g.kiosks[2].progress = 1.;
            tick(&mut g);
            g.phase = Phase::Upgrade;
            g.choose(0);
            assert_eq!(g.story.stops[0].rescue, Some((team, 2)));
            assert_eq!(g.story.stops[1].rescue, None);
            assert_eq!(signal(0, &g.story.stops[0], 1).0, ["MEDIC", "AMMO"][team]);
            assert!(outcome(&g).contains("1 OF 6"));
            assert!(departure(&g, 5, 3, &NIGHTS[5]).contains(["medics", "guards"][team]));
        }
    }

    #[test]
    fn track_signals_follow_completed_bypasses() {
        let mut g = Game::new(622);
        let mut ui = Ui::default();
        for n in 0..=3 {
            if n > 0 {
                g.kiosks[3 - n].progress = 1.;
            }
            tick(&mut g);
            assert_eq!(n, g.story.received);
            g.elapsed += 0.5;
            g.time += 2.;
            tick(&mut g);
            draw(&mut ui, &g, Mode::Play, g.time, 0.);
            assert_eq!(ui.vertices.is_empty(), n == 0);
            ui.vertices.clear();
            g.elapsed += 4.;
            tick(&mut g);
            draw(&mut ui, &g, Mode::Play, g.time, 0.);
            assert!(ui.vertices.is_empty());
        }
    }

    #[test]
    fn shuffled_routes_keep_their_history_and_end_once() {
        let mut g = Game::at(227, 4, false);
        let mut ui = Ui::default();
        let mut stops = vec![];
        for i in 0..12 {
            let d = g.map.id as usize;
            stops.push(g.map.id);
            assert_eq!(
                g.story.stops.iter().map(|s| s.district).collect::<Vec<_>>(),
                stops
            );
            assert_eq!(g.story.page, i);
            assert_eq!(g.story.received, 0);
            assert_eq!(chapter(i, d).title == "The final gate", i == 5);
            g.phase = Phase::Upgrade;
            for age in [0.6, 2.4, 7.8] {
                draw(&mut ui, &g, Mode::Depart, g.time, age);
                assert!(!ui.vertices.is_empty());
                ui.vertices.clear();
            }
            g.choose(0);
        }
        turn_page(&mut g, 1);
        assert_eq!(g.story.page, 0);
        for _ in 0..=12 {
            log(&mut ui, &g);
            assert!(
                ui.vertices
                    .iter()
                    .all(|v| v.pos.iter().all(|f| f.abs() <= 1.))
            );
            ui.vertices.clear();
            turn_page(&mut g, -1);
        }
        assert_eq!(g.story.page, 0);
    }
}

mod stage;
pub use stage::{indoors, shot, stage};

pub fn duration(mode: Mode, g: &Game) -> u32 {
    match mode {
        Mode::Intro => 720,
        Mode::Depart => match g.night {
            6 => 840,
            1..=5 => 630,
            _ => 420,
        },
        _ => 103,
    }
}

pub fn select_page(g: &mut Game, row: usize) {
    let s = &mut g.story;
    let page = s.page / 6 * 6 + row;
    if row < 6 && page < s.stops.len() {
        s.page = page;
    }
}
