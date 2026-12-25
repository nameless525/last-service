use super::*;

fn encounter(kind: u8) -> Game {
    let mut g = hunter(kind);
    g.barrels.clear();
    g.yaw = 0.;
    g.pos.z = if kind == LINEN { 1.75 } else { 7.9 };
    g
}

fn wall(g: &mut Game) {
    g.map.add_extra(crate::district::Solid {
        x: 0.,
        z: 0.5 * g.pos.z,
        bottom: 0.,
        h: 6.,
        w: 14.,
        d: 0.1,
    });
}

#[test]
fn each_visitor_warns_then_hits_once_unless_dodged_or_screened() {
    for kind in PORTER..=HEIR {
        let mut g = encounter(kind);
        advance(&mut g, 23);
        let e = &g.enemies[0];
        assert!(
            e.casting && e.attack < 0.7 && wind_seconds(e) > 0.,
            "windup {kind}"
        );
        assert!(
            g.events
                .iter()
                .any(|v| matches!(v, Event::Warning {kind: k, ..} if *k == kind + 5))
        );
        assert_eq!(g.hp, g.max_hp);
        let mut dash = g.clone();
        dash.dash = 1.;
        let mut covered = g.clone();
        wall(&mut covered);
        let start = g.pos;
        advance(&mut dash, 145);
        advance(&mut covered, 145);
        // Don't let normal post-hit immunity hide repeated damage.
        for _ in 0..145 {
            g.invulnerable = 0.;
            advance(&mut g, 1);
        }
        assert!(g.hp < g.max_hp, "stationary victim {kind}");
        assert!(
            g.events
                .iter()
                .any(|v| matches!(v, Event::Blast {kind: k, ..} if *k == kind + 5))
        );
        assert_eq!(
            g.events
                .iter()
                .filter(|v| matches!(v, Event::Hurt { .. }))
                .count(),
            1
        );
        for state in [&dash, &covered] {
            assert_eq!(state.hp, state.max_hp, "evasion {kind}");
            assert_eq!(state.pos, start, "tether {kind}");
            assert_eq!(state.drowsy, 0.);
        }
        assert!(covered.enemies[0].pos.z < 0.5 * start.z, "wall {kind}");
    }
}

#[test]
fn late_strafe_escapes_locked_attacks() {
    for kind in [PORTER, BAGGAGE, BROCADE, LINEN, DRAIN, OPERATOR, THRESHOLD] {
        let mut g = encounter(kind);
        advance(&mut g, 40);
        let e = g.enemies[0];
        assert!(e.attack >= hunter_lock(kind) && e.attack < 0.7);
        g.pos.x = 5.;
        advance(&mut g, 4);
        assert_eq!(g.enemies[0].target, e.target);
        assert_eq!(g.enemies[0].heading, e.heading);
        advance(&mut g, 105);
        assert_eq!(g.hp, g.max_hp, "tracked after lock {kind}");
        if matches!(kind, BAGGAGE | BROCADE) {
            assert!(g.enemies[0].pos.z > e.target.z, "didn't commit {kind}");
        }
    }
}

#[test]
fn jumpable_sweeps_do_not_drag_or_sedate() {
    for kind in [BROCADE, LULLABY, HEIR] {
        let mut g = encounter(kind);
        advance(&mut g, 56);
        g.pos.y += 1.;
        advance(&mut g, 100);
        assert_eq!(g.hp, g.max_hp);
        assert_eq!(g.drowsy, 0.);
        if kind == BROCADE {
            assert!(g.enemies[0].pos.z > g.pos.z);
        }
    }
}

#[test]
fn turning_away_at_shutter_release_breaks_eye_contact() {
    let mut g = encounter(VOYEUR);
    advance(&mut g, 80);
    assert!(eye_contact(&g, &g.enemies[0]));
    g.yaw = std::f32::consts::FRAC_PI_2;
    assert!(!eye_contact(&g, &g.enemies[0]));
    advance(&mut g, 10);
    assert_eq!(g.hp, g.max_hp);
}

#[test]
fn sedation_only_applies_when_the_pulse_wins_damage_resolution() {
    let mut g = encounter(LULLABY);
    advance(&mut g, 79);
    let mut simultaneous = g.clone();
    warn(&mut simultaneous, g.pos, 1., DT, BRUTE);
    advance(&mut g, 1);
    advance(&mut simultaneous, 1);
    assert_eq!(g.drowsy, 1.);
    assert_eq!(simultaneous.drowsy, 0.);
    assert_eq!(simultaneous.hp, simultaneous.max_hp - 26.);
}

#[test]
fn hair_takes_up_slack_and_can_be_cut() {
    let mut g = encounter(DRAIN);
    advance(&mut g, 70);
    assert_eq!(g.enemies[0].stage, 1);
    let p = g.pos;
    let mut dash = g.clone();
    dash.dash = 1.;
    let mut covered = g.clone();
    wall(&mut covered);
    for state in [&mut g, &mut dash, &mut covered] {
        advance(state, 58);
        assert_eq!(state.enemies[0].stage, 0);
    }
    assert_eq!(dash.pos, p);
    assert_eq!(covered.pos, p);
    assert!(g.pos.z < p.z - 5.);
    assert!(g.pos.z >= g.enemies[0].radius() + 0.85);
}

#[test]
fn linen_heals_only_injured_patients_in_sight_and_never_swaps_to_a_swipe() {
    let mut g = encounter(LINEN);
    for (kind, z) in [(0, -2.), (0, -4.), (LINEN, -6.), (0, -10.)] {
        g.spawn(kind, Vec3::Z * z);
        let ally = g.enemies.last_mut().unwrap();
        ally.hp -= 15.;
        ally.cooldown = 10.;
        ally.special = 10.;
    }
    g.enemies[0].hp -= 15.;
    g.enemies[2].dead = 0.01;
    g.enemies[2].hp = 0.;
    advance(&mut g, 1);
    assert_eq!(g.enemies[0].stage, 1);
    assert!(linen_ally(&g, &g.enemies[0], &g.enemies[1]));
    for i in [0, 2, 3, 4] {
        assert!(!linen_ally(&g, &g.enemies[0], &g.enemies[i]));
    }
    g.enemies.truncate(2);
    let mut interrupted = g.clone();
    interrupted.enemies.truncate(1);
    advance(&mut interrupted, 90);
    assert_eq!(interrupted.hp, interrupted.max_hp);
    let mut covered = g.clone();
    covered.barrels.push(-Vec3::Z);
    // Keep the patient behind the barrel until release.
    for state in [&mut g, &mut covered] {
        for _ in 0..90 {
            state.enemies[1].pos = -Vec3::Z * 2.;
            advance(state, 1);
        }
        assert_eq!(state.hp, state.max_hp);
        assert_eq!(state.enemies[0].hp, state.enemies[0].max_hp - 15.);
    }
    assert_eq!(g.enemies[1].hp, g.enemies[1].max_hp);
    assert_eq!(covered.enemies[1].hp, covered.enemies[1].max_hp - 15.);
}

#[test]
fn three_phones_strike_in_sequence_and_do_not_rehit_spent_lanes() {
    let mut g = encounter(OPERATOR);
    advance(&mut g, 67);
    let lanes = [0, 1, 2].map(|i| phone_lane(&g, &g.enemies[0], i).unwrap());
    assert!(phone_lane(&g, &g.enemies[0], 3).is_none());
    g.pos = lanes[2].0.lerp(lanes[2].1, 0.45);
    advance(&mut g, 34);
    assert_eq!(g.hp, g.max_hp);
    let mut shifted = g.clone();
    shifted.pos = lanes[0].0.lerp(lanes[0].1, 0.45);
    advance(&mut shifted, 26);
    advance(&mut g, 26);
    assert_eq!(g.hp, g.max_hp - 18.);
    assert_eq!(shifted.hp, shifted.max_hp);
    let blasts: Vec<_> = g
        .events
        .iter()
        .filter_map(|ev| match ev {
            Event::Blast { pos, kind: 59 } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(blasts, lanes.map(|(_, end)| end));
}

#[test]
fn heir_rings_have_safe_interiors_and_survive_the_chair() {
    let mut g = encounter(HEIR);
    advance(&mut g, 71);
    assert_eq!(g.hazards.len(), 2);
    assert_eq!(g.hp, g.max_hp);
    g.enemies.clear();
    for (radius, damage) in [
        (1., 0.),
        (3., 0.),
        (4., 18.),
        (6., 0.),
        (8., 18.),
        (9.5, 0.),
    ] {
        let mut copy = g.clone();
        copy.pos.z = radius;
        advance(&mut copy, 35);
        assert_eq!(copy.hazards.len(), 1);
        if radius > 5.8 {
            assert_eq!(copy.hp, copy.max_hp);
        }
        advance(&mut copy, 35);
        assert_eq!(copy.hp, copy.max_hp - damage, "radius {radius}");
        assert!(copy.hazards.is_empty());
    }
}

#[test]
fn charging_body_stops_short_of_drum_even_when_centerline_is_clear() {
    for kind in [BAGGAGE, BROCADE] {
        let mut g = encounter(kind);
        advance(&mut g, 55);
        g.barrels.push(Vec3::new(0.7, 0., 5.));
        let end = charge_end(&g, &g.enemies[0]);
        assert!(end.z < 5.);
        advance(&mut g, 58);
        let e = &g.enemies[0];
        assert!(e.pos.distance(end) < 0.2);
        assert_eq!(e.stage, 1);
        assert_eq!(g.hp, g.max_hp);
    }
}

#[test]
fn jaws_never_reach_past_the_painted_charge_endpoint() {
    for kind in [BAGGAGE, BROCADE] {
        let mut g = encounter(kind);
        advance(&mut g, 55);
        let e = g.enemies[0];
        g.pos = charge_end(&g, &e) + e.heading * 0.5;
        advance(&mut g, 80);
        assert_eq!(g.hp, g.max_hp, "overshot {kind}");
    }
}
