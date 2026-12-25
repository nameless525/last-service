//! Pelt. The wearer holds the skin open at the throat. Another set of
//! hands laces its back shut, opening out in a ripple on each hop.
use super::muzzle::{finger, lock, strip};
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const WHITE: Mat = Mat::cloth(0xe0dacc);
const FUR: Mat = Mat::cloth(0xbdb5ac);
const ROOT: Mat = Mat::cloth(0x8a7c7b);
const FOLD: Mat = Mat::flesh(0x7b5056);
const SKIN_TONE: Mat = Mat::flesh(0xc39c94);
const LID: Mat = Mat::flesh(0x945f60);
const PIT: Mat = Mat::skin(0x190f1d);
const PEARL: Mat = Mat::skin(0x070917);

struct Motion {
    t: f32,
    life: f32,
    wind: f32,
    hop: f32,
    landing: f32,
    spring: f32,
    near: bool,
    far: bool,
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

// Tuft placement follows the ellipsoid normal, with a downward comb and
// a gentle lag in the tips. All samples are fixed in the actor's local frame.
fn down(m: &mut Mesh, d: &Motion, at: Vec3, r: Vec3, amount: usize, length: f32) {
    let n = d.lod(15, 10, 7);
    m.ball(at, r, n, n / 2 + 1, FUR);
    let count = d.lod(amount, amount / 3, amount / 20);
    for i in 0..count {
        let a = i as f32 * 2.399964;
        let h = (i as f32 + 0.5) * 2. / count as f32 - 1.;
        let f = (1. - h * h).sqrt();
        let unit = v(f * a.cos(), h, f * a.sin());
        let out = (unit / r).normalize_or(Y);
        let k = (a * 5.8).cos();
        let tangent = v(0.17 * k, -0.87, 0.16 + 0.27 * (d.t * 4. + a).sin() * d.life);
        let flow = tangent - out * tangent.dot(out) * 0.68 + out * 0.27;
        lock(
            m,
            at + unit * r,
            out,
            flow * (0.85 + 0.31 * (a * 2.).sin()) * length,
            (0.117 + 0.037 * k) * length,
            k,
            fur(i),
        );
    }
}
fn fur(i: usize) -> Mat {
    match i % 7 {
        0 | 4 => WHITE,
        1 | 3 => Mat::cloth(0xd1c8b8),
        2 => Mat::cloth(0xa39692),
        _ => FUR,
    }
}

// Skull sagittal slices. A flatter facial plane carries the brows, tear
// troughs and narrow nose. A recessed lip line follows the width of the jaw.
const PROFILE: [(f32, f32, f32, f32); 15] = [
    (-0.262, 0.017, -0.112, -0.067),
    (-0.249, 0.055, -0.149, -0.003),
    (-0.214, 0.082, -0.168, 0.039),
    (-0.18, 0.107, -0.165, 0.066),
    (-0.139, 0.125, -0.157, 0.088),
    (-0.103, 0.143, -0.163, 0.097),
    (-0.081, 0.154, -0.166, 0.11),
    (-0.047, 0.168, -0.158, 0.118),
    (-0.015, 0.172, -0.149, 0.124),
    (0.028, 0.173, -0.145, 0.125),
    (0.066, 0.172, -0.159, 0.124),
    (0.109, 0.16, -0.155, 0.107),
    (0.154, 0.141, -0.136, 0.085),
    (0.202, 0.099, -0.104, 0.055),
    (0.239, 0.022, -0.052, -0.019),
];
fn profile(y: f32) -> (f32, f32, f32) {
    let i = PROFILE
        .partition_point(|p| p.0 < y)
        .clamp(1, PROFILE.len() - 1);
    let (a, w, z, k) = PROFILE[i - 1];
    let (b, ww, zz, kk) = PROFILE[i];
    let u = ((y - a) / (b - a)).clamp(0., 1.);
    (w + u * (ww - w), z + u * (zz - z), k + u * (kk - k))
}
fn surface(x: f32, y: f32) -> Vec3 {
    let (w, z, k) = profile(y);
    let h = (1. - (x / w).powi(2)).max(0.).sqrt();
    let pit = |cx: f32, cy: f32, rx: f32, ry: f32| {
        (-((x.abs() - cx) / rx).powi(2) - ((y - cy) / ry).powi(2)).exp()
    };
    let relief = 0.020 * pit(0.091, 0.021, 0.046, 0.045)
        - 0.018 * pit(0.116, -0.048, 0.04, 0.035)
        - 0.042 * pit(0.0, -0.054, 0.031, 0.081)
        - 0.016 * pit(0.051, 0.069, 0.047, 0.021)
        + 0.013 * pit(0.029, 0.037, 0.011, 0.04);
    v(
        x,
        y,
        (z + k) * 0.5 + (z - k) * 0.5 * h.powf(0.69) + relief * h,
    )
}
fn skull(m: &mut Mesh, d: &Motion) {
    let n = d.lod(30, 20, 10);
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 30];
    for (i, (y, w, z, k)) in PROFILE.iter().copied().enumerate() {
        let mut row = prev;
        for (j, p) in row[..n].iter_mut().enumerate() {
            let (s, c) = (TAU * j as f32 / n as f32).sin_cos();
            let x = w * s;
            let q = if c > 0. {
                surface(x, y)
            } else {
                v(x, y, (z + k) * 0.5 + (z - k) * 0.5 * c)
            };
            let normal = if c > 0.2 {
                (surface(x, y + 0.012) - surface(x, y - 0.012))
                    .cross(surface(x + 0.005, y) - surface(x - 0.005, y))
            } else {
                v(s, 0., -c)
            };
            *p = (q, m.normal(normal));
        }
        if i != 0 {
            for j in 0..n {
                let l = (j + 1) % n;
                let (a, na) = prev[j];
                let (b, nb) = prev[l];
                let (e, ne) = row[l];
                let (f, nf) = row[j];
                let start = m.vertices.len();
                let mat = if y < -0.205 {
                    Mat::flesh(0x996d6a)
                } else {
                    SKIN_TONE
                };
                m.quad(a, f, e, b, mat);
                for (p, n) in m.vertices[start..].iter_mut().zip([na, nf, ne, na, ne, nb]) {
                    p.normal = n.to_array();
                }
            }
        }
        prev = row;
    }
    if d.near {
        // Branching capillaries in the stretched skin of the forehead.
        for i in 0..13 {
            let x = (i as f32 - 6.) * 0.021 + 0.009 * (i as f32 * 2.6).sin();
            let mut a = surface(x, 0.094);
            for j in 1..=8 {
                let t = j as f32 / 8.;
                let seed = (i * 29 + j * 8 + j * j * 3) as f32;
                let y = 0.084 + 0.009 * (seed * 3.62).sin() + t * (0.123 - 0.028 * x.abs() / 0.13);
                let b = surface(x * (1. - 0.38 * t) + 0.011 * seed.sin(), y) - Z * 0.0015;
                let r = 0.00125 * (1. - 0.54 * t);
                taper(m, a, b, r, r * 0.84, Mat::flesh(0xa06c71));
                if j % 3 == 1 {
                    taper(
                        m,
                        b,
                        surface(
                            b.x + 0.019 * seed.cos(),
                            y + 0.017 + 0.013 * (seed * 1.3).sin(),
                        ) - Z * 0.002,
                        r,
                        0.,
                        LID,
                    );
                }
                a = b;
            }
        }
    }
}

fn grin(m: &mut Mesh, d: &Motion) {
    let opening = 0.031 + 0.017 * d.wind + 0.025 * d.hop;
    let mouth = |u: f32, h: f32| {
        let f = (1. - u * u).max(0.);
        let y = -0.091 - 0.064 * f + h * opening * f.sqrt();
        surface(0.132 * u, y) - Z * (0.010 + 0.008 * d.hop * h.abs())
    };
    let n = d.lod(18, 14, 10);
    for i in 0..n {
        let u = i as f32 * 2. / n as f32 - 1.;
        let w = (i + 1) as f32 * 2. / n as f32 - 1.;
        // The lip curves meet at each corner of the smile.
        if i == 0 {
            m.tri(mouth(u, 0.), mouth(w, 1.), mouth(w, -1.), PIT);
        } else if i + 1 == n {
            m.tri(mouth(u, -1.), mouth(u, 1.), mouth(w, 0.), PIT);
        } else {
            m.quad(
                mouth(u, -1.),
                mouth(u, 1.),
                mouth(w, 1.),
                mouth(w, -1.),
                PIT,
            );
        }
        for s in [-1., 1.] {
            let tooth = |v: f32, y: f32| mouth(u + (w - u) * v, y * s) - Z * 0.004;
            let gap = 0.085 + 0.194 * d.wind + 0.37 * d.hop + 0.047 * (i as f32 * 28.1 + s).sin();
            let a = tooth(0.079, 0.79);
            let b = tooth(0.921, 0.79);
            let c = tooth(0.894, gap);
            let e = tooth(0.118, gap);
            let enamel = Mat::eye(if i % 5 == 0 { 0xe3c29c } else { 0xffe5c4 }, d.life * 0.11);
            if d.near {
                let root = (a + b) * 0.5 - Z * 0.002;
                let tip = (c + e) * 0.5 - Z * 0.003;
                m.quad(a, root, tip, e, enamel);
                m.quad(root, b, c, tip, enamel);
                m.tri(a, e, e + Z * 0.006, Mat::flesh(0xa8796c));
            } else {
                m.quad(a, b, c, e, enamel);
            }
        }
    }
    for s in [-1., 1.] {
        let rim: [_; 21] = std::array::from_fn(|i| {
            let u = i as f32 * 0.1 - 1.;
            (mouth(u, s), 0.004 + 0.005 * (1. - u * u))
        });
        strip(m, &rim, if d.far { 3 } else { 5 }, Mat::flesh(0x632e3d));
        if !d.far {
            let crease: [_; 9] = std::array::from_fn(|i| {
                let u = i as f32 / 8.;
                (
                    surface(
                        s * (0.037 + 0.108 * u),
                        -0.098 + 0.027 * u + 0.009 * (5. * u).cos(),
                    ) - Z * 0.003,
                    0.002 + 0.006 * u,
                )
            });
            strip(m, &crease, 5, LID);
            let fold: [_; 9] = std::array::from_fn(|i| {
                let u = i as f32 / 8.;
                (
                    surface(s * (0.065 + 0.076 * u), -0.204 + 0.101 * u * u) - Z * 0.004,
                    0.001 + 0.002 * u,
                )
            });
            strip(m, &fold, 5, FOLD);
        }
    }
}

fn visage(m: &mut Mesh, d: &Motion) {
    skull(m, d);
    grin(m, d);
    let n = d.lod(16, 10, 6);
    strip(
        m,
        &[
            (v(0., 0.058, -0.151), 0.013),
            (v(0., 0.003, -0.166), 0.025),
            (v(0., -0.045, -0.195), 0.034),
            (v(0., -0.077, -0.212), 0.026),
            (v(0., -0.103, -0.188), 0.),
        ],
        n,
        SKIN_TONE,
    );
    for s in [-1., 1.] {
        m.oval(
            v(s * 0.018, -0.077, -0.204),
            v(0.021, 0.017, 0.022),
            rz(s * 0.31),
            n,
            4,
            LID,
        );
        m.oval(
            v(s * 0.019, -0.083, -0.224),
            v(0.007, 0.012, 0.005),
            rz(-s * 0.34),
            n,
            4,
            PIT,
        );
        let rot = ry(-s * 0.37) * rz(0.28 * s);
        let eye = v(0.089 * s, 0.021, -0.136);
        m.push(eye, rot, 1.);
        m.ball(
            Vec3::ZERO,
            v(0.065, 0.052, 0.038),
            n,
            6,
            Mat::flesh(0x4c2430),
        );
        let blink =
            ease(1. - ((d.t + 0.014 * s).rem_euclid(5.1) - 2.66).abs() * 11.) * (1. - d.wind);
        let height = (1. - 0.92 * blink) * d.life + 0.016;
        let pupil = v(-s * 0.005, 0., -0.018);
        m.ball(pupil, v(0.043, 0.041 * height, 0.041), n, n / 2 + 1, PEARL);
        if !d.far {
            for side in [-1., 1.] {
                let lid: [_; 12] = std::array::from_fn(|i| {
                    let u = i as f32 / 5.5 - 1.;
                    let f = (1. - u * u).max(0.).sqrt();
                    (
                        v(
                            0.057 * u,
                            f * 0.040 * side * height + s * u * 0.012,
                            -0.025 - 0.015 * f,
                        ),
                        0.004 + 0.005 * f,
                    )
                });
                strip(m, &lid, 6, if side > 0. { SKIN_TONE } else { LID });
                let brow: [_; 10] = std::array::from_fn(|i| {
                    let u = i as f32 / 4.5 - 1.;
                    let f = (1. - u * u).max(0.).sqrt();
                    (
                        v(
                            0.067 * u,
                            f * 0.055 * side + s * u * 0.021,
                            -0.009 - 0.016 * f,
                        ),
                        0.003 + 0.009 * f,
                    )
                });
                strip(m, &brow, 6, if side > 0. { LID } else { FOLD });
            }
            for j in 0..3 {
                let x = s * (j as f32 - 0.93) * 0.022;
                let tear = v(x, -0.046, -0.031);
                strip(
                    m,
                    &[
                        (tear, 0.004),
                        (tear + v(0.013 * s, -0.023, 0.010), 0.003),
                        (tear + v(s * 0.019, -0.045, 0.018), 0.),
                    ],
                    4,
                    FOLD,
                );
            }
        }
        if height > 0.28 {
            let glint = Mat::eye(0xd5f5ff, d.life * (1.64 + 1.82 * d.wind));
            m.ball(
                pupil + v(-0.014, 0.016 * height, -0.037),
                Vec3::splat(0.006 + 0.003 * d.wind),
                6,
                4,
                glint,
            );
            m.ball(
                pupil + v(0.014, 0.009 * height, -0.040),
                Vec3::splat(0.0028),
                5,
                3,
                glint,
            );
        }
        m.pop();
    }
}

fn ear(m: &mut Mesh, d: &Motion, s: f32) {
    let n = d.lod(13, 8, 6);
    let flick = ease(1. - ((d.t + s * 0.28).rem_euclid(3.7) - 1.92).abs() * 4.) * d.life;
    // The roots brake with the skull. The tips overshoot, fold, and
    // spring upright while the hindquarters are still compressed.
    let bend = -0.108 * d.landing + 0.058 * d.spring + 0.064 * flick;
    m.push(
        v(0.076 * s, 0.246, 0.054),
        rz(-s * (0.14 + 0.38 * flick + 0.93 * d.wind + 0.34 * d.hop + 0.37 * (1. - d.life)))
            * rx(0.13 + 0.88 * d.hop + 0.13 * (d.t * 4.1 + s).sin() * d.life)
            * ry(-s * 0.32),
        1.,
    );
    // Folded leaf with a hollow front, turned edges and pale guards.
    let pt = |u: f32, t: f32| {
        let width = 0.069 * (0.68 * (t * std::f32::consts::PI).sin() + 0.42 * (1. - t * t)) + 0.004;
        let depth = 0.061 * (1. - u * u) * (0.23 + 0.77 * (t * std::f32::consts::PI).sin());
        v(
            u * width + 0.036 * s * t * t,
            0.516 * t,
            (0.04 + bend + 0.026 * d.life * (d.t * 5.1 + s - 1.6 * t).sin()) * t * t + depth
                - 0.046,
        )
    };
    for j in 0..n {
        let a = j as f32 / n as f32;
        let b = (j + 1) as f32 / n as f32;
        for i in 0..6 {
            let u = i as f32 / 3. - 1.;
            let w = (i + 1) as f32 / 3. - 1.;
            let mat = match i {
                0 | 5 => WHITE,
                1 | 4 => Mat::flesh(0xb47778),
                _ => FOLD,
            };
            let back = |u: f32, t: f32| pt(u, t) + Z * (0.012 + 0.013 * (1. - u * u));
            m.quad(pt(u, a), pt(u, b), pt(w, b), pt(w, a), mat);
            m.quad(back(w, a), back(w, b), back(u, b), back(u, a), FUR);
        }
        for side in [-1., 1.] {
            let a1 = pt(side, a);
            let b1 = pt(side, b);
            taper(m, a1, b1, 0.015 - 0.012 * a, 0.015 - 0.012 * b, WHITE);
            if !d.far {
                let h = (j as f32 * 9.31).sin();
                lock(
                    m,
                    a1,
                    X * side - Z * 0.27,
                    v(side * 0.024, 0.067 + h * 0.023, 0.022),
                    0.010,
                    h,
                    fur(j),
                );
                taper(
                    m,
                    pt(0.99 * side, a),
                    pt(side * (0.57 + 0.21 * h), b) - Z * 0.012,
                    0.007,
                    0.,
                    Mat::cloth(0xe7daca),
                );
                taper(
                    m,
                    pt(0.68 * side, a) - Z * 0.002,
                    pt(0.45 * side, b),
                    0.002,
                    0.,
                    Mat::flesh(0xd99288),
                );
            }
        }
    }
    m.pop();
}

// From the split edge of the hood, over either temple, down to the rump.
// Quadratic cross-sections let the opening taper independently of its back.
fn hood(m: &mut Mesh, d: &Motion, s: f32) {
    let open = 0.024 * d.wind - 0.019 * d.hop;
    let rows = [
        (-0.821, 0.021, 0.139, 0.208, 0.274, 0.562),
        (-0.696, 0.044, 0.036, 0.219, 0.199, 0.558),
        (-0.573, 0.042, -0.028, 0.21, 0.142, 0.501),
        (-0.426, 0.076, -0.08, 0.207, 0.124, 0.462),
        (-0.264, 0.127, -0.094, 0.231, 0.103, 0.423),
        (-0.16, 0.152 + open, -0.113, 0.251, 0.083, 0.391),
        (-0.027, 0.185 + open, -0.085, 0.257, 0.065, 0.362),
        (0.095, 0.173 + open, -0.059, 0.225, 0.065, 0.312),
        (0.182, 0.129, -0.045, 0.184, 0.073, 0.274),
        (0.251, 0.071, -0.022, 0.136, 0.072, 0.192),
        (0.292, 0.006, 0.017, 0.056, 0.063, 0.119),
    ];
    let pt = |j: usize, u: f32| {
        let (y, x, z, w, k, back) = rows[j];
        let seam = 0.015 + 0.016 * d.wind;
        let (a, c) = (u * std::f32::consts::PI).sin_cos();
        let mid = if u < 0.5 { x } else { seam };
        v(
            s * (mid * (1. - a) + w * a),
            y,
            k + if u < 0.5 { (z - k) * c } else { (k - back) * c },
        )
    };
    let n = d.lod(16, 10, 6);
    for j in 1..rows.len() {
        for i in 0..n {
            let a = i as f32 / n as f32;
            let b = (i + 1) as f32 / n as f32;
            let p = pt(j - 1, a);
            let q = pt(j, a);
            let r = pt(j, b);
            let t = pt(j - 1, b);
            let norm = (r - p).cross(t - q).normalize_or(X) * s;
            if s > 0. {
                m.quad(p, q, r, t, FUR);
            } else {
                m.quad(t, r, q, p, FUR);
            }
            if d.far {
                continue;
            }
            for k in 0..d.lod(3, 2, 0) {
                let seed = (j * 71 + i * 17 + k * 47) as f32 + 1.28 * s;
                let h = (seed * 4.127).sin();
                let root = p.lerp(t, 0.5 + 0.44 * h).lerp(
                    q.lerp(r, 0.5 + 0.4 * h),
                    (k as f32 + 0.5 + 0.45 * (seed * 2.15).sin()) / d.lod(3, 2, 1) as f32,
                );
                let base = (p + t - q - r).normalize_or(-Y);
                let comb = base * 0.78
                    + v(
                        0.09 * s * h,
                        -0.18,
                        0.21 + 0.16 * (d.t * 3. + seed).sin() * d.life,
                    );
                lock(
                    m,
                    root,
                    norm,
                    comb * (0.130 + 0.045 * (seed * 7.41).cos()),
                    0.018 + 0.006 * h,
                    h,
                    fur(i + k + j),
                );
            }
        }
        for edge in [0., 1.] {
            let a = pt(j - 1, edge);
            let b = pt(j, edge);
            let lip = if edge == 0. { 0.024 } else { 0.018 };
            let dark = v(-s * 0.018, 0., if edge == 0. { 0.014 } else { -0.014 });
            taper(m, a + dark, b + dark, lip, lip, ROOT);
            taper(m, a, b, lip, lip, WHITE);
            if !d.far {
                for k in 0..5 {
                    let h = (k as f32 * 8.14 + j as f32).sin();
                    let root = a.lerp(b, k as f32 * 0.2);
                    let out = v(0.65 * s, 0., edge * 2. - 1.);
                    lock(
                        m,
                        root + out * lip * 0.6,
                        out,
                        (a - b) * 0.83 + v(s * 0.028, -0.012, 0.032),
                        0.012,
                        h,
                        fur(k + j),
                    );
                }
            }
        }
    }
    if !d.far {
        // Curl the hem over the face. Fine locks run parallel to the fold.
        for j in 1..rows.len() {
            let a = pt(j - 1, 0.);
            let b = pt(j, 0.);
            for k in 0..6 {
                let f = k as f32;
                let root = a.lerp(b, (f + 0.26) / 6.) + v(s * (f * 0.002 - 0.006), 0., -0.023);
                let axis = (a - b).normalize_or(-Y);
                lock(
                    m,
                    root,
                    v(0.2 * s, 0., -1.),
                    axis * (0.07 + 0.022 * f.sin()) + X * s * 0.014,
                    0.008,
                    f.sin(),
                    fur(k + j),
                );
            }
        }
    }
    ear(m, d, s);
    let btn = v(0.162 * s, 0.155, -0.045);
    let rot = ry(-s * 0.86);
    m.push(btn, rot, 1.);
    m.ball(Vec3::ZERO, v(0.051, 0.055, 0.036), n, 6, ROOT);
    m.ball(-Z * 0.017, v(0.04, 0.043, 0.032), n, 6, PEARL);
    m.ball(
        v(-0.014, 0.015, -0.046),
        Vec3::splat(0.006),
        6,
        3,
        Mat::eye(0xf0fdff, d.life * 1.35),
    );
    m.pop();
    // A row of little opposing hands on the back keeps the seam shut.
    if !d.far {
        for j in 1..rows.len() - 1 {
            let a = pt(j - 1, 1.);
            let b = pt(j, 1.);
            taper(m, a - X * s * 0.012, b - X * s * 0.012, 0.028, 0.028, FOLD);
            let f = j as f32 / rows.len() as f32;
            let curl = 0.016 * (d.t * 4. + j as f32 * 1.3).sin() * d.hop
                - 0.057 * ease((d.hop - 0.42 * f) / 0.58)
                + 0.013 * d.landing;
            let c = a.lerp(b, 0.51 + s * 0.114);
            m.oval(
                c + X * s * 0.032,
                v(0.042, 0.037, 0.027),
                rz(-s * 0.23),
                7,
                4,
                LID,
            );
            for i in 0..3 {
                let f = i as f32 - 1.;
                let start = c + v(0.041 * s, 0.022 * f, 0.007);
                let end = c + v(
                    -s * (0.044 + curl),
                    0.019 * f - s * 0.023,
                    0.031 + 0.006 * f,
                );
                let mid = c + v(0.001 * s, 0.018 * f, 0.041);
                finger(
                    m,
                    [start, start.lerp(mid, 0.52) + Z * 0.009, mid, end],
                    Z,
                    0.014,
                    3,
                    SKIN_TONE,
                );
            }
        }
    }
    let hand = v((0.177 + open) * s, -0.211, -0.144);
    let elbow = v(0.137 * s, -0.418, 0.002);
    strip(
        m,
        &[
            (elbow, 0.047),
            (elbow.lerp(hand, 0.58) + X * s * 0.021, 0.034),
            (hand + Y * 0.013, 0.033),
        ],
        n,
        FOLD,
    );
    m.oval(
        hand,
        v(0.044, 0.069, 0.041),
        rz(0.38 * s),
        n,
        n / 2,
        SKIN_TONE,
    );
    let pads = d.lod(8, 5, 3);
    for i in 0..4 {
        let f = i as f32 - 1.5;
        let spread = d.wind * 0.025 + 0.015 * d.life * (d.t * 3. + i as f32 + s).sin();
        let root = hand + v(s * 0.022, f * 0.033, 0.012);
        finger(
            m,
            [
                root,
                root + v(s * 0.016, 0.023, -0.048),
                root + v(-s * 0.023, 0.042 + spread * 0.5, -0.069),
                root + v(-s * (0.063 + 0.005 * f), 0.019 + spread, -0.050),
            ],
            -Z,
            0.016,
            pads,
            SKIN_TONE,
        );
    }
    finger(
        m,
        [
            hand,
            hand + v(-0.041 * s, 0.018, -0.017),
            hand + v(-0.06 * s, 0.061, 0.005),
            hand + v(-0.04 * s, 0.093, 0.027),
        ],
        -X * s,
        0.018,
        pads,
        LID,
    );
    // Empty forepaws of the disguise hang below the wearer's wrists.
    let paw = v(
        0.046 * s,
        -0.535 + 0.069 * d.hop,
        -0.122 - 0.132 * d.hop + 0.012 * d.life * (d.t * 4. + s).sin(),
    );
    let joint = v(0.15 * s, -0.431, -0.012);
    strip(
        m,
        &[
            (v(0.182 * s, -0.264, 0.006), 0.047),
            (joint + v(0.018 * s, 0.046, 0.), 0.052),
            (joint, 0.05),
            (joint.lerp(paw, 0.41) + Y * 0.027, 0.043),
            (paw + Y * 0.026, 0.043),
            (paw - Y * 0.036, 0.037),
        ],
        n,
        FUR,
    );
    for j in 0..4 {
        let k = j as f32 - 1.5;
        let toe = paw + v(k * 0.019, -0.019, 0.006 * k * k);
        strip(
            m,
            &[
                (toe, 0.014),
                (toe - Y * 0.038 - Z * 0.008, 0.012),
                (toe - Y * 0.071, 0.007),
            ],
            d.lod(6, 4, 3),
            FUR,
        );
        taper(
            m,
            toe - Y * 0.064,
            toe - Y * 0.093 + Z * 0.009,
            0.009,
            0.,
            FOLD,
        );
    }
    if !d.far {
        for i in 0..16 {
            let a = i as f32 * 2.3999;
            let out = v(a.sin(), 0., a.cos());
            let root = joint.lerp(paw, i as f32 / 16.) + out * 0.048;
            lock(
                m,
                root,
                out,
                v(-s * 0.018, -0.04, -0.03),
                0.009,
                a.sin(),
                fur(i),
            );
        }
    }
}

fn leg(m: &mut Mesh, d: &Motion, s: f32, paw: Vec3, lift: f32, pitch: f32) {
    let hip = v(0.15 * s, 0.618 + lift, 0.169);
    let knee =
        v(0.221 * s, 0.538 + lift * 0.68, -0.107) + v(0., paw.y - 0.062, paw.z - 0.166) * 0.41;
    let thigh = hip.lerp(knee, 0.68);
    let shank = hip.lerp(paw, 0.73) + v(-0.045 * s, 0., 0.069);
    let n = d.lod(12, 8, 5);
    down(
        m,
        d,
        thigh,
        v(0.156, 0.232, 0.216),
        d.lod(188, 166, 128),
        0.112,
    );
    strip(
        m,
        &[
            (knee, 0.102),
            (knee.lerp(shank, 0.58), 0.07),
            (shank, 0.056),
            (paw + Y * 0.027, 0.069),
            (paw, 0.055),
        ],
        n,
        FUR,
    );
    if !d.far {
        for i in 0..d.lod(41, 18, 0) {
            let a = i as f32 * 2.4;
            let dir = v(a.sin(), 0., a.cos());
            let root = knee.lerp(shank, (i as f32 * 0.263).fract()) + dir * 0.071;
            lock(
                m,
                root,
                dir,
                v(0.012 * dir.z, -0.095, 0.051),
                0.012,
                a.cos(),
                fur(i),
            );
        }
    }
    m.push(paw, ry(-s * 0.18) * rx(pitch), 1.);
    m.oval(
        v(0.025 * s, 0.001, -0.167),
        v(0.087, 0.058, 0.239),
        ry(-s * 0.104),
        n,
        5,
        FUR,
    );
    for j in 0..4 {
        let u = j as f32 - 1.5;
        let root = v(0.04 * s + 0.038 * u, 0.005, -0.217);
        let toe = v(0.069 * s + 0.058 * u, -0.016, -0.419 + 0.023 * u * u);
        strip(
            m,
            &[
                (root, 0.037),
                (root.lerp(toe, 0.55) + Y * 0.014, 0.032),
                (toe, 0.027),
                (toe - Z * 0.021, 0.019),
            ],
            d.lod(8, 5, 4),
            Mat::flesh(0xb9a291),
        );
        strip(
            m,
            &[
                (toe, 0.019),
                (toe - Z * 0.027 + Y * 0.003, 0.017),
                (toe - v(0.005 * u, 0.021, 0.061), 0.),
            ],
            d.lod(6, 4, 3),
            Mat::skin(0x795649),
        );
        if !d.far {
            let pad = toe + Y * 0.027 + Z * 0.027;
            m.ball(pad, v(0.016, 0.011, 0.019), 7, 3, SKIN_TONE);
            let root = root + Y * 0.018;
            taper(
                m,
                root,
                root.lerp(toe, 0.71) + Y * 0.036,
                0.011,
                0.005,
                WHITE,
            );
        }
    }
    m.pop();
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    // The second hop can start on the landing frame. Finish the tuck
    // within 0.48 s of takeoff so the feet already meet the ground.
    let hop = ease((attack - 0.624) / 0.094) * (1. - ease((attack - 0.78) / 0.067)) * tension;
    let landing = p.motion.land * life;
    let spring = 0.5 * (1. - (p.stride - 0.77).cos()) * p.speed * (tension - hop);
    let d = Motion {
        landing,
        spring,
        hop,
        t: p.time + (p.id % 61) as f32 * 1.3,
        life,
        wind: ease(attack / 0.49) * (1. - ease((attack - 0.59) / 0.13)) * tension,
        near: p.distance < 6.5 && fall < 0.84,
        far: p.distance > 19. || fall > 0.9,
    };
    let side = if p.id.is_multiple_of(2) { 1. } else { -1. };
    let gait = p.speed.clamp(0., 1.)
        * (tension - d.wind.max(d.hop))
        * (1. - p.motion.air)
        * (1. - landing);
    let step = crate::gait::step(p.stride, 1., p.span.max(1.29));
    let breath = (d.t * 3.8).sin() * life;
    let lift = 0.018 * breath - 0.196 * d.wind + 0.081 * d.hop + 0.287 * step.lift * gait
        - 0.079 * p.hurt * life
        - 0.136 * landing
        - 0.051 * spring;
    m.push(p.pos, ry(-p.yaw), 1.);
    m.push(
        v(0., 0.81 - 0.532 * fall, 0.233 * fall),
        rx(fall * 1.56) * rz(0.23 * side * fall),
        1.,
    );
    m.push(-Y * 0.81, Quat::IDENTITY, 1.);
    for s in [-1., 1.] {
        let step = crate::gait::step(p.stride + 0.146 * s, 1., p.span.max(1.29));
        let pitch = 0.59 * step.pitch * gait - 0.18 * d.hop;
        let paw = v(
            s * (0.154 + 0.052 * d.wind + 0.035 * landing),
            0.057 + 0.255 * d.hop,
            0.166 + 0.042 * s - 0.086 * d.hop,
        ) + (p.travel.normalize_or(-Z) * step.along + Y * (step.lift * 0.81)) * gait
            + v(0.096 * s, 0.141, -0.162) * fall;
        // The long toes need more clearance than a human shoe at toe-off.
        let paw = paw.with_y(paw.y.max(0.057 - 0.474 * pitch.sin()));
        leg(m, &d, s, paw, lift, pitch);
    }
    down(
        m,
        &d,
        v(0., 0.624 + lift, 0.138),
        v(0.197, 0.317, 0.264),
        203,
        0.141,
    );
    let tic = ease(0.5 + 2.2 * (d.t * 1.73).sin()) - 0.5;
    let head = v(
        0.016 * tic * life,
        1.452 + lift,
        -0.226 + 0.064 * d.wind - 0.056 * d.hop + 0.074 * p.hurt * life - 0.046 * landing,
    );
    m.push(
        head,
        rz(0.176 * tic * life + 0.21 * side * d.wind + 0.17 * p.hurt * life)
            * rx(-0.08 * d.wind + 0.084 * d.hop + 0.019 * breath - 0.123 * landing),
        1.,
    );
    strip(
        m,
        &[
            (v(0., -0.812, 0.325), 0.164),
            (v(0., -0.568, 0.232), 0.153),
            (v(0., -0.376, 0.172), 0.161),
            (v(0., -0.154, 0.138), 0.194),
            (v(0., 0.022, 0.131), 0.179),
            (v(0., 0.215, 0.072), 0.085),
        ],
        d.lod(14, 10, 6),
        ROOT,
    );
    for s in [-1., 1.] {
        strip(
            m,
            &[
                (v(0.035 * s, -0.56, 0.016), 0.025),
                (v(0.073 * s, -0.338, 0.011), 0.023),
                (v(0.097 * s, -0.113, -0.013), 0.045),
            ],
            d.lod(8, 5, 4),
            FOLD,
        );
        hood(m, &d, s);
    }
    visage(m, &d);
    m.pop();
    m.pop();
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        pt.pos[1] = pt.pos[1].max(p.pos.y + 0.002);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ears_fold_before_takeoff_and_feet_tuck_during_the_hop() {
        let mut mesh = Mesh::default();
        let mut limits = |attack| {
            mesh.clear(Vec3::ZERO, X, Y);
            draw(
                &mut mesh,
                &Pose {
                    kind: 43,
                    attack,
                    ..Default::default()
                },
            );
            mesh.vertices
                .iter()
                .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p.pos[1]), hi.max(p.pos[1]))
                })
        };
        let (base, tips) = limits(0.);
        assert!(base < 0.01 && (2.19..2.27).contains(&tips));
        assert!(limits(0.55).1 < tips - 0.29);
        assert!(limits(0.75).0 > 0.14);
        assert_eq!(limits(1.), (base, tips));
    }

    #[test]
    fn rabbit_motion_preserves_finite_geometry_and_detail_budgets() {
        muzzle::exercise(draw, 43, [88_000, 53_000, 14_000]);
    }
}
