//! Looking back at a raincoat reveals the rest of its occupants.
use super::auntie::Portrait;
use super::lure::cord;
use super::*;

const TARP: Mat = Mat::metal(0xc78a29);
const FOLD: Mat = Mat::metal(0x8f561b);
const HEM: Mat = Mat::metal(0xe6aa38);
const LIGHT: Mat = Mat::metal(0xffdf81);
const LINING: Mat = Mat::skin(0x251821);
const VOID: Mat = Mat::skin(0x050410);
const LEATHER: Mat = Mat::metal(0x161724);
const TENDON: Mat = Mat::skin(0xb38d83);
const RUST: Mat = Mat::metal(0x6b4526);

fn hood(m: &mut Mesh, d: &Portrait) {
    // Cross sections from the nape towards the face. The last two are a
    // turned-back seam around the sunken, unoccupied cavity.
    let rows = [
        (0.139, 0.038, 0.11, 0.105),
        (0.094, 0.075, 0.155, 0.19),
        (-0.024, 0.111, 0.183, 0.241),
        (-0.1, 0.118, 0.181, 0.231),
        (-0.19, 0.113, 0.157, 0.211),
        (-0.203, 0.108, 0.149, 0.207),
        (-0.201, 0.107, 0.137, 0.198),
        (-0.194, 0.106, 0.13, 0.189),
    ];
    let n = if d.far {
        8
    } else if d.near {
        28
    } else {
        16
    };
    let mut prev = [Vec3::ZERO; 28];
    for (j, &(z, y, w, h)) in rows.iter().enumerate() {
        let mut next = prev;
        for (i, pt) in next[..n].iter_mut().enumerate() {
            let a = i as f32 * TAU / n as f32;
            let (s, c) = a.sin_cos();
            let wrinkle = 0.006 * (a * 7. + j as f32 * 0.61).sin();
            let pinch = 1. - 0.43 * ease((-c - 0.12) / 0.88);
            *pt = v(
                (w + wrinkle) * s * pinch,
                y + (h + wrinkle) * c,
                z - 0.033 * c + 0.015 * (a * 4. + 0.83).cos(),
            );
        }
        for i in 0..n {
            let k = (i + 1) % n;
            if j > 0 {
                let mat = if j == 7 {
                    LINING
                } else if j == 6 {
                    HEM
                } else if i % 7 == 2 || j == 4 {
                    FOLD
                } else {
                    TARP
                };
                m.quad(prev[i], prev[k], next[k], next[i], mat);
                if !d.far && j == 3 && i % 5 == 0 {
                    m.tri(next[i], prev[i], prev[i].lerp(prev[k], 0.17), LIGHT);
                }
            } else {
                m.tri(next[i], next[k], v(0., 0.04, 0.157), FOLD);
            }
            if j == 7 {
                // Keep the hood a single dark shape even in a direct flashlight.
                let start = m.vertices.len();
                m.tri(next[i], next[k], v(0., 0.114, -0.184), Mat::cavity());
                let normal = m.normal(Vec3::NEG_Y).to_array();
                for point in &mut m.vertices[start..] {
                    point.normal = normal;
                }
            }
        }
        prev = next;
    }
}

// Flat black eye sockets and eight enamel facets keep the other grins
// readable through the rear opening without drawing sixteen portrait rigs.
// The coat is open at the back. At arm's length each occupant can look
// through the slit independently. Keep the extra detail out of frontal shots.
fn passenger(m: &mut Mesh, d: &Portrait, k: f32) {
    let tint = (k * 5.412).sin();
    let t = d.time * (1.17 + 0.28 * tint) + k * 2.3;
    let glance = 0.0037 * ease((t.sin() + 0.5) * 4.) - 0.0019;
    let skin = Mat::eye(if tint > 0. { 0xa6817a } else { 0x967578 }, 0.123);
    let bruise = Mat::skin(0x513035);
    let enamel = Mat::eye(0xe0cdbb, 0.14 * d.life);
    m.ball(v(0., 0.014, 0.024), v(0.094, 0.113, 0.084), 14, 7, VOID);
    m.ball(Vec3::ZERO, v(0.081, 0.099, 0.074), 16, 10, skin);
    m.ball(v(0., -0.004, -0.069), v(0.009, 0.029, 0.012), 8, 5, skin);
    m.ball(v(0., -0.014, -0.079), v(0.011, 0.009, 0.01), 8, 5, skin);
    for s in [-1., 1.] {
        m.ball(
            v(s * 0.006, -0.018, -0.085),
            v(0.003, 0.002, 0.002),
            5,
            3,
            bruise,
        );
        let p = v(0.032 * s, 0.013, -0.064);
        m.oval(
            p + v(0., -0.006, 0.003),
            v(0.029, 0.031, 0.009),
            rz(s * 0.21),
            11,
            5,
            bruise,
        );
        m.oval(p, v(0.028, 0.027, 0.011), rz(-s * 0.23), 12, 6, VOID);
        let axis = p + v(glance, 0.0013 * t.cos(), -0.01);
        m.ball(
            axis,
            v(0.013, 0.012, 0.006),
            12,
            5,
            Mat::eye(0xf9e8d5, 0.31 * d.life),
        );
        m.ball(
            axis - Vec3::Z * 0.005,
            v(0.008, 0.008, 0.002),
            10,
            4,
            Mat::skin(0x493737),
        );
        m.ball(axis - Vec3::Z * 0.006, v(0.005, 0.0055, 0.002), 9, 4, VOID);
        m.ball(
            axis + v(0.002, 0.003, -0.008),
            Vec3::splat(0.0019),
            6,
            3,
            Mat::eye(0xc8edff, 1.4 * d.life),
        );
        let mut root = p + v(-0.004 * s, -0.019, -0.01);
        for j in 1..5 {
            let tip = root + v(s * 0.003, -0.006, -0.001);
            m.tri(root, root + Vec3::X * (0.003 / j as f32), tip, bruise);
            root = tip;
        }
    }
    let curl = 0.024 + 0.006 * tint + 0.003 * t.sin();
    let gape = 0.013 + 0.004 * (t * 2.).cos();
    let lip = |u: f32, h: f32| {
        v(
            0.056 * u,
            -0.049 + curl * u * u + gape * h * (1. - 0.83 * u * u),
            -0.071 + 0.019 * u * u + 0.002 * h * h,
        )
    };
    for j in 0..14 {
        let a = j as f32 / 7. - 1.;
        let b = a + 1. / 7.;
        m.quad(lip(a, 1.2), lip(b, 1.2), lip(b, -1.2), lip(a, -1.2), VOID);
        for h in [-1., 1.] {
            let z = Vec3::Z * 0.002;
            let edge = h * (0.82 + 0.09 * (j as f32 * k).cos());
            let u = b - 0.013;
            let gap = h * (0.07 + 0.12 * t.sin());
            m.quad(
                lip(a, gap) - z,
                lip(u, gap) - z,
                lip(u - 0.009, edge) - z,
                lip(a + 0.008, edge) - z,
                enamel,
            );
            m.quad(
                lip(a, h * 1.04),
                lip(b, h * 1.04),
                lip(b, h * 1.28),
                lip(a, h * 1.28),
                bruise,
            );
        }
    }
}

fn passengers(m: &mut Mesh, d: &Portrait, reveal: bool) {
    for row in 0..7 {
        let n = if row == 0 {
            1
        } else if row % 2 == 0 {
            3
        } else {
            2
        };
        for i in 0..n {
            let u = i as f32 - (n - 1) as f32 * 0.5;
            let k = (i + row * 3) as f32;
            let x = u * if n == 2 { 0.187 } else { 0.152 };
            let y = 1.651 - 0.176 * row as f32;
            // A row peers out, then passes its stare to the row below it.
            let peer = ease((d.fear - row as f32 * 0.085) / 0.45);
            let z = 0.112 - 0.053 * u * u + 0.01 * (d.time * 3. + k).sin() * d.life + 0.033 * peer;
            let roll = 0.23 * (k * 8.).sin() + 0.057 * (d.time * 1.3 + k).sin() * d.life;
            m.push(
                v(x, y, z),
                ry(TAU * 0.5 + 0.18 * u * (1. - peer))
                    * rz(roll * (1. - 0.81 * peer))
                    * rx(0.116 * peer),
                if n == 2 { 1. } else { 0.91 },
            );
            if reveal {
                passenger(m, d, k);
                m.pop();
                continue;
            }
            let skin = Mat::eye(0x8e6962, 0.071);
            if !d.near {
                m.ball(Vec3::ZERO, v(0.082, 0.095, 0.068), 6, 4, skin);
                for s in [-1., 1.] {
                    let pt = v(0.029 * s, 0.019, -0.064);
                    m.ball(pt, v(0.025, 0.023, 0.01), 5, 3, VOID);
                    m.ball(
                        pt - Vec3::Z * 0.009,
                        Vec3::splat(0.008),
                        4,
                        2,
                        Mat::eye(0xfddcba, 0.34 * d.life),
                    );
                }
                m.tri(
                    v(-0.047, -0.026, -0.06),
                    v(0., -0.056, -0.078),
                    v(0.047, -0.026, -0.06),
                    Mat::skin(0xffecdc),
                );
                m.pop();
                continue;
            }
            m.ball(v(0., 0.011, 0.019), v(0.097, 0.116, 0.082), 8, 5, VOID);
            m.ball(Vec3::ZERO, v(0.081, 0.098, 0.074), 8, 5, skin);
            m.ball(v(0., -0.012, -0.075), v(0.011, 0.019, 0.016), 5, 3, skin);
            for s in [-1., 1.] {
                let p = v(0.032 * s, 0.013, -0.067);
                m.ball(p, v(0.028, 0.027, 0.011), 6, 3, VOID);
                m.ball(
                    p - Vec3::Z * 0.011,
                    v(0.012, 0.012, 0.006),
                    6,
                    3,
                    Mat::eye(0xfddcba, 0.21 * d.life),
                );
                if d.near {
                    m.ball(p - Vec3::Z * 0.017, Vec3::splat(0.007), 5, 3, VOID);
                    m.ball(
                        p + v(0.004, 0.003, -0.022),
                        Vec3::splat(0.0026),
                        4,
                        2,
                        Mat::eye(0xdef9ff, 1.2 * d.life),
                    );
                }
            }
            let mouth = |u: f32| v(0.056 * u, -0.049 + 0.022 * u * u, -0.067 + 0.014 * u * u);
            for j in 0..8 {
                let u = j as f32 * 0.25 - 1.;
                let a = mouth(u);
                let b = mouth(u + 0.25);
                m.quad(
                    a + Vec3::Y * 0.012,
                    b + Vec3::Y * 0.012,
                    b - Vec3::Y * 0.012,
                    a - Vec3::Y * 0.012,
                    VOID,
                );
                let y = Vec3::Y * 0.006;
                let dz = Vec3::Z * 0.002;
                m.quad(
                    a + y - dz,
                    b.lerp(a, 0.14) + y - dz,
                    b.lerp(a, 0.14) - y - dz,
                    a - y - dz,
                    Mat::eye(0xe8c9a5, 0.12 * d.life),
                );
            }
            m.pop();
        }
    }
}

fn coat(m: &mut Mesh, d: &Portrait, s: f32, flare: f32) {
    let rings = [
        (0.452, 0.261, 0.204),
        (0.489, 0.266, 0.203),
        (0.511, 0.263, 0.204),
        (0.79, 0.249, 0.191),
        (1.04, 0.239, 0.174),
        (1.29, 0.221, 0.169),
        (1.37, 0.23, 0.17),
        (1.42, 0.219, 0.165),
        (1.62, 0.216, 0.158),
        (1.701, 0.25, 0.165),
        (1.79, 0.245, 0.169),
        (1.857, 0.143, 0.121),
    ];
    let n = if d.far {
        6
    } else if d.near {
        19
    } else {
        12
    };
    let mut prev = [Vec3::ZERO; 20];
    for (j, &(y, w, h)) in rings.iter().enumerate() {
        let mut row = prev;
        for (i, p) in row[..=n].iter_mut().enumerate() {
            let u = i as f32 / n as f32;
            let a = u * (2.34 + 0.73 * ease((y - 1.51) / 0.35));
            let (si, co) = a.sin_cos();
            let t = (11. * a + 0.29 * j as f32 + 0.32 * s).sin();
            let fold = 1. + 0.055 * t + 0.027 * (a * 28. + j as f32 * 1.85).sin();
            let flutter = (1. - ease((y - 0.49) / 0.67))
                * (0.041 * (d.time * 4. + s + a).sin() * d.life + flare * 0.091);
            *p = v(
                s * (si * w * fold + 0.009 + flutter * si),
                y + 0.017 * si * (a * 4. + j as f32 * 0.91).sin(),
                -co * h * fold + 0.54 * flutter,
            );
        }
        if j > 0 {
            for i in 0..n {
                let (a, b, c, d0) = (prev[i], prev[i + 1], row[i + 1], row[i]);
                let key = (i * 31 + j * 13) as f32;
                let mat = if j == 1 || i == n - 1 {
                    HEM
                } else if j == 2 || j == 6 || i % 5 == 1 {
                    FOLD
                } else if (i + j) % 9 == 0 {
                    RUST
                } else {
                    TARP
                };
                m.quad(a, b, c, d0, mat);
                if d.near {
                    let norm = (b - a).cross(d0 - a).normalize_or(Vec3::NEG_Z) * -s;
                    let at = a.lerp(d0, 0.49 + 0.42 * (key * 1.76).sin()) + norm * 0.001;
                    let ray = (d0 - a) * (0.11 + 0.06 * key.cos());
                    let width = (b - a) * 0.13;
                    if key.sin() > 0.02 {
                        m.tri(at, at + ray, at + ray * 0.21 + width, LIGHT);
                    }
                    if key.cos() > 0.67 && j >= 4 {
                        m.oval(
                            at,
                            v(0.002, 0.006, 0.002),
                            rz(0.17 * key.sin()),
                            4,
                            3,
                            Mat::metal(0xf4e3b2),
                        );
                    }
                    if j == 3 {
                        let mud = a.lerp(b, 0.42) + norm * 0.001;
                        m.tri(
                            mud,
                            mud + (b - a) * 0.28,
                            mud + ray * 0.7,
                            Mat::metal(0x594128),
                        );
                    }
                }
            }
            let (a, mut b) = (prev[0], row[0]);
            if j == 10 {
                b = a.lerp(b, 0.31);
            }
            if j < 11 {
                m.beam(a, b, 0.016, 0.019, LEATHER);
            }
            if d.near && j < 11 {
                let teeth = (b.distance(a) / 0.012).ceil() as usize;
                for k in 0..teeth {
                    let center = a.lerp(b, (k as f32 + 0.5) / teeth as f32);
                    m.cuboid(
                        center + v(-s * 0.004, 0., -0.01),
                        v(0.011, 0.006, 0.007),
                        Mat::metal(0xb7a388),
                    );
                }
            }
            let (a, b) = (prev[n], row[n]);
            m.beam(a, b, 0.016, 0.011, FOLD);
            // Shadow lining closes the front and back slits. The colony is
            // modelled in relief on the back, recessed behind both lapels.
            let middle = |pt: Vec3| v(0., pt.y, 0.038);
            m.quad(a, b, middle(b), middle(a), VOID);
            m.quad(prev[0], row[0], middle(row[0]), middle(prev[0]), LINING);
            if j % 2 == 0 || j == 3 {
                let p = b + Vec3::Z * 0.006;
                m.ball(p, v(0.017, 0.017, 0.007), 7, 4, Mat::metal(0xc5b598));
                m.ball(p + Vec3::Z * 0.006, v(0.009, 0.009, 0.006), 6, 3, VOID);
            }
        }
        prev = row;
    }
    // The false hands grip the zip, visible between the two sleeve openings.
    let pinch = 0.014 * d.fear;
    let hand =
        v(s * 0.083, 1.594 - 0.089 * flare + 0.028 * s * d.fear, 0.0) - Vec3::Z * (0.18 + pinch);
    m.oval(hand, v(0.042, 0.047, 0.022), rz(s * 0.71), 9, 5, TENDON);
    for i in 0..4 {
        let h = i as f32;
        let root = hand + v(-s * 0.014, 0.041 - 0.017 * h, 0.);
        let tip = root + v(-s * (0.057 - 0.003 * h), -0.017, -0.027);
        cord(
            m,
            &[
                (root, 0.013),
                (root.lerp(tip, 0.42) + v(0., 0.009, -0.009), 0.01),
                (tip, 0.008),
                (tip + v(-s * 0.005, -0.009, 0.007), 0.),
            ],
            6,
            |_, j| if j == 1 { Mat::skin(0x8f5a60) } else { TENDON },
        );
        if d.near {
            m.oval(
                tip - Vec3::Z * 0.007,
                v(0.009, 0.006, 0.003),
                rz(0.39 * s),
                5,
                3,
                Mat::skin(0xffdab8),
            );
        }
    }
}

fn sleeve(m: &mut Mesh, d: &Portrait, s: f32, swing: f32) {
    let shoulder = v(0.211 * s, 1.755, -0.005);
    let end = v(
        s * (0.281 + 0.125 * d.fear),
        1.014 + 0.072 * d.fear,
        swing - 0.054 - 0.197 * d.fear,
    );
    let elbow = shoulder.lerp(end, 0.51) + v(0.029 * s, 0.006, 0.054);
    m.ball(
        shoulder,
        v(0.088, 0.084, 0.119),
        if d.far { 5 } else { 9 },
        4,
        TARP,
    );
    let path = [
        (shoulder, 0.089),
        (shoulder.lerp(elbow, 0.19), 0.097),
        (shoulder.lerp(elbow, 0.61), 0.081),
        (shoulder.lerp(elbow, 0.77), 0.091),
        (elbow, 0.072),
        (elbow.lerp(end, 0.13), 0.093),
        (elbow.lerp(end, 0.63), 0.078),
        (elbow.lerp(end, 0.87), 0.086),
        (elbow.lerp(end, 0.91), 0.088),
        (end, 0.091),
        (end, 0.077),
        (end.lerp(elbow, 0.17), 0.067),
    ];
    let n = if d.far { 5 } else { 13 };
    cord(m, &path, n, |j, i| match j {
        11 => VOID,
        9 => FOLD,
        10 => HEM,
        _ if i % 5 == 1 => FOLD,
        _ if i % 5 == 3 => HEM,
        _ => TARP,
    });
    m.ball(end.lerp(elbow, 0.2), v(0.072, 0.029, 0.071), 8, 4, VOID);
    if !d.far {
        for k in 0..6 {
            let u = k as f32 * 0.16 + 0.07;
            let a = shoulder.lerp(elbow, u);
            let b = elbow.lerp(end, u);
            for p in [a, b] {
                let pt = p + v(0.044 * s, 0., -0.069);
                m.tri(
                    pt,
                    pt + v(0.011 * s, 0.067, -0.004),
                    pt + v(0.004 * s, 0.022, -0.007),
                    LIGHT,
                );
            }
        }
    }
}

fn boots(m: &mut Mesh, p: &Pose, s: f32, life: f32) {
    let n = if p.distance > 16. || life < 0.15 {
        5
    } else {
        10
    };
    let step = crate::gait::step(p.stride, s, p.span.max(1.32));
    let travel = p.travel.try_normalize().unwrap_or(Vec3::NEG_Z);
    let weight = p.speed * life;
    let mut stride = (travel * step.along + Vec3::Y * step.lift) * weight;
    // On a crossing step the swinging boot passes in front of its
    // planted partner. Fold the knee in the same direction as the toe.
    let crossing = ease((-s * stride.x + 0.025) / 0.19);
    stride.z -= crossing * 0.187 * ease(stride.y / 0.17);
    let ankle = v(s * 0.114, 0.083, 0.) + stride;
    let knee = v(s * (0.124 + 0.041 * crossing), 0.523, 0.) + stride * 0.42
        - Vec3::Z * (0.68 * stride.y + 0.026 * weight + 0.214 * (1. - life));
    let welt = ankle.lerp(knee, 0.51);
    cord(
        m,
        &[
            (ankle, 0.061),
            (ankle.lerp(welt, 0.69), 0.067),
            (welt, 0.071),
            (welt + Vec3::Y * 0.025, 0.092),
            (welt.lerp(knee, 0.27), 0.079),
            (knee, 0.088),
            (v(s * 0.096, 0.87, 0.), 0.088),
        ],
        n,
        |j, i| {
            if j == 3 || i == 4 {
                Mat::metal(0x353745)
            } else {
                LEATHER
            }
        },
    );
    m.push(
        ankle,
        ry(-0.27 * travel.x * weight) * rx(step.pitch * weight),
        1.,
    );
    m.ball(v(0., -0.02, -0.054), v(0.078, 0.062, 0.14), n, 4, LEATHER);
    m.ball(
        v(0., -0.061, -0.055),
        v(0.081, 0.023, 0.146),
        n,
        4,
        Mat::skin(0x090a12),
    );
    m.pop();
}
fn locks(m: &mut Mesh, d: &Portrait, rot: Quat) {
    let black = Mat::metal(0x11101a);
    let sheen = Mat::metal(0x352e34);
    m.ball(
        v(0., 99., 62.),
        v(189., 183., 182.),
        if d.far { 8 } else { 15 },
        if d.far { 5 } else { 9 },
        black,
    );
    let down = rot.conjugate() * Vec3::NEG_Y;
    let count = if d.near {
        56
    } else if d.far {
        7
    } else {
        18
    };
    for i in 0..count {
        let u = i as f32 / count as f32;
        let k = i as f32 * 2.4;
        let (s, c) = (u * TAU).sin_cos();
        let fringe = c.max(0.);
        let root = v(s * 169., 161. + fringe * 56., -130. * c);
        let edge = v(s * 192., 85. + fringe * 111., -171. * c);
        let stream = |u: f32| {
            let wave = d.time * 4.2 + 0.31 * k - u * 2.71;
            v(28. * wave.sin(), -6., 13. * wave.cos() + 44. * d.fear)
                * d.life
                * (1. - 0.94 * fringe)
                * u
                * u
        };
        let length =
            (178. + 126. * k.cos() + 145. * s.max(0.)) * (1. - 0.84 * ease((fringe - 0.45) / 0.45));
        let weight = if d.far {
            24.
        } else if i % 4 == 0 {
            16. - 10. * fringe
        } else {
            3. + k.sin() * 1.5
        };
        let a = root.lerp(edge, 0.5) + v(0., 8., 0.);
        let b = edge + v(26. * s, -75., -22. * c);
        let c = b + down * length * 0.31 + stream(0.31);
        let e = b + down * length * 0.71 + stream(0.71);
        let tip = b + down * length + stream(1.);
        cord(
            m,
            &[
                (v(-56., 258., 48.), weight * 0.46),
                (
                    root.lerp(v(-43., 273., 8.), 0.39) + v(0., 13., -19.),
                    weight,
                ),
                (root, weight),
                (a, weight),
                (edge, weight * 0.68),
                (b, weight * 0.63),
                (c, weight * 0.42),
                (e, weight * 0.26),
                (tip, 0.),
            ],
            if d.near { 5 } else { 3 },
            |_, j| if j == 2 && i % 3 == 0 { sheen } else { black },
        );
        if d.near && s > 0.82 && i % 4 == 0 {
            let drop = tip + down * 4.;
            m.oval(
                drop,
                v(3., 6., 3.),
                rot.conjugate(),
                6,
                4,
                Mat::eye(0xb5cfdb, 0.3 * d.life),
            );
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let t = p.time - p.dead / 0.95 + (p.id % 173) as f32 * 2.23;
    let fall = ease(p.dead);
    let life = 1. - fall;
    let wind = ease(attack / 0.59) * (1. - ease((attack - 0.6) / 0.12)) * tension;
    let strike = ease((attack - 0.6) / 0.12) * (1. - ease((attack - 0.77) / 0.23)) * tension;
    let d = Portrait {
        guest: true,
        near: p.distance < 7. && fall < 0.66,
        far: p.distance > 16. || fall > 0.86,
        fear: wind + strike,
        time: t,
        life,
    };
    let start = m.vertices.len();
    m.push(p.pos, ry(-p.yaw), 1.);
    let weight = p.speed * life;
    let rise = -0.034 * crate::gait::compression(p.stride, p.span.max(1.32)) * weight
        + 0.009 * (t * 3.).cos() * life;
    let roll =
        rz(-0.037 * weight * p.stride.sin() + 0.062 * wind - 0.15 * strike + 0.074 * p.hurt * life)
            * ry(0.071 * weight * (p.stride - 0.34).cos() + 0.087 * p.motion.turn * life);
    for s in [-1., 1.] {
        boots(m, p, s, life);
    }
    m.push(v(0., rise, 0.028 * wind - 0.109 * strike), roll, 1.);
    for s in [-1., 1.] {
        coat(m, &d, s, strike);
        sleeve(
            m,
            &d,
            s,
            0.139 * s * weight * (p.stride - 0.43).cos() + 0.027 * (t * 3. + s).cos() * life
                - 0.115 * strike,
        );
    }
    if !d.far {
        let eye = ry(p.yaw) * (m.eye - p.pos);
        passengers(m, &d, d.near && p.distance < 4. && eye.z > 0.15);
    }
    m.push(
        v(0., 1.816, -0.021),
        rz(0.04 * (t * 1.5).sin() * life + 0.08 * wind) * rx(-0.18 * strike),
        1.,
    );
    hood(m, &d);
    m.pop();
    let head = roll.conjugate()
        * v(
            0.56 + 0.025 * (t * 2.).sin() * life - 0.053 * strike,
            1.93 + 0.026 * (t * 2.7).sin() * life + 0.091 * wind - 0.112 * strike - 0.61 * rise,
            -0.3 + 0.074 * wind - 0.16 * strike,
        );
    let mut arc = [
        (v(0., 1.72, 0.117), 0.101),
        (v(0.017, 1.89, 0.204), 0.083),
        (v(0.059, 2.117, 0.204), 0.084),
        (v(0.111, 2.247, 0.142), 0.083),
        (v(0.18, 2.31, 0.068), 0.079),
        (v(0.258, 2.319, 0.), 0.073),
        (v(0.353, 2.279, -0.054), 0.077),
        (
            head.lerp(v(0.353, 2.279, -0.054), 0.65) + v(0., 0.05, 0.037),
            0.079,
        ),
        (head + v(-0.113, 0.11, 0.13), 0.093),
        (head, 0.138),
    ];
    // Carry the turn through the entire loop of neck, with the
    // crown bowing after the hood but before the face drops.
    for (index, (joint, _)) in arc.iter_mut().enumerate().take(8).skip(1) {
        let u = index as f32 / 8.;
        let arch = 4. * u * (1. - u);
        *joint += v(
            0.033 * (t * 2. - 3. * u).sin() * life - 0.069 * p.motion.turn * life,
            0.046 * wind - 0.069 * strike - 0.152 * fall,
            0.044 * wind - 0.092 * strike - 0.034 * weight * (p.stride - u * 2.).sin(),
        ) * arch;
    }
    cord(m, &arc, if d.far { 7 } else { 14 }, |_, i| {
        if i % 5 == 0 {
            Mat::skin(0x8f6a68)
        } else {
            TENDON
        }
    });
    if d.near {
        for k in 0..9 {
            let mut sinew = arc;
            let mut u = Vec3::X;
            for (j, (pos, r)) in sinew.iter_mut().enumerate() {
                let axis = (arc[(j + 1).min(arc.len() - 1)].0 - arc[j.saturating_sub(1)].0)
                    .normalize_or(Vec3::Y);
                let v = axis.cross(u).normalize_or(Vec3::Z);
                u = v.cross(axis);
                let a = k as f32 * TAU / 9. + j as f32 * 0.26;
                *pos += (u * a.cos() + v * a.sin()) * *r * 0.951;
                *r = 0.007 + 0.003 * (j as f32 + k as f32).cos();
            }
            cord(m, &sinew, 5, |_, _| {
                if k % 3 == 0 {
                    Mat::skin(0xd0aaa1)
                } else {
                    Mat::skin(0x8c5b63)
                }
            });
        }
    }
    let tilt =
        rz(-0.608 + 0.089 * (t * 1.95).sin() * life - 0.395 * wind + 0.417 * strike + 0.44 * fall)
            * ry(0.074 + 0.067 * (t * 0.92).sin() * life + 0.084 * strike)
            * rx(-0.079 + 0.125 * p.hurt * life);
    m.push(head, tilt, 0.00114);
    d.face(m);
    locks(m, &d, tilt);
    m.pop();
    m.pop();
    m.pop();
    // Crumple at the knees before toppling. The neck trails the hood.
    let spin = ry(-p.yaw) * rx(1.55 * fall) * ry(p.yaw);
    for vertex in &mut m.vertices[start..] {
        let mut local = Vec3::from_array(vertex.pos) - p.pos;
        let bend = ease(local.y / 0.87);
        local.y *= 1. - 0.52 * ease(p.dead / 0.74);
        local = local.lerp(spin * local, bend);
        local.y = (local.y + 0.195 * fall * bend).max(0.);
        vertex.pos = (local + p.pos).to_array();
        if fall > 0. {
            let n = Vec3::from_array(vertex.normal);
            vertex.normal = n.lerp(spin * n, bend).normalize_or(n).to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coat_opening_reveals_the_passengers() {
        let mut m = Mesh::default();
        m.clear(v(0., 1.35, 1.1), Vec3::X, Vec3::Y);
        draw(
            &mut m,
            &Pose {
                distance: 1.7,
                ..Pose::default()
            },
        );
        assert!(m.vertices.len() < 160_000);
        assert!(
            m.vertices
                .iter()
                .all(|pt| Vec3::from_array(pt.normal).is_normalized())
        );
        let rear = m.vertices.len();
        m.clear(v(0., 1.35, -1.1), Vec3::X, Vec3::Y);
        draw(
            &mut m,
            &Pose {
                distance: 1.7,
                ..Pose::default()
            },
        );
        assert!(rear > m.vertices.len() + 20_000);
    }
    #[test]
    fn displaced_gaze_and_hidden_colony() {
        let mut m = Mesh::default();
        for (distance, budget) in [(1., 90_000), (11., 48_000), (21., 14_000)] {
            for (attack, dead) in [(0., 0.), (0.55, 0.), (0.72, 0.), (0.91, 0.), (0., 1.)] {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        dead,
                        time: 0.4,
                        speed: 0.5,
                        span: 2.1,
                        stride: 0.8,
                        ..Pose::default()
                    },
                );
                assert!(
                    (1..budget).contains(&m.vertices.len()),
                    "{} vertices at {distance} m",
                    m.vertices.len()
                );
                assert!(m.vertices.iter().all(|pt| pt.pos[1] >= 0.
                    && Vec3::from_array(pt.pos).is_finite()
                    && Vec3::from_array(pt.normal).is_finite()));
                if dead == 1. {
                    assert!(m.vertices.iter().all(|pt| pt.pos[1] < 1.1));
                } else {
                    let gaze = m.vertices.iter().find(|pt| pt.data[0] > 2.).unwrap();
                    assert!(gaze.pos[0] > 0.31 && (gaze.pos[1] - 1.93).abs() < 0.26);
                    if attack == 0.72 {
                        assert!(gaze.pos[2] < -0.67);
                    }
                    if distance < 7. {
                        assert!(
                            m.vertices
                                .iter()
                                .filter(|pt| pt.data[0] > 1. && pt.pos[2] > 0.08)
                                .count()
                                > 100
                        );
                    }
                }
            }
        }
    }
}
