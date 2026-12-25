use super::*;

fn encounter(kind: u8) -> Game {
    let mut g = hunter(kind);
    g.barrels.clear();
    if kind == AUNTIE {
        g.yaw = std::f32::consts::PI;
    }
    if kind == VESPER {
        g.enemies[0].pos.y = 4.;
    }
    g
}

fn cover(g: &mut Game) {
    g.map.add_extra(crate::district::Solid {
        x: 0.,
        z: 4.,
        bottom: 0.,
        h: 8.,
        w: 15.,
        d: 0.15,
    });
}

#[test]
fn every_district_attack_warns_and_respects_late_cover() {
    for kind in VESPER..=SLICKER {
        let mut g = encounter(kind);
        advance(&mut g, 32);
        let e = &g.enemies[0];
        assert!(e.casting && (0. ..0.7).contains(&e.attack), "windup {kind}");
        assert!(
            g.events
                .iter()
                .any(|ev| matches!(ev, Event::Warning { kind: k, .. } if *k == effect(kind)))
        );
        assert_eq!(g.hp, g.max_hp, "early damage {kind}");
        let mut covered = g.clone();
        cover(&mut covered);
        let mut dash = g.clone();
        dash.dash = 1.;
        for state in [&mut g, &mut dash, &mut covered] {
            advance(state, 126);
        }
        assert_eq!(dash.hp, dash.max_hp, "hit during dash {kind}");
        assert_eq!(covered.hp, covered.max_hp, "hit behind wall {kind}");
        assert!(covered.enemies[0].pos.z < 4., "crossed wall {kind}");
        assert_eq!(covered.pos, dash.pos, "pulled behind wall {kind}");
        if kind == BROOD {
            assert_eq!(g.enemies.iter().filter(|e| e.kind == SPIDER).count(), 2);
        } else {
            assert!(g.hp < g.max_hp, "missed stationary player {kind}");
        }
        assert!(
            g.events
                .iter()
                .any(|ev| matches!(ev, Event::Blast { kind: k, .. } if *k == effect(kind))),
            "no impact {kind}"
        );
    }
}

#[test]
fn a_locked_mark_allows_a_late_escape() {
    for kind in [VESPER, MUZZLE, TENANT, PALL, SLICKER, AUNTIE] {
        let mut g = encounter(kind);
        while g.enemies[0].attack < 0.5 && g.time < 2. {
            advance(&mut g, 1);
        }
        let e = &g.enemies[0];
        assert!(e.attack >= 0.5 && e.attack < 0.7);
        if kind == MUZZLE {
            assert!(e.pos.x.abs() > 1.5);
        }
        let lock = e.target;
        g.pos.x = 5.;
        advance(&mut g, 5);
        assert_eq!(g.enemies[0].target, lock);
        advance(&mut g, 86);
        assert_eq!(g.hp, g.max_hp, "tracked late dodge {kind}");
        assert_eq!(g.pos.x, 5.);
    }
}

#[test]
fn muzzle_pounces_along_the_locked_heading_and_lands_after_a_miss() {
    let mut g = encounter(MUZZLE);
    advance(&mut g, 49);
    let e = g.enemies[0];
    g.pos.x = 4.;
    advance(&mut g, 15);
    let mid = g.enemies[0];
    assert!(mid.pos.y > 0.25);
    assert!((mid.pos - e.pos).dot(side(e.heading)).abs() < 0.01);
    advance(&mut g, 37);
    assert_eq!(g.hp, g.max_hp);
    assert_eq!(g.enemies[0].pos.y, 0.);
    assert!(g.enemies[0].pos.z > e.target.z);
}

#[test]
fn skimming_and_finger_sweeps_can_be_jumped() {
    for kind in [SKIM, KNELL] {
        let mut g = encounter(kind);
        advance(&mut g, 53);
        g.pos.y = 1.;
        advance(&mut g, 88);
        assert_eq!(g.hp, g.max_hp);
        if kind == SKIM {
            assert!(g.enemies[0].pos.z > g.pos.z);
        } else {
            assert_eq!(
                g.events
                    .iter()
                    .filter(|e| matches!(e, Event::Blast { kind: 50, .. }))
                    .count(),
                5
            );
        }
    }
}

#[test]
fn doll_triplet_uses_the_preview_points_and_detonates_in_order() {
    let mut g = encounter(BISQUE);
    advance(&mut g, 61);
    let points = [0, 1, 2].map(|i| mine_point(&g, &g.enemies[0], i).unwrap());
    advance(&mut g, 9);
    assert_eq!(g.hazards.len(), 3);
    for (h, p) in g.hazards.iter().zip(points) {
        assert_eq!(h.pos, p);
    }
    advance(&mut g, 60);
    assert_eq!(g.hp, g.max_hp);
    advance(&mut g, 45);
    let impacts: Vec<_> = g
        .events
        .iter()
        .filter_map(|ev| match ev {
            Event::Blast { pos, kind: 43 } => Some(*pos),
            _ => None,
        })
        .collect();
    assert_eq!(impacts, points);
}

#[test]
fn a_spit_becomes_a_live_pool_then_fades() {
    let mut g = encounter(OSSUARY);
    advance(&mut g, 80);
    assert!(g.hazards.iter().any(|h| h.ttl == 0.85));
    assert_eq!(g.hp, g.max_hp);
    advance(&mut g, 42);
    assert_eq!(g.hp, g.max_hp - 14.);
    assert!(g.hazards.iter().any(|h| h.ttl == 3. && h.radius == 1.25));
    g.enemies.clear();
    g.invulnerable = 0.;
    advance(&mut g, 1);
    assert_eq!(g.hp, g.max_hp - 21.);
    advance(&mut g, 190);
    assert!(g.hazards.is_empty());
}

#[test]
fn gaze_stops_auntie_except_during_reload() {
    let mut g = encounter(AUNTIE);
    g.yaw = 0.;
    advance(&mut g, 80);
    assert_eq!(g.enemies[0].pos, Vec3::ZERO);
    assert_eq!(g.enemies[0].attack, 0.);
    g.reload = 0.3;
    advance(&mut g, 24);
    assert!(g.enemies[0].casting);
    let mut stopped = g.clone();
    stopped.reload = 0.;
    advance(&mut stopped, 70);
    advance(&mut g, 70);
    assert_eq!(stopped.hp, stopped.max_hp);
    assert_eq!(stopped.enemies[0].attack, 0.);
    assert!(g.hp < g.max_hp);
}

#[test]
fn tenant_reels_then_bites_but_dashing_or_cover_cuts_the_line() {
    let mut g = encounter(TENANT);
    advance(&mut g, 69);
    assert_eq!(g.enemies[0].stage, 1);
    let mut dash = g.clone();
    let mut wall = g.clone();
    let prev = g.pos;
    dash.dash = 1.;
    cover(&mut wall);
    for state in [&mut g, &mut dash, &mut wall] {
        state.invulnerable = 0.;
        advance(state, 72);
        assert_eq!(state.enemies[0].stage, 0);
    }
    assert_eq!(dash.pos, prev);
    assert_eq!(wall.pos, prev);
    assert_eq!(wall.hp, wall.max_hp - 9.);
    assert!(g.pos.z < 2.);
    assert_eq!(g.hp, g.max_hp - 28.);
}

#[test]
fn pall_draws_survivors_back_to_the_locked_center_only() {
    let mut g = encounter(PALL);
    advance(&mut g, 46);
    g.pos.x = 3.;
    advance(&mut g, 45);
    assert_eq!(g.enemies[0].stage, 1);
    assert!((2. ..3.).contains(&g.pos.x));
    assert_eq!(g.pos.z, 8.);
    let p = g.pos;
    g.dash = 1.;
    advance(&mut g, 20);
    assert_eq!(g.pos, p);
    assert_eq!(g.enemies[0].stage, 0);
}

#[test]
fn pelt_reacquires_between_hops() {
    let mut g = encounter(PELT);
    advance(&mut g, 48);
    g.pos.x = 3.5;
    advance(&mut g, 43);
    assert_eq!(g.hp, g.max_hp);
    assert_eq!(g.enemies[0].stage, 1);
    assert_eq!(g.enemies[0].target, g.pos);
    let mut dodge = g.clone();
    dodge.pos.x = -3.;
    advance(&mut g, 60);
    advance(&mut dodge, 60);
    assert_eq!(g.hp, g.max_hp - 13.);
    assert_eq!(dodge.hp, dodge.max_hp);
    assert_eq!(
        g.events
            .iter()
            .filter(|e| matches!(e, Event::Blast { kind: 48, .. }))
            .count(),
        2
    );
}

#[test]
fn slicker_decoy_is_harmless_and_replaced_by_a_second_warning() {
    let mut g = encounter(SLICKER);
    g.yaw = 0.;
    advance(&mut g, 20);
    let decoy = g.enemies[0].target;
    assert!(decoy.z > g.pos.z);
    g.pos.x += 1.;
    advance(&mut g, 21);
    assert_eq!(g.enemies[0].target, g.pos);
    assert_eq!(g.enemies[0].pos, Vec3::ZERO);
    for pos in [decoy, g.pos] {
        assert!(g.events.contains(&Event::Warning { pos, kind: 51 }));
    }
    g.pos = decoy;
    advance(&mut g, 65);
    assert_eq!(g.hp, g.max_hp);
}

#[test]
fn skim_sweeps_beneath_low_platforms_but_stops_at_drums() {
    let mut g = encounter(SKIM);
    g.map.add_extra(crate::district::Solid {
        x: 0.,
        z: 3.,
        bottom: 0.9,
        h: 1.6,
        w: 7.,
        d: 2.,
    });
    advance(&mut g, 43);
    assert!(g.enemies[0].casting);
    let mut drum = g.clone();
    drum.barrels.push(Vec3::Z * 6.);
    for _ in 0..47 {
        advance(&mut g, 1);
        advance(&mut drum, 1);
        let e = &drum.enemies[0];
        assert!(e.pos.z <= 6. - 0.41 - e.radius() + 0.01);
        assert_eq!(e.pos.y, 0.);
    }
    assert_eq!(drum.hp, drum.max_hp);
    assert_eq!(g.hp, g.max_hp - 16.);
}

#[test]
fn a_pistol_headshot_interrupts_hatching() {
    let mut g = encounter(BROOD);
    g.pistol = true;
    advance(&mut g, 57);
    assert!(g.enemies[0].casting);
    let head = g.enemies[0].head_center();
    for _ in 0..5 {
        let gaze = head - g.camera();
        g.yaw = yaw(gaze);
        g.pitch = det::atan2(gaze.y, flat(gaze).length());
    }
    g.tick(crate::game::Input {
        fire: true,
        ..Default::default()
    });
    assert_eq!(g.hit_zone, 2);
    assert!(g.enemies[0].hp > 0.);
    assert!(!g.enemies[0].casting);
    assert!(g.enemies[0].special > 1.);
    advance(&mut g, 60);
    assert!(g.enemies.iter().all(|e| e.kind != SPIDER));
}
