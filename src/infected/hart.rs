//! The Hart. The crown's hands all clench on the same frame as the snare.
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const PELT: Mat = Mat::cloth(0x1c1925);
const HIDE: Mat = Mat::skin(0x453441);
const ANTLER: Mat = Mat::skin(0xc9b8a5);
const JOINT: Mat = Mat::skin(0x9f847d);
const PIT: Mat = Mat::skin(0x110916);

struct Motion {
    t: f32,
    life: f32,
    fist: f32,
    wind: f32,
    rebound: f32,
    load: f32,
    near: bool,
    far: bool,
}

// Uncapped rings transported along a branch. The subtle longitudinal
// ridges carry through each turn of the wrist, knee and hock.
fn limb(m: &mut Mesh, path: &[(Vec3, f32)], n: usize, mat: Mat) {
    let mut x = (path[1].0 - path[0].0)
        .normalize_or(Y)
        .any_orthogonal_vector();
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 10];
    for (j, &(at, r)) in path.iter().enumerate() {
        let (b, rb) = path[(j + 1).min(path.len() - 1)];
        let (a, ra) = path[j.saturating_sub(1)];
        let axis = (b - a).normalize_or(Y);
        let y = axis.cross(x).normalize_or(axis.any_orthogonal_vector());
        x = y.cross(axis);
        let mut row = prev;
        for (i, pt) in row[..n].iter_mut().enumerate() {
            let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
            let rad = x * s + y * c;
            *pt = (
                at + rad * r * (if i % 2 == 0 { 1.04 } else { 0.97 }),
                m.normal(rad + axis * ((ra - rb) / a.distance(b).max(0.001))),
            );
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let (a, na) = prev[i];
                let (b, nb) = prev[k];
                let (c, nc) = row[k];
                let (d, nd) = row[i];
                let start = m.vertices.len();
                if r == 0. {
                    m.tri(a, c, b, mat);
                } else {
                    m.quad(a, d, c, b, mat);
                }
                let normals = if r == 0. {
                    [na, nc, nb, na, nc, nb]
                } else {
                    [na, nd, nc, na, nc, nb]
                };
                for (p, n) in m.vertices[start..].iter_mut().zip(normals) {
                    p.normal = n.to_array();
                }
            }
        }
        prev = row;
    }
}

fn mask(m: &mut Mesh, near: bool) {
    // Blender vertex normals and skin shading from tools/hart_mask.py.
    type Point = (Vec3, Vec3, [u8; 4]);
    static LEVELS: std::sync::OnceLock<[Vec<[Point; 3]>; 2]> = std::sync::OnceLock::new();
    let levels = LEVELS.get_or_init(|| {
        let bytes = include_bytes!("../../assets/hart.bin");
        let mut data = bytes.iter().copied();
        let mut byte = || data.next().unwrap();
        let mut word = || u16::from_le_bytes([byte(), byte()]);
        std::array::from_fn(|_| {
            let n = word();
            let count = word();
            let points: Vec<_> = (0..n)
                .map(|_| {
                    let pos =
                        Vec3::from_array(std::array::from_fn(|_| word() as i16 as f32 / 30000.));
                    let [a, b] = word().to_le_bytes();
                    let [c, r] = word().to_le_bytes();
                    let [g, h] = word().to_le_bytes();
                    (
                        pos,
                        v(a as i8 as f32, b as i8 as f32, c as i8 as f32),
                        [r, g, h, 255],
                    )
                })
                .collect();
            (0..count)
                .map(|_| std::array::from_fn(|_| points[word() as usize]))
                .collect()
        })
    });
    for tri in &levels[(!near) as usize] {
        let i = m.vertices.len();
        let [a, b, c] = tri.map(|x| x.0);
        let normals = tri.map(|x| m.normal(x.1).to_array());
        m.tri(a, b, c, ANTLER);
        for ((pt, n), (_, _, rgba)) in m.vertices[i..].iter_mut().zip(normals).zip(tri) {
            pt.normal = n;
            pt.rgba = *rgba;
        }
    }
}

fn face(m: &mut Mesh, d: &Motion) {
    m.ball(
        v(0., 0.048, 0.079),
        v(0.161, 0.194, 0.167),
        if d.far { 7 } else { 14 },
        if d.far { 4 } else { 9 },
        PELT,
    );
    mask(m, d.near);
    for s in [-1., 1.] {
        let tip = v(s * 0.43, 0.17 + 0.023 * (d.t * 4. + s).sin() * d.life, 0.14);
        let base = v(0.1 * s, 0.061, 0.07);
        let edge = base.lerp(tip, 0.48);
        let mid = edge - Z * 0.028;
        let up = edge + Y * 0.069;
        let low = edge - Y * 0.078;
        for (a, b) in [(base, up), (up, tip), (tip, low), (low, base)] {
            m.tri(mid, a, b, Mat::flesh(0x543545));
            m.tri(edge + Z * 0.06, b, a, PELT);
            if !d.far {
                taper(m, a, b, 0.018, if b == tip { 0. } else { 0.012 }, PELT);
            }
        }
        let light = d.life * (0.93 + d.wind);
        m.push(
            v(s * 0.068, 0.045, -0.123),
            ry(-s * 0.37) * rz(-s * 0.066),
            1.,
        );
        let n = if d.far { 6 } else { 14 };
        m.ball(Vec3::ZERO, v(0.061, 0.047, 0.023), n, 4, PIT);
        let eye = v(0., 0., -0.017);
        m.ball(
            eye,
            v(0.034, 0.031 * d.life + 0.001, 0.022),
            n,
            5,
            Mat::eye(0xdaf0ff, light),
        );
        if !d.far {
            m.ball(
                eye - Z * 0.021,
                v(0.014, 0.015, 0.004),
                9,
                4,
                Mat::eye(0xc2ccde, light * 0.36),
            );
            for f in [-1., 1.] {
                let path: [_; 9] = std::array::from_fn(|i| {
                    let u = i as f32 / 4. - 1.;
                    let q = 1. - u * u;
                    (
                        v(u * 0.056, f * q * 0.037, -0.011 - q * 0.012),
                        0.003 + 0.008 * q,
                    )
                });
                limb(m, &path, 5, if f < 0. { JOINT } else { c(0x634955) });
            }
            limb(
                m,
                &[
                    (v(-0.052 * s, 0.047, -0.027), 0.003),
                    (v(-0.027 * s, 0.060, -0.032), 0.007),
                    (v(0.014 * s, 0.071, -0.029), 0.007),
                    (v(0.039 * s, 0.070, -0.018), 0.005),
                    (v(0.065 * s, 0.055, 0.012), 0.),
                ],
                5,
                c(0x705456),
            );
        }
        m.pop();
        m.oval(
            v(0.018 * s, -0.034, -0.177),
            v(0.011, 0.005, 0.008),
            rz(s * 0.33),
            6,
            3,
            PIT,
        );
    }
    let count = if d.far { 8 } else { 16 };
    let mouth = |u: f32, h: f32| {
        let k = 1. - u * u;
        v(
            0.116 * u,
            -0.029 - 0.072 * k + h * k * (0.037 + 0.014 * d.fist),
            -0.107 - 0.052 * k,
        )
    };
    for i in 0..count {
        let a = i as f32 * 2. / count as f32 - 1.;
        let b = (i + 1) as f32 * 2. / count as f32 - 1.;
        m.quad(
            mouth(a, -1.),
            mouth(a, 1.),
            mouth(b, 1.),
            mouth(b, -1.),
            PIT,
        );
        for s in [-1., 1.] {
            let h = if s > 0. { 0.11 } else { -0.32 } - s * 0.16 * d.fist;
            let tooth = |x: f32, y: f32| mouth(x, y) - Z * 0.004;
            m.quad(
                tooth(a + 0.005, s * 0.87),
                tooth(a + 0.011, h),
                tooth(b - 0.011, h),
                tooth(b - 0.005, s * 0.87),
                Mat::eye(0xffeacc, 0.12 * d.life),
            );
            if !d.far {
                let lip = |x: f32| mouth(x, s) - Z * 0.001;
                taper(m, lip(a), lip(b), 0.006, 0.006, c(0x813b46));
            }
        }
    }
}

// In palm space the fingers extend along +Y and fold over the eye toward -Z.
fn hand(m: &mut Mesh, d: &Motion, seed: f32) {
    let n = if d.near { 8 } else { 5 };
    let fist = d.fist;
    if d.far {
        m.ball(Y * 0.06, v(0.066, 0.075, 0.042), 5, 3, ANTLER);
    } else {
        m.ball(Y * 0.06, v(0.069, 0.079, 0.039), n, 5, ANTLER);
    }
    let blink = ease(1. - ((d.t * 1.7 + seed).rem_euclid(8.) - 0.22).abs() * 7.) * d.life;
    let aperture = (1. - fist) * (1. - blink) * d.life;
    if aperture > 0.03 {
        let at = v(0., 0.065, -0.036);
        let h = 0.031 * aperture;
        let hot = Mat::eye(
            if d.wind > 0.5 { 0xff8368 } else { 0xbcdcf3 },
            d.life * (0.48 + 1.2 * d.wind),
        );
        if d.far {
            m.tri(at - X * 0.04, at + Y * h - Z * 0.02, at + X * 0.04, hot);
        } else {
            m.ball(at, v(0.046, h + 0.006, 0.012), n, 3, PIT);
            m.ball(at - Z * 0.01, v(0.037, h * 0.84, 0.011), n, 3, hot);
            let iris = at - Z * 0.02 + X * (0.008 * (d.t * 1.3 + seed).sin());
            m.ball(iris, v(0.018, h * 0.82, 0.008), n, 3, PIT);
            if d.near {
                for h in [-1., 1.] {
                    let lid: [_; 7] = std::array::from_fn(|j| {
                        let u = j as f32 / 3. - 1.;
                        let curve = 1. - u * u;
                        (
                            at + v(0.044 * u, h * curve * 0.035, -0.008 * curve),
                            0.004 + 0.003 * curve,
                        )
                    });
                    limb(m, &lid, 4, JOINT);
                }
                m.ball(
                    iris + v(-0.007, 0.009, -0.007),
                    Vec3::splat(0.005),
                    5,
                    3,
                    Mat::eye(0xffffff, d.life * 2.),
                );
            }
        }
    }
    for i in 0..5 {
        let thumb = i == 0;
        let k = i as f32 - 2.5;
        let start = if thumb {
            v(-0.045, 0.055, 0.)
        } else {
            v(k * 0.033, 0.123 - 0.008 * k * k, 0.)
        };
        // Stagger knuckles while keeping every finger shut on the snare frame.
        let fist = fist + (0.26 * k + 0.13 * seed.sin()) * fist * (1. - fist);
        let spread = if thumb { 1.12 } else { -k * 0.31 };
        let yaw =
            rz(spread * (1. - 0.92 * fist) + 0.085 * (seed + i as f32 + d.t * 2.).sin() * d.life);
        let len = [0.085, 0.111, 0.133, 0.115, 0.087][i];
        let ray = |bend: f32| yaw * rx(-bend) * Y * len;
        let a = start + ray(0.05 + fist * 1.37) * 0.44;
        let b = a + ray(0.28 + fist * 2.47) * 0.34;
        let tip = b + ray(0.49 + fist * 3.16) * 0.23;
        if d.far {
            taper(m, start, tip, 0.019, 0., ANTLER);
        } else {
            limb(
                m,
                &[
                    (start, 0.017),
                    (a, 0.014),
                    (b, 0.012),
                    (tip, 0.008),
                    (tip + ray(0.55 + fist * 3.22) * 0.06, 0.),
                ],
                if d.near { 5 } else { 3 },
                ANTLER,
            );
            if d.near {
                m.ball(a, Vec3::splat(0.015), 5, 3, JOINT);
                taper(
                    m,
                    tip,
                    tip + ray(0.96 + fist * 3.16) * 0.143,
                    0.009,
                    0.,
                    c(0x4a333b),
                );
            }
        }
    }
}

fn crown(m: &mut Mesh, d: &Motion, s: f32) {
    let p = |x: f32, y, z: f32| v(s * x, y, z + 0.57 * x + 0.39 * (z - 0.13));
    let n = if d.far { 4 } else { 8 };
    let a = p(0.323, 0.261, 0.125);
    let b = p(0.637, 0.366, 0.262);
    let c = p(0.71, 0.676, 0.373);
    let e = p(1., 0.52, 0.468);
    limb(
        m,
        &[
            (p(0.089, 0.1, 0.085), 0.095),
            (p(0.202, 0.213, 0.099), 0.078),
            (a, 0.064),
            (p(0.49, 0.28, 0.19), 0.061),
            (b, 0.088),
            (p(0.722, 0.491, 0.277), 0.056),
            (p(0.678, 0.602, 0.324), 0.044),
            (c, 0.045),
        ],
        n,
        ANTLER,
    );
    limb(
        m,
        &[
            (b, 0.072),
            (p(0.752, 0.462, 0.369), 0.056),
            (p(0.84, 0.513, 0.428), 0.049),
            (e, 0.044),
        ],
        n,
        ANTLER,
    );
    // Each tine has its own bend, twist and wrist angle.
    let branches = [
        (
            p(0.131, 0.14, 0.076),
            p(0.135, 0.242, 0.014),
            p(0.184, 0.301, -0.052),
            -0.36,
        ),
        (a, p(0.386, 0.366, 0.14), p(0.373, 0.475, 0.114), 0.22),
        (
            p(0.394, 0.255, 0.158),
            p(0.49, 0.314, 0.328),
            p(0.505, 0.512, 0.51),
            -0.19,
        ),
        (b, p(0.702, 0.212, 0.228), p(0.813, 0.194, 0.118), -1.17),
        (c, p(0.65, 0.722, 0.419), p(0.635, 0.812, 0.498), 0.18),
        (
            p(0.69, 0.601, 0.337),
            p(0.822, 0.688, 0.381),
            p(0.861, 0.766, 0.243),
            -0.48,
        ),
        (e, p(1.048, 0.59, 0.435), p(1.05, 0.662, 0.455), -0.25),
        (e, p(1.145, 0.518, 0.501), p(1.198, 0.579, 0.648), -0.98),
        (
            p(0.924, 0.516, 0.449),
            p(1.108, 0.229, 0.512),
            p(1.256, 0.301, 0.481),
            -0.81,
        ),
    ];
    for (i, (root, bend, end, roll)) in branches.into_iter().enumerate() {
        let seed = i as f32 * 2.4 + s;
        let wobble = (d.t * 2.5 + seed).sin() * d.life;
        let lag = d.rebound * (0.61 + 0.33 * seed.cos()) - 0.21 * d.load;
        let wrist = end
            + v(
                s * wobble * 0.014,
                0.026 * d.wind + 0.041 * lag,
                -0.064 * d.fist + 0.044 * lag,
            );
        limb(
            m,
            &[
                (root, 0.041),
                (root.lerp(bend, 0.66), 0.031),
                (bend.lerp(end, 0.22), 0.037),
                (wrist, 0.029),
            ],
            n,
            ANTLER,
        );
        m.push(
            wrist,
            rz(s * roll + 0.116 * wobble)
                * ry(-s * (0.2 + 0.52 * (seed * 3.).sin()))
                * rx(-0.27 * d.fist + 0.17 * wobble + 0.42 * lag),
            if i == 0 || i == 3 { 0.79 } else { 1. },
        );
        hand(m, d, seed);
        m.pop();
        if !d.far {
            for j in 0..7 {
                let u = j as f32 * 0.142;
                let r = root.lerp(bend, u);
                let h = 0.09 + 0.22 * (u * 40. + seed).sin().powi(4);
                m.tri(
                    r - (X + Z) * 0.005,
                    r + (X + Z) * 0.005,
                    r - Y * h + Z * 0.025 * wobble,
                    PELT,
                );
            }
        }
    }
    if !d.far {
        for f in [-1., 1.] {
            let at = b + Z * (0.081 * f);
            m.ball(at, v(0.072, 0.054, 0.022), 10, 4, JOINT);
            m.ball(
                at + Z * 0.017 * f,
                v(0.052, 0.036, 0.018),
                10,
                4,
                Mat::eye(0xc2d3db, 0.52 * d.life),
            );
            m.ball(at + Z * 0.031 * f, v(0.027, 0.029, 0.012), 10, 4, PIT);
        }
    }
}

fn coat(m: &mut Mesh, d: &Motion, at: Vec3, r: Vec3, q: Quat, length: f32) {
    m.oval(
        at,
        r,
        q,
        if d.far { 7 } else { 16 },
        if d.far { 5 } else { 10 },
        PELT,
    );
    let count = if d.far {
        35
    } else if d.near {
        390
    } else {
        125
    };
    for i in 0..count {
        let (x, z) = (i as f32 * 2.39996).sin_cos();
        let y = i as f32 * 2. / count as f32 - 1.;
        let w = (1. - y * y).sqrt();
        let n = q * v(w * x, y, w * z);
        let root = at + q * (v(w * x, y, w * z) * r) * 0.947;
        let l = length * (0.41 + 0.61 * (x * 27. + z).sin().powi(6)) * (1. - n.y * 0.47);
        let tip = root + v(0.017 * (d.t * 3. + z).sin() * d.life, -l, l * 0.19) + n * 0.049;
        let width = n.cross(Y).normalize_or(X) * (0.008 + 0.013 * z.abs());
        let col = Mat::cloth([0x1b1724, 0x474558, 0x13121f, 0x302f42, 0x272430][i % 5]);
        let mid = root.lerp(tip, 0.38) + n * 0.038;
        if d.far {
            m.tri(root - width, root + width, tip, col);
        } else {
            m.quad(
                root - width,
                root + width,
                mid + width * 0.54,
                mid - width * 0.54,
                col,
            );
            m.tri(mid - width * 0.54, mid + width * 0.54, tip, col);
        }
    }
}

fn leg(m: &mut Mesh, d: &Motion, p: &Pose, s: f32, rear: bool, bob: f32) {
    let cycle = (p.stride / TAU + s * 0.25 + if rear { 0.36 } else { 0. }).rem_euclid(1.);
    // Shorten ground contact at a gallop instead of shortening the stride.
    let span = p.span.clamp(1.24, 4.1);
    let stance = 0.58f32.min(1.52 / span);
    let swing = ((cycle - stance) / (1. - stance)).max(0.);
    let speed = p.speed.min(1.) * d.life;
    let lift = (swing * TAU * 0.5).sin().powi(2) * speed;
    let travel = p.travel.with_y(0.).normalize_or(-Z)
        * ((0.5 * stance - cycle + ease(swing)) * span * speed);
    let root = if rear {
        v(s * 0.137, 1.46, 0.887)
    } else {
        v(s * 0.22, 1.53, -0.237)
    };
    let root = root + Y * bob;
    let foot = v(
        s * if rear { 0.373 } else { 0.206 },
        0.096 + lift * 0.236,
        if rear {
            1.076 - s * 0.109 * (1. - speed)
        } else {
            -0.45 + s * 0.11 * (1. - speed)
        },
    ) + travel;
    // Break at the fetlock before the hoof swings through. The forelegs
    // fold first, followed by the hocks as the carcass rolls over.
    let fold = ease((1. - d.life - if rear { 0.18 } else { 0. }) / 0.64);
    let foot = foot + v(s * 0.083, 0.47, if rear { -0.21 } else { 0.32 }) * fold;
    let flex = lift * (0.64 + 0.32 * (TAU * 0.5 * swing).cos());
    let ankle = foot + rx(flex + 0.44 * fold) * v(0., 0.245, 0.059);
    let knee = root.lerp(ankle, 0.55)
        + v(
            s * 0.017,
            0.037,
            if rear {
                0.203 + 0.19 * fold
            } else {
                -0.041 - 0.34 * fold
            } - lift * 0.11,
        );
    let elbow = root.lerp(knee, 0.48) + Z * if rear { -0.22 } else { 0.128 };
    let n = if d.far { 4 } else { 8 };
    limb(
        m,
        &[
            (root, 0.136),
            (root.lerp(elbow, 0.59), 0.109),
            (elbow, 0.071),
            (elbow.lerp(knee, 0.67), 0.042),
            (knee, 0.063),
            (knee.lerp(ankle, 0.19), 0.037),
            (knee.lerp(ankle, 0.78), 0.032),
            (ankle, 0.058),
            (ankle.lerp(foot, 0.52), 0.039),
            (foot, 0.064),
        ],
        n,
        HIDE,
    );
    if !d.far {
        for (a, b) in [(root, elbow), (elbow, knee), (knee, ankle), (ankle, foot)] {
            m.ball(b, Vec3::splat(0.063), 8, 4, HIDE);
            for j in [-1., 1.] {
                let o = v(s * 0.039, 0., 0.02 * j);
                taper(m, a + o * 1.35, b + o, 0.018, 0.013, c(0x68505a));
            }
        }
    }
    for f in [-1., 1.] {
        let a = foot + X * (f * 0.029);
        let b = a + rx(-0.71 * flex + 0.27 * lift) * v(f * 0.011, -0.096, -0.047);
        m.tube(a, b, 0.029, 0.042, n, Mat::metal(0x251e29));
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let d = Motion {
        t: afterlife::time(p) + (p.id % 113) as f32 * 2.39996,
        life,
        fist: ease((p.attack - 0.52) / 0.18) * (1. - ease((p.attack - 0.79) / 0.21)) * life + fall,
        wind: ease(p.attack / 0.48) * (1. - ease((p.attack - 0.53) / 0.17)) * life,
        rebound: ease((p.attack - 0.67) / 0.115) * (1. - ease((p.attack - 0.785) / 0.215)) * life,
        load: (p.stride * 2. - 0.31).cos() * p.speed.min(1.) * life,
        near: p.distance < 10. && fall < 0.95,
        far: p.distance > 25. || fall > 0.96,
    };
    let bob =
        0.047 * d.load + 0.016 * (d.t * 2.8).sin() * life - 0.053 * d.wind + 0.032 * d.rebound;
    m.push(
        p.pos + Y * (1.38 - 1.17 * fall),
        ry(-p.yaw) * rz(fall * 1.55),
        1.,
    );
    m.push(-Y * 1.38, Quat::IDENTITY, 1.);
    for s in [-1., 1.] {
        leg(m, &d, p, s, false, bob);
        leg(m, &d, p, s, true, bob);
    }
    m.push(Y * bob, Quat::IDENTITY, 1.);
    coat(
        m,
        &d,
        v(0., 1.46, -0.103),
        v(0.286, 0.465, 0.508),
        Quat::IDENTITY,
        0.32,
    );
    coat(
        m,
        &d,
        v(0., 1.511, 0.412),
        v(0.17, 0.212, 0.57),
        rx(0.13),
        0.213,
    );
    coat(
        m,
        &d,
        v(0., 1.412, 0.861),
        v(0.229, 0.287, 0.337),
        rx(0.21),
        0.228,
    );
    coat(
        m,
        &d,
        v(0., 1.363, 1.188),
        v(0.105, 0.226, 0.14),
        rx(-0.69 + 0.22 * d.wind - 0.18 * d.rebound) * rz(0.23 * (d.t * 2.).sin() * life),
        0.38,
    );
    let head = v(
        0.,
        2.36 + 0.058 * d.wind - 0.105 * d.fist - 0.021 * d.load,
        -1.04 + 0.079 * p.hurt * life - 0.063 * d.fist + 0.048 * d.rebound,
    );
    let shoulder = v(0., 1.61, -0.367);
    let jaw = head + v(0., -0.068, 0.104);
    coat(
        m,
        &d,
        shoulder.lerp(jaw, 0.5),
        v(0.146, 0.566, 0.163),
        Quat::from_rotation_arc(Y, (jaw - shoulder).normalize()),
        0.335,
    );
    if !d.far {
        for i in 0..20 {
            let z = i as f32 * 0.073 - 0.385;
            let h = (1.46 + 0.465 * (1. - ((z + 0.103) / 0.508).powi(2)).max(0.).sqrt())
                .max(1.725 - 0.088 * (z - 0.4));
            let a = v(0., h, z);
            m.oval(a, v(0.058, 0.047, 0.051), rx(0.31), 7, 4, JOINT);
            taper(m, a, a + v(0., 0.078, 0.045), 0.041, 0., ANTLER);
        }
        for s in [-1., 1.] {
            for i in 0..7 {
                let z = i as f32 * 0.072 - 0.28;
                let path: [_; 11] = std::array::from_fn(|j| {
                    let u = j as f32 / 10.;
                    let (x, y) = (u * 2.71 + 0.221).sin_cos();
                    let w = z + 0.1 * (u * 4.8).sin();
                    let r = (1. - ((w + 0.103) / 0.508).powi(2)).sqrt();
                    (
                        v(s * 0.289 * r * x, 1.46 + 0.466 * r * y, w),
                        0.012 + 0.012 * x,
                    )
                });
                limb(m, &path, 6, c(0x635561));
            }
        }
    }
    m.push(
        head,
        ry((ease(0.5 + 1.73 * (d.t * 1.37).sin()) - 0.5)
            * 0.26
            * life
            * (1. - d.wind - d.fist).max(0.))
            * rz(0.047 * (d.t * 1.7).sin() * life + 0.12 * d.wind)
            * rx(-0.052 + 0.141 * d.wind - 0.139 * d.fist + 0.087 * d.rebound),
        1.,
    );
    face(m, &d);
    for s in [-1., 1.] {
        crown(m, &d, s);
    }
    m.pop();
    m.pop();
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        pt.pos[1] = pt.pos[1].max(p.pos.y + 0.003);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn palm_eyes_disappear_together_at_impact() {
        let mut mesh = Mesh::default();
        let mut glints = |attack| {
            mesh.clear(v(0., 1.6, -4.), X, Y);
            draw(
                &mut mesh,
                &Pose {
                    attack,
                    distance: 4.,
                    ..Default::default()
                },
            );
            mesh.vertices
                .iter()
                .filter(|pt| pt.pos[1] > 2.55 && pt.data[0] == 2.)
                .count()
        };
        let open = glints(0.);
        assert!(open > 0);
        assert_eq!(glints(0.7), 0);
        assert_eq!(glints(1.), open);
    }

    #[test]
    fn hart_walk_attack_and_collapse() {
        let mut mesh = Mesh::default();
        for (distance, budget) in [(4., 88000), (15., 55000), (32., 14000)] {
            for i in 0..21 {
                let t = i as f32 * 0.1;
                mesh.clear(v(0., 1.6, -distance), X, Y);
                draw(
                    &mut mesh,
                    &Pose {
                        time: t,
                        attack: t.min(1.),
                        dead: (t - 1.).max(0.),
                        stride: t * TAU,
                        speed: 1.,
                        distance,
                        ..Default::default()
                    },
                );
                let n = mesh.vertices.len();
                if i == 0 {
                    println!("{distance}m: {n} vertices");
                }
                assert!((1..budget).contains(&n), "{distance}m: {n} vertices");
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|pt| Vec3::from_array(pt.pos).is_finite()
                            && pt.pos[1] >= -0.0001
                            && Vec3::from_array(pt.normal).is_finite())
                );
                if i == 20 {
                    assert!(mesh.vertices.iter().all(|pt| pt.data[0] == 0.));
                }
            }
        }
    }
}
