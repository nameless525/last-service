use super::*;
use crate::game::Input;

#[test]
fn hush_hears_actual_shots_only_inside_the_listening_window() {
    let mut g = hunter(HUSH);
    g.yaw = std::f32::consts::PI;
    let shot = Input {
        fire: true,
        ..Input::default()
    };
    let mut early = g.clone();
    early.tick(shot);
    assert!(
        early
            .events
            .iter()
            .any(|ev| matches!(ev, Event::Shot { .. }))
    );
    early.events.clear();
    advance(&mut early, 108);
    assert_eq!(early.hp, early.max_hp);
    advance(&mut g, 55);
    assert!(g.events.contains(&Event::Warning {
        pos: Vec3::ZERO,
        kind: REBUKE
    }));
    let mut quiet = g.clone();
    quiet.ammo = 0;
    quiet.tick(shot);
    assert_eq!(quiet.enemies[0].stage, 0);
    advance(&mut quiet, 55);
    assert_eq!(quiet.hp, quiet.max_hp);
    assert!(
        !quiet
            .events
            .iter()
            .any(|ev| matches!(ev, Event::Blast { kind: REBUKE, .. }))
    );
    g.tick(shot);
    assert_eq!(g.enemies[0].stage, 1);
    assert_eq!(g.hp, g.max_hp);
    let mut cover = g.clone();
    wall(&mut cover);
    advance(&mut cover, 55);
    advance(&mut g, 55);
    assert_eq!(cover.hp, cover.max_hp);
    assert!((g.hp - (g.max_hp - 22.)).abs() < 0.01);
}

fn wall(g: &mut Game) {
    g.map.add_extra(crate::district::Solid {
        x: 0.,
        z: 4.,
        bottom: 0.,
        h: 9.,
        w: 8.,
        d: 0.25,
    });
}

#[test]
fn lightning_strikes_only_the_marked_floor_in_sequence() {
    let mut g = hunter(MEDUSA);
    g.barrels.clear();
    g.enemies[0].pos.y = 4.5;
    advance(&mut g, 41);
    let marks = [0, 1, 2].map(|i| storm_point(&g, &g.enemies[0], i).unwrap());
    assert_eq!(marks[0], g.pos);
    let mut sheltered = g.clone();
    sheltered.map.add_extra(crate::district::Solid {
        x: 0.,
        z: 8.,
        bottom: 3.,
        h: 3.5,
        w: 2.,
        d: 2.,
    });
    advance(&mut sheltered, 110);
    assert_eq!(sheltered.hp, sheltered.max_hp);
    assert!(!sheltered.events.contains(&Event::Blast {
        pos: marks[0],
        kind: STORM
    }));
    for (i, p) in marks.into_iter().enumerate() {
        let mut target = g.clone();
        target.pos = p;
        advance(&mut target, 41 + 27 * i);
        assert_eq!(target.hp, target.max_hp);
        advance(&mut target, 5);
        assert_eq!(target.hp, target.max_hp - 19.);
    }
    g.pos.z += 3.;
    advance(&mut g, 110);
    let strikes: Vec<_> = g
        .events
        .iter()
        .filter_map(|ev| match ev {
            Event::Blast { pos, kind: STORM } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(strikes, marks);
    assert_eq!(g.hp, g.max_hp);
}

#[test]
fn jump_or_strafe_over_a_committed_rush_or_swarm() {
    for (kind, jump_tick, damage) in [(CROOKED, 62, 19.), (RAT_KING, 88, 18.)] {
        let mut g = hunter(kind);
        advance(&mut g, 42);
        assert!(g.events.contains(&Event::Warning {
            pos: Vec3::ZERO,
            kind: effect(kind)
        }));
        let mut sidestep = g.clone();
        sidestep.pos.x = 2.25;
        let mut blocked = g.clone();
        wall(&mut blocked);
        advance(&mut g, jump_tick - 42);
        assert_eq!(g.hp, g.max_hp);
        let mut jump = g.clone();
        for t in 0..55 {
            jump.tick(Input {
                jump: t == 0,
                ..Input::default()
            });
        }
        advance(&mut g, 55);
        advance(&mut blocked, 100);
        advance(&mut sidestep, 100);
        assert_eq!(jump.hp, jump.max_hp, "jump failed {kind}");
        assert_eq!(sidestep.hp, sidestep.max_hp);
        assert_eq!(blocked.hp, blocked.max_hp);
        assert_eq!(g.hp, g.max_hp - damage);
    }
}

#[test]
fn swarm_stops_at_a_rooftop_edge() {
    let mut g = hunter(RAT_KING);
    g.map.add_extra(crate::district::Solid {
        x: 0.,
        z: 0.,
        bottom: 3.,
        h: 3.5,
        w: 8.,
        d: 8.,
    });
    g.enemies[0].pos.y = 3.5;
    // Same-height landing across a gap. A straight visibility ray clears
    // both roofs but the ground swarm must still stop at the first edge.
    g.map.add_extra(crate::district::Solid {
        x: 0.,
        z: 8.,
        bottom: 3.,
        h: 3.5,
        w: 8.,
        d: 4.,
    });
    g.pos.y = 3.5;
    advance(&mut g, 116);
    let e = &g.enemies[0];
    assert_eq!(e.stage, 1);
    assert!(e.target.z <= 4.);
    assert_eq!(g.hp, g.max_hp);
}
