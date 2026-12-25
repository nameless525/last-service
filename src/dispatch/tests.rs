use super::*;
use crate::game::Input;

fn take(g: &mut Game, index: usize) {
    g.pos = g.dispatch.routes[index].pickup;
    for _ in 0..42 {
        g.events.clear();
        tick(g);
    }
    assert_eq!(g.dispatch.active, Some(index));
    assert_eq!(target(g), Some(g.target()));
}

#[test]
fn connected_lanes_keep_gates_open_across_seeds() {
    for id in 0..6 {
        for seed in 0..36 {
            let mut g = Game::at(seed, id, false);
            let routes = g.dispatch.routes;
            reset(&mut g);
            assert_eq!(routes, g.dispatch.routes);
            assert!(routes[0].pickup.distance(routes[1].pickup) >= 21.);
            for r in routes {
                assert!(r.pickup.distance(r.drop) >= 18.9);
                assert!(g.map.free(r.pickup, 1.6) && g.map.free(r.drop, 1.6));
                if gated(id) {
                    assert!(g.map.free(r.gate, GATE));
                    assert!(g.map.ceiling(r.gate, GATE) > 4.);
                }
                for step in 0..=100 {
                    let p = r.pickup.lerp(r.drop, step as f32 / 100.);
                    assert!(g.map.free(p, 0.36), "{seed} {id} {r:?}");
                    assert!(g.map.sites.iter().all(|q| p.distance(*q) > 3.9));
                    assert!(g.map.pads.iter().all(|q| p.distance(*q) > 1.9));
                }
            }
        }
    }
}

#[test]
fn routes_open_after_first_defense_and_cancel_at_next_defense() {
    let mut g = Game::new(727);
    g.pos = g.dispatch.routes[0].pickup;
    for _ in 0..90 {
        tick(&mut g);
    }
    assert_eq!(g.dispatch.active, None);
    g.kiosks[0].progress = 1.;
    tick(&mut g);
    assert!(g.dispatch.hold > 0.);
    g.pos += Vec3::Z * 4.;
    tick(&mut g);
    assert_eq!(g.dispatch.hold, 0.);
    take(&mut g, 0);
    g.pos = g.kiosks[2].pos;
    g.kiosks[2].progress = 0.29;
    crate::defense::tick(&mut g);
    assert_eq!(g.dispatch.active, None);
    assert_eq!(g.dispatch.saved, None);
    assert!(!available(&g));
    assert_eq!(g.marked().unwrap().kind, 20);
    assert_eq!(g.powered(), 1);
}

#[test]
fn failed_cargo_is_free_to_retry() {
    for id in [0, 2, 3] {
        let mut g = Game::at(55, id, false);
        g.kiosks[0].progress = 1.;
        take(&mut g, 0);
        match id {
            0 => g.dispatch.left = DT,
            2 => g.events.push(Event::Shot {
                muzzle: g.pos,
                weapon: 0,
                pistol: false,
            }),
            _ => g.events.push(Event::Hurt { from: g.pos }),
        };
        g.pos = target(&g).unwrap();
        tick(&mut g);
        assert_eq!(g.powered(), 1);
        assert_eq!(g.score, 0);
        assert_eq!(g.dispatch.active, None);
        assert!(prompt(&g).is_some());
        take(&mut g, 1);
    }
}

#[test]
fn one_delivery_per_night_skips_one_defense_and_pays_once() {
    for id in 0..6 {
        for i in 0..2 {
            let mut g = Game::at(73, id, i == 1);
            g.enemies.clear();
            g.kiosks[0].progress = 1.;
            g.hp = 40.;
            g.reserve = 0;
            g.armory.owned[2] = true;
            if i == 1 {
                g.kiosks[1].progress = 1.;
            }
            take(&mut g, i);
            let r = g.dispatch.routes[i];
            if gated(id) {
                g.pos = r.drop;
                tick(&mut g);
                assert_eq!(g.dispatch.saved, None);
                g.pos = r.gate;
                tick(&mut g);
                assert!(!g.dispatch.passed);
                if id == 1 {
                    g.movement.grounded = false;
                    g.pos.y = 0.65;
                } else {
                    g.dash = 0.8;
                }
                tick(&mut g);
                assert!(g.dispatch.passed);
                g.movement.grounded = true;
                g.dash = 0.;
            } else if id == 5 {
                let initial = target(&g);
                for _ in 0..30 {
                    tick(&mut g);
                }
                assert_ne!(initial, target(&g));
            }
            g.pos = target(&g).unwrap();
            g.tick(Input::default());
            assert_eq!(g.dispatch.saved, Some(i));
            assert_eq!(g.powered(), 2 + i);
            assert!(g.events.iter().any(|e| matches!(e, Event::Power { .. })));
            assert_eq!(g.score, 500);
            if i == 0 {
                assert_eq!(g.hp, 75.);
                assert!(g.featured);
                assert_eq!(g.phase, Phase::Power);
            } else {
                assert_eq!(g.reserve, 12);
                assert_eq!(g.stocks[0], 24);
                assert_eq!(g.stocks[1], 0);
                assert_eq!(g.phase, Phase::Boss);
                assert!(g.boss().is_some());
            }
            g.pos = g.dispatch.routes[1 - i].pickup;
            for _ in 0..70 {
                tick(&mut g);
            }
            assert_eq!(g.dispatch.active, None);
            assert_eq!(g.score, 500);
            assert!(!available(&g));
            g.phase = Phase::Upgrade;
            g.choose(0);
            assert_eq!(g.dispatch.saved, None);
            assert_eq!(g.dispatch.notice, 0.);
        }
    }
}

// The capsule must traverse the actual lane and catch the moving light
// with normal inputs. Isolate geometry and timing from combat pressure.
#[test]
fn a_running_player_can_finish_each_delivery() {
    use sapphire_math::Vec2;
    for id in 0..6 {
        for i in 0..2 {
            let mut g = Game::at(379, id, false);
            g.kiosks[0].progress = 1.;
            g.enemies.clear();
            g.spawn_cd = 30.;
            let r = g.dispatch.routes[i];
            g.pos = r.pickup;
            let dir = (r.drop - r.pickup).normalize();
            g.yaw = dir.x.atan2(-dir.z);
            for _ in 0..43 {
                g.tick(Input::default());
            }
            assert_eq!(g.dispatch.active, Some(i));
            for _ in 0..390 {
                let gate = !g.dispatch.passed && g.pos.distance(r.gate) < 3.45;
                g.tick(Input {
                    movement: Vec2::Y,
                    jump: gate && id == 1,
                    dash: gate && id == 4,
                    ..Input::default()
                });
                if g.dispatch.saved.is_some() {
                    break;
                }
            }
            assert_eq!(g.dispatch.saved, Some(i), "{id} {r:?} {:?}", g.pos);
        }
    }
}

#[test]
fn loading_carrying_and_retrieval_have_world_geometry() {
    for id in 0..6 {
        let mut g = Game::at(379, id, false);
        g.kiosks[0].progress = 1.;
        g.pos = g.dispatch.routes[0].pickup;
        let mut mesh = crate::geo::Mesh::default();
        let mut render = |g: &Game| {
            mesh.clear(g.pos + Vec3::Y, Vec3::X, Vec3::Y);
            draw(&mut mesh, g);
            assert!(!mesh.vertices.is_empty() && !mesh.lights.is_empty());
            assert!(
                mesh.vertices
                    .iter()
                    .chain(&mesh.trans)
                    .all(|v| Vec3::from_array(v.pos).is_finite())
            );
        };
        render(&g);
        take(&mut g, 0);
        render(&g);
        g.dispatch.passed = true;
        g.pos = target(&g).unwrap();
        tick(&mut g);
        assert!(g.dispatch.saved.is_some());
        render(&g);
    }
}
