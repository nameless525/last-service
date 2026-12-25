//! Procession. The train supplies individual ground contacts, so bends
//! change the facing of each pair of arms independently of the head.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

const PALE: Mat = Mat::skin(0xcebdb1);
const HIDE: Mat = Mat::flesh(0xb2a1a2);
const FOLD: Mat = Mat::skin(0x75606b);
const LIP: Mat = Mat::skin(0x974e54);
const THROAT: Mat = Mat::skin(0x09050c);
const IVORY: Mat = Mat::skin(0xe7d5b5);
const SEAM: Mat = Mat::skin(0x39303b);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lod {
    Distant,
    Mid,
    Close,
}

// Curve the shallow relief into the surrounding hide. The dark planes
// inside the lips and eye sockets keep their own sharp edges.
fn cheek(m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, d: Vec3, mat: Mat) {
    let start = m.vertices.len();
    m.quad(a, b, c, d, mat);
    let normal = |p: Vec3| m.normal(v(p.x * 1.63, p.y * 0.58, p.z - 0.29));
    let [na, nb, nc, nd] = [a, b, c, d].map(normal);
    for (vert, n) in m.vertices[start..].iter_mut().zip([na, nb, nc, na, nc, nd]) {
        vert.normal = n.to_array();
    }
    // Darken the skin as it folds into the seam, flush it inside the mouth.
    for (vert, point) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, d]) {
        if point.z > 0. {
            vert.rgba = [107, 87, 93, 255];
        } else if point.y < 0.14 && point.z < -0.35 {
            vert.rgba = [156, 111, 111, 255];
        }
    }
}

// The projecting lip, brow and cheek share edges. Draw only the relief above
// the shell. Vary the eyes and the drop of the chin with each breath.
fn mask(m: &mut Mesh, pos: Vec3, rot: Quat, size: f32, phase: f32, fine: bool) {
    m.push(pos, rot, size);
    let h = 0.43 + 0.083 * phase.sin();
    let w = 0.26 + 0.052 * (phase * 0.83).cos();
    let skin = if phase.cos() > 0.3 {
        Mat::skin(0xb9a6a0)
    } else {
        HIDE
    };
    let lip = v(0., -0.38, -0.43);
    let hole = lip + Vec3::Z * 0.087;
    let point = |x: f32, y: f32| lip + v(x * w, y * h, x * x * 0.06);
    let mut a = point(0., 1.);
    let mut b = v(0., 0.25, -0.4);
    for (x, y, q) in [
        (0.78, 0.74, v(0.58, 0.34, -0.28)),
        (1., 0., v(0.84, 0.08, 0.09)),
        (0.73, -0.78, v(0.56, -0.76, 0.07)),
        (0., -1., v(0., -1.06, -0.08)),
        (-0.73, -0.78, v(-0.56, -0.76, 0.07)),
        (-1., 0., v(-0.84, 0.08, 0.09)),
        (-0.78, 0.74, v(-0.58, 0.34, -0.28)),
        (0., 1., v(0., 0.25, -0.4)),
    ] {
        let p = point(x, y);
        cheek(m, a, p, q, b, skin);
        m.tri(a, p, hole, THROAT);
        if fine && y.abs() > 0.65 {
            m.tri(
                a,
                p,
                a.lerp(p, 0.33) + v(0., -0.097 * y, -0.013),
                if y > 0. { IVORY } else { LIP },
            );
        }
        a = p;
        b = q;
    }
    let crown = v(0., 1.02, 0.072);
    let ridge = v(0., 0.66, -0.35);
    for s in [-1., 1.] {
        let ear = v(s * 0.58, 0.34, -0.28);
        let edge = v(s * 0.69, 0.64, 0.08);
        cheek(m, ear, b, ridge, edge, skin);
        m.tri(ear, edge, v(s * 0.84, 0.08, 0.09), FOLD);
        m.tri(edge, ridge, crown, skin);
        m.tri(
            b,
            v(s * 0.145, 0.18, -0.41),
            v(0., 0.08, -0.59),
            if s > 0. { PALE } else { HIDE },
        );
        let eye = v(s * 0.245, 0.39, -0.39);
        let r = 0.06 + 0.04 * (phase + s * 0.31).cos();
        m.tri(
            eye + v(-s * 0.14, 0., -0.034),
            eye + v(0., r, 0.),
            eye + v(s * 0.19, -0.07, 0.033),
            THROAT,
        );
        if fine {
            m.tri(
                v(0., 0.08, -0.59),
                v(s * 0.145, 0.18, -0.41),
                v(s * 0.076, 0.109, -0.452),
                SEAM,
            );
            m.tri(
                eye + v(-s * 0.14, 0., -0.034),
                eye - v(0., r + 0.035, 0.),
                eye + v(s * 0.19, -0.07, 0.033),
                SEAM,
            );
            m.tri(
                eye + v(-s * 0.14, 0.087, -0.036),
                eye + v(s * 0.21, 0.045, 0.031),
                ridge,
                PALE,
            );
        }
    }
    m.pop();
}

// Concentric loops follow the corners of the mouth back into the cheek.
// The lower lip, chin and gums move together while the top teeth stay fixed.
fn mouth(m: &mut Mesh, lod: Lod, open: f32, t: f32) {
    let h = 0.138 + 0.063 * open;
    let w = 0.10 + 0.014 * open;
    let center = v(0., 0.019 - h, -0.518);
    let n = if lod == Lod::Close { 32 } else { 16 };
    let contour = |i: usize| {
        let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
        let x = s.signum() * s.abs().powf(0.78);
        let y = c.signum() * c.abs().powf(0.83);
        let a = center + v(w * x * (1. + 0.054 * y), h * y, x * x * 0.037 - y * 0.009);
        let rim = v(x, y, 0.);
        [
            a + v(-x * 0.044, -y * 0.067, 0.059),
            a,
            a + rim * 0.012 - Vec3::Z * 0.009,
            a + rim * 0.024 + Vec3::Z * 0.003,
            a + rim * 0.043 + Vec3::Z * 0.023,
            a + rim * 0.051 + Vec3::Z * 0.022,
            a + v(x * (0.082 + 0.054 * y), 0.084 * y, 0.101),
            a + v(x * (0.105 + 0.074 * y), 0.109 * y, 0.205),
        ]
    };
    let mut a = contour(0);
    for i in 1..=n {
        let b = contour(i % n);
        m.tri(a[0], b[0], center + Vec3::Z * 0.068, THROAT);
        for (k, mat) in [THROAT, Mat::skin(0x592335), LIP, PALE, FOLD, HIDE, FOLD]
            .into_iter()
            .enumerate()
        {
            m.quad(a[k], b[k], b[k + 1], a[k + 1], mat);
        }
        a = b;
    }
    for s in [-1., 1.] {
        m.ball(
            center + v(s * 0.024, -h + 0.066, 0.049),
            v(0.041, 0.042, 0.022),
            8,
            4,
            Mat::flesh(0x793541),
        );
        for j in 0..5 {
            let f = (j as f32 + 0.5) * 0.2;
            for sign in [-1., 1.] {
                let len = if j == 3 { 0.043 } else { 0.032 - 0.007 * f };
                let y = (1. - f.powf(2.56)).powf(0.415);
                let root = center
                    + v(
                        s * f * w * (1. + 0.054 * sign),
                        sign * h * y,
                        0.037 * f * f - sign * 0.009,
                    );
                let tooth = root + v(-s * 0.004, -sign * len * 0.34, 0.009);
                if lod == Lod::Distant {
                    m.tri(
                        root - Vec3::X * 0.01,
                        root + Vec3::X * 0.01,
                        tooth - Vec3::Y * sign * 0.024,
                        IVORY,
                    );
                } else {
                    m.oval(
                        tooth,
                        v(0.013 - f * 0.002, len * 0.59, 0.012),
                        rz(-s * sign * f * 0.31),
                        5,
                        3,
                        if j < 3 { IVORY } else { c(MARROW) },
                    );
                }
            }
        }
        if lod == Lod::Close {
            let a = center + v(s * w * 0.85, h * 0.68, 0.011);
            let b = center + v(s * w * 0.78, -h * 0.71, 0.02);
            let knee = a.lerp(b, 0.67) + v(0.004 * (t * 8. + s).sin(), 0., -0.01);
            taper(m, a, knee, 0.0018, 0.0007, PALE);
            taper(m, knee, b, 0.0007, 0.0021, LIP);
        }
    }
    m.ball(
        center + v(0., -h - 0.054, 0.084),
        v(0.099, 0.057, 0.059),
        10,
        5,
        HIDE,
    );
}

fn face(m: &mut Mesh, lod: Lod, open: f32, t: f32, warning: f32) {
    m.ball(v(0., 0.093, -0.305), v(0.278, 0.236, 0.148), 14, 7, HIDE);
    for s in [-1., 1.] {
        let eye = v(s * 0.125, 0.154, -0.439);
        let tilt = rz(-s * 0.22);
        m.oval(
            eye,
            v(0.091, 0.058, 0.035),
            tilt,
            10,
            5,
            Mat::skin(0x332430),
        );
        m.oval(
            eye + v(0., 0.002, -0.021),
            v(0.072, 0.037, 0.024),
            tilt,
            10,
            4,
            THROAT,
        );
        m.oval(
            eye + v(0., -0.006, -0.033),
            v(0.043, 0.027, 0.022),
            tilt,
            10,
            5,
            Mat::eye(0x292933, 0.17 + warning),
        );
        m.ball(
            eye + v(-0.008, 0.004, -0.055),
            v(0.005, 0.003, 0.002),
            5,
            3,
            Mat::eye(0xc4d9da, 0.27),
        );
        if lod == Lod::Close {
            anatomy::Part::Brow.draw(m, Vec3::ZERO, v(s, 1., 1.));
        } else {
            m.oval(
                eye + v(-s * 0.009, 0.067, -0.006),
                v(0.122, 0.052, 0.053),
                rz(-0.40 * s),
                10,
                5,
                HIDE,
            );
        }
        let cheek = v(s * 0.185, 0.042, -0.39);
        m.oval(cheek, v(0.083, 0.117, 0.069), rz(-s * 0.32), 9, 5, HIDE);
        if lod != Lod::Distant {
            // Tight lids, crow's feet, parallel folds below the zygoma.
            for k in 0..3 {
                let y = k as f32 * 0.015;
                let inner = eye + v(-s * 0.054, -0.025 - y, -0.029 + y * 0.96);
                let mid = eye + v(0., -0.043 - y, -0.033 + y * 0.77);
                let outer = eye + v(s * (0.081 + y), -0.014 - y, 0.001);
                let mat = if k == 0 { LIP } else { FOLD };
                taper(m, inner, mid, 0.002, 0.006, mat);
                taper(m, mid, outer, 0.006, 0.002, mat);
                let knot = v(s * (0.155 + y), -0.004, -0.462 + y * 0.8);
                let root = v(s * (0.073 + y), 0.1, -0.48 + y);
                let end = v(s * (0.133 + y), -0.242 - open * 0.073, -0.432 + y);
                taper(m, root, knot, 0.004, 0.008, PALE);
                taper(m, knot, end, 0.008, 0.002, HIDE);
                if lod == Lod::Mid {
                    let a = v(s * (0.019 + y * 0.67), 0.207 + y, -0.464 - y * 0.64);
                    let b = v(s * (0.063 + y * 0.29), 0.24 + y, -0.498 + y * 0.19);
                    let d = v(s * 0.218, 0.188 + y, -0.471 + y * 0.73);
                    let fold = if k == 1 { FOLD } else { HIDE };
                    taper(m, a, b, 0.002, 0.004, fold);
                    taper(m, b, d, 0.004, 0., fold);
                }
                let tear = eye + v(-0.061 * s, -0.017 - y, -0.034);
                let end = v(s * (0.196 + y), -0.016 + y * 1.6, -0.452 + 0.27 * y);
                m.tri(tear, tear + Vec3::X * 0.006, end, FOLD);
            }
        }
    }
    m.oval(
        v(0., 0.15, -0.476),
        v(0.038, 0.103, 0.041),
        rx(0.46),
        10,
        6,
        PALE,
    );
    m.ball(v(0., 0.102, -0.53), v(0.049, 0.05, 0.046), 10, 5, HIDE);
    for s in [-1., 1.] {
        let wing = v(s * 0.043, 0.083, -0.519);
        m.ball(wing, v(0.037, 0.034, 0.04), 9, 4, HIDE);
        m.oval(
            wing + v(-s * 0.004, -0.012, -0.034),
            v(0.018, 0.014, 0.009),
            rz(-s * 0.39),
            7,
            4,
            THROAT,
        );
        taper(
            m,
            wing + v(-s * 0.02, -0.019, -0.014),
            v(s * 0.019, 0.031, -0.538),
            0.008,
            0.011,
            PALE,
        );
    }
    mouth(m, lod, open, t);
}

fn feelers(m: &mut Mesh, lod: Lod, t: f32, warning: f32, rush: f32, life: f32) {
    let n = if lod == Lod::Close { 26 } else { 12 };
    for s in [-1., 1.] {
        let root = v(s * 0.204, 0.261, -0.274);
        let mut a = root;
        let mut r = 0.044;
        for j in 1..=n {
            let u = j as f32 / n as f32;
            let k = 1. - u;
            let sway = (t * 3.2 - 4. * u + s).sin() * life;
            let recoil = (warning + rush) * u * u * (0.18 * s + 0.33 * rush);
            let b = root
                + v(
                    s * (1.078 * u + 0.185 * (PI * u).sin() + 0.06 * u * sway),
                    u * (1.58 - 2.04 * u + warning * 0.36 + sway * 0.099 - rush * 0.18) * life,
                    -1.16 * u - 0.39 * u * u + 0.082 * sway * u + recoil,
                );
            let radius = 0.0024 + 0.04 * k * k;
            taper(m, a, b, r, radius, if j % 3 == 0 { FOLD } else { SEAM });
            if j % 3 == 0 && lod == Lod::Close {
                m.tube(a, a.lerp(b, 0.35), r * 1.19, r * 1.12, 5, HIDE);
            }
            a = b;
            r = radius;
        }
    }
}

fn head(m: &mut Mesh, lod: Lod, t: f32, warning: f32, rush: f32, life: f32) {
    let near = lod == Lod::Close;
    m.ball(Vec3::ZERO, v(0.46, 0.503, 0.391), 14, 8, FOLD);
    let open = life * (0.49 + 0.098 * (t * 4.).sin() + 0.44 * warning + 0.24 * rush);
    if lod != Lod::Distant {
        for (row, (y, n, size)) in [
            (-0.83, 8, 0.117),
            (-0.45, 11, 0.151),
            (0., 13, 0.162),
            (0.49, 11, 0.138),
            (0.96, 8, 0.111),
            (1.35, 4, 0.095),
        ]
        .into_iter()
        .enumerate()
        {
            for j in 0..n {
                let angle = (j as f32 + 0.5 * (row % 2) as f32) * TAU / n as f32;
                let rot = ry(angle) * rx(y);
                let dir = rot * Vec3::NEG_Z;
                if dir.z < -0.64 && dir.y < 0.69 {
                    continue;
                }
                let phase = t * 3. + j as f32 * 2.31 + row as f32;
                mask(
                    m,
                    dir * v(0.461, 0.505, 0.396),
                    rot * rz(0.27 * phase.sin()),
                    size,
                    phase,
                    near,
                );
            }
        }
        mask(m, v(0., 0.386, -0.326), rx(0.34), 0.126, t * 2., near);
        for s in [-1., 1.] {
            for j in 0..3 {
                let k = j as f32;
                mask(
                    m,
                    v(s * (0.29 - 0.023 * k), 0.158 - k * 0.222, -0.3178),
                    ry(-s * 0.51) * rz(s * (0.1 + k * 0.2)),
                    0.125,
                    t * 3. + s + k,
                    near,
                );
            }
        }
    }
    face(m, lod, open, t, warning);
    feelers(m, lod, t, warning, rush, life);
}

// Two scuttling cycles per locomotion stride. In stance the change in
// fore/aft offset cancels the body's advance. Return on a lifted arc.
fn plant(phase: f32, span: f32) -> (f32, f32) {
    let u = (phase / TAU).rem_euclid(1.);
    let swing = ((u - 0.55) / 0.45).max(0.);
    (
        span * 0.5 * (0.275 - u + ease(swing)),
        0.16 * (PI * swing).sin().powi(2),
    )
}

fn palm(m: &mut Mesh, side: f32, lod: Lod, front: bool, t: f32, curl: f32) {
    if lod == Lod::Distant {
        taper(m, v(0., 0.11, 0.), v(0., 0.04, -0.29), 0.084, 0.046, HIDE);
        return;
    }
    m.oval(
        v(0., 0.069, -0.085),
        v(0.109, 0.052, 0.124),
        rx(-0.23),
        if front { 9 } else { 6 },
        if front { 5 } else { 3 },
        HIDE,
    );
    let detailed = lod == Lod::Close;
    for (i, (x, z)) in [
        (-0.203, -0.225),
        (-0.108, -0.353),
        (-0.008, -0.391),
        (0.098, -0.352),
        (0.195, -0.282),
    ]
    .into_iter()
    .enumerate()
    {
        let bend = curl * (1. + 0.26 * (t + i as f32).cos());
        let tip = v(
            side * x * (1. - bend * 0.28),
            0.019 - 0.036 * bend,
            z + 0.067 * bend,
        );
        let joint = v(
            side * (i as f32 - 2.) * 0.045,
            0.051,
            if i == 0 { -0.082 } else { -0.166 },
        );
        if !detailed {
            taper(m, joint, tip, 0.034, 0.017, PALE);
            continue;
        }
        let knuckle = joint.lerp(tip, 0.55) + Vec3::Y * (0.028 + bend * 0.044);
        let end = tip.lerp(knuckle, 0.17);
        taper(m, joint, knuckle, 0.034, 0.026, HIDE);
        taper(m, knuckle, tip, 0.027, 0.019, PALE);
        m.tri(
            end + v(-0.015, 0.022, 0.014),
            end + v(0.015, 0.022, 0.014),
            tip + v(0., 0.019, -0.005),
            IVORY,
        );
        if front {
            m.ball(tip, Vec3::splat(0.019), 5, 3, HIDE);
            m.ball(knuckle, Vec3::splat(0.028), 5, 3, HIDE);
            m.ball(joint, Vec3::splat(0.035), 5, 3, HIDE);
            taper(
                m,
                v(0., 0.134, -0.01),
                joint + Vec3::Y * 0.029,
                0.012,
                0.008,
                PALE,
            );
        }
    }
    if detailed && front {
        mask(m, v(0., 0.119, -0.075), rx(1.3), 0.071, t, true);
    }
}

// A single surface from shoulder to palm. Blend the two bone directions at
// the elbow to keep the outside of the bend rounded even at full extension.
fn arm_skin(m: &mut Mesh, shoulder: Vec3, elbow: Vec3, wrist: Vec3, size: f32) {
    let upper = (elbow - shoulder).normalize_or_zero();
    let lower = (wrist - elbow).normalize_or_zero();
    let across = upper
        .cross(lower)
        .try_normalize()
        .unwrap_or_else(|| upper.any_orthogonal_vector());
    let profiles = [
        (shoulder, upper, 0.135),
        (shoulder.lerp(elbow, 0.34), upper, 0.151),
        (shoulder.lerp(elbow, 0.82), upper, 0.108),
        (elbow, (upper + lower).normalize_or_zero(), 0.139),
        (elbow.lerp(wrist, 0.25), lower, 0.117),
        (elbow.lerp(wrist, 0.78), lower, 0.069),
        (wrist, lower, 0.061),
        (wrist - Vec3::Y * size * 0.038, Vec3::NEG_Y, 0.067),
    ];
    let mut last = [(Vec3::ZERO, Vec3::ZERO); 6];
    for (i, (base, axis, r)) in profiles.into_iter().enumerate() {
        let forward = axis.cross(across);
        let ring = std::array::from_fn(|j| {
            let (a, b) = (TAU * j as f32 / 6.).sin_cos();
            let radial = across * a + forward * b;
            (base + radial * size * r, m.normal(radial))
        });
        if i > 0 {
            for j in 0..6 {
                let k = (j + 1) % 6;
                let start = m.vertices.len();
                m.quad(last[j].0, last[k].0, ring[k].0, ring[j].0, HIDE);
                let [a, b, c, d] = [last[j].1, last[k].1, ring[k].1, ring[j].1];
                for (vert, normal) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, d]) {
                    vert.normal = normal.to_array();
                }
            }
        }
        last = ring;
    }
}

struct Section {
    i: usize,
    radius: f32,
    height: f32,
    life: f32,
    phase: f32,
    compression: f32,
    lod: Lod,
}

impl Section {
    fn arm(&self, m: &mut Mesh, p: &Pose, s: f32) {
        let Self {
            i,
            radius,
            height,
            life,
            phase,
            compression,
            lod,
        } = *self;
        let front = i == 0;
        let size = if front { 1.35 } else { radius * 1.3 + 0.29 };
        let reach = if front {
            1.12
        } else if i == 1 {
            0.59
        } else {
            0.26 * size
        };
        let gait = p.speed.clamp(0., 1.) * life;
        let (step, lift) = plant(
            p.stride * 2. - i as f32 * 1.16 + s * FRAC_PI_2,
            p.span.max(1.35),
        );
        let shoulder = v(s * radius * 0.76, height + radius * 0.26, -0.04);
        let spread = (1. - life) * 0.28;
        let direction = if front {
            p.travel.with_y(0.).try_normalize().unwrap_or(Vec3::NEG_Z)
        } else {
            Vec3::NEG_Z
        };
        let hand = v(
            s * (if front { 0.72 } else { radius + size * 0.64 } + spread),
            lift * gait * size,
            -reach,
        ) + direction * step * gait;
        let elbow = v(
            s * (radius + size * (if front { 0.365 } else { 0.50 }) + spread),
            (0.69 + 0.068 * (phase + s).sin() * life - 0.139 * compression) * size * life
                + hand.y * 0.62
                + 0.13 * size * (1. - life),
            hand.z * 0.45 + if front { -0.10 } else { 0.11 * size },
        );
        let wrist = hand + v(0., size * 0.108, 0.);
        if lod != Lod::Close {
            taper(m, shoulder, elbow, size * 0.121, size * 0.085, HIDE);
            taper(m, elbow, wrist, size * 0.087, size * 0.061, HIDE);
        } else {
            let muscle = elbow.lerp(wrist, 0.30);
            arm_skin(m, shoulder, elbow, wrist, size);
            // Match the faces on the forearm to the bend in the wrist.
            let axis = (elbow - wrist).normalize_or_zero();
            let outward = v(0.57 * s, 0., -1.);
            let side = outward.cross(axis).normalize_or_zero();
            let normal = axis.cross(side);
            let rot = Quat::from_mat3(&sapphire_math::Mat3::from_cols(side, axis, -normal));
            mask(
                m,
                muscle + normal * size * 0.092,
                rot,
                size * 0.112,
                phase + s,
                false,
            );
            mask(
                m,
                shoulder.lerp(elbow, 0.57) + v(s * 0.025, 0.082, -0.072) * size,
                ry(-s * 0.37) * rx(0.68),
                size * 0.115,
                phase - s,
                false,
            );
            if i <= 2 {
                mask(
                    m,
                    elbow + v(s * 0.052, 0.038, -0.093) * size,
                    ry(-s * 0.47) * rx(0.37),
                    size * 0.102,
                    phase + 2.1,
                    true,
                );
                mask(
                    m,
                    elbow.lerp(wrist, 0.72) + normal * size * 0.074,
                    rot,
                    size * 0.087,
                    phase,
                    true,
                );
                taper(
                    m,
                    muscle + normal * size * 0.081,
                    wrist + normal * size * 0.068,
                    0.024,
                    0.009,
                    HIDE,
                );
            }
        }
        m.push(
            hand,
            ry(if front { -0.08 * s } else { -0.63 * s }) * rx(lift * 1.52 * gait),
            size,
        );
        palm(m, s, lod, front, phase, lift * gait * 5.);
        m.pop();
    }

    fn shell(&self, m: &mut Mesh) {
        let Self {
            i,
            radius,
            height,
            phase,
            lod,
            ..
        } = *self;
        let center = Vec3::Y * height;
        let near = lod == Lod::Close;
        let depth = if i == 0 { 0.54 } else { 0.393 };
        let radii = v(radius, radius * 1.09, depth);
        m.ball(
            center,
            radii,
            if near { 11 } else { 7 },
            if near { 7 } else { 4 },
            FOLD,
        );
        if lod == Lod::Distant {
            return;
        }
        // Follow the curvature around the flank, changing the orientation
        // of the small heads as they meet at the spine.
        let count = if !near {
            6
        } else if i < 7 {
            12
        } else {
            9
        };
        for j in 0..count {
            let a = TAU * (j as f32 + 0.5 * (i % 2) as f32) / count as f32;
            let t = phase + j as f32 * 2.39;
            let dir = v(a.sin(), a.cos(), 0.);
            if dir.y < -0.83 {
                continue;
            }
            let rot = rz(-a) * rx(FRAC_PI_2 - 0.21 * t.cos()) * rz(1.5 * a.sin() + t.sin() * 0.19);
            mask(
                m,
                center + radii * dir + Vec3::Z * (0.047 * t.sin()),
                rot,
                (radius * 0.354 + 0.037) * (1. + 0.086 * t.sin()),
                t,
                i < 4 && near,
            );
        }
        if i == 0 {
            for j in -2..=2 {
                let a = j as f32 * 0.665;
                let rot = ry(a) * rx(-0.73);
                mask(
                    m,
                    center + radii * (rot * Vec3::NEG_Z),
                    rot,
                    0.138,
                    phase + 2. * a,
                    near,
                );
            }
            for j in -2..=2 {
                let a = j as f32 * 0.46;
                let rot = ry(a) * rx(0.24);
                mask(
                    m,
                    center + radii * (rot * Vec3::NEG_Z),
                    rot,
                    0.151,
                    phase - a,
                    near,
                );
            }
            for j in -3..=3 {
                let a = j as f32 * 0.52;
                let rot = ry(a) * rx(-0.22);
                mask(
                    m,
                    center + radii * (rot * Vec3::NEG_Z),
                    rot,
                    0.166,
                    phase + a,
                    near,
                );
            }
        }
        if i == 10 {
            for j in 0..5 {
                let u = j as f32 * 0.2;
                mask(
                    m,
                    center
                        + v(
                            0.,
                            radius * (0.85 - u * 0.82) - 0.12 * (0.15 + u * 0.82),
                            0.19 + u * 0.9,
                        ),
                    rx(1.86),
                    0.112 - 0.086 * u,
                    phase + u,
                    false,
                );
            }
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let lod = if p.distance > 23. {
        Lod::Distant
    } else if p.distance > 10. {
        Lod::Mid
    } else {
        Lod::Close
    };
    let face_dir = ry(-p.yaw);
    let mut track = [p.pos; 11];
    if p.train[0] == Vec3::ZERO {
        // Gentle S for a stationary specimen without a movement history.
        for i in 1..=10 {
            let theta = (i as f32 * 0.62).sin() * 0.69;
            track[i] = track[i - 1] + face_dir * ry(theta) * Vec3::Z * 0.57;
        }
    } else {
        track[1..].copy_from_slice(&p.train);
    }

    let t = afterlife::time(p) + (p.id % 137) as f32 * 2.39996;
    let alive = 1. - ease(p.dead * 1.29);
    // Combat can advance straight to recovery on a wall impact.
    let attack = p.motion.attack.unwrap_or(p.attack);
    let warning = alive * ease(attack / 0.59) * (1. - ease((attack - 0.63) / 0.09));
    let rush = alive * ease((attack - 0.62) / 0.10) * (1. - ease((attack - 0.78) / 0.22));
    let mut last = p.pos;
    let mut prev_r = 0.;
    for i in 0..=10 {
        let f = i as f32;
        let life = 1. - ease((p.dead - 0.025 * f) / 0.75);
        // Compression passes down the train after the skull strikes.
        let delay = 0.016 * f;
        let compression = ease((attack - 0.59 - delay) / 0.115)
            * (1. - ease((attack - 0.71 - delay) / (0.29 - delay)))
            * life;
        let phase = t * 3.2 - f * 0.9 + 0.87 * compression;
        let load = (4. * p.stride - f * 2.32).cos() * p.speed;
        let radius = [
            0.554, 0.565, 0.527, 0.503, 0.497, 0.469, 0.432, 0.393, 0.34, 0.28, 0.2,
        ][i];
        let rise = [
            0.317, 0.118, 0.088, 0.115, 0.14, 0.17, 0.162, 0.138, 0.099, 0.084, 0.052,
        ][i];
        let height = radius * 1.1
            + life
                * (rise
                    + 0.029 * phase.sin()
                    + 0.018 * load
                    + (0.11 * warning - 0.05 * rush) / (1. + f * f)
                    - 0.054 * compression);
        let center = track[i] + Vec3::Y * height;
        let tangent = track[(i + 1).min(10)] - track[i.saturating_sub(1)];
        let axis = if i == 0 || tangent.with_y(0.).length_squared() < 0.0001 {
            face_dir
        } else {
            ry(tangent.x.atan2(tangent.z))
        };
        if i > 0 {
            m.tube(last, center, prev_r * 0.87, radius * 0.89, 10, SEAM);
        }
        last = center;
        prev_r = radius;
        let section_start = m.vertices.len();
        let part = Section {
            i,
            radius,
            height,
            life,
            phase,
            compression,
            lod,
        };
        m.push(track[i], axis, 1.);
        part.shell(m);
        if i == 10 {
            m.tube(
                Vec3::Y * height,
                v(0., height - 0.12, 1.09),
                radius,
                0.,
                9,
                HIDE,
            );
        }
        for s in [-1., 1.] {
            part.arm(m, p, s);
        }
        m.pop();
        if life < 1. {
            // Each segment may land on a different stair.
            for pt in &mut m.vertices[section_start..] {
                pt.pos[1] = pt.pos[1].max(track[i].y);
            }
        }
    }
    m.push(p.pos, face_dir, 1.);
    let head_start = m.vertices.len();
    let hurt = p.hurt * alive;
    let skull = v(
        0.052 * (t * 1.8).sin() * alive + 0.23 * (1. - alive),
        0.56 + alive * (1.02 + 0.03 * (t * 3.2).sin()) + 0.202 * warning - 0.18 * rush,
        -0.16 + 0.112 * warning - 0.31 * rush + 0.10 * hurt - 0.54 * (1. - alive),
    );
    let base = v(0., 0.63 + 0.26 * alive, 0.);
    let neck = base.lerp(skull, 0.59);
    m.tube(base, skull, 0.47, 0.417, 12, FOLD);
    if lod != Lod::Distant {
        for j in [-1., 1.] {
            let rot = ry(j * 0.273);
            mask(
                m,
                base.lerp(skull, 0.465) + rot * Vec3::NEG_Z * 0.468,
                rot,
                0.115,
                t * 3. + j,
                lod == Lod::Close,
            );
        }
        for j in 0..12 {
            if j == 0 || j == 11 || j == 1 {
                continue;
            }
            let a = j as f32 * TAU / 12.;
            let rot = ry(a);
            mask(
                m,
                neck + (rot * Vec3::NEG_Z) * 0.444,
                rot * rz(0.21 * (t + a).sin()),
                0.157,
                t * 3. + a,
                lod == Lod::Close,
            );
        }
    }
    let tilt = ry(0.075 * (t * 1.61).sin() * alive)
        * rx(0.24 * warning - 0.133 * rush + 0.19 * hurt)
        * rz(0.084 * (t * 1.35).cos() * alive + 0.21 * hurt + 0.59 * (1. - alive));
    m.push(skull, tilt, 1.);
    head(m, lod, t, warning, rush, alive);
    m.pop();
    m.pop();
    if p.dead > 0. {
        // The low feeler drapes across the floor when the head rolls.
        for pt in &mut m.vertices[head_start..] {
            pt.pos[1] = pt.pos[1].max(p.pos.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planted_hand_cancels_the_advancing_train() {
        for span in [1.43, 2.41, 3.5] {
            for i in 0..55 {
                let u = i as f32 * 0.01;
                let (shift, lift) = plant(u * TAU, span);
                assert_eq!(lift, 0.);
                assert!((shift + u * span * 0.5 - plant(0., span).0).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn bends_collapse_and_geometry_budget() {
        let mut m = Mesh::default();
        for distance in [1., 12., 31.] {
            for i in 0..=12 {
                let mut p = Pose {
                    kind: 27,
                    yaw: 0.5,
                    attack: i as f32 / 12.,
                    time: 1.37,
                    distance,
                    ..Pose::default()
                };
                if i % 2 == 1 {
                    p.train = std::array::from_fn(|j| v(j as f32 * 0.51, 0., 0.5));
                    p.dead = p.attack;
                }
                m.clear(Vec3::ZERO, Vec3::X, Vec3::Y);
                draw(&mut m, &p);
                let n = m.vertices.len();
                assert!(n < 64_000 && n > 0, "{distance}: {n}");
                assert!(distance < 30. || n < 20_000);
                assert!(
                    m.vertices
                        .iter()
                        .all(|v| Vec3::from_array(v.pos).is_finite()
                            && Vec3::from_array(v.normal).is_finite())
                );
                let min_y = m
                    .vertices
                    .iter()
                    .map(|v| v.pos[1])
                    .fold(f32::INFINITY, f32::min);
                assert!(min_y.abs() < 0.04, "{distance} / {i}: {min_y}");
            }
        }
    }
}
