//! A bathful of hair walking on human hands. The strands in the strainer are
//! continuous from the plug to the floor and draw taut against the locked target.
use super::lure::cord;
use super::*;

const DARK: Mat = Mat::cloth(0x090912);
const SHADOW: Mat = Mat::skin(0x482e39);
const PALE: Mat = Mat::skin(0xc89f94);
const SKIN_WET: Mat = Mat::skin(0xab837d);
const NAIL: Mat = Mat::skin(0xe1beb0);
const LIP: Mat = Mat::flesh(0x814949);
const RIM: Mat = Mat::metal(0xcfb596);
const TARNISH: Mat = Mat::metal(0x765339);
const LO: [Mat; 5] = [
    Mat::cloth(0x100f16),
    Mat::cloth(0x19151c),
    Mat::skin(0x161820),
    Mat::cloth(0x231e24),
    Mat::skin(0x0e0d14),
];

struct Rig {
    near: bool,
    far: bool,
    t: f32,
    live: f32,
    clog: f32,
    cast: f32,
    lash: f32,
    walk: f32,
    fall: f32,
}

impl Rig {
    fn lod(&self, high: usize, medium: usize, low: usize) -> usize {
        if self.far {
            low
        } else if self.near {
            high
        } else {
            medium
        }
    }
}

// Parallel ridges with irregular, broken glints. The normal rolls around each
// lock instead of following the creases where the clumps overlap.
fn lock(m: &mut Mesh, path: &[(Vec3, f32)], out: Vec3, seed: usize, shine: bool) {
    folded(m, path, seed, shine, |_| out, false);
}
fn folded(
    m: &mut Mesh,
    path: &[(Vec3, f32)],
    seed: usize,
    shine: bool,
    facing: impl Fn(usize) -> Vec3,
    wrapped: bool,
) {
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 3];
    let mut across = Vec3::X;
    let mut last = Vec3::ZERO;
    let mut width = Vec3::ZERO;
    for (j, &(center, r)) in path.iter().enumerate() {
        let axis = (path[(j + 1).min(path.len() - 1)].0 - path[j.saturating_sub(1)].0)
            .normalize_or(Vec3::NEG_Y);
        // Transport the section around each bend. A hard facing test here
        // flips the highlights when a free end brushes the ground.
        let out = facing(j);
        let raw = axis.cross(out);
        across = if j == 0 || wrapped {
            raw.normalize_or(axis.any_orthogonal_vector())
        } else {
            let projected = across - axis * across.dot(axis);
            (projected + raw * 0.32).normalize_or(across)
        };
        let normal = across.cross(axis).normalize_or(out);
        let ridge = center + normal * r * 0.42;
        let row = [
            (center - across * r, m.normal(normal - across * 1.45)),
            (ridge, m.normal(normal)),
            (center + across * r, m.normal(normal + across * 1.45)),
        ];
        let line = ridge + across * r * 0.19 - normal * (r * 0.06 - 0.0006);
        let w = across * (r * 0.128).min(0.0025);
        if j > 0 {
            for i in 0..2 {
                let [a, b, c, d] = [prev[i], prev[i + 1], row[i + 1], row[i]];
                let start = m.vertices.len();
                m.quad(a.0, b.0, c.0, d.0, LO[(seed + 2 * i) % 5]);
                for (pt, q) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, d]) {
                    pt.normal = q.1.to_array();
                }
            }
            if shine {
                m.quad(
                    last - width,
                    last + width,
                    line + w,
                    line - w,
                    if (seed + j * 3) % 7 == 1 {
                        Mat::skin(0x756e69)
                    } else {
                        Mat::skin(0x494654)
                    },
                );
            }
        }
        prev = row;
        last = line;
        width = w;
    }
}

fn spot(x: f32, y: f32) -> f32 {
    (-x * x - y * y).exp()
}

// Recess the orbits, push up the zygoma and taper the jaw. All dimensions
// here are relative to the line of the two eyes.
fn cheek(x: f32, y: f32) -> f32 {
    let u = x.abs();
    -0.223 + 1.56 * x * x + 0.74 * y.max(0.).powi(2) + 0.038 * spot((u - 0.086) / 0.053, y / 0.041)
        - 0.018 * spot((u - 0.126) / 0.052, (y + 0.063) / 0.036)
        - 0.037 * spot(x / 0.027, (y + 0.047) / 0.084)
        - 0.016 * spot((u - 0.06) / 0.069, (y - 0.029 - u * 0.22) / 0.026)
        + 0.022 * spot((u - 0.118) / 0.04, (y + 0.14) / 0.055)
        - 0.013 * spot(x / 0.094, (y + 0.184) / 0.088)
}
fn skull(m: &mut Mesh, d: &Rig) {
    let n = d.lod(36, 20, 9);
    let rows = d.lod(26, 17, 8);
    let mut prev = [(Vec3::ZERO, Vec3::ZERO, [0u8; 4]); 37];
    for j in 0..=rows {
        let y = 0.327 - j as f32 * 0.725 / rows as f32;
        let width = 0.207
            - 0.047 * ease((-y - 0.061) / 0.21)
            - 0.136 * ease((-y - 0.278) / 0.122)
            - 0.048 * ease((y - 0.19) / 0.137);
        let mut row = prev;
        for (i, z) in row[..=n].iter_mut().enumerate() {
            let x = width * (2. * i as f32 / n as f32 - 1.);
            let u = x.abs();
            let p = v(x, y, cheek(x, y));
            let norm = m.normal(v(
                cheek(x + 0.002, y) - cheek(x - 0.002, y),
                cheek(x, y + 0.002) - cheek(x, y - 0.002),
                -0.004,
            ));
            let bruise = spot((u - 0.092) / 0.066, (y + 0.01) / 0.065);
            let hollow = spot((u - 0.135) / 0.041, (y + 0.15) / 0.09);
            let mut col = v(203., 166., 156.).lerp(v(50., 19., 26.), (1.32 * bruise).min(1.));
            col = col.lerp(v(94., 50., 60.), hollow * 0.85);
            col *= 1.
                - 0.39 * ease((u - 0.135) / 0.061)
                - 0.44 * ease((y - 0.155) / 0.15)
                - 0.37 * ease((-y - 0.31) / 0.088);
            *z = (p, norm, [col.x as u8, col.y as u8, col.z as u8, 255]);
        }
        if j > 0 {
            for i in 0..n {
                let [a, b, c, e] = [prev[i], prev[i + 1], row[i + 1], row[i]];
                let begin = m.vertices.len();
                m.quad(a.0, b.0, c.0, e.0, SKIN_WET);
                for (p, (_, norm, color)) in m.vertices[begin..].iter_mut().zip([a, b, c, a, c, e])
                {
                    p.normal = norm.to_array();
                    p.rgba = color;
                }
            }
        }
        prev = row;
    }
    let seg = d.lod(13, 8, 5);
    m.ball(
        v(0., -0.088, -0.237),
        v(0.034, 0.035, 0.043),
        seg,
        d.lod(7, 5, 3),
        PALE,
    );
    for s in [-1., 1.] {
        m.ball(
            v(0.032 * s, -0.103, -0.229),
            v(0.027, 0.018, 0.025),
            seg,
            d.lod(6, 4, 3),
            SKIN_WET,
        );
        m.oval(
            v(0.03 * s, -0.112, -0.249),
            v(0.012, 0.006, 0.007),
            rz(s * 0.23),
            seg,
            3,
            Mat::cavity(),
        );
        if d.far {
            continue;
        }
        // Fatigue lines below the eye and across the brow, then the fold
        // pulled down the cheek by the weight of the metal collar.
        for k in 0..d.lod(8, 3, 0) {
            let mut path = [(Vec3::ZERO, 0.); 10];
            for (j, b) in path.iter_mut().enumerate() {
                let a = j as f32 / 9.;
                let w = (a * std::f32::consts::PI).sin();
                let f = k as f32;
                let (x, y) = match k {
                    0 | 1 => (0.053 + 0.10 * a + 0.015 * w + f * 0.008, -0.093 - 0.148 * a),
                    2..=4 => (
                        0.038 + 0.125 * a,
                        -0.025 - 0.026 * w - 0.009 * (f - 2.) + 0.017 * a,
                    ),
                    5 => (0.014 + 0.018 * a, 0.041 + 0.062 * a),
                    _ => (
                        0.003 + 0.119 * a,
                        0.123 + 0.028 * (f - 6.) - 0.014 * w + 0.004 * (f + 16. * a).cos(),
                    ),
                };
                *b = (
                    v(s * x, y, cheek(x, y) - 0.0015),
                    0.0004 + w * if k == 0 { 0.0034 } else { 0.0015 },
                );
            }
            cord(
                m,
                &path,
                3,
                |_, _| if k == 1 { PALE } else { Mat::skin(0x784f50) },
            );
        }
    }
}

// Polar inlays with bevels. Used for the tarnished drain holes as well as
// the ring of the iris. Axial offsets point toward the viewer.
fn disc(m: &mut Mesh, p: Vec3, n: usize, profile: &[(f32, f32, Mat)]) {
    for i in 0..n {
        let dir = |k: usize| {
            let (s, c) = (k as f32 * TAU / n as f32).sin_cos();
            v(s, c, 0.)
        };
        let (a, b) = (dir(i), dir(i + 1));
        let mut prev = p;
        let mut edge = p;
        for (j, &(r, z, mat)) in profile.iter().enumerate() {
            let q = p - v(0., 0., z);
            let (pa, pb) = (q + a * r, q + b * r);
            if j == 0 {
                m.tri(p, pa, pb, mat);
            } else {
                m.quad(prev, pa, pb, edge, mat);
            }
            prev = pa;
            edge = pb;
        }
    }
}

fn eye(m: &mut Mesh, d: &Rig, side: f32, back: bool) {
    let basis = if back {
        Vec3::ZERO
    } else {
        v(0.088 * side, 0., -0.205)
    };
    let height = if back {
        0.039
    } else {
        0.021 + 0.009 * d.clog + 0.004 * d.cast
    };
    let scale = if back { 1.22 } else { 1. };
    let n = d.lod(16, 10, 6);
    m.push(
        basis,
        ry(-side * 0.19) * rz(side * (0.176 - 0.067 * d.clog)),
        scale,
    );
    m.ball(
        Vec3::ZERO,
        v(0.060, height + 0.013, 0.022),
        n,
        d.lod(6, 4, 3),
        Mat::flesh(0x531d26),
    );
    m.ball(
        v(0., 0., -0.009),
        v(0.049, height, 0.025),
        n,
        d.lod(7, 5, 3),
        Mat::eye(0xc4b9b2, d.live * 0.23),
    );
    let glance =
        d.live * 0.005 * (1. - d.clog - d.cast) * (ease(((d.t * 1.7).sin() - 0.76) * 9.) - 0.42);
    let center = v(glance - side * 0.003, 0.002 + d.clog * 0.003, -0.037);
    let catch = Mat::eye(0xe6f8ff, 2.5 * d.live);
    disc(
        m,
        center,
        n,
        &[
            (0.009 - 0.003 * d.clog, 0., Mat::cavity()),
            (0.015, -0.0008, Mat::eye(0x88a8ae, 0.39 * d.live)),
            (0.019, -0.002, Mat::skin(0x364451)),
            (0.021, -0.004, Mat::skin(0x17171f)),
        ][..if d.far { 2 } else { 4 }],
    );
    m.ball(
        center + v(0.005, 0.007, -0.001),
        Vec3::splat(0.0038),
        d.lod(7, 5, 4),
        3,
        catch,
    );
    if !d.far {
        for s in [-1., 1.] {
            let mut lid = [(Vec3::ZERO, 0.); 17];
            for (j, b) in lid[..=n].iter_mut().enumerate() {
                let u = j as f32 * 2. / n as f32 - 1.;
                let arch = (1. - u * u).max(0.).sqrt();
                let h = arch * height;
                *b = (
                    v(u * 0.054, s * h, -0.016 - 0.012 * arch),
                    0.004 + 0.003 * arch,
                );
            }
            cord(
                m,
                &lid[..=n],
                5,
                |_, i| if i == 0 || s < 0. { LIP } else { DARK },
            );
            if s > 0. && !back {
                let brow = [
                    (v(-0.063 * side, 0.031, -0.022), 0.004),
                    (v(-0.041 * side, 0.039, -0.021), 0.014),
                    (v(0.003, 0.048, -0.015), 0.013),
                    (v(0.043 * side, 0.048, -0.009), 0.009),
                    (v(0.073 * side, 0.035, 0.001), 0.),
                ];
                cord(m, &brow, 7, |_, i| if i < 3 { DARK } else { SHADOW });
            }
        }
        if d.near {
            for j in 0..17 {
                let (s, c) = (j as f32 * TAU / 17.).sin_cos();
                let ray = v(s, c, 0.);
                let p = center + ray * 0.011;
                m.tri(
                    p,
                    p + v(c, -s, 0.) * 0.0017,
                    center + ray * 0.017 + Vec3::Z * 0.001,
                    Mat::eye(0x394757, 0.13),
                );
            }
        }
    }
    m.pop();
}

// Profile is built from the inside out. A rubber gasket sits under the rim.
fn plug(m: &mut Mesh, d: &Rig, rear: bool) {
    let n = if rear {
        d.lod(16, 9, 6)
    } else {
        d.lod(38, 24, 12)
    };
    let stain = Mat::metal(0x483124);
    let brass = Mat::metal(0x9c8060);
    let profile = [
        (0.103, 0., brass),
        (0.108, 0.008, TARNISH),
        (0.114, 0.012, RIM),
        (0.121, 0.011, Mat::metal(0xecdac6)),
        (0.126, 0.005, brass),
        (0.126, -0.023, stain),
        (0.132, -0.027, SHADOW),
        (0.138, -0.021, LIP),
        (0.146, -0.031, SKIN_WET),
        (0.158, -0.106, Mat::skin(0x825956)),
    ];
    disc(m, Vec3::ZERO, n, &profile[..if rear { 6 } else { 10 }]);
    let hole = |m: &mut Mesh, pt: Vec3, r: f32| {
        disc(
            m,
            pt,
            if rear {
                d.lod(8, 5, 4)
            } else {
                d.lod(12, 7, 5)
            },
            &[
                (r, 0.0003, Mat::cavity()),
                (r * 1.1, 0.003, stain),
                (r * 1.26, -0.0007, brass),
            ][..if d.far { 1 } else { 3 }],
        );
    };
    hole(m, v(0., 0., -0.001), 0.031);
    for i in 0..10 {
        let a = TAU * i as f32 / 10.;
        hole(m, v(0.076 * a.sin(), 0.076 * a.cos(), -0.001), 0.018);
        if !rear && !d.far {
            let b = a + TAU / 20.;
            hole(m, v(0.048 * b.sin(), 0.048 * b.cos(), -0.001), 0.007);
            if d.near {
                for j in 0..3 {
                    let t = b + j as f32 * 0.082;
                    let ray = v(t.sin(), t.cos(), 0.);
                    let edge = ray * 0.115 - Vec3::Z * 0.013;
                    m.tri(
                        edge,
                        edge + ray * 0.005,
                        edge + v(t.cos(), -t.sin(), 0.) * 0.005,
                        TARNISH,
                    );
                }
            }
        }
    }
}

fn cast(m: &mut Mesh, d: &Rig, start: Vec3, target: Vec3) {
    // The free end leaves the wet floor last. When it lets go the wave
    // propagates back to the mouth instead of retracting the tip linearly.
    let count = d.lod(25, 13, 4);
    let n = d.lod(17, 11, 7);
    for i in 0..count {
        let f = i as f32;
        let a = 2.4 * f;
        let root = start + v(a.sin() * 0.051, -0.022 + 0.029 * a.cos(), -0.002);
        let mut path = [(Vec3::ZERO, 0.); 20];
        for (j, p) in path[..=n].iter_mut().enumerate() {
            let u = j as f32 / n as f32;
            let sweep = d.lash * (1. - 0.26 * (1. - d.lash) * u);
            let sway =
                0.026 * (d.t * 3.1 - 7. * u).sin() * d.live + 0.045 * d.walk * (d.t * 6. - u).sin();
            let bow = (u * std::f32::consts::PI).sin();
            let lump = (0.5 + 0.5 * (d.t * 11. - u * 18.).cos()) * d.clog;
            let s = a + u * 4.9 + 0.46 * (d.t * 2.7 + f - u * 10.).sin() * d.live;
            let salt = if i % 4 == 0 { 1.5 } else { 1. };
            let spread = salt * (0.045 + 0.038 * u + 0.065 * lump * bow);
            let down = v(
                start.x + sway * u + 0.065 * u * u,
                0.026 + 0.01 * a.sin() + (root.y - 0.026) * (1. - ease((u + 0.15) / 0.924)) / 0.93,
                start.z - 0.04 - 0.073 * u - (0.174 + 0.133 * f.cos()) * ease((u - 0.66) / 0.34),
            );
            let line = root.lerp(target, u)
                + v(
                    0.049 * (10. * u - 9. * d.t).sin(),
                    -0.095 + 0.06 * (15. * u - d.t * 13.).sin(),
                    0.,
                ) * bow;
            let offset =
                v(s.sin(), s.cos() * sweep, s.cos() * (1. - sweep)) * spread * (1. - 0.64 * sweep);
            let point = down.lerp(line, sweep) + offset;
            let rad = if i < 5 {
                0.038
            } else if i % 4 == 1 {
                0.005
            } else {
                0.017
            };
            *p = (
                root.lerp(point, ease(u * 7.5)),
                rad * (1. + 0.48 * d.clog + 0.6 * lump)
                    * (1. - 0.69 * u)
                    * (1. - 0.45 * sweep)
                    * (1. - 0.78 * ease((u - 0.88) / 0.12)),
            );
        }
        if i < 5 {
            cord(m, &path[..=n], d.lod(6, 4, 3), |_, k| LO[(i + k) % 5]);
        } else {
            lock(m, &path[..=n], v(0., 0.44, -1.), i, i % 3 == 0);
        }
    }
}

// Half steps along the uniform Catmull-Rom curve soften the silhouette of
// the long locks while keeping their roots fixed to a moving scalp.
fn tress(m: &mut Mesh, pts: &[Vec3], w: f32, normal: Vec3, seed: usize, detail: bool) {
    let mut path = [(Vec3::ZERO, 0.); 25];
    let n = (pts.len() - 1) * if detail { 2 } else { 1 };
    for (j, b) in path[..=n].iter_mut().enumerate() {
        let i = if detail { j / 2 } else { j };
        let x = j as f32 / n as f32;
        let p = if detail && j % 2 == 1 {
            (pts[i] + pts[i + 1]) * 0.5625
                - (pts[i.saturating_sub(1)] + pts[(i + 2).min(pts.len() - 1)]) * 0.0625
        } else {
            pts[i]
        };
        *b = (
            p,
            w * (0.94 + 0.16 * (x * 14. + seed as f32).sin())
                * (1. - 0.961 * ease((x - 0.57) / 0.43)),
        );
    }
    lock(
        m,
        &path[..=n],
        normal,
        seed,
        detail && !seed.is_multiple_of(3),
    )
}

fn crown(m: &mut Mesh, d: &Rig, s: f32) {
    let n = d.lod(20, 13, 5);
    for i in 0..n {
        let u = i as f32 / (n - 1) as f32;
        let f = (i as f32 + 0.36 * s) * 2.397;
        let reach = 0.12 * f.sin();
        let flutter = d.live * (0.027 * (d.t * 2.4 + f).sin() + 0.014 * (d.t * 6.2 + f).cos());
        let x = s * (0.167 + 0.133 * u + 0.021 * f.cos());
        let z = (-177. + 318. * u * u) * 0.001;
        let end = -0.96 + 0.31 * u * (f * 3.).cos().abs();
        let hair = [
            v(s * (0.003 + 0.035 * u), 0.31, -0.149 + u * 0.17),
            v(x * 0.38, 0.309 + 0.059 * u + 0.017 * f.cos(), z - 0.016),
            v(x * 0.85, 0.195 + u * 0.127, z - 0.036 + 0.022 * f.sin()),
            v(x + 0.016 * f.cos(), 0.028 + 0.143 * u, z - 0.012),
            v(x + 0.014 * f.sin(), -0.177, z + 0.027 * f.cos()),
            v(x + flutter, -0.39, z + 0.026 * f.sin() + d.clog * 0.09),
            v(
                x + 0.027 * s + 1.3 * flutter,
                -0.63,
                z + 0.032 * f.cos() + d.cast * 0.12,
            ),
            v(x + 0.067 * s + flutter, end + 0.046, z + reach + 0.03),
            v(x + s * (0.18 + reach) + flutter, end, z + reach - 0.04),
        ];
        tress(
            m,
            &hair,
            if i % 5 == 2 {
                0.006
            } else {
                if d.far {
                    0.079
                } else {
                    0.029 + 0.011 * f.cos()
                }
            },
            v(s * u, 0., u - 1.),
            i,
            d.near,
        );
    }
    if d.far {
        return;
    }
    // A few wet wisps are plastered to the forehead and thread below one eye.
    for i in 0..d.lod(9, 4, 0) {
        let f = i as f32;
        let width = 0.002 + 0.002 * (f * 5.6).cos().abs();
        let x = s * (0.03 + f * 0.017);
        let mut path = [Vec3::ZERO; 10];
        for (j, pt) in path.iter_mut().enumerate() {
            let u = j as f32 / 9.;
            let y = 0.301 - u * (0.28 + 0.21 * (f * 3.8).sin().abs());
            let dx = x * (1. - (1. - u).powi(2))
                + 0.021 * (f + u * 6. + 0.089 * d.t.sin()).sin()
                + s * u * u * (0.065 + 0.04 * f.cos());
            let bend = if i == 1 && s < 0. { 0.17 * u * u } else { 0. };
            let x = dx + bend;
            *pt = v(
                x,
                y,
                cheek(x, y).min(-0.154)
                    - 0.014
                    - 0.042 * spot(y / 0.048, (x.abs() - 0.087) / 0.058),
            );
        }
        tress(m, &path, width, Vec3::NEG_Z, i + 7, false);
    }
    // A second, much smaller pair of hands holds the head together.
    let squeeze = d.clog * 0.027 - d.cast * 0.022;
    let palm = v(s * (0.198 - squeeze), 0.286, -0.121);
    m.oval(palm, v(0.048, 0.081, 0.055), rz(s * 0.37), 10, 5, SKIN_WET);
    for i in 0..5 {
        let u = i as f32;
        let curl = 0.012 * (d.t * 3.4 + u * 0.69 + s).sin() * d.live;
        let knuckle = palm + v(-s * 0.01, 0.072 - u * 0.032, -0.047);
        let mid = knuckle + v(-s * (0.066 - 0.008 * u + curl), 0.014, -0.03);
        let tip = mid + v(-s * (0.05 - 0.004 * u + curl), -0.039 - squeeze, -0.003);
        cord(
            m,
            &[
                (palm, 0.021),
                (knuckle, 0.021),
                (knuckle.lerp(mid, 0.43), 0.016),
                (mid, 0.019),
                (mid.lerp(tip, 0.59), 0.014),
                (tip, 0.011),
                (tip - Vec3::Y * 0.009, 0.),
            ],
            d.lod(7, 4, 3),
            |j, k| if j == 3 && k < 4 { PALE } else { SKIN_WET },
        );
        if d.near {
            m.oval(
                tip + v(s * 0.008, 0.008, -0.011),
                v(0.009, 0.014, 0.004),
                rz(-s * 0.71),
                6,
                3,
                NAIL,
            );
        }
    }
}

// The heel of each palm carries the weight first. The five fingertips
// release in order, with a rolling curl held until the next reach.
fn hand(m: &mut Mesh, d: &Rig, s: f32, roll: f32) {
    let n = d.lod(11, 8, 6);
    m.oval(
        v(0., -0.046, -0.048),
        v(0.127, 0.057, 0.148),
        rx(-0.26),
        n,
        d.lod(7, 4, 3),
        SKIN_WET,
    );
    m.ball(
        v(0., -0.009, 0.),
        v(0.086, 0.082, 0.079),
        n,
        d.lod(6, 4, 3),
        SKIN_WET,
    );
    for (i, (u, len, dx)) in [
        (-1.08, 0.118, -0.128),
        (-0.59, 0.191, -0.043),
        (-0.03, 0.22, 0.017),
        (0.51, 0.193, 0.072),
        (0.94, 0.132, 0.114),
    ]
    .into_iter()
    .enumerate()
    {
        let f = i as f32;
        let th = i == 0;
        let tense = d.clog * (0.45 + 0.37 * (d.t * 5. + f).sin()) + d.cast;
        let curl = ease((roll - f * 0.051) / 0.78) * (0.77 + 0.19 * (f * 2.4).cos());
        let root = v(
            0.099 * s * u,
            -0.059,
            if th { -0.039 } else { -0.132 + u * u * 0.032 },
        );
        let knuckle = root
            + v(
                s * dx * 0.32,
                0.008 + 0.025 * tense + curl * 0.032,
                -0.37 * len,
            );
        let mid = root
            + v(
                s * dx * 0.73,
                -0.02 + 0.009 * tense + curl * 0.024,
                -0.76 * len,
            );
        let tip = root + v(s * dx, -0.034 - 0.021 * curl, -len + 0.037 * curl);
        if d.far {
            taper(m, root, tip, 0.036, 0.019, PALE);
            continue;
        }
        let shade = |j: usize, k: usize| {
            if j == 4 && k < 3 {
                Mat::flesh(0x975d57)
            } else if k < 4 {
                SKIN_WET
            } else {
                PALE
            }
        };
        let path = [
            (root * 0.63, 0.042),
            (root, 0.036),
            (root.lerp(knuckle, 0.6), 0.026),
            (knuckle, 0.031),
            (knuckle.lerp(mid, 0.63), 0.022),
            (mid, 0.024),
            (tip, 0.018),
            (tip + (tip - mid) * 0.28, 0.),
        ];
        cord(m, &path, d.lod(8, 5, 3), shade);
        if d.near {
            let tendon = [
                (v(0., 0.045, 0.), 0.009),
                (v(s * u * 0.046, 0.02, -0.054), 0.011),
                (root + Vec3::Y * 0.032, 0.008),
                (knuckle + Vec3::Y * 0.028, 0.),
            ];
            cord(m, &tendon, 5, |_, i| if i == 2 { SKIN_WET } else { PALE });
            let nail = tip.lerp(mid, 0.18) + Vec3::Y * 0.017;
            m.oval(
                nail,
                v(0.014, 0.007, 0.023),
                ry(-s * dx * 5.1) * rx(-0.21 - 0.45 * curl),
                7,
                4,
                NAIL,
            );
            let dir = (mid - tip).normalize_or(Vec3::Z);
            let cut = dir.cross(Vec3::Y) * 0.01;
            m.tri(
                nail + cut,
                nail - cut,
                nail + dir * 0.028,
                Mat::flesh(0x713d37),
            );
        }
    }
}

fn limb(m: &mut Mesh, p: &Pose, d: &Rig, s: f32, front: bool, spine: Vec3) {
    let u = (2. * p.stride / TAU + 0.25 * s + if front { 0. } else { 0.452 }).rem_euclid(1.);
    let turn = ((u - 0.61) / 0.39).clamp(0., 1.);
    let swing = (turn * std::f32::consts::PI).sin().powi(2) * d.walk;
    let gait = p.travel.with_y(0.).normalize_or(Vec3::NEG_Z)
        * ((0.305 - u + ease(turn)) * p.span.clamp(1.1, 3.9) * 0.5 * d.walk);
    let heel = v(
        s * (if front { 0.745 } else { 0.49 } + 0.32 * d.fall + 0.063 * swing),
        0.115 + 0.172 * swing,
        if front { -0.632 } else { 0.783 },
    ) + gait;
    let root = spine
        + v(
            s * 0.251,
            if front { -0.035 } else { -0.174 },
            if front { -0.204 } else { 0.295 },
        );
    let upper =
        root + v(
            s * (if front { 0.421 } else { 0.277 } + 0.06 * d.clog + 0.215 * d.fall),
            0.018 + 0.076 * swing - 0.068 * d.cast + 0.039 * d.clog,
            if front { -0.068 } else { 0.15 },
        ) + gait * 0.2;
    let elbow = upper.lerp(heel, 0.401)
        + v(
            s * (0.029 + 0.12 * d.fall),
            -0.074 * swing,
            if front { 0.206 } else { -0.171 },
        );
    let profile = [
        (root, 0.156),
        (root.lerp(upper, 0.53), 0.127),
        (root.lerp(upper, 0.75), 0.113),
        (upper.lerp(root, 0.089) + (elbow - upper) * 0.028, 0.116),
        (upper.lerp(elbow, 0.103) + (root - upper) * 0.018, 0.115),
        (upper.lerp(elbow, 0.257), 0.112),
        (upper.lerp(elbow, 0.59), 0.087),
        (elbow, 0.081),
        (elbow.lerp(heel, 0.2), 0.094),
        (elbow.lerp(heel, 0.39), 0.087),
        (elbow.lerp(heel, 0.71), 0.067),
        (heel, 0.064),
    ];
    cord(m, &profile, d.lod(13, 8, 5), |j, i| {
        if j <= 3 {
            DARK
        } else if i % 5 == 1 {
            Mat::skin(0x38282a)
        } else {
            Mat::skin(0x624c4b)
        }
    });
    let count = d.lod(16, 9, 3);
    for i in 0..count {
        let f = i as f32;
        let a = TAU * f / count as f32;
        let mut path = [(Vec3::ZERO, 0.); 12];
        let mut x = Vec3::Z;
        for (j, b) in path.iter_mut().enumerate() {
            let (at, r) = profile[j];
            let u = j as f32 / (profile.len() - 1) as f32;
            let axis = (profile[(j + 1).min(profile.len() - 1)].0 - profile[j.saturating_sub(1)].0)
                .normalize_or(Vec3::NEG_Y);
            let y = axis.cross(x).normalize_or(Vec3::X);
            x = y.cross(axis);
            let angle = a
                + s * (2.4 + 0.78 * (f * 2.35).sin()) * u
                + 0.22 * (j as f32 * 1.8 + f * 0.92).sin();
            let taper = 1. - 0.82 * ease((u - 0.73) / 0.27);
            let strand = if d.far {
                0.054
            } else if i % 3 == 1 {
                0.007
            } else {
                0.039
            };
            let gust =
                d.live * (0.006 * (d.t * 3.3 + f - 6. * u).cos() + 0.025 * d.cast * (1. - u));
            *b = (
                at + (x * angle.cos() + y * angle.sin()) * (r * 1.055 + gust + 0.007 * f.cos()),
                strand * taper,
            );
        }
        folded(
            m,
            &path,
            i,
            d.near && i % 3 == 0,
            |j| path[j].0 - profile[j].0,
            true,
        );
    }
    m.push(
        heel,
        ry(-s * if front { 0.15 } else { 0.27 }) * rx(-0.16 * swing),
        if front { 1. } else { 0.874 },
    );
    hand(m, d, s, swing);
    m.pop();
    if !d.far {
        // Fine threads still drip from the underside of the armpits.
        for i in 0..d.lod(9, 5, 0) {
            let f = i as f32;
            let a =
                root.lerp(upper, 0.11 + 0.72 * f / 12.) + v(0., -0.026, 0.09 * (f * 2.13).cos());
            let b = a - v(0., (0.42 + 0.296 * (f * 4.3).sin()) * d.live, 0.)
                + v(0.034 * (d.t * 3. + f).sin(), -0.11, 0.068 * d.walk);
            let rel = 0.013 * (d.t * 3.1 + f).sin() * d.live;
            tress(
                m,
                &[
                    a,
                    a.lerp(b, 0.32) + v(rel, 0., -0.012),
                    a.lerp(b, 0.71) + v(0., 0., rel),
                    b,
                ],
                0.004 + 0.01 * f.sin().abs(),
                Vec3::NEG_Z,
                i,
                d.near,
            );
            if i % 3 == 0 && d.near {
                m.ball(b, v(0.004, 0.011, 0.004), 5, 3, Mat::eye(0x83959e, 0.24));
            }
        }
    }
}

fn sleeper(m: &mut Mesh, d: &Rig, k: f32) {
    let n = d.lod(12, 9, 6);
    let start = m.vertices.len();
    m.ball(
        v(0., 0.013, 0.029),
        v(0.165, 0.185, 0.131),
        n,
        d.lod(8, 5, 3),
        DARK,
    );
    m.ball(
        Vec3::ZERO,
        v(0.117, 0.15, 0.116),
        n,
        d.lod(9, 6, 4),
        SKIN_WET,
    );
    if d.far {
        return;
    }
    let breathe = d.live * 0.008 * (d.t * 2.41 + k).sin();
    m.ball(v(0., 0., -0.104), v(0.018, 0.049, 0.022), 8, 5, SKIN_WET);
    m.ball(v(0., -0.027, -0.122), v(0.023, 0.014, 0.015), 8, 4, PALE);
    let mouth = v(0., -0.098 - breathe, -0.098);
    m.ball(mouth, v(0.059, 0.051, 0.016), 10, 4, LIP);
    m.ball(
        mouth - Vec3::Z * 0.006,
        v(0.052, 0.049, 0.016),
        10,
        4,
        Mat::cavity(),
    );
    for s in [-1., 1.] {
        let eye = v(s * 0.047, 0.024, -0.098);
        m.oval(eye, v(0.04, 0.025, 0.015), ry(-s * 0.4), 9, 4, SHADOW);
        m.oval(
            eye + v(0., 0.005, -0.005),
            v(0.037, 0.019, 0.016),
            ry(-s * 0.4),
            9,
            4,
            SKIN_WET,
        );
        let line = eye - v(0., 0.005, 0.019);
        m.tri(
            line + v(-0.031 * s, 0.002, -0.009),
            line - v(0., 0.006, 0.),
            line + v(0.032 * s, 0.006, 0.012),
            DARK,
        );
        if d.near {
            m.ball(
                v(0.013 * s, -0.034, -0.134),
                v(0.006, 0.004, 0.003),
                6,
                3,
                SHADOW,
            );
            let brow = [
                (eye + v(-s * 0.031, 0.031, -0.016), 0.004),
                (eye + v(0., 0.044, -0.007), 0.007),
                (eye + v(0.04 * s, 0.034, 0.021), 0.),
            ];
            cord(m, &brow, 4, |_, _| SHADOW);
        }
        for i in 0..d.lod(6, 3, 0) {
            let f = i as f32;
            let x = s * (0.078 + 0.016 * f);
            let z = -0.09 + 0.013 * f;
            let sway = d.live * 0.023 * (d.t * 2.7 + f + k).sin();
            tress(
                m,
                &[
                    v(0., 0.16, z + 0.08),
                    v(x * 0.72, 0.132, z - 0.01),
                    v(x, 0.056, z - 0.01),
                    v(x + sway, -0.083, z - 0.002),
                    v(x * 0.8 + sway, -0.2, z + 0.023),
                    v(x + sway, -0.38, z + 0.11),
                ],
                0.022,
                v(0., 0., -1.),
                i,
                d.near && i % 2 == 0,
            );
        }
    }
    for i in 0..d.lod(7, 4, 0) {
        let f = i as f32;
        let x = 0.011 * (f - 3.);
        let sway = 0.04 * (d.t * 2.7 + k + f).cos() * d.live;
        tress(
            m,
            &[
                mouth + v(x, 0.006, -0.02),
                v(1.4 * x, -0.155, -0.138),
                v(1.33 * x + sway, -0.23, -0.105),
                v(x + sway, -0.41, -0.034),
            ],
            0.021,
            Vec3::NEG_Z,
            i,
            d.near,
        );
    }
    if d.near {
        m.head_surface(start);
    }
}

fn tail(m: &mut Mesh, d: &Rig, spine: Vec3) {
    let end = v(
        0.089 + 0.098 * (1.6 * d.t).sin() * d.live,
        0.069 + 0.012 * d.walk,
        1.357,
    );
    let arc = [
        (spine + v(0., -0.289, 0.373), 0.262),
        (spine + v(0., -0.345, 0.519), 0.218),
        (v(-0.021, 0.366 - 0.18 * d.fall, 0.732), 0.177),
        (v(-0.045, 0.192, 0.794), 0.143),
        (v(-0.047, 0.11, 0.921), 0.136),
        (v(0.01, 0.097, 1.101), 0.109),
        (end - Vec3::Z * 0.103, 0.082),
        (end, 0.06),
    ];
    cord(m, &arc, d.lod(13, 9, 5), |_, i| LO[i % 5]);
    let count = d.lod(14, 8, 0);
    for i in 0..count {
        let mut path = [Vec3::ZERO; 8];
        for (j, b) in path.iter_mut().enumerate() {
            let (x, r) = arc[j];
            let a = TAU * i as f32 / count as f32
                + j as f32 * 0.83
                + 0.31 * (2.8 * d.t - j as f32).cos() * d.live;
            let turn = rx((1. - ease(j as f32 / 6.)) * 1.25);
            *b = x + turn * v(a.sin() * r, a.cos() * r, 0.) * 1.022;
        }
        tress(m, &path, 0.034, Vec3::Y, i, d.near && i % 2 == 0);
    }
    m.push(end, ry(TAU * 0.5) * rx(0.47), 0.523);
    plug(m, d, true);
    m.pop();
    if !d.far {
        // Alternate vertical and horizontal links to reveal the chain's twist.
        let link = |u: f32| {
            end + v(
                0.33 * u - 0.026 * (TAU * u).sin(),
                -0.052 * ease(u * 4.),
                0.137 * (3.1 * u).sin() + 0.01,
            )
        };
        for i in 0..14 {
            let a = link(i as f32 / 14.);
            let b = link((i + 1) as f32 / 14.);
            let mid = (a + b) * 0.5;
            let long = (b - a) * 0.71;
            let short = if i % 2 == 0 {
                Vec3::Y
            } else {
                long.cross(Vec3::Y).normalize_or(Vec3::X)
            } * 0.009;
            let mut path = [(Vec3::ZERO, 0.); 9];
            for (j, p) in path.iter_mut().enumerate() {
                let (s, c) = (TAU * j as f32 / 8.).sin_cos();
                *p = (mid + long * s + short * c, 0.0033);
            }
            cord(m, &path, 3, |_, k| if k == 1 { TARNISH } else { RIM });
        }
    }
}

fn body(m: &mut Mesh, d: &Rig, spine: Vec3) {
    let n = d.lod(16, 11, 8);
    m.ball(
        spine - v(0., 0.104, 0.),
        v(0.398, 0.467, 0.531),
        n,
        d.lod(13, 8, 5),
        DARK,
    );
    m.ball(
        spine + v(0., -0.066, 0.277),
        v(0.416, 0.412, 0.36),
        n,
        d.lod(10, 6, 4),
        DARK,
    );
    let count = d.lod(47, 32, 13);
    for i in 0..count {
        let a = TAU * i as f32 / count as f32;
        let f = i as f32 * 2.394;
        let dir = v(a.sin(), 0., a.cos());
        let tangent = v(-dir.z, 0., dir.x);
        let w = 0.028 + 0.021 * f.cos();
        let offset = 0.077 * f.sin();
        let radius = dir * v(0.436, 0., if dir.z > 0. { 0.646 } else { 0.547 });
        let wave = (d.t * 2.4 + f).cos() * 0.038 * d.live;
        let floor = spine.with_y(0.031) + radius;
        let end = floor + Vec3::Y * (0.063 + 0.085 * f.cos()) * (1. - d.fall);
        let pts = [
            spine + v(0., 0.334, 0.) + radius * 0.097,
            spine + v(0., 0.34, 0.) + radius * 0.45 + tangent * offset,
            spine + v(0., 0.224 + 0.025 * f.cos(), 0.) + radius * 0.83 + tangent * 0.053,
            spine + v(0., -0.034, 0.) + radius + tangent * offset,
            spine + v(0., -0.237, 0.) + radius * 1.013 + tangent * (offset + wave),
            spine.lerp(end, 0.69) + radius * 0.266 + tangent * (wave + 0.03),
            end + tangent * (wave + offset),
            end + dir * (0.142 + offset) + tangent * (wave + offset),
        ];
        tress(
            m,
            &pts,
            if d.far {
                0.096
            } else if d.near {
                w + 0.036
            } else {
                0.063
            },
            dir,
            i,
            d.near,
        );
    }
    // These heads exhale at different rates. The eye below them never shuts.
    for (i, (base, yaw, tilt, roll)) in [
        (v(0., 0.187, 0.555), 0.27, 0.42, -0.33),
        (v(-0.292, -0.044, 0.521), -0.66, 0.2, 0.41),
        (v(0.245, -0.338, 0.573), 0.52, 0.052, -0.27),
    ]
    .into_iter()
    .enumerate()
    {
        let k = i as f32 * 2.107;
        let rock = d.live * 0.056 * (d.t * 1.69 + k).sin() + d.clog * 0.17 - d.cast * 0.19;
        m.push(
            spine + base + Vec3::Y * rock * 0.11,
            ry(TAU * 0.5 + yaw) * rx(tilt + rock) * rz(roll + rock),
            1.,
        );
        sleeper(m, d, k);
        m.pop();
    }
    m.push(spine + v(0., -0.183, 0.656), ry(TAU * 0.5), 1.19);
    m.ball(v(0., 0., 0.032), v(0.143, 0.11, 0.057), n, 5, DARK);
    eye(m, d, 0., true);
    if !d.far {
        for j in 0..12 {
            let s = if j % 2 == 0 { 1. } else { -1. };
            let f = j as f32 / 12.;
            tress(
                m,
                &[
                    v(-0.174, s * 0.029, 0.017),
                    v(-0.074, s * (0.022 + 0.032 * f), -0.021),
                    v(0., s * (0.068 + 0.049 * f - 0.017 * d.clog), -0.029),
                    v(0.096, s * 0.033, -0.013),
                    v(0.137, s * 0.009, 0.042),
                ],
                0.018,
                Vec3::NEG_Z,
                j,
                d.near,
            );
        }
    }
    m.pop();
    tail(m, d, spine);
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let live = 1. - fall;
    let t = p.time + 1.721 * (p.id % 119) as f32 - p.dead / 0.95;
    let wind = ease(p.attack / 0.58) * (1. - ease((p.attack - 0.579) / 0.125)) * live;
    let cast_amt = ease((p.attack - 0.559) / 0.143) * (1. - ease((p.attack - 0.708) / 0.26)) * live;
    let d = Rig {
        near: p.distance < 8.35,
        far: p.distance >= 18.,
        t,
        live,
        clog: wind,
        cast: cast_amt,
        lash: ease((p.attack - 0.568) / 0.132) * (1. - ease((p.attack - 0.905) / 0.095)) * live,
        walk: p.speed.clamp(0., 1.) * live,
        fall,
    };
    let yaw = ry(-p.yaw);
    let target = if p.reach.length_squared() > 0.01 {
        yaw.conjugate() * p.reach
    } else {
        v(0., 1.04, -3.7)
    };
    let pulse = (t * 2.79).sin() * live;
    let hurt = p.hurt * live;
    let sway = d.walk * 0.055 * (p.stride * 2.).cos();
    let bob = 0.028 * d.walk * (p.stride * 4.).sin() + 0.016 * pulse;
    let spine = v(
        sway + 0.027 * pulse + 0.15 * fall,
        1.145 + bob + 0.043 * wind - 0.11 * cast_amt - 0.663 * fall,
        0.013 + 0.06 * hurt + 0.053 * wind - 0.117 * cast_amt,
    );
    m.push(p.pos, yaw, 1.);
    body(m, &d, spine);
    for s in [-1., 1.] {
        limb(m, p, &d, s, true, spine);
        limb(m, p, &d, s, false, spine);
    }
    let head = spine
        + v(
            -0.019 * pulse - 0.53 * sway + 0.085 * hurt,
            -0.132 + 0.013 * (2.33 * t).cos() * live - 0.07 * wind + 0.106 * cast_amt
                - 0.014 * fall,
            -0.465 + 0.062 * hurt + 0.041 * wind - 0.069 * cast_amt - 0.243 * fall,
        );
    let tilt = rz(0.038 * (1.79 * t).cos() * live + 0.196 * hurt - 0.096 * wind + 0.95 * fall)
        * ry(0.046 * (1.42 * t).sin() * live + 0.14 * hurt)
        * rx(0.045 + 0.04 * pulse - 0.166 * wind + 0.215 * cast_amt + 0.16 * hurt - 0.67 * fall);
    m.push(head, tilt, 1.);
    let face = m.vertices.len();
    m.ball(
        v(0., 0.05, 0.046),
        v(0.261, 0.351, 0.245),
        d.lod(15, 10, 7),
        d.lod(13, 7, 5),
        DARK,
    );
    skull(m, &d);
    for s in [-1., 1.] {
        eye(m, &d, s, false);
        crown(m, &d, s);
    }
    let mouth = v(
        0.,
        -0.267 - 0.018 * wind,
        -0.267 - 0.029 * wind - 0.016 * cast_amt,
    );
    m.push(mouth, rx(-0.036), 1. + 0.121 * wind);
    plug(m, &d, false);
    m.pop();
    if d.near {
        m.head_surface(face);
    }
    m.pop();
    cast(m, &d, head + tilt * mouth, target);
    m.pop();
    // Settle loose strands on the floor without forcing entire polygons
    // into one plane. Low strands slide outward as the weight comes down.
    for pt in &mut m.vertices[start..] {
        let y = pt.pos[1] - p.pos.y;
        if y < 0.017 {
            pt.pos[1] = p.pos.y + 0.017 / (1. + (0.017 - y) / 0.017);
            let away = Vec3::from_array(pt.pos) - p.pos;
            let flat = away.with_y(0.).normalize_or(Vec3::X);
            pt.pos[0] += flat.x * (0.017 - y) * 0.26;
            pt.pos[2] += flat.z * (0.017 - y) * 0.26;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strainer_and_line() {
        let mut m = Mesh::default();
        for distance in [3., 12., 26.] {
            for (attack, dead) in [
                (0., 0.),
                (0.54, 0.),
                (0.7, 0.),
                (0.89, 0.),
                (0.96, 0.),
                (0., 1.),
            ] {
                m.vertices.clear();
                let p = Pose {
                    distance,
                    attack,
                    dead,
                    time: 2.,
                    speed: 0.84,
                    stride: 0.65,
                    span: 2.1,
                    reach: v(0.75, 1.15, -4.2),
                    ..Pose::default()
                };
                draw(&mut m, &p);
                let count = m.vertices.len() / 3;
                let budget = if distance > 25. {
                    4000
                } else if distance > 8.35 {
                    16500
                } else {
                    38000
                };
                assert!(count <= budget, "{distance}m {count} triangles");
                assert!(
                    m.vertices
                        .iter()
                        .all(|q| Vec3::from_array(q.pos).is_finite()
                            && q.pos[1] >= 0.
                            && Vec3::from_array(q.normal).is_normalized())
                );
                if (0.7..=0.905).contains(&attack) {
                    assert!(
                        m.vertices
                            .iter()
                            .any(|q| Vec3::from_array(q.pos).distance(p.reach) < 0.07)
                    );
                }
                if dead == 1. {
                    assert!(m.vertices.iter().all(|q| q.pos[1] < 1.));
                }
            }
        }
    }
}
