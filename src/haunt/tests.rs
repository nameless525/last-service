use super::*;
use crate::game::Enemy;
use sapphire_math::Quat;

fn frame(g: &mut Game) -> Option<u8> {
    g.events.clear();
    g.time += DT;
    tick(g);
    g.events.iter().find_map(|e| match e {
        Event::Haunt { cue, .. } => Some(*cue),
        _ => None,
    })
}

fn plaza(id: u8) -> Game {
    let mut g = Game::at(727, id, false);
    g.enemies.clear();
    reset(&mut g);
    g
}

#[test]
fn quiet_sequence_at_every_station() {
    for id in 0..6 {
        let mut g = plaza(id);
        let before = g.clone();
        let mut cues = vec![];
        for _ in 0..20 * 60 {
            if let Some(cue) = frame(&mut g) {
                cues.push(cue);
            }
        }
        assert_eq!(cues, [0, 3, 1, 2], "district {id}");
        assert_eq!((before.pos, before.hp, before.ammo), (g.pos, g.hp, g.ammo));
        assert!(g.enemies.is_empty() && g.hazards.is_empty());
    }
}

#[test]
fn reduced_setting_persists_across_stops_and_cancels_mid_scare() {
    let mut g = plaza(0);
    g.haunt.serial = 2;
    for _ in 0..90 {
        frame(&mut g);
    }
    assert!(matches!(g.haunt.scene.unwrap().act, Act::Behind { .. }));
    g.haunt.reduced = true;
    frame(&mut g);
    assert!(g.haunt.scene.is_none());
    reset(&mut g);
    assert!(g.haunt.reduced);
    let cues = (0..66 * 60)
        .filter_map(|_| frame(&mut g))
        .collect::<Vec<_>>();
    assert_eq!(cues, [0, 0, 0]);
}

#[test]
fn real_attacker_takes_priority_during_rush() {
    let mut g = plaza(0);
    g.haunt.serial = 2;
    for _ in 0..140 {
        frame(&mut g);
        if matches!(g.haunt.scene.map(|s| s.act), Some(Act::Rush { .. })) {
            break;
        }
    }
    assert!(matches!(g.haunt.scene.unwrap().act, Act::Rush { .. }));
    g.enemies.push(Enemy::new(1, g.pos + Vec3::X * 4.));
    assert_eq!(frame(&mut g), None);
    assert!(g.haunt.scene.is_none());
    for _ in 0..600 {
        assert_ne!(frame(&mut g), Some(2));
    }
}

#[test]
fn portrait_faces_camera_for_oblique_views_and_cuts_before_near_plane() {
    let mut mesh = Mesh::default();
    for angle in [0., 1.6, 2.8, -2.4] {
        let eye = v(11., 3., -8.);
        let forward = Quat::from_rotation_y(angle) * v(0., -0.3, -1.).normalize();
        let cam = CameraData::look_at(eye, eye + forward, Vec3::Y, 1., 1.7, 0.045);
        mesh.clear(eye, forward.cross(Vec3::Y).normalize(), Vec3::Y);
        figures::rush(&mut mesh, &cam, eye + forward * 4., 1., 0.38, angle > 0.);
        assert!(!mesh.vertices.is_empty());
        let mut eyes = 0;
        for v in &mesh.vertices {
            let p = cam.view.transform_point3(Vec3::from_array(v.pos));
            assert!(p.is_finite() && p.z < -0.045 && p.z > -1.);
            if v.data[0] >= 2. {
                assert!(p.x.abs() < 0.15 && p.y.abs() < 0.13 && p.z > -0.37);
                eyes += 1;
            }
        }
        assert!(eyes > 0);
    }
}

#[test]
#[ignore = "diagnostic wave timing across districts"]
fn campaign_timings() {
    for id in 0..6 {
        let mut g = Game::at(727, id, false);
        let mut runner = crate::trials::Runner::default();
        let mut cues = vec![];
        let mut calm = 0.;
        for t in 0..5400 {
            if g.phase != Phase::Power {
                break;
            }
            let input = runner.controller(&g, t, 0.92);
            g.tick(input);
            if g.haunt.quiet > 0. {
                calm += DT
            }
            for &e in &g.events {
                if let Event::Haunt { cue, .. } = e {
                    cues.push((cue, g.time))
                }
            }
        }
        eprintln!("district {id} calm {calm:.2} of {:.2} {cues:?}", g.time);
    }
}

#[test]
fn turning_round_catches_the_copy_at_the_source_of_the_breath() {
    let mut g = plaza(0);
    g.haunt.serial = 2;
    for _ in 0..90 {
        if frame(&mut g) == Some(1) {
            break;
        }
    }
    let Act::Behind { feet } = g.haunt.scene.unwrap().act else {
        panic!("no footsteps")
    };
    let dir = feet - g.pos;
    assert!(dir.dot(g.forward()) < 0.);
    g.yaw = dir.x.atan2(-dir.z);
    frame(&mut g);
    let Act::Rush { origin, .. } = g.haunt.scene.unwrap().act else {
        panic!("no lunge")
    };
    assert_eq!(origin, Some(feet + Vec3::Y * 1.61));
}
