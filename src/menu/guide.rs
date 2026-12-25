use super::*;

pub(super) const GUIDE: [(&str, &str); 8] = [
    ("1", "CONTROLS"),
    ("2", "INFECTED"),
    ("3", "ARSENAL"),
    ("4", "ELITES"),
    ("5", "BOSSES"),
    ("7", "HUNTERS"),
    ("8", "RESCUE"),
    ("9", "VISITORS"),
];
pub(super) const TAB_START: f32 = LEFT;
pub(super) const TAB_WIDTH: f32 = 1680. / GUIDE.len() as f32;

// Archive index order is stable across captures. Each row links the
// tactical advice to the corresponding portrait and turntable.
pub(super) fn cases(page: usize) -> &'static [usize] {
    match page {
        1 => &[0, 1, 3, 4, 9, 13, 19, 20, 6, 5, 10, 8, 11, 7, 12, 21],
        3 => &[22, 23, 24],
        4 => &[2, 14, 15, 16, 17, 18],
        5 => &[38, 46, 47, 42, 36, 43, 40, 41, 45, 37, 44, 39],
        7 => &[48, 56, 49, 53, 55, 50, 52, 54, 51, 57],
        _ => &[],
    }
}

fn case_bounds(page: usize, i: usize) -> (f32, f32, f32, f32) {
    let col = (i % 2) as f32;
    let row = (i / 2) as f32;
    match page {
        1 => (
            112. + (i / 8) as f32 * 862.,
            239. + (i % 8) as f32 * 84.,
            828.,
            80.,
        ),
        3 => (112., 230. + i as f32 * 174., 1680., 164.),
        4 => (112. + col * 855., 246. + row * 217., 833., 193.),
        5 => (384. + col * 710., 368. + row * 95., 701., 88.),
        7 => (112. + col * 856., 307. + row * 126., 824., 116.),
        _ => unreachable!(),
    }
}

pub(super) fn case_hit(page: usize, mouse: Vec2) -> Option<usize> {
    (0..cases(page).len()).find(|&i| {
        let (x, y, w, h) = case_bounds(page, i);
        (x..x + w).contains(&mouse.x) && (y..y + h).contains(&mouse.y)
    })
}

pub(super) fn draw(s: &mut Session) {
    let page = s.guide_page;
    let mouse = s.last_cursor * Vec2::new(1920., 1080.);
    let hover = input::tab_hit(mouse);
    let u = &mut s.ui;
    u.spaced(114., 88., 68., "FIELD GUIDE", 2, WHITE, 1., 0., 0.);
    u.spaced(
        1798.,
        89.,
        22.,
        "A / D    CHANGE PAGE",
        0,
        WHITE,
        0.85,
        1.,
        2.,
    );
    u.rect(LEFT, 214., 1680., 2., WHITE, 0.28);
    for (i, (key, name)) in GUIDE.iter().enumerate() {
        let x = TAB_START + i as f32 * TAB_WIDTH;
        let active = i == page;
        let color = if active { GOLD } else { WHITE };
        let alpha = if active || hover == Some(i) { 1. } else { 0.7 };
        if active || hover == Some(i) {
            u.rect(
                x,
                146.,
                TAB_WIDTH,
                68.,
                color,
                if active { 0.1 } else { 0.05 },
            );
            u.rect(x, 212., TAB_WIDTH, 4., color, alpha);
        }
        u.spaced(
            x + TAB_WIDTH * 0.5,
            180.,
            26.,
            &format!("{key}   {name}"),
            0,
            color,
            alpha,
            0.5,
            1.8,
        );
    }
    let start = u.vertices.len();
    if !cases(page).is_empty() {
        u.spaced(
            1050.,
            89.,
            22.,
            "W / S    SELECT     ENTER    INSPECT",
            0,
            WHITE,
            0.85,
            0.5,
            2.,
        );
        if s.choice > 0 {
            let (x, y, w, h) = case_bounds(page, s.choice - 1);
            shade(u, x, y, w, h, GOLD, 0.11);
            u.rect(x - 4., y, 4., h, GOLD, 1.);
            arrow(u, x + w - 22., y + h * 0.5, 1., GOLD, 1.);
        }
    }
    match page {
        0 => controls(u),
        1 => infected_guide(u),
        2 => arsenal(u),
        3 => elite_guide(u),
        4 => boss_guide(u),
        5 => hunters(u),
        6 => rescue(u),
        _ => visitors(u),
    }
    reveal(
        u,
        start,
        ease(s.frame.saturating_sub(s.menu_state.tab), 9.),
        12.,
    );
    let hot = mouse.x > 1190. && (955.0..1050.).contains(&mouse.y);
    let c = if hot { WHITE } else { GOLD };
    u.rect(1354., 966., 446., 73., c, if hot { 0.19 } else { 0.10 });
    u.rect(1354., 966., 4., 73., c, 1.);
    keycap(u, 1390., 1002., "6", c);
    u.spaced(1460., 1002., 21., "VIEW CASE FILES", 1, c, 1., 0., 1.4);
    arrow(u, 1761., 1002., 1., c, 1.);
}

fn controls(u: &mut Ui) {
    for (j, (key, action)) in [
        ("W A S D", "Move"),
        ("MOUSE", "Look"),
        ("LMB  /  F", "Fire"),
        ("RMB  /  E", "Aim"),
        ("C", "Switch between first and third person"),
        ("SPACE", "Jump or hold to climb"),
        ("SHIFT", "Dodge or air dash"),
        ("TAB", "Hold for district map"),
        ("1 - 6", "Select weapon"),
        ("Q", "Cycle weapons"),
        ("R", "Reload"),
        ("X", "Discharge at full power"),
        ("ESC", "Pause"),
        ("C", "Signal Log while paused"),
        ("V", "Hide gore FX, reduce scares and flashes"),
    ]
    .iter()
    .enumerate()
    {
        let y = 264. + j as f32 * 44.;
        u.spaced(126., y, 24., key, 0, GOLD, 1., 0., 1.7);
        u.text(298., y, 23., action, 1, WHITE, 0.97, 0.);
    }
    u.rect(845., 249., 2., 656., WHITE, 0.15);
    for (j, (heading, lines)) in [
        (
            "01    ACTIVATE A TERMINAL",
            [
                "Stand beside a gold terminal until its alarm sounds.",
                "Climb a wall or use a cyan pad to reach the roof.",
                "Return after each fight to finish charging.",
            ],
        ),
        (
            "02    DEFEND THE LINE",
            [
                "First, kill three infected while within 14 m.",
                "Next, kill the marked Hound. Last, kill the elite.",
                "Skip fights with hunts (7) and rescues (8).",
            ],
        ),
        (
            "03    CATCH THE TRAIN",
            [
                "All three terminals online? Take down the boss.",
                "Aim for the core. Dodge at impact to slow time.",
                "Follow the exit marker and choose an upgrade.",
            ],
        ),
    ]
    .iter()
    .enumerate()
    {
        let y = 271. + j as f32 * 224.;
        u.spaced(912., y, 32., heading, 0, GOLD, 1., 0., 2.);
        for (i, line) in lines.iter().enumerate() {
            u.text(912., y + 48. + i as f32 * 40., 24., line, 1, WHITE, 1., 0.);
        }
    }
}
fn infected_guide(u: &mut Ui) {
    for (i, (name, info)) in [
        ("WALKER", "A leg shot slows its approach."),
        ("RUNNER", "Sidestep the lunge or break its stride."),
        ("SPIDER", "Climbs walls. Watch the edge of your roof."),
        ("LEAPER", "Dodge after it leaves the ground."),
        ("REAPER", "Circles behind you. Check the map."),
        ("GHOST", "Blinks to your flank after a warning."),
        (
            "HARRIER",
            "Hovering hunter. Leave the roof edge as it dives.",
        ),
        ("MANTIS", "Climbs fast. Stay clear for both slashes."),
        ("SCREAMER", "Summons a pack. Silence it first."),
        ("SPITTER", "Move out of the acid splash."),
        ("WARDEN", "Dodge across its line of three strikes."),
        ("BLOATER", "Explodes up close. Shoot the amber core."),
        ("MEDIC", "Heals nearby infected. Aim for its core."),
        ("BULWARK", "Flank its shield or shoot exposed legs."),
        ("CRUSHER", "Dodge sideways and fire into the core."),
        ("MOURNER", "Blinks, then strikes where you were standing."),
    ]
    .iter()
    .enumerate()
    {
        let x = 128. + (i / 8) as f32 * 862.;
        let y = 263. + (i % 8) as f32 * 84.;
        u.spaced(x, y, 23., name, 0, GOLD, 1., 0., 1.8);
        u.text(x, y + 31., 22., info, 1, WHITE, 0.92, 0.);
    }
}

fn arsenal(u: &mut Ui) {
    for (i, (name, role, tip)) in [
        (
            "SHOTGUN",
            "Close range, wide spread.",
            "Aim to tighten the pattern.",
        ),
        (
            "PISTOL",
            "Accurate with unlimited ammo.",
            "Save your reserves for crowds.",
        ),
        (
            "CARBINE",
            "Controlled automatic fire.",
            "Use bursts at medium range.",
        ),
        (
            "MARKSMAN",
            "Scoped rifle for long sightlines.",
            "Headshots deal exceptional damage.",
        ),
        (
            "SMG",
            "Fast fire and high mobility.",
            "Strafe through close fights.",
        ),
        (
            "HAND CANNON",
            "Pierces armor and knocks targets back.",
            "Flank shields before firing.",
        ),
    ]
    .iter()
    .enumerate()
    {
        let x = 126. + (i % 2) as f32 * 855.;
        let y = 284. + (i / 2) as f32 * 169.;
        crate::hud::weapon_icon(u, i as u8, x, y + 9., WHITE);
        u.rect(x + 209., y - 15., 30., 30., GOLD, 1.);
        u.text(x + 224., y, 21., &(i + 1).to_string(), 0, INK, 1., 0.5);
        u.spaced(x + 256., y, 31., name, 0, GOLD, 1., 0., 2.);
        u.text(x + 209., y + 46., 23., role, 1, WHITE, 1., 0.);
        u.text(x + 209., y + 80., 23., tip, 1, WHITE, 0.84, 0.);
    }
    u.rect(126., 746., 1648., 2., WHITE, 0.24);
    u.text(
        126.,
        792.,
        23.,
        "Start with shotgun and pistol. Find four field cases on TAB. Keep guns between nights.",
        1,
        WHITE,
        0.92,
        0.,
    );
    u.text(126.,835.,22.,"Earn 12 merit from kills for one permanent run bonus each night. Tougher enemies pay more.",1,GOLD,0.96,0.);
}

fn elite_guide(u: &mut Ui) {
    for (j, (name, attack, tip)) in [
        (
            "RAM",
            "Lowers a shoulder and charges in a straight line.",
            "Dodge to the side, then jump the shock wave.",
        ),
        (
            "MATRON",
            "Three nests erupt in sequence and hatch Spiders.",
            "Stay clear of the nests. Focus fire on her core.",
        ),
        (
            "BELLMAN",
            "Sends widening rings of sound across the street.",
            "Watch the warning circles and move between the rings.",
        ),
    ]
    .iter()
    .enumerate()
    {
        let y = 310. + j as f32 * 174.;
        let x = 163.;
        u.tri(x, y - 23., x + 20., y, x, y + 23., RED, 1.);
        u.tri(x, y - 23., x - 20., y, x, y + 23., RED, 1.);
        u.text(x, y, 24., &(j + 1).to_string(), 0, WHITE, 1., 0.5);
        u.spaced(x + 61., y, 46., name, 0, WHITE, 1., 0., 2.);
        u.text(620., y - 18., 26., attack, 1, GOLD, 1., 0.);
        u.text(620., y + 26., 25., tip, 1, WHITE, 0.92, 0.);
        u.rect(126., y + 88., 1648., 2., WHITE, 0.24);
    }
    u.text(
        126.,
        796.,
        24.,
        "Red diamonds mark elites on the map. Aim for their exposed cores.",
        1,
        WHITE,
        0.92,
        0.,
    );
}

fn boss_guide(u: &mut Ui) {
    for (i, (kind, attack, tip)) in [
        (
            2,
            "Slams the ground in a rage.",
            "Jump the shock wave. Target the chest.",
        ),
        (
            14,
            "Crossing waves pull you off course.",
            "Dodge diagonally away from the crossing.",
        ),
        (
            15,
            "Pounces through a spiral of petals.",
            "Keep moving until she commits.",
        ),
        (
            16,
            "Drains nearby infected to heal.",
            "Clear the pack. Dodge between strikes.",
        ),
        (
            17,
            "Charges and leaves a burning trail.",
            "Dodge across the charge. Avoid the trail.",
        ),
        (
            18,
            "Blinks through a closing carousel.",
            "Watch for gaps as the ring tightens.",
        ),
    ]
    .iter()
    .enumerate()
    {
        let x = 129. + (i % 2) as f32 * 855.;
        let y = 271. + (i / 2) as f32 * 217.;
        let c = crate::district::COLORS[i];
        u.rect(x, y - 10., 5., 68., c, 1.);
        u.spaced(x + 22., y, 21., crate::district::NAMES[i], 0, c, 1., 0., 2.);
        u.spaced(
            x + 20.,
            y + 47.,
            40.,
            crate::game::boss_name(*kind),
            0,
            WHITE,
            1.,
            0.,
            2.,
        );
        u.text(x + 22., y + 98., 23., attack, 1, WHITE, 0.97, 0.);
        u.text(x + 22., y + 133., 23., tip, 1, WHITE, 0.84, 0.);
    }
}

fn hunters(u: &mut Ui) {
    u.text(
        122.,
        267.,
        23.,
        "Kill both hunters and stand by the Signal Key to skip the last defense. Check Visitors (9) for other threats.",
        1,
        WHITE,
        0.95,
        0.,
    );
    u.spaced(
        400.,
        335.,
        22.,
        "FIRST SIGNAL    /    STALKER",
        0,
        GOLD,
        1.,
        0.,
        2.,
    );
    u.spaced(
        1110.,
        335.,
        22.,
        "SECOND SIGNAL    /    HEAVY",
        0,
        GOLD,
        1.,
        0.,
        2.,
    );
    for (i, (stalker, first, heavy, second)) in [
        (
            "MUZZLE",
            "Wait for the feint. Dodge the pounce.",
            "KNELL",
            "Jump the fingers as they slam down.",
        ),
        (
            "SLICKER",
            "Ignore the decoy. Leave the blast mark.",
            "TENANT",
            "Break the tongue's pull behind cover.",
        ),
        (
            "VESPER",
            "Move sideways as the beam locks on.",
            "PALL",
            "Leave the snare. Shoot the face at its hem.",
        ),
        (
            "AUNTIE",
            "Watch her. Back away before you reload.",
            "BROOD",
            "A headshot stops the hatchlings.",
        ),
        (
            "SKIM",
            "Jump over its low rush.",
            "OSSUARY",
            "Avoid the acid trail. Shoot its face.",
        ),
        (
            "PELT",
            "Reverse direction after its first hop.",
            "BISQUE",
            "Move clear of all three doll mines.",
        ),
    ]
    .iter()
    .enumerate()
    {
        let y = 402. + i as f32 * 95.;
        u.rect(LEFT, y - 37., 1680., 1.5, WHITE, 0.2);
        u.spaced(123., y + 14., 24., NAMES[i], 0, COLORS[i], 1., 0., 1.3);
        for (x, name, tip) in [(400., stalker, first), (1110., heavy, second)] {
            u.spaced(x, y, 25., name, 0, WHITE, 1., 0., 1.5);
            u.text(x, y + 32., 21., tip, 1, WHITE, 0.83, 0.);
        }
    }
}

fn visitors(u: &mut Ui) {
    for (col, title) in ["FIRST SIGNAL", "SECOND SIGNAL"].iter().enumerate() {
        let (x, _, _, _) = case_bounds(7, col);
        u.spaced(x + 18., 265., 24., title, 0, GOLD, 1., 0., 2.);
    }
    for (i, (&index, tip)) in cases(7)
        .iter()
        .zip([
            "When the key swings, run off the mark.",
            "Circle behind the door before it slams shut.",
            "Sidestep the rush as the cases spring open.",
            "Sidestep the hair or dash to snap it.",
            "Dodge the center shot, then step back into its lane.",
            "Watch the rug bunch up. Jump over its teeth.",
            "Shoot her face to stop her healing nearby infected.",
            "Jump when the springs release to avoid slowing down.",
            "Turn away or take cover as the lens focuses.",
            "Leave the center, then slip between the two rings.",
        ])
        .enumerate()
    {
        let (x, y, w, _) = case_bounds(7, i);
        let (name, district) = crate::archive::Archive::label(index);
        let tint = COLORS[district];
        u.rect(x + 8., y, w - 16., 1.5, WHITE, 0.2);
        u.spaced(
            x + 18.,
            y + 35.,
            24.,
            &format!("{:02}", index + 1),
            0,
            tint,
            1.,
            0.,
            1.,
        );
        u.spaced(x + 69., y + 35., 31., name, 0, WHITE, 1., 0., 1.8);
        u.spaced(
            x + w - 54.,
            y + 35.,
            21.,
            NAMES[district],
            0,
            tint,
            1.,
            1.,
            1.5,
        );
        u.text(x + 18., y + 79., 22., tip, 1, WHITE, 0.9, 0.);
    }
}

fn rescue(u: &mut Ui) {
    let c = crate::dispatch::COLOR;
    u.spaced(122., 285., 36., "RESCUE A STRANDED CREW", 0, c, 1., 0., 2.);
    for (j, lines) in [
        [
            "After the first defense, check the map for two",
            "field radios. Stand within 2 m of one to load up.",
            "",
        ],
        [
            "Follow the marker to the matching beacon.",
            "A failed delivery sends cargo back to the radio.",
            "Starting a terminal defense cancels the delivery.",
        ],
        [
            "One rescue per night earns 500 points and",
            "powers the farthest offline terminal.",
            "",
        ],
    ]
    .iter()
    .enumerate()
    {
        for (n, line) in lines.iter().enumerate() {
            u.text(
                122.,
                350. + j as f32 * 143. + n as f32 * 38.,
                23.,
                line,
                1,
                WHITE,
                0.96,
                0.,
            );
        }
    }
    for (i, (call, reward)) in [
        ("A    MEDIC", "+35 HP"),
        ("B    AMMO", "+12 shells and weapon reserves"),
    ]
    .iter()
    .enumerate()
    {
        let y = 788. + i as f32 * 65.;
        u.spaced(122., y, 26., call, 0, c, 1., 0., 2.);
        u.text(341., y, 23., reward, 1, WHITE, 1., 0.);
    }
    u.spaced(
        1000.,
        285.,
        36.,
        "DELIVERY CONDITIONS",
        0,
        WHITE,
        1.,
        0.,
        2.,
    );
    u.rect(968., 362., 2., 475., WHITE, 0.38);
    for (i, name) in NAMES.iter().enumerate() {
        let y = 362. + i as f32 * 95.;
        station(u, 969., y, 8., COLORS[i], true);
        u.spaced(1000., y, 26., name, 0, COLORS[i], 1., 0., 1.6);
        u.spaced(
            1000.,
            y + 36.,
            20.,
            crate::dispatch::rule(i as u8),
            1,
            WHITE,
            0.91,
            0.,
            1.,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guide_entries_resolve_to_distinct_valid_case_files() {
        let mut seen = [false; 58];
        for page in 0..GUIDE.len() {
            for (i, &case) in cases(page).iter().enumerate() {
                let (x, y, w, h) = case_bounds(page, i);
                assert!(x >= 100. && x + w <= 1810. && y >= 224. && y + h <= 941.);
                for point in [Vec2::new(x + 1., y + 1.), Vec2::new(x + w - 1., y + h - 1.)] {
                    assert_eq!(case_hit(page, point), Some(i));
                }
                assert!(!seen[case]);
                seen[case] = true;
            }
        }
        assert!(seen[36..].iter().all(|&linked| linked));
    }
}
