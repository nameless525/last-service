use crate::{
    district::District,
    districts,
    effects::Effects,
    game::{Game, Phase},
    geo::{Mat, Mesh, v},
    hero, infected, landmarks, station, street, terrain,
};
use sapphire_math::{Quat, Vec3};
use sapphire_render::CameraData;
pub fn build(map: &District) -> Mesh {
    let mut world = Mesh::default();
    terrain::build(&mut world, map);
    districts::build(&mut world, map);
    if map.id == 0 {
        station::build(&mut world);
    } else {
        landmarks::build(&mut world, map);
    }
    infrastructure(&mut world, map);
    crate::aftermath::build(&mut world, map);
    if matches!(map.id, 0 | 3) {
        street::build(&mut world, map.id);
    } else {
        street::forecourt(&mut world, map);
    }
    report!(
        "{} • {} triangles • {} luminaires",
        crate::district::NAMES[map.id as usize],
        world.vertices.len() / 3,
        world.lights.len()
    );
    world
}
fn shade(m: &mut Mesh, p: Vec3, r: f32) {
    let p = p + Vec3::Y * 0.028;
    for i in 1..=4 {
        let s = r * (i as f32 * 0.26);
        m.oval(
            p,
            v(s, 0.002, s * 0.79),
            Quat::IDENTITY,
            12,
            2,
            Mat::new(0x09071a).alpha(0.22),
        );
    }
}
fn terminals(m: &mut Mesh, g: &Game, t: f32) {
    let y = Vec3::Y;
    if let Some(d) = g.defense
        && d.wave == 0
        && d.remaining > 0
    {
        let origin = g.kiosks[d.site].pos;
        let r = (14f32.powi(2) - (g.pos.y - origin.y).powi(2))
            .max(0.)
            .sqrt();
        let hint = Mat::lit(
            if g.pos.distance(origin) > 14. {
                0xff4132
            } else {
                0xffa854
            },
            1.7,
        );
        if r > 1. {
            for i in 0..96 {
                let angle = i as f32 * std::f32::consts::TAU / 96.;
                let (s, c) = angle.sin_cos();
                let mut a = origin + v(s * r, 0., c * r);
                a.y = g.map.floor(a.with_y(g.pos.y + 0.65), 0.01) + 0.045;
                if (a.y - g.pos.y).abs() < 1.2 {
                    m.tube(a, a + v(c, 0., -s) * 0.46, 0.026, 0.026, 4, hint);
                }
            }
        }
    }
    for (i, k) in g.kiosks.iter().enumerate() {
        let on = k.progress >= 1.;
        let col = if on { 0x63ffe0 } else { 0xffb845 };
        let metal = Mat::new(0x313748);
        let light = Mat::lit(col, 2. + (t * 4.).sin() * 0.4);
        let p = k.pos;
        m.push(p, Quat::IDENTITY, 1.);
        m.cuboid(v(0., 0.1, 0.), v(0.85, 0.2, 0.85), metal);
        m.cuboid(v(0., 0.7, 0.), v(0.61, 1.17, 0.61), Mat::new(0xaa5c25));
        m.cuboid(v(0., 1.18, 0.), v(0.65, 0.39, 0.65), metal);
        m.cuboid(v(0., 1.28, 0.), v(0.68, 0.05, 0.68), light);
        m.tube(y * 1.37, y * 1.52, 0.12, 0.1, 10, light);
        for j in 0..4 {
            m.push(
                Vec3::ZERO,
                Quat::from_rotation_y(j as f32 * std::f32::consts::FRAC_PI_2),
                1.,
            );
            m.cuboid(v(0., 0.62, 0.305), v(0.52, 0.67, 0.02), metal);
            m.text(
                v(0., 0.77, 0.32),
                Vec3::X,
                y,
                ["01", "02", "03"][i],
                0.28,
                light,
            );
            m.text(
                v(0., 1.105, 0.329),
                Vec3::X,
                y,
                if on { "ON LINE" } else { "POWER" },
                0.10,
                light,
            );
            for n in 0..6 {
                m.cuboid(
                    v(0., 0.36 + n as f32 * 0.041, 0.32),
                    v(0.39, 0.016, 0.03),
                    Mat::new(0x0e1018),
                )
            }
            m.pop();
        }
        m.pop();
        m.glow(p + y * 1.46, 0.78, col, 0.97);
        m.light(p + y * 1.64, col, 3.6, 5.);
        if !on {
            m.tube(
                p + y * 1.6,
                p + y * 4.6,
                0.085,
                0.01,
                6,
                Mat::lit(col, 1.5).alpha(0.12),
            )
        }
        shade(m, p, 0.77);
    }
    for (i, p) in g.pickups.iter().enumerate() {
        if m.eye.distance_squared(p.pos) > 65. * 65. {
            continue;
        }
        let c = if p.health { 0x56ffce } else { 0xeec186 };
        let l = Mat::lit(c, 1.6);
        m.push(
            p.pos + y * (0.31 + 0.032 * (t * 3. + i as f32).sin()),
            Quat::from_rotation_y(t * 0.8),
            1.,
        );
        m.cuboid(Vec3::ZERO, v(0.48, 0.29, 0.26), Mat::skin(0x303d47));
        for z in [-0.136, 0.136] {
            if p.health {
                m.cuboid(v(0., 0., z), v(0.2, 0.058, 0.012), l);
                m.cuboid(v(0., 0., z), v(0.058, 0.2, 0.012), l);
            } else {
                for n in -1..=1 {
                    m.cuboid(v(n as f32 * 0.078, 0., z), v(0.042, 0.16, 0.012), l)
                }
            }
        }
        m.pop();
        m.glow(p.pos + y * 0.24, 0.65, c, 0.4);
    }
}
pub fn draw(m: &mut Mesh, g: &Game, e: &Effects, cam: &CameraData, t: f32, open: f32) {
    let eye = cam.position;
    let inv = cam.view.transpose();
    m.clear(eye, inv.x_axis.truncate(), inv.y_axis.truncate());
    if g.map.id == 0 {
        station::animate(m, t, open);
    } else {
        landmarks::animate(m, &g.map, t, open);
    }
    terrain::animate(m, &g.map, t, eye);
    props(m, g, t, eye);
    if matches!(g.map.id, 0 | 3) {
        street::animate(m, t);
    }
    terminals(m, g, t);
    crate::armory::draw(m, g, t);
    let shoulder = eye.distance_squared(g.camera()) < 0.0001;
    let pov = g.first_person && shoulder;
    let dist = eye.distance(g.pos + Vec3::Y * 1.5);
    let muzzle = if pov {
        std::mem::swap(&mut m.foreground, &mut m.vertices);
        let muzzle = hero::first_person(m, g, t, cam);
        std::mem::swap(&mut m.foreground, &mut m.vertices);
        muzzle
    } else if dist > 0.35 {
        shade(m, g.pos.with_y(g.map.floor(g.pos, 0.)), 0.69);
        let start = m.vertices.len();
        let muzzle = hero::player(m, g, t);
        if shoulder && dist < 0.83 {
            let visibility = ((dist - 0.35) / 0.48).clamp(0., 1.);
            for v in &mut m.vertices[start..] {
                v.rgba[3] = (v.rgba[3] as f32 * visibility) as u8;
            }
        }
        muzzle
    } else {
        g.muzzle()
    };
    for z in &g.enemies {
        let dist = eye.distance(z.pos);
        if (cam.view.transform_point3(z.pos).z > (if z.kind == 27 { 7. } else { 2. }) && dist > 4.)
            || dist < 0.22
        {
            continue;
        }
        let veil = crate::wither::begin(m);
        shade(
            m,
            z.pos.with_y(g.map.floor(z.pos, 0.)),
            if z.is_boss() || z.is_elite() {
                1.3
            } else {
                0.6
            },
        );
        // Leave the threat in the world, but dissolve its silhouette when it
        // passes through the spring arm between the player and the lens.
        let start = m.vertices.len();
        let trans = m.trans.len();
        let mut motion = z.gait.motion;
        let retract = |a: f32| {
            if matches!(z.kind, 41 | 52) && z.stage != 1 && (0.70..0.94).contains(&a) {
                0.94 + (a - 0.7) * 0.25
            } else {
                a
            }
        };
        motion.attack = motion.attack.map(retract);
        infected::draw(
            m,
            &infected::Pose {
                motion,
                bound: z.bound,
                pos: z.pos,
                yaw: z.gait.facing.unwrap_or(z.yaw),
                time: t - (z.dead - 1. / 0.95).max(0.),
                stride: z.gait.stride,
                span: z.gait.span,
                travel: Quat::from_rotation_y(z.gait.facing.unwrap_or(z.yaw)) * z.gait.travel,
                speed: z.gait.blend,
                district: g.map.id,
                train: z.train,
                reach: if z.attack > 0.
                    || (z.dead > 0.
                        && matches!(z.kind, 35 | 41 | 52)
                        && motion.attack.is_some_and(|a| a > 0.))
                {
                    z.target - z.pos
                } else {
                    Vec3::ZERO
                },
                climb: if z.kind == 25 {
                    let s = Vec3::new(z.yaw.cos(), 0., z.yaw.sin());
                    let eye = z.pos + Vec3::Y * 1.8;
                    let gap = g.map.trace(eye, s, 0.15).min(g.map.trace(eye, -s, 0.15));
                    ((3.7 - gap) / 2.6).clamp(0., 1.)
                } else {
                    z.gait.reach
                },
                vy: z.vy,
                attack: retract(z.attack),
                hurt: z.gait.flinch,
                dead: (z.dead * 0.95).min(1.),
                kind: z.kind,
                id: z.id,
                distance: dist,
            },
        );
        crate::ragdoll::deform(m, start, trans, z, &g.map);
        if shoulder && dist < 4.6 {
            let to_actor = z.pos - g.pos;
            let ahead = to_actor.dot(Vec3::new(g.yaw.sin(), 0., -g.yaw.cos()));
            if ahead < 0.14 {
                let alpha = (((ahead + 0.74) / 0.88).clamp(0., 1.) * 255.) as u8;
                for v in &mut m.vertices[start..] {
                    v.rgba[3] = alpha;
                }
            }
        }
        crate::wither::draw(m, veil, z, g.haunt.reduced);
    }
    if g.phase == Phase::Boss
        && let Some(b) = g.boss()
    {
        m.light(b.pos + Vec3::Y * 3., 0xff2542, 4., 12.);
    }
    crate::aftermath::draw(m, g, t);
    crate::incidents::draw(m, g, t);
    e.draw(m, g, muzzle, eye);
}
fn infrastructure(m: &mut Mesh, map: &District) {
    let y = Vec3::Y;
    let metal = Mat::new(0x233346);
    let ice = Mat::lit(0x65ffec, 2.1);
    for &p in &map.pads {
        for (h, r, mat) in [
            (0.055, 1.48, metal),
            (0.062, 1.37, ice),
            (0.07, 1.29, metal),
        ] {
            m.tube(p + y * (h - 0.008), p + y * h, r, r, 24, mat);
        }
        for i in 0..12 {
            let a = std::f32::consts::TAU * i as f32 / 12.;
            let dir = v(a.sin(), 0., a.cos());
            m.beam(
                p + dir * 1.15 + y * 0.077,
                p + dir * 1.26 + y * 0.077,
                0.07,
                0.03,
                ice,
            );
        }
        for i in -1..=1 {
            let q = p + v(0., 0.076, i as f32 * 0.39);
            for side in [-1., 1.] {
                m.beam(
                    q + v(0.62 * side, 0., 0.18),
                    q - v(0., 0., 0.13),
                    0.08,
                    0.046,
                    ice,
                );
            }
        }
        m.light(p + y * 0.51, 0x38fff5, 2.4, 4.3);
    }
    for &p in &map.traps {
        m.cuboid(p + y * 0.022, v(2.8, 0.05, 1.52), metal);
        for k in -6..=6 {
            m.cuboid(
                p + v(k as f32 * 0.19, 0.055, 0.),
                v(0.07, 0.01, 1.14),
                Mat::lit(0xff6334, 0.75),
            );
        }
        for s in [-1., 1.] {
            m.cuboid(
                p + v(0., 0.058, 0.69 * s),
                v(2.68, 0.012, 0.064),
                Mat::lit(0xffb033, 1.),
            );
        }
    }
}
fn props(m: &mut Mesh, g: &Game, t: f32, eye: Vec3) {
    for &p in &g.map.pads {
        if eye.distance_squared(p) > 45. * 45. {
            continue;
        }
        for n in 0..3 {
            let k = (t * 0.75 + n as f32 / 3.).fract();
            m.glow(
                p + Vec3::Y * (0.2 + k * 1.48),
                0.65,
                0x45faff,
                (1. - k) * 0.37,
            );
            for s in [-1., 1.] {
                let q = p + Vec3::Y * (0.25 + 1.11 * k);
                m.beam(
                    q + v(0.28 * s, 0., 0.),
                    q + v(0., 0.17, 0.),
                    0.045,
                    0.035,
                    Mat::lit(0x72fffb, 2.).alpha(0.9 * (1. - k)),
                );
            }
        }
    }
    for &p in &g.barrels {
        if eye.distance_squared(p) > 72. * 72. {
            continue;
        }
        let y = Vec3::Y;
        m.tube(p, p + y * 1.18, 0.394, 0.394, 12, Mat::lit(0xb82a26, 0.32));
        for h in [0.08, 0.32, 0.85, 1.14] {
            m.tube(
                p + y * h,
                p + y * (h + 0.043),
                0.41,
                0.41,
                12,
                if h > 1. {
                    Mat::lit(0xff5825, 2.)
                } else {
                    Mat::new(0x211e2d)
                },
            );
        }
        for d in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
            let center = p + y * 0.58 + d * 0.397;
            m.text(center, y.cross(d), y, "!", 0.33, Mat::lit(0xffd974, 1.3));
        }
    }
}
