//! Foreground rig. Camera space in millimetres, looking down -Z.
use super::*;
use crate::game::Game;
use sapphire_render::CameraData;

// The flared inner bore follows the sight cone from the eyepiece
// through to the objective, preserving a clear reticle at full zoom.
pub(super) fn scope(m: &mut Mesh, accent: u32) {
    const H: f32 = 196.;
    let section = [
        (80., 34.5, INK),
        (82., 36., EDGE),
        (82., 39., INK),
        (83., 39.7, STEEL),
        (83., 40.8, EDGE),
        (82., 41., INK),
        (82., 47., RUBBER),
        (79., 49., COAT),
        (69., 49., INK),
        (66., 48., EDGE),
        (62., 48., PLATE),
        (60., 48., INK),
        (55., 46., COAT),
        (-21., 54., INK),
        (-24., 56., EDGE),
        (-34., 56., INK),
        (-38., 56., PLATE),
        (-99., 64., INK),
        (-105., 68., accent),
        (-112., 68., EDGE),
        (-120., 68., RUBBER),
        (-126., 67., INK),
        (-126., 62., INK),
        (80., 34.5, INK),
    ];
    let radial = |a: f32| v(a.sin(), a.cos(), 0.);
    for i in 0..64 {
        let angle = i as f32 * TAU / 64.;
        let a = radial(angle);
        let b = radial(angle + TAU / 64.);
        let at = |(z, r, _), dir: Vec3| v(0., H, z) + dir * r;
        for q in section.windows(2) {
            m.quad(
                at(q[0], a),
                at(q[1], a),
                at(q[1], b),
                at(q[0], b),
                Mat::metal(q[0].2),
            );
        }
        let upright = i % 16 == 0;
        let tick = if upright {
            4.
        } else if i % 4 == 0 {
            2.4
        } else {
            1.15
        };
        m.obox(
            v(0., H, 83.) + a * 44.,
            v(if upright { 1.8 } else { 0.75 }, tick, 1.),
            z(-angle),
            Mat::lit(if upright { accent } else { STEEL }, 0.35),
        );
        m.obox(
            v(0., H, 74.) + a * 49.,
            v(2., 1.9, 8.),
            z(-angle),
            c(RUBBER),
        );
    }
    for d in [18., -77.] {
        hardware(m, v(0., 131., d), v(55., 35., 21.), RUBBER);
        for side in [-1., 1.] {
            hardware(m, v(side * 32., 126., d), v(13., 15., 17.), EDGE);
        }
    }
    for dir in [Vec3::X, Vec3::Y] {
        let point = |r| v(0., H, -5.) + dir * r;
        rod(m, point(48.), point(63.), 17., INK);
        rod(m, point(62.), point(64.), 17.5, accent);
        rod(m, point(64.), point(72.), 18., EDGE);
        rod(m, point(72.), point(76.), 16., RUBBER);
    }
}

#[derive(Clone, Copy)]
struct Hold {
    grip: Vec3,
    rotation: Quat,
    pump: f32,
    release: f32,
    reload: f32,
}

fn hold(p: &Pose, w: &Weapon, a: &Action, f: &Follow) -> Hold {
    let reload = if w.id == 0 && p.recoil < 1. {
        ease(f.loading)
    } else {
        ease(p.reload / 0.22) * (1. - ease((p.reload - 0.74) / 0.26))
    };
    let swap = ease(p.draw);
    let step = p.speed * (1. - p.air) * (1. - p.dash);
    let stride = (p.stride - 0.57).cos() * step;
    let bob = crate::gait::compression(p.stride - 0.61, p.span.max(1.24)) * step;
    let air = a.flight * (a.fall - a.rise);
    let drop = p.dash + a.impact * 0.72;
    let free = (1. - f.ready) * (1. - reload) * (1. - p.aim);
    let release = (a.wall + a.crest + 0.28 * a.flight) * free;
    let ads = p.aim * (1. - reload);
    let recoil = w.kick * f.kick * (1. - 0.58 * ads);
    let weight = (1. - ads) * (1. - swap);
    let (idle, height, eye_relief) = match w.id {
        1 => (v(149., -179., -402.), 111., 428.),
        2 => (v(168., -222., -344.), 150., 300.),
        3 => (v(183., -263., -373.), 196., 345.),
        4 => (v(164., -207., -328.), 150., 303.),
        5 => (v(152., -194., -396.), 141., 421.),
        _ => (v(167., -219., -349.), 149., 301.),
    };
    let breath = (p.time * 2.75).sin() * (1. - p.speed);
    let offset = v(
        13. * stride - 24. * f.turn - 19. * a.drive.x - 27. * drop,
        3.5 * breath - 8. * bob - 11. * f.lift + 19. * air - 37. * drop - 13. * p.speed,
        6. * stride + 10. * bob - 25. * a.drive.z + 19. * drop,
    );
    let mut grip = idle.lerp(v(0., -height, -eye_relief), ads) + offset * weight;
    let tuck = if w.short() { 0.22 } else { 0.13 };
    let cant = -0.095 + 0.3 * w.cant;
    let mut angles = v(
        0.035 - 0.017 * bob + 0.007 * breath - 0.048 * f.lift + 0.067 * air - 0.20 * drop,
        0.101 + 0.018 * stride + 0.053 * f.turn + tuck * drop,
        cant + 0.035 * stride + 0.074 * a.drive.x + 0.063 * f.turn - 0.32 * drop,
    ) * (1. - ads);
    grip += v(4., -3., 154.) * recoil + Vec3::Z * f.load * 9.;
    angles += v(0.73, 0.09, -0.21) * recoil;
    grip = grip.lerp(v(221., -257., -307.), release);
    angles = angles.lerp(v(0.23, -0.19, -0.57), release);
    let insert = ease((p.reload - 0.66) / 0.084) * (1. - ease((p.reload - 0.744) / 0.10));
    let reload_angle = if w.id == 0 {
        v(0.12, 0.34, 1.06)
    } else if w.id == 5 {
        v(0.20, 0.39, 0.43)
    } else {
        v(0.19, 0.34, -0.85)
    };
    let center = if w.id == 0 {
        v(97., -155., -360.)
    } else {
        v(104., -123., -361.)
    };
    grip = grip.lerp(center, reload) + v(0., 10., -6.) * insert;
    angles = angles.lerp(reload_angle, reload) + v(-0.055, 0., 0.021) * insert;
    grip = grip.lerp(v(171., -451., -274.), swap);
    angles = angles.lerp(v(-0.67, 0.49, -0.77), swap);
    let rotation = y(angles.y) * x(angles.x) * z(angles.z);
    let pump = if w.id == 0 {
        90. * (PI * ease((0.79 - p.recoil) / 0.79)).sin()
    } else {
        0.
    };
    Hold {
        grip,
        rotation,
        pump,
        release,
        reload,
    }
}

fn sleeve(m: &mut Mesh, wrist: Vec3, s: f32) {
    // The same segmented armour and tape as the world model. Aim the
    // elbows below the frame so both cuffs follow their glove sockets.
    let elbow = wrist + (v(272. * s, -492., -82.) - wrist).normalize_or(Vec3::NEG_Y) * 280.;
    // A high handhold can lift the elbow into the shot. Continue the padded
    // sleeve down past the lower edge instead of ending the mesh at the cuff.
    let d = limb(m, elbow, v(260. * s, -514., 0.));
    shell(
        m,
        &[
            (23., 54., 54., 54.),
            (-39., 59., 60., 61.),
            (-d * 0.58, 70., 70., 72.),
            (-d, 84., 86., 86.),
        ],
        16,
        COAT,
    );
    band(m, -64., 25., 67., 68., PLATE);
    band(m, -52., 6., 68., 69., WHITE);
    m.pop();
    m.ball(elbow, v(59., 63., 61.), 14, 8, c(PLATE));
    gauntlet(m, elbow, wrist, s);
    let d = limb(m, elbow, wrist);
    band(m, -d + 11., 14., 43., 44., RUBBER);
    band(m, -d + 23., 4., 47., 48., EDGE);
    band(m, -d + 60., 12., 49., 50., COAT);
    band(m, -d + 73., 4., 50., 50., STEEL);
    // Stitched outer gauntlet and lapped closure.
    for side in [-1., 1.] {
        for i in 0..6 {
            let u = 82. + i as f32 * 13.;
            let radius = 48. + 0.095 * (u - 82.);
            m.push(v(0., -d + u, 0.), y(side * 0.63), 1.);
            block(m, v(0., 0., radius), v(2.2, 7., 3.), EDGE);
            m.pop();
        }
    }
    m.pop();
    m.ball(wrist, v(37., 36., 37.), 14, 8, c(INK));
}

fn glove(m: &mut Mesh, side: f32, open: f32) {
    hand(m, side, open);
    let pad = v(46. * side, 0., -2.).lerp(v(0., 1., 20.), open);
    // The rescue badge is sewn into the dorsal knuckle plate. The plate
    // rotates with the thumb as the hand opens against a wall.
    m.push(pad, y((side + open) * PI * 0.5), 1.);
    casing(m, v(0., 0., 7.), v(33., 32., 4.), 3., INK);
    casing(m, v(0., 0., 10.), v(27., 26., 3.), 2., SHADE);
    cross(m, v(0., 0., 14.), 19., WHITE);
    for sign in [-1., 1.] {
        for i in -2..=2 {
            hardware(m, v(20. * sign, i as f32 * 8., 7.), v(1.6, 4., 1.9), EDGE);
        }
    }
    m.pop();
}

// Small receiver hardware is only visible from behind the sights. Keep
// these screws, painted indices and raised rubber seals out of the world LOD.
fn hardware_detail(m: &mut Mesh, w: &Weapon, g: &Game) {
    let screw = |m: &mut Mesh, p: Vec3| {
        rod(m, p - Vec3::Z * 2., p, 2.6, INK);
        rod(m, p, p + Vec3::Z * 0.55, 1.95, STEEL);
        m.obox(p + Vec3::Z * 0.94, v(2.9, 0.65, 0.25), z(0.56), c(INK));
    };
    if matches!(w.id, 0 | 2) {
        let width = if w.id == 0 { 29. } else { 31. };
        let top = if w.id == 0 { 172. } else { 177. };
        for s in [-1., 1.] {
            hardware(m, v(s * width, 146., -38.), v(7., 33., 4.), EDGE);
            for h in [132., 160.] {
                screw(m, v(s * width, h, -35.));
            }
            m.cuboid(
                v(s * (width - 3.), 149., -38.),
                v(2., 7., 2.),
                Mat::lit(w.accent, 1.2),
            );
        }
        hardware(m, v(0., top, -38.), v(42., 7., 5.), PLATE);
        for j in -2..=2 {
            hardware(m, v(j as f32 * 6., top, -35.), v(2., 4., 1.), EDGE);
        }
    }
    let (h, d) = if w.short() {
        (75., if w.id == 1 { 42. + g.recoil * 42. } else { 32. })
    } else {
        (107., 42.)
    };
    casing(m, v(0., h, d), v(37., 17., 8.), 3., INK);
    hardware(m, v(0., h, d + 5.9), v(24., 11., 1.1), RUBBER);
    for s in [-1., 1.] {
        screw(m, v(s * 14.5, h, d + 6.));
    }
    if w.id == 1 {
        cross(m, v(0., h, d + 7.), 8., WHITE);
    } else {
        let full = g.mag_capacity().max(1);
        let rounds = g.magazine().min(full);
        let color = if 4 * rounds <= full { RED } else { w.accent };
        for i in 0..6 {
            let active = i * full < rounds * 6;
            m.cuboid(
                v(i as f32 * 3.6 - 9., h, d + 6.9),
                v(2.3, 5.8, 0.6),
                if active {
                    Mat::lit(color, 1.1)
                } else {
                    c(EDGE)
                },
            );
        }
    }
    if !w.short() {
        // Unit engraving on the angled left side of the breech.
        hardware(m, v(-34., 79., -43.), v(3., 29., 94.), INK);
        m.text(
            v(-36., 81., -43.),
            Vec3::Z,
            Vec3::Y,
            "RESCUE  07",
            11.,
            Mat::lit(WHITE, 0.37),
        );
        hardware(m, v(-36., 71., -43.), v(1.5, 2., 66.), w.accent);
        for i in 0..4 {
            m.obox(
                v(-34., 83., -103. - 8. * i as f32),
                v(4., 26., 3.),
                x(0.27),
                c(EDGE),
            );
        }
    }
}

pub fn first_person(m: &mut Mesh, g: &Game, t: f32, cam: &CameraData) -> Vec3 {
    let p = player_pose(g, t);
    let f = &g.movement.follow;
    let w = Weapon::equipped(&p);
    let a = Action::sample(&p, f);
    let Hold {
        grip,
        rotation,
        pump,
        release,
        reload,
    } = hold(&p, &w, &a, f);
    let camera = Quat::from_mat4(&cam.view).conjugate();
    m.push(cam.position, camera, 0.001);
    m.push(grip, rotation, 1.);
    let muzzle = grip + rotation * gun(m, &p, pump, &w, true);
    hardware_detail(m, &w, g);
    glove(m, 1., 0.);
    m.pop();
    sleeve(m, grip + rotation * v(32., -13., 37.), 1.);
    let well = grip + rotation * w.well;
    let mut support = grip + rotation * (w.foregrip + Vec3::Z * pump);
    if w.id == 0 {
        support = support.lerp(well, reload);
    }
    let pocket = v(-97., -401., -310.);
    let mut left = if p.reload < 0.18 {
        support.lerp(well, ease(p.reload / 0.18))
    } else if p.reload < 0.44 {
        well.lerp(pocket, ease((p.reload - 0.18) / 0.26))
    } else if p.reload < 0.75 {
        let u = ease((p.reload - 0.44) / 0.31);
        pocket.lerp(well, u) - v(72., 24., -23.) * (PI * u).sin()
    } else {
        well.lerp(support, ease((p.reload - 0.75) / 0.25))
    };
    let reach = v(
        -221.,
        14. + 132. * p.stride.sin(),
        -438. + 55. * p.stride.cos(),
    )
    .lerp(v(-274., -151., -399.), a.crest);
    left = left.lerp(reach, release);
    let cradle = if w.short() || w.id == 4 { 0.22 } else { 1.23 };
    let support_q = rotation * x(0.11 + 0.19 * reload) * z(cradle * (1. - reload));
    let q = support_q.slerp(x(-1.13 * a.crest) * z(0.16), release);
    m.push(left, q, 1.);
    glove(m, -1., release);
    if (0.19..0.76).contains(&p.reload) {
        match w.id {
            0 => {
                rod(m, v(0., 0., -47.), v(0., 0., 38.), 13., RED);
                rod(m, v(0., 0., 23.), v(0., 0., 39.), 14., AMBER);
            }
            5 => {
                tube_z(m, 0., -32., 12., 32., AMBER);
                tube_z(m, 0., 11., 28., 29., INK);
            }
            _ => magazine(m, w.id, w.accent),
        }
    }
    m.pop();
    sleeve(
        m,
        left + q * v(-34., -9., 40.).lerp(v(0., -49., 12.), release),
        -1.,
    );
    m.pop();
    cam.position + camera * muzzle * 0.001
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(eye: Vec3, forward: Vec3, fov: f32) -> CameraData {
        CameraData::look_at(
            eye,
            eye + forward,
            Vec3::Y,
            fov.to_radians(),
            16. / 9.,
            0.035,
        )
    }

    fn weapon(id: u8) -> Game {
        let mut g = Game::new(7);
        g.pistol = id == 1;
        g.gun = if g.pistol { 0 } else { id };
        assert_eq!(g.weapon_id(), id);
        g
    }

    #[test]
    fn successive_shells_keep_the_loading_port_exposed() {
        let mut g = weapon(0);
        g.ammo = 1;
        g.reserve = 4;
        let pose = |game: &Game| {
            let p = player_pose(game, game.time);
            let f = &game.movement.follow;
            hold(&p, &Weapon::equipped(&p), &Action::sample(&p, f), f)
        };
        let mut old = pose(&g);
        let mut inserts = 0;
        for i in 0..120 {
            g.tick(crate::game::Input {
                reload: i == 0,
                ..Default::default()
            });
            let next = pose(&g);
            if g.events.contains(&crate::game::Event::Shell) {
                inserts += 1;
                if inserts < 4 {
                    assert!(next.reload > 0.95);
                    assert!(old.grip.distance(next.grip) < 1.);
                }
            }
            old = next;
        }
        assert_eq!(inserts, 4);
        assert_eq!(old.reload, 0.);
    }

    #[test]
    fn all_six_sights_keep_the_centre_ray_clear() {
        let mut m = Mesh::default();
        for id in 0..6 {
            let mut g = weapon(id);
            g.aim = 1.;
            g.movement.sprint = 1.;
            g.movement.follow.turn = 0.87;
            let cam = camera(Vec3::ZERO, Vec3::NEG_Z, if id == 3 { 26. } else { 46. });
            m.vertices.clear();
            let muzzle = first_person(&mut m, &g, 1., &cam);
            assert!(muzzle.x.abs() < 1e-4 && muzzle.z < -0.4);
            assert!(m.trans.is_empty());
            // The optical aperture must be real geometry. Neither the
            // stock nor a near-plane triangle can cover the centre pixel.
            for face in m.vertices.as_chunks::<3>().0 {
                let [a, b, c] = face.map(|p| Vec3::from_array(p.pos));
                if a.z.max(b.z).max(c.z) > -0.035 {
                    continue;
                }
                let edges = [a.cross(b).z, b.cross(c).z, c.cross(a).z];
                let occluded = edges.iter().all(|&e| e >= 0.) || edges.iter().all(|&e| e <= 0.);
                assert!(
                    !occluded || (b - a).cross(c - a).z.abs() < 1e-12,
                    "weapon {id} obscures reticle with {a:?} {b:?} {c:?}"
                );
            }
        }
    }

    #[test]
    fn muzzle_follows_camera_through_stride_reload_and_recoil() {
        let mut mesh = Mesh::default();
        let idle = camera(Vec3::ZERO, Vec3::NEG_Z, 68.);
        let moving = camera(v(-18., 5., 33.), v(0.57, -0.71, 0.23), 68.);
        for id in 0..6 {
            let mut g = weapon(id);
            for frame in 0..24 {
                let u = frame as f32 / 24.;
                g.stride = u * TAU;
                g.movement.sprint = 1.;
                g.movement.cadence = 8.6;
                g.movement.follow.kick = 1. - u;
                g.reload = u;
                mesh.vertices.clear();
                let local = first_person(&mut mesh, &g, u, &idle);
                assert!(local.z < -0.2);
                mesh.vertices.clear();
                let world = first_person(&mut mesh, &g, u, &moving);
                assert!(local.distance(moving.view.transform_point3(world)) < 1e-5);
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|vertex| Vec3::from_array(vertex.pos).is_finite()
                            && Vec3::from_array(vertex.normal).is_finite())
                );
            }
        }
    }
}
