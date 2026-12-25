use super::*;
use crate::{district::COLORS, geo::Mat, hero};
use sapphire_math::Quat;
use std::f32::consts::PI;

const COAL: Mat = Mat::new(0x0d0b19);
const BLACK: Mat = Mat::new(0x030208);
const IVORY: Mat = Mat::eye(0xded9c9, 0.24);
const RED: Mat = Mat::flesh(0x7a1e31);

fn face_dir(p: Vec3) -> Quat {
    Quat::from_rotation_y(p.x.atan2(p.z))
}

// Keep the opaque depth test even for partially dissolved figures.
fn dissolve(m: &mut Mesh, start: usize, opacity: f32) {
    for vertex in &mut m.vertices[start..] {
        vertex.rgba[3] = (255. * opacity.clamp(0., 1.)) as u8;
    }
}

pub(super) fn passenger(m: &mut Mesh, g: &Game, p: Vec3, facing: Vec3, i: usize, age: f32) {
    let start = m.vertices.len();
    let height = [0.92, 1.02, 1., 1.09, 0.96][i];
    let coat = Mat::new(0x110f1c);
    let lining = Mat::new(0x2e2633);
    let ticket = Mat::eye(COLORS[g.map.id as usize], 0.75);
    let body = face_dir(facing);
    m.push(p, body, height);
    for s in [-1., 1.] {
        let foot = v(s * 0.094, 0.055, 0.012 * s);
        m.ball(foot + Vec3::Z * 0.047, v(0.066, 0.056, 0.127), 7, 4, BLACK);
        m.tube(foot, foot + Vec3::Y * 0.86, 0.052, 0.096, 7, COAL);
        let shoulder = v(s * 0.176, 1.31, 0.);
        let wrist = v(s * 0.237, 0.665, 0.022);
        m.tube(shoulder, wrist, 0.079, 0.049, 7, coat);
        m.ball(shoulder, v(0.073, 0.079, 0.093), 7, 4, coat);
        m.ball(
            wrist - Vec3::Y * 0.032,
            v(0.033, 0.073, 0.036),
            6,
            4,
            lining,
        );
        if s > 0. {
            m.beam(wrist, wrist - Vec3::Y * 0.108, 0.028, 0.082, lining);
            m.cuboid(wrist - Vec3::Y * 0.245, v(0.124, 0.316, 0.432), COAL);
            m.cuboid(
                wrist + v(0.064, -0.168, 0.129),
                v(0.008, 0.046, 0.069),
                ticket,
            );
        }
    }
    m.ball(v(0., 1.12, 0.), v(0.213, 0.305, 0.14), 8, 6, coat);
    m.tube(
        v(0., 0.71 - i as f32 * 0.033, 0.),
        v(0., 1.23, 0.),
        0.212,
        0.16,
        8,
        coat,
    );
    m.tube(v(0., 1.295, 0.), v(0., 1.511, 0.), 0.095, 0.062, 7, BLACK);
    m.cuboid(v(0.088, 1.266, 0.134), v(0.051, 0.075, 0.01), ticket);

    // Two knocks, then one. The shoulders never turn.
    let turn =
        ease((age - [0.42, 0.65, 1.46, 0.65, 0.42][i]) * if g.haunt.reduced { 2. } else { 7. });
    let toward = body.inverse() * (m.eye - p);
    let rot = Quat::IDENTITY.slerp(face_dir(toward), turn)
        * Quat::from_rotation_z((0.34 + 0.09 * i as f32) * turn)
        * Quat::from_rotation_x(0.51 * (1. - turn));
    m.push(v(0., 1.569, 0.021), rot, 1.);
    m.ball(Vec3::ZERO, v(0.108, 0.147, 0.108), 9, 6, BLACK);
    m.ball(v(0., 0.061, -0.015), v(0.123, 0.113, 0.119), 8, 5, COAL);
    if g.map.id == 0 || g.map.id == 4 {
        m.tube(v(0., 0.088, 0.), v(0., 0.158, 0.), 0.127, 0.141, 9, coat);
        m.ball(v(0., 0.086, 0.089), v(0.115, 0.009, 0.113), 8, 3, BLACK);
        m.cuboid(v(0., 0.128, 0.137), v(0.028, 0.029, 0.008), ticket);
    }
    if turn > 0.2 {
        for s in [-1., 1.] {
            m.ball(
                v(0.048 * s, 0.009, 0.103),
                v(0.014, 0.008 * turn, 0.011),
                6,
                3,
                Mat::eye(0xffecd6, 1.72),
            );
        }
        m.ball(
            v(0., -0.078, 0.091),
            v(0.025, 0.041, 0.007),
            7,
            4,
            Mat::eye(0x97304a, 0.57),
        );
    }
    m.pop();
    // Drowned commuters still carry their umbrellas.
    if g.map.id == 1 || g.map.id == 5 {
        m.tube(
            v(-0.25, 0.56, 0.),
            v(-0.25, 2.06, 0.),
            0.014,
            0.009,
            5,
            lining,
        );
        m.tube(v(-0.25, 1.79, 0.), v(-0.25, 2., 0.), 0.482, 0.033, 10, COAL);
        m.tube(
            v(-0.25, 1.77, 0.),
            v(-0.25, 1.79, 0.),
            0.486,
            0.482,
            10,
            lining,
        );
    }
    m.pop();
    dissolve(
        m,
        start,
        0.91 * ease((age - 0.06 * i as f32) * 2.9) * ease((3.75 - age - 0.064 * i as f32) * 2.1),
    );
}

pub(super) fn double(m: &mut Mesh, g: &Game, feet: Vec3, walked: f32, age: f32) {
    let look = m.eye - feet;
    let start = m.vertices.len();
    let stride = 4.9 * walked;
    // Copy Rin's equipped weapon and reload, though this one never fires.
    hero::draw(
        m,
        &hero::Pose {
            pos: feet,
            yaw: look.x.atan2(-look.z),
            pitch: -0.21,
            time: g.time,
            stride,
            speed: 0.66,
            span: 1.28,
            travel: -Vec3::Z,
            draw: 0.52,
            vault: 0.,
            dash: 0.,
            recoil: 0.,
            reload: g.reload,
            pistol: g.pistol,
            weapon: g.weapon_id(),
            aim: 0.,
            air: 0.,
            vy: 0.,
            climb: 0.,
            land: 0.,
        },
    );
    let twist = ease((age - 0.51) * 1.7);
    let tilt = Quat::from_axis_angle(look.normalize(), twist * 1.87);
    let pivot = feet + Vec3::Y * 1.46;
    for a in &mut m.vertices[start..] {
        let p = Vec3::from_array(a.pos);
        let q = ease((p.y - feet.y - 1.455) * 12.);
        if q > 0. {
            a.pos = p
                .lerp(pivot + tilt * (p - pivot + Vec3::Y * (twist * 0.139)), q)
                .to_array();
            a.normal = tilt.mul_vec3(Vec3::from_array(a.normal)).to_array();
        }
        let [r, b, c, _] = a.rgba;
        a.rgba = if r > b.saturating_mul(2) {
            [130, 8, 32, 255]
        } else {
            [r / 3, b / 3, c / 2, 255]
        };
        a.data[0] = 0.07;
    }
    m.push(pivot, tilt * face_dir(look), 1.);
    for side in [-1., 1.] {
        m.ball(
            v(side * 0.041, 0.117 + twist * 0.139, 0.182),
            v(0.013, 0.007, 0.006),
            7,
            4,
            Mat::eye(0xf2fdff, 2.65),
        );
    }
    m.pop();
    dissolve(m, start, 0.82 * ease(age * 3.2));
}

fn hand(m: &mut Mesh, s: f32, open: f32) {
    let wrist = v(s * 225., -204., -63.);
    let palm = v(s * (167. - open * 26.), -58., 107. + open * 53.);
    let shoulder = v(s * 171., -217., -218.);
    m.tube(shoulder, wrist, 62., 38., 11, COAL);
    m.ball(shoulder, v(67., 62., 62.), 10, 6, COAL);
    m.tube(
        wrist,
        wrist.lerp(palm, 0.24),
        38.,
        34.,
        11,
        Mat::cloth(0x433745),
    );
    m.tube(wrist, palm, 28., 21., 9, COAL);
    m.oval(
        palm,
        v(35., 61., 20.),
        Quat::from_rotation_z(-s * 0.48),
        11,
        7,
        Mat::flesh(0x9e9396),
    );
    for i in 0..5 {
        let n = i as f32 - 2.;
        let thumb = i == 0;
        let root = palm + v(s * n * 15., if thumb { -8. } else { 37. - n * n * 4. }, 3.);
        let len = if thumb { 32. } else { 57. - n * n * 5. };
        let joint = root
            + v(
                s * if thumb { -34. } else { n * 10. - 22. * open },
                len,
                33. + open * 13.,
            );
        let bend = joint + v(s * (n * 7. - 20. * open), len * 0.69, -4.);
        let tip = bend + v(-s * 8., len * 0.22, -24. * open);
        m.tube(root, joint, 9., 7., 8, Mat::flesh(0xcabdb6));
        m.ball(joint, Vec3::splat(7.8), 7, 5, IVORY);
        m.tube(joint, bend, 7., 5., 7, IVORY);
        m.tube(bend, tip, 5.6, 3.8, 7, RED);
        m.tube(tip, tip + v(-s * 4., 1., -17.), 4., 0., 6, BLACK);
        let fold = palm + v(s * n * 8., 3., 21. - n * n * 1.4);
        let tendon = palm + v(s * n * 4., -35., 15.);
        m.tube(root + Vec3::Z * 8., fold, 3.7, 1.7, 6, Mat::flesh(0xc9a999));
        m.tube(fold, tendon, 1.7, 0.3, 6, RED);
        m.tube(bend + Vec3::Z * 4., tip, 2.8, 1., 5, BLACK);
    }
}

fn mouth(m: &mut Mesh, open: f32) {
    let jaw = 71. + 101. * open;
    let arc = |u: f32, upper: bool| {
        let q = 1. - u * u;
        v(
            u * (82. - 12. * open),
            if upper {
                -23. - 25. * q
            } else {
                -23. - jaw * q
            },
            119. - 45. * u * u,
        )
    };
    let mut prev = [arc(-1., true), arc(-1., false)];
    for i in 1..=28 {
        let u = i as f32 / 14. - 1.;
        let top = arc(u, true);
        let bottom = arc(u, false);
        let next = [top, bottom];
        m.quad(prev[0], top, bottom, prev[1], BLACK);
        for j in 0..2 {
            let sign = if j == 0 { -1. } else { 1. };
            let rim = next[j];
            let from = prev[j];
            m.tube(from, rim, 7., 7., 8, RED);
            m.tube(
                from + Vec3::Z * 6.,
                rim + Vec3::Z * 6.,
                1.,
                1.,
                6,
                Mat::eye(0xcf685b, 0.38),
            );
            if i % 2 == 1 && (3..=25).contains(&i) {
                let base = (rim + from) * 0.5 + Vec3::Z * 6.;
                let len = (1. - u * u) * (14. + (i as f32 * 14.).sin() * 3. + 5. * open);
                let end = base + v(-u * 4., sign * len, 5. * u.abs());
                m.tube(base, end, 5.2, 4. - 1.8 * u.abs(), 7, IVORY);
                m.tube(
                    end,
                    end + v(0., sign * 1.8, -0.5),
                    3.,
                    0.,
                    6,
                    Mat::eye(0xe5d7be, 0.34),
                );
            }
        }
        if i % 5 == 0 || i == 7 {
            let mid = top.lerp(bottom, 0.58) + v(2., 7., 3.);
            let wet = Mat::eye(0xe5aaa1, 0.22);
            m.tube(top + Vec3::Z * 3., mid, 1.4, 0.41, 5, wet);
            m.tube(mid, bottom + Vec3::Z * 3., 0.41, 2., 5, wet);
        }
        prev = next;
    }
}

fn portrait(m: &mut Mesh, open: f32, t: f32) {
    let skin = Mat::flesh(0xe5d8c8);
    let chin = -81. - 99. * open;
    m.ball(v(0., -309., -221.), v(216., 170., 116.), 18, 10, COAL);
    m.tube(
        v(0., -235., -199.),
        v(0., -52., -60.),
        68.,
        49.,
        12,
        Mat::flesh(0x977682),
    );
    m.oval(
        v(0., -198., -169.),
        v(136., 41., 110.),
        Quat::from_rotation_x(-0.42),
        14,
        8,
        Mat::cloth(0x801229),
    );
    m.ball(v(0., 13., 0.), v(109., 132., 104.), 24, 17, skin);
    m.ball(v(0., chin, 42.), v(54., 28., 60.), 16, 9, skin);
    m.ball(v(0., 61., -34.), v(128., 132., 105.), 18, 12, COAL);
    m.oval(
        v(0., 0., 99.),
        v(12., 39., 14.),
        Quat::from_rotation_x(-0.42),
        14,
        9,
        skin,
    );
    m.ball(v(0., -26., 114.), v(16., 11., 12.), 14, 8, skin);
    for s in [-1., 1.] {
        m.ball(v(s * 9., -31., 120.), v(4., 2.4, 3.), 8, 5, BLACK);
        m.tube(
            v(s * 89., -27., 31.),
            v(s * 39., chin, 52.),
            25.,
            17.,
            11,
            skin,
        );
        m.oval(
            v(s * 64., -10., 71.),
            v(29., 26., 20.),
            Quat::from_rotation_y(s * 0.36),
            12,
            8,
            skin,
        );
        let eye = v(s * 46., 25. + s * 4., 94.);
        let rot = Quat::from_rotation_z(s * 0.19);
        m.tube(v(s * 19., 59., 97.), v(s * 51., 71., 81.), 3., 3.5, 6, COAL);
        m.tube(v(s * 51., 71., 81.), v(s * 87., 57., 61.), 3.5, 0., 6, COAL);
        for i in 0..8 {
            let a = i as f32 * 0.21;
            let hair = v(s * (23. + 18. * a.sin()), 149. - 23. * a, 49. + 15. * a);
            let temple = v(s * (52. + 13. * a.sin()), 82. - 18. * a, 95.);
            m.tube(hair, temple, 2., 1.3, 5, BLACK);
            m.tube(
                temple,
                eye + v(s * (21. + 13. * a.sin()), -29. - 15. * a, 6.),
                1.3,
                0.,
                5,
                BLACK,
            );
        }
        m.oval(eye, v(36., 30., 16.), rot, 17, 10, Mat::flesh(0x561727));
        m.oval(eye + Vec3::Z * 6., v(34., 27., 15.), rot, 17, 9, BLACK);
        let iris = eye + v(-s * 3., 1., 14.);
        m.ball(iris, v(18., 18., 14.), 16, 10, Mat::eye(0xfef8d4, 0.74));
        m.ball(
            iris + Vec3::Z * 13.,
            v(6., 7., 2.),
            13,
            7,
            Mat::eye(0x970b1b, 0.52),
        );
        m.ball(iris + Vec3::Z * 15., v(3., 5., 1.), 9, 6, BLACK);
        m.ball(
            iris + v(-2., 3., 16.),
            Vec3::splat(1.7),
            8,
            4,
            Mat::eye(0xffffff, 2.),
        );
        for i in 0..5 {
            let grim = eye + v((i as f32 - 2.) * 9., -14., 17.);
            m.tube(
                grim,
                grim + v(s * 3., -23. - (i as f32 * 9.).cos() * 12., -12.),
                3.,
                0.,
                6,
                BLACK,
            );
        }
        for i in 0..19 {
            let n = i as f32;
            let a = 0.3 + n * 0.073;
            let root = v(s * 116. * a.sin(), 80. + 88. * a.cos(), 30.);
            let mid = v(s * (87. + n * 2.4), 30. - 6. * n, 93. - 3. * n);
            let end = v(
                s * (135. + 5. * n + 23. * (n * 11. + t * 7.).sin()),
                -175. - 74. * n.cos(),
                -68. - n * 9.,
            );
            m.tube(root, mid, 11., 8., 6, if i % 3 == 0 { COAL } else { BLACK });
            m.tube(mid, end, 8., 0., 6, BLACK);
        }
        hand(m, s, open);
    }
    mouth(m, open);
}

// Keep the head in perspective at the end of the arc.
pub(super) fn rush(
    m: &mut Mesh,
    cam: &CameraData,
    origin: Vec3,
    side: f32,
    t: f32,
    inverted: bool,
) {
    let inv = cam.view.transpose();
    let forward = -inv.z_axis.truncate();
    let right = inv.x_axis.truncate();
    let up = inv.y_axis.truncate();
    let rush = ease(t / 0.31);
    let open = ease((t - 0.13) * 5.3);
    let sting = (t * 69.).sin() * open;
    let target = cam.position
        + forward * (0.49 - 0.044 * open)
        + right * (side * 0.044 + 0.009 * sting)
        + up * (if inverted { -0.031 } else { 0.031 });
    let p = origin.lerp(target, rush);
    if (p - cam.position).dot(forward) < 0.32 {
        return;
    }
    let local = cam.view.transform_point3(p);
    let rot = Quat::from_mat4(&inv)
        * Quat::from_rotation_arc(Vec3::Z, -local.normalize())
        * Quat::from_rotation_z(if inverted {
            PI - side * 0.21
        } else {
            side * (0.82 - 0.63 * rush) + 0.024 * sting
        });
    m.push(p, rot, 0.001);
    portrait(m, open, t);
    m.pop();
}
