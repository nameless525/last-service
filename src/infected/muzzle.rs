//! Muzzle. The hands stay pinned to the wolf's skull while its jaw breaks loose.
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const HIDE: Mat = Mat::skin(0x222032);
const FUR: Mat = Mat::cloth(0x171725);
const RIB: Mat = Mat::skin(0x48303c);
const SKULL: Mat = Mat::skin(0x35212b);
const PIT: Mat = Mat::skin(0x0a0610);
const PALM: Mat = Mat::flesh(0xb59088);
const DIGIT: Mat = Mat::flesh(0xd3b1a1);
const CLAW: Mat = Mat::skin(0x9a8471);

// Ring strips with smooth normals, shared with Pelt's ears, snout and fingers.
// A zero radius endpoint produces a fan rather than folded triangles.
pub(super) fn strip(m: &mut Mesh, path: &[(Vec3, f32)], sides: usize, mat: Mat) {
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 16];
    let mut x = (path[1].0 - path[0].0)
        .normalize_or(Y)
        .any_orthogonal_vector();
    for (i, &(at, r)) in path.iter().enumerate() {
        let (a, ra) = path[i.saturating_sub(1)];
        let (b, rb) = path[(i + 1).min(path.len() - 1)];
        let dir = (b - a).normalize_or(Y);
        let z = dir.cross(x).normalize_or(dir.any_orthogonal_vector());
        x = z.cross(dir);
        let slope = dir * ((ra - rb) / a.distance(b).max(0.001));
        let mut row = prev;
        for (k, p) in row[..sides].iter_mut().enumerate() {
            let (s, c) = (k as f32 * TAU / sides as f32).sin_cos();
            let axis = x * c + z * s;
            *p = (at + axis * r, m.normal(axis + slope));
        }
        if i != 0 {
            for k in 0..sides {
                let j = (k + 1) % sides;
                let (a, an) = prev[k];
                let (b, bn) = prev[j];
                let (c, cn) = row[j];
                let (d, dn) = row[k];
                let start = m.vertices.len();
                let normals = if r == 0. {
                    m.tri(a, b, c, mat);
                    [an, bn, cn, an, bn, cn]
                } else if path[i - 1].1 == 0. {
                    m.tri(a, c, d, mat);
                    [an, cn, dn, an, cn, dn]
                } else {
                    m.quad(a, b, c, d, mat);
                    [an, bn, cn, an, cn, dn]
                };
                for (p, n) in m.vertices[start..].iter_mut().zip(normals) {
                    p.normal = n.to_array();
                }
            }
        }
        prev = row;
    }
}

// Fingernails are flattened in the tangent plane of the distal phalanx.
pub(super) fn finger(m: &mut Mesh, points: [Vec3; 4], out: Vec3, w: f32, n: usize, skin: Mat) {
    let [a, b, c, d] = points;
    let tip = (d - c).normalize_or(-Y);
    if n == 3 {
        strip(
            m,
            &[(a, w), (b, w), (c, w * 0.91), (d + tip * w, 0.)],
            3,
            skin,
        );
        return;
    }
    let knuckle = b.lerp(c, 0.52) + out.normalize_or_zero() * w * 0.14;
    strip(
        m,
        &[
            (a, w * 1.13),
            (a.lerp(b, 0.72), w * 0.94),
            (b, w * 1.09),
            (b.lerp(knuckle, 0.34), w * 0.98),
            (knuckle, w * 0.88),
            (c, w * 0.98),
            (c.lerp(d, 0.33), w * 0.87),
            (d, w * 0.8),
            (d + tip * w * 0.52, w * 0.61),
            (d + tip * w * 0.81, 0.),
        ],
        n,
        skin,
    );
    let side = tip.cross(out).normalize_or(X);
    let front = side.cross(tip);
    let nail = d + front * w * 0.80;
    let rot = Quat::from_mat3(&sapphire_math::Mat3::from_cols(side, tip, front));
    m.oval(
        nail,
        v(0.59, 0.79, 0.20) * w,
        rot,
        if n > 5 { 7 } else { 4 },
        3,
        Mat::skin(0xcdab8c),
    );
    if n > 5 {
        for joint in [b, c] {
            let along = if joint == b {
                (c - b).normalize_or(tip)
            } else {
                tip
            };
            let side = along.cross(out).normalize_or(side);
            let up = side.cross(along);
            let p = joint + up * w * if joint == b { 1.079 } else { 0.977 };
            for j in [-1., 1.] {
                let f = side * w * j;
                m.tri(
                    p - along * w * 0.065,
                    p + along * w * 0.025,
                    p + f * 0.72 - up * w * 0.17,
                    Mat::flesh(0x8f5c57),
                );
                m.tri(
                    p + along * w * 0.18,
                    p + along * w * 0.25,
                    p + f * 0.42 + along * w * 0.20 - up * w * 0.08,
                    Mat::flesh(0xa9766a),
                );
            }
        }
        let crease = c + front * w * 0.97;
        m.tri(
            crease - side * w * 0.62,
            crease + side * w * 0.62,
            crease + tip * w * 0.21,
            Mat::flesh(0x804c47),
        );
        let edge = nail + tip * w * 0.5 + front * w * 0.15;
        m.tri(
            edge - side * w * 0.43,
            edge + side * w * 0.43,
            edge + tip * w * 0.25,
            Mat::skin(0xffe4bd),
        );
    }
}

// Small swept locks. The outer ridge catches light even when the fur is black.
pub(super) fn lock(m: &mut Mesh, root: Vec3, out: Vec3, flow: Vec3, r: f32, k: f32, mat: Mat) {
    let side = out.cross(flow).normalize_or(X) * r;
    let a = root - out * r * 0.31;
    let b = root + flow * 0.48 + out * r * (0.96 + 0.26 * k) + side * k * 0.54;
    let tip = root + flow + out * r * 1.26 - side * k * 0.29;
    let mid = b + out * r * 0.48;
    let a1 = a - side;
    let a2 = a + side;
    let l = b - side * 0.67;
    let h = b + side * 0.67;
    m.quad(a1, l, mid, a, mat);
    m.quad(a, mid, h, a2, mat);
    m.tri(l, tip, mid, mat);
    m.tri(mid, tip, h, mat);
}

struct Motion {
    t: f32,
    life: f32,
    wind: f32,
    bite: f32,
    trot: f32,
    spring: f32,
    pitch: f32,
    bank: f32,
    far: bool,
    near: bool,
}

impl Motion {
    fn lod(&self, a: usize, b: usize, c: usize) -> usize {
        if self.far {
            c
        } else if self.near {
            a
        } else {
            b
        }
    }
}

fn muzzle(m: &mut Mesh, d: &Motion) {
    let n = d.lod(14, 10, 7);
    let jaw = d.bite * 0.57 + d.wind * 0.13 + 0.035 * (d.t * 5.).sin() * d.life;
    // The open space between jaws really opens to the rear of the throat.
    let hinge = v(0., -0.113, -0.036);
    let top = v(0., -0.279, -0.328);
    let low = v(0., -0.350, -0.298);
    let lower = |p| hinge + rx(-jaw) * (p - hinge);
    m.ball(
        v(0., 0.045, 0.044),
        v(0.221, 0.233, 0.212),
        n,
        n / 2 + 1,
        SKULL,
    );
    strip(
        m,
        &[
            (hinge + Y * 0.14, 0.147),
            (hinge + Y * 0.049 - Z * 0.09, 0.132),
            (top + Y * 0.066 + Z * 0.061, 0.090),
            (top + Y * 0.057, 0.069),
            (top + Y * 0.044 - Z * 0.040, 0.),
        ],
        n,
        SKULL,
    );
    m.oval(
        top + v(0., 0.055, -0.015),
        v(0.088, 0.05, 0.045),
        rx(-0.38),
        n,
        5,
        PIT,
    );
    strip(
        m,
        &[
            (hinge, 0.077),
            (lower(hinge.lerp(low, 0.64)), 0.055),
            (lower(low), 0.055),
            (lower(low - Z * 0.049), 0.),
        ],
        n,
        Mat::flesh(0x582936),
    );
    if !d.far {
        // Strands between the naked muzzle and the fingers that bind it.
        strip(
            m,
            &[
                (hinge + v(0., 0.109, -0.086), 0.062),
                (v(0., -0.111, -0.225), 0.081),
                (top + v(0., 0.105, 0.028), 0.067),
                (top + v(0., 0.039, -0.031), 0.),
            ],
            9,
            Mat::flesh(0x673947),
        );
        for s in [-1., 1.] {
            strip(
                m,
                &[
                    (v(s * 0.048, 0.23, 0.065), 0.043),
                    (v(s * 0.042, 0.261, -0.012), 0.036),
                    (v(s * 0.023, 0.241, -0.145), 0.025),
                    (v(s * 0.018, 0.182, -0.185), 0.),
                ],
                6,
                PALM,
            );
        }
    }
    for s in [-1., 1.] {
        let side = |u: f32| v(s * (0.098 - 0.04 * u), 0.038 * (1. - u) * u, -0.015 * u);
        let gum = |u: f32| hinge.lerp(top, u) + side(u);
        let chin = |u: f32| lower(hinge.lerp(low, u) + side(u) * 0.89);
        let tooth = d.lod(9, 6, 4);
        for i in 0..tooth {
            let u = i as f32 / tooth as f32;
            let f = (i + 1) as f32 / tooth as f32;
            let (a, b) = (gum(u), gum(f));
            let (c, e) = (chin(u), chin(f));
            m.quad(a, b, e, c, PIT);
            for (root, sign, other) in [(a.lerp(b, 0.48), -1., c), (c.lerp(e, 0.5), 1., a)] {
                let tip = root.lerp(other, 0.05)
                    + v(
                        -s * 0.009,
                        sign * (if i + 2 == tooth { 0.088 } else { 0.048 }),
                        -0.016,
                    );
                taper(m, root + X * s * 0.006, tip, 0.021, 0., Mat::skin(0xecd8b1));
            }
            if !d.far {
                taper(m, a, b, 0.016, 0.015, Mat::flesh(0x842e42));
                taper(m, c, e, 0.014, 0.013, Mat::flesh(0x712539));
            }
        }
        // Fingers reach past each ear and alternate at the center of the forehead.
        let mut ear = v(0.179 * s, 0.156, 0.016);
        m.push(
            ear,
            rz(-s * (0.22 + 0.65 * d.wind + 0.065 * d.life * (d.t * 4. + s).sin()))
                * rx(0.18 + d.bite * 0.67),
            1.,
        );
        strip(
            m,
            &[
                (Vec3::ZERO, 0.073),
                (v(0., 0.088, 0.), 0.075),
                (v(0.019 * s, 0.164, 0.014), 0.047),
                (v(0.038 * s, 0.295, 0.010), 0.),
            ],
            n,
            HIDE,
        );
        m.tri(
            v(-0.057, 0.07, -0.062),
            v(0.057, 0.07, -0.062),
            v(0.037 * s, 0.255, -0.018),
            PIT,
        );
        if !d.far {
            for j in [-1., 1.] {
                strip(
                    m,
                    &[
                        (v(0.050 * j, 0.059, -0.054), 0.013),
                        (v(0.041 * j + 0.014 * s, 0.162, -0.023), 0.009),
                        (v(0.038 * s, 0.283, 0.005), 0.),
                    ],
                    5,
                    Mat::skin(0x51404e),
                );
            }
        }
        m.pop();
        ear.y -= 0.061;
        m.oval(
            ear + v(s * 0.018, 0.023, -0.043),
            v(0.070, 0.137, 0.148),
            rz(s * 0.25),
            n,
            n / 2,
            PALM,
        );
        m.oval(
            v(s * 0.14, -0.079, -0.084),
            v(0.077, 0.113, 0.109),
            rz(-s * 0.4),
            n,
            n / 2,
            Mat::flesh(0x967575),
        );
        let digits = d.lod(7, 5, 3);
        for j in 0..3 {
            let u = j as f32;
            let h = 0.067 + 0.068 * u + 0.032 * s + 0.035 * d.wind;
            let f = (d.t * 3. + u * 1.5 + s).sin() * 0.010 * d.life;
            let z = -0.222 + 0.019 * u * u;
            if !d.far {
                strip(
                    m,
                    &[
                        (v(0.195 * s, 0.051 + 0.047 * u, 0.083), 0.012),
                        (v(0.253 * s, 0.046 + 0.060 * u, 0.), 0.018),
                        (v(0.261 * s, 0.057 + 0.041 * u, -0.074), 0.021),
                        (v(0.213 * s, h, -0.136), 0.012),
                        (v(0.166 * s, h, z + 0.041), 0.),
                    ],
                    6,
                    Mat::flesh(0xca9d92),
                );
                let start = v(0.127 * s, -0.03 - 0.03 * u, -0.013);
                strip(
                    m,
                    &[
                        (start, 0.016),
                        (v(0.196 * s, -0.042 - 0.031 * u, -0.043), 0.021),
                        (v(0.211 * s, -0.053 - 0.024 * u, -0.114), 0.018),
                        (v(0.143 * s, -0.107, -0.19), 0.013),
                    ],
                    5,
                    PALM,
                );
            }

            finger(
                m,
                [
                    v(0.210 * s, 0.015 + 0.066 * u, -0.083),
                    v(0.163 * s, h - 0.007, z + 0.032),
                    v(0.049 * s, h + 0.019 * s + 0.019, z - 0.004),
                    v(-s * (0.093 - f), h + 0.011 * s + f, z - 0.028),
                ],
                -Z,
                0.031,
                digits,
                if j == 1 { PALM } else { DIGIT },
            );
            if !d.far {
                finger(
                    m,
                    [
                        v(0.195 * s, 0.04 + u * 0.05, 0.032),
                        v(0.149 * s, 0.095 + u * 0.042, 0.207),
                        v(0.104 * s, 0.133 + u * 0.023, 0.301 + 0.039 * u),
                        v(0.057 * s, 0.126 + 0.019 * u, 0.417 + 0.032 * u),
                    ],
                    X * s + Y,
                    0.024,
                    digits,
                    PALM,
                );
            }
        }
        // The opposing thumbs frame the pupils. Their tips twitch before release.
        let twitch = d.life * (d.t * 7. + s).sin() * 0.012;
        finger(
            m,
            [
                v(0.189 * s, -0.034, -0.055),
                v(0.153 * s, -0.051, -0.163),
                v(0.075 * s, -0.073, -0.246),
                v(-0.04 * s, -0.113 + 0.022 * s + twitch, -0.294 - 0.023 * s),
            ],
            -Z,
            0.036,
            digits,
            DIGIT,
        );
        for i in 0..3 {
            let f = i as f32;
            finger(
                m,
                [
                    v(0.152 * s, -0.062, 0.003 - 0.047 * f),
                    v(0.134 * s, -0.146, -0.145 - 0.044 * f),
                    v(
                        (0.103 - 0.040 * f) * s,
                        -0.20 + 0.024 * f,
                        -0.282 - 0.036 * f,
                    ),
                    v(
                        (0.082 - 0.034 * f + 0.005 * s) * s,
                        -0.266 + 0.009 * f + twitch + s * 0.013,
                        -0.338 - 0.03 * f,
                    ),
                ],
                -Z,
                0.030,
                digits,
                if i == 1 { PALM } else { DIGIT },
            );
        }
        if !d.far {
            finger(
                m,
                [
                    v(0.153 * s, -0.077, -0.044),
                    v(0.111 * s, -0.152, -0.126),
                    lower(v(0.086 * s, -0.301, -0.203)),
                    lower(v(0.067 * s, -0.388, -0.313)),
                ],
                s * X - Z,
                0.025,
                digits,
                PALM,
            );
        }
        let eye = v(0.066 * s, -0.013, -0.192);
        m.oval(eye, v(0.079, 0.061, 0.053), rz(0.18 * s), n, 5, PIT);
        if !d.far {
            for dir in [-1., 1.] {
                let folds: [_; 8] = std::array::from_fn(|i| {
                    let u = i as f32 / 3.5 - 1.;
                    let r = 1. - u * u;
                    (
                        eye + v(u * 0.060, 0.036 * dir * r + 0.005 * u, -0.033 - 0.012 * r),
                        0.003 + 0.005 * r,
                    )
                });
                strip(m, &folds, 5, Mat::flesh(0x6a3d49));
            }
        }
        let focus = (d.t * 1.7).sin() * 0.007 * d.life;
        m.ball(
            eye - Z * 0.043,
            v(0.029, 0.027, 0.020),
            n,
            6,
            Mat::eye(0xe1f1ff, d.life * (0.56 + 1.25 * d.wind)),
        );
        if !d.far {
            let pupil = eye + v(focus, 0., -0.062);
            m.ball(pupil, v(0.010, 0.012, 0.005), 9, 5, PIT);
            m.ball(
                pupil + v(-0.007, 0.009, -0.005),
                Vec3::splat(0.005),
                6,
                3,
                glow(0xffffff, 1.6 * d.life),
            );
            let drip = lower(low + v(s * 0.044, -0.047, -0.014));
            let len = 0.127 + 0.049 * s + 0.056 * (d.t * 3. + s).cos();
            let end = drip + v(0.011 * (d.t * 5.).sin(), -len, 0.017 + d.bite * 0.102) * d.life;
            if d.life > 0.05 {
                taper(
                    m,
                    drip,
                    end,
                    0.0026,
                    0.001,
                    Mat::eye(0xc6d6e9, d.life * 0.25),
                );
                m.ball(
                    end,
                    v(0.004, 0.009, 0.004),
                    6,
                    3,
                    Mat::eye(0xe2f0ff, d.life * 0.51),
                );
            }
        }
    }
    let a = top - Z * 0.023;
    let b = lower(low - Z * 0.031);
    m.quad(
        a - X * 0.069,
        a + X * 0.069,
        b + X * 0.055,
        b - X * 0.055,
        PIT,
    );
    if !d.far {
        for (at, sign) in [(a, 1.), (b, -1.)] {
            let lip: [_; 9] = std::array::from_fn(|i| {
                let f = i as f32 / 4. - 1.;
                (
                    at + v(
                        f * 0.063,
                        0.009 * sign + 0.013 * f * f,
                        -0.014 + 0.015 * f * f,
                    ),
                    0.009,
                )
            });
            strip(m, &lip, 6, Mat::flesh(0x793347));
        }
        for s in [-1., 1.] {
            let base = a + v(s * 0.054, 0.009, -0.012);
            strip(
                m,
                &[
                    (base, 0.014),
                    (base + v(s * 0.006, -0.029, -0.007), 0.010),
                    (base + v(-s * 0.003, -0.066 - 0.013 * d.bite, 0.), 0.),
                ],
                8,
                Mat::skin(0xf8dfb4),
            );
        }
        let tongue = lower(low + v(0., 0.06, -0.042));
        let tip = tongue + v(0.031, -0.046, -0.033) * d.bite;
        if d.bite > 0.04 {
            m.oval(
                tip,
                v(0.043, 0.031, 0.071) * d.bite,
                rx(0.41),
                9,
                5,
                Mat::flesh(0xa52642),
            );
        }
    }
    for i in 0..6 {
        let f = i as f32 - 0.5 * 5.;
        for (p, y) in [(a, -1.), (b, 1.)] {
            let p = p + v(f * 0.019, -0.001 + 0.003 * f * f, -0.016 + 0.002 * f * f);
            taper(
                m,
                p - Y * y * 0.013,
                p + Y * y * (0.032 + 0.003 * (f * 4.).sin()) - Z * 0.006,
                0.010,
                0.006,
                Mat::skin(0xffe5ba),
            );
        }
    }
}

// Transverse body stations, specified from the occiput through the tucked
// abdomen to the root of the tail. The back and sternum have separate arcs.
// Drive both the ribs and the shoulder / hip sockets from the same
// spine. The rear legs load first, the front paws absorb the landing.
fn spine_offset(d: &Motion, z: f32) -> Vec3 {
    let along = ease((z + 0.84) / 1.9);
    v(
        d.bank * along,
        d.pitch * (along - 0.5) + d.spring * 4. * along * (1. - along),
        0.,
    )
}

fn trunk(m: &mut Mesh, d: &Motion, head: Vec3) {
    let breath = 0.019 * d.life * (d.t * 4.).sin();
    let stations = [
        (head.z + 0.061, 0.151, head.y + 0.203, head.y - 0.077),
        (head.z + 0.315, 0.126, head.y + 0.235, head.y - 0.013),
        (-0.56, 0.148, 1.476, 1.176),
        (-0.397, 0.208, 1.624, 1.108),
        (-0.28, 0.254, 1.788, 1.027),
        (-0.12, 0.286, 1.677, 0.987 - breath),
        (0.082, 0.272, 1.578, 1.024 - breath),
        (0.247, 0.222, 1.518, 1.114),
        (0.409, 0.145, 1.495, 1.256),
        (0.568, 0.133, 1.524, 1.293),
        (0.772, 0.199, 1.573, 1.203),
        (0.936, 0.193, 1.511, 1.236),
        (1.062, 0.073, 1.401, 1.319),
    ];
    let ring = |i: usize, angle: f32| {
        let (z, w, top, bottom) = stations[i];
        let (s, c) = angle.sin_cos();
        let spine = (1. - c.max(0.).powi(7)) * 0.17;
        let x = if i < 2 {
            head.x * (1. - i as f32 * 0.47)
        } else {
            0.
        };
        v(
            x + w * s,
            (top + bottom) * 0.5 + (top - bottom) * 0.5 * c * (1. - spine),
            z,
        ) + spine_offset(d, z) * ease((z - head.z) / 0.65)
    };
    let n = d.lod(20, 14, 8);
    for i in 1..stations.len() {
        for j in 0..n {
            let a = j as f32 * TAU / n as f32;
            let b = (j + 1) as f32 * TAU / n as f32;
            let mat = if (4..=7).contains(&i) && a.cos() < 0.66 && a.cos() > -0.73 {
                Mat::flesh(0x261320)
            } else {
                FUR
            };
            let p = ring(i - 1, a);
            let q = ring(i, a);
            let r = ring(i, b);
            let u = ring(i - 1, b);
            m.quad(p, q, r, u, mat);
            if d.far {
                continue;
            }
            for k in 0..d.lod(3, 1, 0) {
                let seed = (i * 19 + j * 41 + k * 17) as f32;
                let t = 0.5 + 0.45 * (seed * 12.04).cos();
                let root = p
                    .lerp(q, t)
                    .lerp(u.lerp(r, t), 0.5 + 0.45 * (seed * 3.34).sin());
                let normal = (q - p).cross(u - p).normalize_or(Y);
                if (5..=7).contains(&i) && a.cos().abs() < 0.57 {
                    continue;
                }
                let flow = v(
                    0.027 * seed.cos(),
                    0.044 * a.cos() - 0.042 + 0.027 * (seed + d.t * 4.).sin() * d.life,
                    0.112 + 0.053 * seed.sin(),
                );
                lock(
                    m,
                    root,
                    normal,
                    flow,
                    0.011 + 0.008 * (seed * 8.).sin(),
                    seed.sin(),
                    if k == 1 { Mat::cloth(0x454252) } else { HIDE },
                );
            }
        }
    }
    if d.far {
        return;
    }
    for s in [-1., 1.] {
        for j in 0..7 {
            let rib: [_; 10] = std::array::from_fn(|i| {
                let t = i as f32 / 9.;
                let a = (0.28 + 2.586 * t) * s;
                let f = 4. + j as f32 * 0.478 + 0.44 * (t * 4.6).sin();
                let i = f.floor() as usize;
                let pt = ring(i, a).lerp(ring(i + 1, a), f.fract());
                (
                    pt - v(0.013 * s, 0.006, 0.),
                    0.011 + 0.032 * (t * std::f32::consts::PI).sin(),
                )
            });
            strip(m, &rib, d.lod(7, 5, 4), RIB);
        }
    }
    for j in 0..19 {
        let f = 3.5 + j as f32 * 0.434;
        let i = f.floor() as usize;
        let at = ring(i, 0.).lerp(ring(i + 1, 0.), f.fract());
        m.oval(
            at,
            v(0.045, 0.037, 0.057),
            rx(0.3),
            7,
            4,
            Mat::skin(0x3d3648),
        );
        taper(m, at, at + v(0., 0.069, 0.044), 0.029, 0., HIDE);
    }
}

fn leg(m: &mut Mesh, p: &Pose, d: &Motion, s: f32, back: bool, drop: f32) {
    let gait = crate::gait::step(p.stride + if back { 2.26 } else { 0.0 }, s, p.span.max(1.3));
    let weight = d.trot;
    let socket = if back {
        v(0.212 * s, 1.467, 0.819)
    } else {
        v(0.254 * s, 1.536, -0.296)
    };
    let socket = socket + spine_offset(d, socket.z);
    let base = if back {
        v(0.255 * s, 0.055, 0.866 + 0.097 * s)
    } else {
        v(0.30 * s, 0.055, -0.73 + 0.076 * s)
    };
    let paw =
        base + v(
            s * 0.063 * d.wind,
            gait.lift * weight + drop,
            (if back { 0.333 } else { -0.281 }) * d.bite,
        ) + p.travel.normalize_or(-Z) * gait.along * weight
            + v(s * 0.118, 0.39, if back { 0.27 } else { -0.34 }) * (1. - d.life)
            + Y * d.bite * if back { 0.126 } else { 0.4 };
    let fold = (1.49 - (paw - socket).length()).clamp(-0.12, 0.45);
    let knee = socket.lerp(paw, if back { 0.31 } else { 0.41 })
        + if back {
            v(0.055 * s, 0.021, -0.293 - 0.44 * fold)
        } else {
            v(0.029 * s, -0.055, 0.184 + 0.47 * fold)
        };
    let hock = knee.lerp(paw, if back { 0.46 } else { 0.57 })
        + if back {
            v(0.025 * s, 0.026, 0.282 + 0.26 * fold)
        } else {
            v(0.005 * s, -0.011, 0.027)
        };
    let n = d.lod(11, 8, 5);
    let peak = if back {
        v(0.066 * s, 0.149, 0.005)
    } else {
        v(-0.107 * s, 0.179, 0.038)
    };
    let path = [
        (socket + peak, 0.),
        (socket + peak * 0.36, 0.089),
        (socket, 0.136),
        (socket.lerp(knee, 0.44), if back { 0.145 } else { 0.118 }),
        (socket.lerp(knee, 0.79), 0.078),
        (knee, 0.092),
        (knee.lerp(hock, 0.23), if back { 0.089 } else { 0.064 }),
        (knee.lerp(hock, 0.82), 0.046),
        (hock, 0.063),
        (hock.lerp(paw, 0.24), 0.049),
        (hock.lerp(paw, 0.77), 0.039),
        (paw, 0.055),
    ];
    strip(m, &path, n, HIDE);
    if !d.far {
        for i in 0..d.lod(48, 18, 0) {
            let f = (i as f32 * 18.837).sin() * 1.72 + 3.01;
            let k = f as usize;
            let (a, r) = path[k];
            let (b, w) = path[k + 1];
            let (sn, cs) = (2.4 * i as f32).sin_cos();
            let dir = (b - a).normalize_or(-Y);
            let x = dir.cross(Z).normalize_or(X);
            let out = x * cs + dir.cross(x) * sn;
            let root = a.lerp(b, f.fract()) + out * (r + (w - r) * f.fract());
            lock(
                m,
                root,
                out,
                dir * (0.07 + 0.045 * sn) + Z * 0.062,
                0.014,
                sn,
                FUR,
            );
        }
        for j in [-1., 1.] {
            strip(
                m,
                &[
                    (knee + X * s * 0.083, 0.012),
                    (knee.lerp(hock, 0.65) + v(0.039 * s, 0., j * 0.029), 0.008),
                    (hock + X * 0.052 * s, 0.011),
                    (hock.lerp(paw, 0.7) + v(0.038 * s, 0., 0.016 * j), 0.006),
                    (paw + X * s * 0.032, 0.004),
                ],
                4,
                Mat::skin(0x514351),
            );
        }
    }
    m.push(
        paw,
        ry(-s * 0.105) * rx(gait.pitch * weight - 0.38 * d.bite),
        1.,
    );
    m.ball(-Z * 0.048, v(0.09, 0.056, 0.101), n, 4, HIDE);
    for j in 0..4 {
        let f = j as f32 - 1.5;
        let toe = v(0.045 * f, -0.018, -0.124 + 0.015 * f * f);
        if !d.far {
            m.ball(toe, v(0.029, 0.038, 0.051), 7, 4, Mat::skin(0x393443));
        }
        taper(
            m,
            toe + Y * 0.01,
            toe + v(0.007 * f, -0.027, -0.08),
            0.025,
            0.,
            CLAW,
        );
    }
    m.pop();
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let wind = ease(attack / 0.51) * (1. - ease((attack - 0.59) / 0.116)) * tension;
    let bite = ease((attack - 0.61) / 0.098) * (1. - ease((attack - 0.828) / 0.172)) * tension;
    // A frozen attack clock must never blend a running gait back
    // into the collapsing body as the jaws slacken.
    let trot = p.speed.clamp(0., 1.) * (tension - wind.max(bite)) * (1. - p.motion.air);
    let land = p.motion.land * life;
    let pressure = (p.stride * 2. - 1.31).cos() * trot;
    let d = Motion {
        wind,
        bite,
        trot,
        spring: 0.039 * pressure + 0.074 * wind - 0.058 * bite,
        pitch: 0.086 * (p.stride * 2. - 0.47).sin() * trot - 0.109 * wind + 0.135 * land,
        bank: 0.056 * p.stride.sin() * trot - 0.065 * p.motion.turn * life,
        t: p.time + (p.id % 47) as f32 * 1.43,
        life,
        near: p.distance < 6.5 && fall < 0.82,
        far: p.distance > 19. || fall > 0.9,
    };
    let drop = d.wind * 0.216 - 0.042 * d.bite
        + 0.041 * (trot + pressure)
        + 0.137 * land
        + 0.114 * p.hurt * life;
    let side = if p.id.is_multiple_of(2) { 1. } else { -1. };
    m.push(p.pos, ry(-p.yaw), 1.);
    // Roll sideways about the rib cage, following the legs to the ground.
    m.push(
        v(0., 1.29 - drop - 0.987 * ease(p.dead / 0.88), 0.),
        rz(side
            * (1.56 * fall
                + 0.104 * ease((p.dead - 0.53) / 0.27) * (1. - ease((p.dead - 0.8) / 0.2)))),
        1.,
    );
    m.push(-Y * 1.29, Quat::IDENTITY, 1.);
    let head = v(
        side * (0.092 * d.wind - 0.036 * d.bite),
        1.161 + 0.017 * (d.t * 3.2).sin() * life - 0.064 * d.wind
            + 0.057 * d.bite
            + 0.026 * pressure
            - 0.038 * land,
        -1.114 + 0.094 * d.wind - 0.127 * d.bite + 0.077 * p.hurt * life,
    );
    trunk(m, &d, head);
    for s in [-1., 1.] {
        for back in [false, true] {
            leg(m, p, &d, s, back, drop);
        }
    }
    let tail: [_; 15] = std::array::from_fn(|i| {
        let f = i as f32 / 14.;
        (
            v(
                d.bank * (1. - f) + 0.191 * f * (d.t * 4.1 - f * 4.).sin() * life
                    - 0.144 * f * f * p.motion.turn * life,
                1.383 - 1.276 * f * f + 0.42 * d.wind * f + 0.31 * d.bite * f,
                0.966 + 0.431 * (f * 1.764).sin() + 0.51 * f * f * d.bite,
            ),
            0.077 * (1. - f).powi(3) + 0.019 * (1. - f),
        )
    });
    strip(m, &tail, d.lod(9, 6, 4), HIDE);
    m.push(
        head,
        rz(side * (0.052 * life * (d.t * 2.4).sin() + 0.178 * d.wind) + p.hurt * 0.32 * life)
            * rx(0.058 + 0.23 * d.bite + 0.103 * d.wind),
        1.,
    );
    muzzle(m, &d);
    m.pop();
    m.pop();
    m.pop();
    m.pop();
    for v in &mut m.vertices[start..] {
        v.pos[1] = v.pos[1].max(p.pos.y + 0.002);
    }
}

#[cfg(test)]
pub(super) fn exercise(draw: fn(&mut Mesh, &Pose), kind: u8, budgets: [usize; 3]) {
    let mut mesh = Mesh::default();
    let pos = v(1., 1.7, -3.5);
    for (distance, budget) in [4., 12., 28.].into_iter().zip(budgets) {
        for i in 0..=20 {
            let t = i as f32 / 10.;
            mesh.clear(Vec3::ZERO, X, Y);
            draw(
                &mut mesh,
                &Pose {
                    kind,
                    pos,
                    distance,
                    time: t + 2.66,
                    stride: t * TAU,
                    speed: 1.,
                    travel: X,
                    span: 2.3,
                    id: i % 2,
                    yaw: t,
                    attack: t.min(1.),
                    dead: (t - 1.).max(0.),
                    ..Default::default()
                },
            );
            assert!((1..budget).contains(&mesh.vertices.len()));
            assert!(
                mesh.vertices
                    .iter()
                    .all(|pt| Vec3::from_array(pt.pos).is_finite()
                        && pt.pos[1] >= pos.y
                        && Vec3::from_array(pt.normal).is_finite())
            );
            if i == 20 {
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|pt| pt.data[0] == 0. && pt.pos[1] < pos.y + 0.92)
                );
            }
            assert_eq!(mesh.normal(Y), Y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compare every vertex at loop boundaries. An integer time step can
    // hide a single-frame pop in a tentacle, shell plate or cloth fringe.
    #[test]
    fn hunter_cycles_wrap_and_corpses_settle() {
        let mut a = Mesh::default();
        let mut b = Mesh::default();
        for kind in 35..=46 {
            let base = Pose {
                kind,
                id: 5,
                time: 1.16,
                speed: 1.,
                travel: v(0.8, 0., -0.6),
                span: 2.64,
                distance: 3.,
                ..Default::default()
            };
            let fallen = Pose { dead: 1., ..base };
            let strike = Pose {
                attack: 0.73,
                reach: v(1., 1., -3.75),
                ..base
            };
            let mut interrupted = Pose {
                dead: 0.0001,
                attack: 0.,
                ..strike
            };
            interrupted.motion.attack = Some(strike.attack);
            for (which, start, end) in [
                (
                    "stride",
                    base,
                    Pose {
                        stride: TAU,
                        ..base
                    },
                ),
                ("recovery", base, Pose { attack: 1., ..base }),
                ("death", fallen, Pose { time: 4., ..fallen }),
                ("interruption", strike, interrupted),
            ] {
                a.clear(Vec3::ZERO, X, Y);
                b.clear(Vec3::ZERO, X, Y);
                super::super::draw(&mut a, &start);
                super::super::draw(&mut b, &end);
                assert_eq!(a.vertices.len(), b.vertices.len(), "{kind} {which}");
                for (u, v) in a.vertices.iter().zip(&b.vertices) {
                    let gap = Vec3::from_array(u.pos).distance(Vec3::from_array(v.pos));
                    assert!(gap < 0.0002, "{kind} {which}: {gap} at {:?}", u.pos);
                }
            }
        }
    }

    #[test]
    fn jaws_drop_during_pounce_and_close_afterwards() {
        let mut mesh = Mesh::default();
        let mut gape = |attack| {
            mesh.clear(Vec3::ZERO, X, Y);
            draw(
                &mut mesh,
                &Pose {
                    kind: 37,
                    attack,
                    ..Default::default()
                },
            );
            let mut low = f32::INFINITY;
            let mut high = f32::NEG_INFINITY;
            for v in &mesh.vertices {
                if v.rgba == [0xff, 0xe5, 0xba, 255] {
                    low = low.min(v.pos[1]);
                    high = high.max(v.pos[1]);
                }
            }
            high - low
        };
        let rest = gape(0.);
        assert!(rest > 0.04 && rest < 0.16);
        assert!(gape(0.73) > rest + 0.10);
        assert_eq!(gape(1.), rest);
    }

    #[test]
    fn wolf_feint_stride_and_death_at_all_detail_levels() {
        exercise(draw, 37, [58_000, 36_000, 7_000]);
    }
}
