//! The Heir. The man in the chair is asleep. His brother in the springs isn't.
use super::lure::cord;
use super::*;
const MOSS: Mat = Mat::cloth(0x595643);
const DENT: Mat = Mat::cloth(0x36332e);
const PIPE: Mat = Mat::cloth(0x887857);
const STUD: Mat = Mat::metal(0xd8a466);
const OLD: Mat = Mat::flesh(0xc69d8c);
const SHADOW: Mat = Mat::flesh(0x814e49);
const LIP: Mat = Mat::flesh(0x603038);
const WINE: Mat = Mat::cloth(0x4b202c);
const STRIPE: Mat = Mat::cloth(0x874046);
const WOOL: Mat = Mat::cloth(0x281c27);
const PIT: Mat = Mat::cavity();

struct Rig {
    near: bool,
    far: bool,
    t: f32,
    wind: f32,
    bite: f32,
    recoil: f32,
    hurt: f32,
    life: f32,
    sway: f32,
}
impl Rig {
    fn n(&self, high: usize, mid: usize, low: usize) -> usize {
        if self.near {
            high
        } else if self.far {
            low
        } else {
            mid
        }
    }
}

// Sew rows together with a continuous normal across the edge of each panel.
fn panel(
    m: &mut Mesh,
    n: usize,
    h: usize,
    wrap: bool,
    point: impl Fn(usize, usize) -> Vec3,
    paint: impl Fn(usize, usize) -> Mat,
) {
    // Reuse adjacent rows when taking differences. A sewn vertex needs only
    // one evaluation of its contour, even for the moving lids and striped cuffs.
    let sample_row = |j| {
        let mut points = [Vec3::ZERO; 65];
        for (i, pt) in points[..=n].iter_mut().enumerate() {
            *pt = point(i, j);
        }
        points
    };
    let mut current = sample_row(0);
    let mut below = current;
    let mut last = [(Vec3::ZERO, Vec3::ZERO); 65];
    for j in 0..=h {
        let above = if j < h { sample_row(j + 1) } else { current };
        let mut row = last;
        for (i, sample) in row[..=n].iter_mut().enumerate() {
            let left = if i == 0 && wrap {
                n - 1
            } else {
                i.saturating_sub(1)
            };
            let right = if i == n && wrap { 1 } else { (i + 1).min(n) };
            let across = current[right] - current[left];
            let up = above[i] - below[i];
            *sample = (
                current[i],
                m.normal(up.cross(across).normalize_or(Vec3::NEG_Z)),
            );
        }
        if j > 0 {
            for i in 0..n {
                let [a, b, c, d] = [last[i], row[i], row[i + 1], last[i + 1]];
                let start = m.vertices.len();
                m.quad(a.0, b.0, c.0, d.0, paint(i, j - 1));
                for (pt, (_, normal)) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, d]) {
                    pt.normal = normal.to_array();
                }
            }
        }
        last = row;
        below = current;
        current = above;
    }
}

fn stripe(i: usize) -> Mat {
    match i % 6 {
        0 => STRIPE,
        1 | 4 => WINE,
        _ => WOOL,
    }
}

// A tailored cross section, with the weave running all the way around bent joints.
fn suit(m: &mut Mesh, path: &[(Vec3, f32)], n: usize, depth: f32) {
    panel(
        m,
        n,
        path.len() - 1,
        true,
        |i, j| {
            let (p, r) = path[j];
            let dir = (path[(j + 1).min(path.len() - 1)].0 - path[j.saturating_sub(1)].0)
                .normalize_or(Vec3::Y);
            let z = dir.cross(Vec3::X).normalize_or(Vec3::Z);
            let x = z.cross(dir);
            let seam = [0., -0.6, -0.7, 0.42, 0.51, -0.24][i % 6];
            let a = TAU * (i as f32 + seam) / n as f32;
            let wrinkle = (a * 5. + j as f32 * 1.4).sin();
            p + (x * a.sin() + z * a.cos() * depth) * (r * (1. + 0.048 * wrinkle))
        },
        |i, j| if j == 0 && n >= 24 { WINE } else { stripe(i) },
    );
}

fn bolt(m: &mut Mesh, p: Vec3) {
    m.ball(p, Vec3::splat(0.008), 4, 2, STUD);
}

// The cushion is one continuous surface. Its split parts around the incisor roots.
fn seat(m: &mut Mesh, d: &Rig) {
    let gape = 0.084 * d.wind + 0.011 * d.recoil + 0.003 * (1. + (d.t * 2.4).sin()) * d.life;
    let at = |u: f32, h: f32| {
        let bend = u * u;
        v(
            0.661 * u,
            0.503 + 0.159 * bend * bend + h * (0.049 + gape) * (1. - 0.94 * bend * bend),
            -0.467 + 0.077 * bend * bend - 0.035 * d.wind * (1. - bend),
        )
    };
    let n = d.n(40, 22, 10);
    let u = |i: usize| i as f32 * 2. / n as f32 - 1.;
    panel(
        m,
        n,
        1,
        false,
        |i, j| at(u(i), j as f32 * 2. - 1.),
        |_, _| PIT,
    );
    for s in [-1., 1.] {
        let rows = [
            (0., -0.009),
            (0.012, -0.026),
            (0.025, -0.007),
            (0.039, -0.019),
            (0.062, -0.013),
            (0.085, 0.01),
            (0.11, 0.066),
        ];
        let edge = |u: f32, j: usize| {
            let (dy, dz) = rows[j];
            let pt = at(u, s);
            let target = if s < 0. { 0.341 } else { 0.827 - 0.018 * u * u };
            let y = pt.y + (target - pt.y) * dy / 0.11;
            v(pt.x, y, pt.z + dz + 0.006 * (u * 32. + 2. * j as f32).cos())
        };
        let h = if d.far { 2 } else { 6 };
        panel(
            m,
            n,
            h,
            false,
            |i, j| edge(s * u(i), j * 6 / h),
            |_, j| match j {
                0 if !d.far => LIP,
                1 if !d.far => SHADOW,
                2 => DENT,
                3 => PIPE,
                _ => MOSS,
            },
        );
        let teeth = d.n(33, 25, 17);
        for i in 0..teeth {
            let k = i as f32 + (if s > 0. { 0.53 } else { 0.32 });
            let a = (k * 2. / teeth as f32 - 1.) * 0.953;
            let taper = 1. - 0.95 * a.powi(4);
            let w = 0.612 / teeth as f32;
            let r = (0.025 + 0.003 * (k * 14.).sin()) * taper;
            let p = at(a, s) + v(0., -s * r, -0.009);
            let bone = Mat::eye(
                [0xd9c39f, 0xae9274, 0xd3b28d, 0xbfa482][i % 4],
                0.11 + 0.31 * d.wind,
            );
            if d.far {
                m.quad(
                    p + v(-w, r, 0.),
                    p + v(w, r, 0.),
                    p + v(w * 0.86, -r, 0.),
                    p + v(-w * 0.86, -r, 0.),
                    bone,
                );
            } else {
                m.oval(
                    p,
                    v(w, r * 1.17, 0.014),
                    rz(0.21 * (k * 7.).cos() - a.powi(3) * 0.38),
                    d.n(6, 4, 4),
                    d.n(4, 3, 2),
                    bone,
                );
            }
        }
        if d.near {
            for i in 0..8 {
                let u = 0.58 + 0.05 * i as f32;
                let p = at(s * u, 1.);
                let q = at(s * u, -1.);
                let width = 0.0009 + 0.001 * (i as f32 * 3.).cos().abs();
                let z = Vec3::Z * 0.028;
                cord(
                    m,
                    &[
                        (p - z, width * 2.),
                        (p.lerp(q, 0.62) - z, width),
                        (q - z, width * 2.),
                    ],
                    3,
                    |_, _| Mat::eye(0xdbaa97, 0.19),
                );
            }
        }
    }
    let rings = [
        (0.329, 0.55, 0.34),
        (0.353, 0.66, 0.409),
        (0.413, 0.686, 0.434),
        (0.612, 0.687, 0.427),
        (0.771, 0.681, 0.419),
        (0.816, 0.614, 0.369),
        (0.836, 0.48, 0.295),
        (0.844, 0.04, 0.03),
    ];
    let count = d.n(32, 20, 10);
    panel(
        m,
        count,
        7,
        true,
        |i, j| {
            let (y, w, z) = rings[j];
            let (a, b) = (i as f32 * TAU / count as f32).sin_cos();
            let square = |x: f32| x.signum() * x.abs().powf(0.47);
            v(square(a) * w, y, 0.069 - square(b) * z)
        },
        |_, j| if j == 1 || j == 4 { DENT } else { MOSS },
    );
    m.ball(
        v(0., 0.337, 0.063),
        v(0.65, 0.025, 0.415),
        d.n(16, 10, 6),
        3,
        DENT,
    );
}

// Wing back, welt and rolled arms.
fn wing(m: &mut Mesh, d: &Rig, s: f32) {
    let rows = [
        (0.38, 0.53, 0.122, 0.373),
        (0.46, 0.55, 0.145, 0.42),
        (0.77, 0.55, 0.136, 0.413),
        (0.91, 0.559, 0.136, 0.441),
        (1.051, 0.567, 0.167, 0.465),
        (1.113, 0.55, 0.136, 0.411),
        (1.158, 0.53, 0.101, 0.329),
    ];
    let n = d.n(24, 16, 8);
    panel(
        m,
        n,
        6,
        true,
        |i, j| {
            let (y, x, w, dep) = rows[j];
            let (a, b) = (i as f32 * TAU / n as f32).sin_cos();
            v(s * x + w * a, y, 0.036 - dep * b)
        },
        |_, j| if j == 3 { DENT } else { MOSS },
    );
    m.oval(
        v(s * 0.58, 1.012, -0.003),
        v(0.178, 0.126, 0.481),
        rx(-0.084),
        n,
        d.n(10, 6, 3),
        MOSS,
    );
    let seam = |f: f32| {
        let arch = ease((f - 0.66) * 3.);
        let angle = arch * 3.84;
        v(
            s * (0.596 + 0.045 * (1. - arch) + 0.102 * angle.sin()),
            0.406 + 0.575 * f.min(0.66) / 0.66 + 0.089 * (1. - angle.cos()) * 0.5,
            -0.391 - 0.057 * f - 0.023 * arch,
        )
    };
    if !d.far {
        let welt: [_; 22] = std::array::from_fn(|i| (seam(i as f32 / 21.), 0.012));
        cord(m, &welt, 6, |_, _| DENT);
        if d.near {
            for (p, _) in welt {
                bolt(m, p - Vec3::Z * 0.01)
            }
        }
    }
    let profile = [
        (0.764, 0.447, 0.178, 0.23, 0.241),
        (1.03, 0.453, 0.182, 0.207, 0.289),
        (1.246, 0.465, 0.179, 0.188, 0.335),
        (1.404, 0.461, 0.214, 0.175, 0.353),
        (1.654, 0.456, 0.267, 0.172, 0.352),
        (1.817, 0.45, 0.293, 0.183, 0.344),
        (1.941, 0.472, 0.244, 0.206, 0.289),
        (2.004, 0.499, 0.152, 0.231, 0.209),
        (2.021, 0.51, 0.023, 0.243, 0.039),
    ];
    let rail = |a: f32, j: usize| {
        let (y, x, w, z, dep) = profile[j];
        let (sin, cos) = a.sin_cos();
        let rumple = 0.009 * (a * 7. + j as f32 * 1.8).sin();
        v(s * x + (w + rumple) * sin, y, z - (dep + rumple) * cos)
    };
    panel(
        m,
        n,
        8,
        true,
        |i, j| rail(i as f32 * TAU / n as f32, j),
        |_, _| MOSS,
    );
    if !d.far {
        for angle in [1.19, 2.19] {
            let path: [_; 9] = std::array::from_fn(|j| (rail(s * angle, j), 0.013));
            cord(m, &path, 6, |_, _| DENT);
            if d.near {
                for pair in path.windows(2) {
                    let a = pair[0].0;
                    let b = pair[1].0;
                    let count = (a.distance(b) / 0.036).ceil() as usize;
                    for i in 0..count {
                        bolt(m, a.lerp(b, i as f32 / count as f32) + Vec3::X * s * 0.012)
                    }
                }
            }
        }
    }
}

fn watcher(m: &mut Mesh, d: &Rig, s: f32) {
    let phase = (d.t * 1.77 + s * 0.07).sin();
    let blink = ease((phase - 0.961) / 0.039) * (1. - d.wind);
    let open = (1. - blink) * (1. - d.bite * 0.75) * (1. - 0.7 * d.hurt) * d.life;
    let n = d.n(26, 15, 8);
    let iris =
        0.031 * (2. * ease(((d.t * 2.1).sin() + 0.25) * 2.) - 1.) * (1. - d.wind) - 0.014 * s;
    m.push(
        v(0.438 * s, 1.625, -0.089),
        ry(-0.14 * s) * rz(s * 0.048),
        1.,
    );
    let r = v(0.194, 0.151, 0.168);
    let surface = |x: f32, y: f32| {
        v(
            x,
            y,
            -r.z * (1. - (x / r.x).powi(2) - (y / r.y).powi(2)).max(0.).sqrt(),
        )
    };
    m.ball(
        Vec3::ZERO,
        r,
        n,
        d.n(12, 7, 4),
        Mat::eye(0xb59481, 0.13 * open),
    );
    if d.far {
        m.ball(
            v(iris, 0., -0.162),
            v(0.082, 0.074, 0.014),
            7,
            3,
            Mat::eye(0x3a2924, 0.28 * open),
        );
    } else {
        let pupil = 0.032 + 0.026 * d.wind + 0.007 * (d.t * 3.4 + s * 0.35).sin();
        let rings = [0.001, pupil, pupil + 0.004, 0.073, 0.082];
        panel(
            m,
            n,
            4,
            true,
            |i, j| {
                let a = -(i as f32) * TAU / n as f32;
                let x = iris + rings[j] * a.cos();
                let y = 0.004 + rings[j] * a.sin();
                surface(x, y) - Vec3::Z * (0.011 - 0.0014 * j as f32)
            },
            |i, j| match j {
                1 | 2 => Mat::eye(
                    [0x39352f, 0x584831, 0x464437, 0x3a302b][i % 4],
                    0.17 + 1.28 * d.wind,
                ),
                3 => Mat::skin(0x20191c),
                _ => PIT,
            },
        );
        if d.near {
            for side in [-1., 1.] {
                for i in 0..5 {
                    let h = i as f32 - 2.;
                    let path: [_; 5] = std::array::from_fn(|j| {
                        let x = side * (0.158 - j as f32 * 0.012);
                        let y = h * (0.009 + 0.003 * j as f32)
                            + 0.009 * (j as f32 * 8. + h * 4.5 + side * 1.9).sin();
                        (
                            surface(x, y) - Vec3::Z * 0.001,
                            0.00145 - j as f32 * 0.00033,
                        )
                    });
                    cord(m, &path, 3, |_, _| Mat::flesh(0x7c3030));
                }
            }
        }
    }
    for (x, y, r) in [(-0.017, 0.018, 0.011), (0.018, 0.008, 0.004)] {
        m.ball(
            surface(iris + x, y) - Vec3::Z * 0.014,
            Vec3::splat(r),
            d.n(7, 5, 4),
            3,
            Mat::eye(0xd9f5ff, 2.93 * open),
        );
    }
    // The lid margin, waterline, tarsal plate and upholstery move as one sheet.
    for h in [-1., 1.] {
        let count = d.n(12, 8, 4);
        let section = |u: f32, j: usize| {
            let bow = 1. - u * u;
            let amount = if h > 0. {
                0.055 + 0.062 * d.wind
            } else {
                0.071 + 0.04 * d.wind
            };
            let along = j as f32 / 12.;
            let y0 = bow * (amount * open - 0.003) + 0.008 * (u * 3.9 + s * 1.7).cos() * bow * open;
            let y1 = (0.125 + 0.217 * bow) * (if h > 0. { 1. } else { 0.91 });
            let y = h * (y0 + (y1 - y0) * along);
            let x = u * (0.194 + 0.043 * along);
            let z = surface(x, y).z.min(-0.067 - 0.055 * bow + 0.064 * along);
            let bias = [
                0.026, 0.036, 0.03, 0.012, 0.033, 0.046, 0.018, 0.046, 0.008, 0.036, 0., -0.031,
                -0.098,
            ][j];
            let wiggle = 0.009 * (u * 11. + j as f32 * 0.6).sin() * ease(along * 4.);
            v(
                x,
                y + wiggle,
                z - bias + (0.002 + along * 0.015) * (u * 22. + j as f32 * 0.71).cos(),
            )
        };
        panel(
            m,
            n,
            count,
            false,
            |i, j| section(h * (2. * i as f32 / n as f32 - 1.), j * 12 / count),
            |_, j| match j * 12 / count {
                0 => LIP,
                1 => Mat::flesh(0xad7363),
                2 => SHADOW,
                3 | 6 | 8 => DENT,
                4 => PIPE,
                _ => MOSS,
            },
        );
        if d.near {
            for j in [1, 3, 6, 8] {
                let line: [_; 19] = std::array::from_fn(|i| {
                    (section(i as f32 / 9. - 1., j) - Vec3::Z * 0.001, 0.003)
                });
                cord(m, &line, 4, |_, _| {
                    if j == 1 {
                        Mat::eye(0xce9a88, 0.12)
                    } else {
                        DENT
                    }
                });
            }
        }
    }
    m.pop();
}

fn bridge(m: &mut Mesh, d: &Rig) {
    let n = d.n(24, 14, 7);
    m.ball(
        v(0., 1.355, 0.245),
        v(0.589, 0.684, 0.242),
        n,
        d.n(15, 8, 4),
        DENT,
    );
    m.ball(
        v(0., 1.895, 0.026),
        v(0.216, 0.119, 0.149),
        n,
        d.n(9, 5, 3),
        Mat::flesh(0x946957),
    );
    for s in [-1., 1.] {
        let p = v(0.084 * s, 1.882, -0.109);
        let swell = 0.007 * (d.t * 2.4).sin() * d.life + 0.016 * d.wind;
        m.oval(
            p,
            v(0.058 + swell, 0.036 + swell, 0.022),
            rz(-0.47 * s),
            d.n(14, 8, 5),
            d.n(6, 4, 2),
            PIT,
        );
        if !d.far {
            let fold: [_; 11] = std::array::from_fn(|j| {
                let a = j as f32 * TAU / 10.;
                let x = (0.066 + swell) * a.cos();
                let y = (0.047 + swell) * a.sin();
                (
                    p + rz(-0.47 * s) * v(x, y, 0.012 * s * a.cos() - 0.008),
                    0.011 + 0.004 * a.sin(),
                )
            });
            cord(m, &fold, 6, |_, _| Mat::flesh(0x925f51));
            for k in 0..4 {
                let f = k as f32;
                let ridge: [_; 8] = std::array::from_fn(|i| {
                    let u = i as f32 / 7.;
                    (
                        v(
                            s * (0.127 + 0.299 * u + 0.017 * f),
                            1.72 + 0.189 * u + 0.019 * f + 0.015 * (u * 5.).sin(),
                            -0.011 - 0.11 * (u * 2.64).sin(),
                        ),
                        0.006 + 0.024 * (u * 3.13).sin(),
                    )
                });
                cord(m, &ridge, 6, |_, _| if k % 2 == 0 { DENT } else { MOSS });
            }
        }
    }
}

// Sculpt the temples, sagging cheeks and long chin around the eye line.
fn face(m: &mut Mesh, d: &Rig, brother: bool) {
    let n = if brother {
        d.n(18, 12, 6)
    } else {
        d.n(30, 18, 6)
    };
    let age = Mat::eye(0xc59d88, 0.11);
    let start = m.vertices.len();
    let gasp = if brother {
        0.
    } else {
        0.018 + 0.009 * d.wind + 0.004 * d.life * (d.t * 2.4).sin()
    };
    if d.far {
        m.ball(Vec3::ZERO, v(0.103, 0.146, 0.122), 6, 4, age);
        m.ball(v(0., -0.054, -0.114), v(0.03, 0.032, 0.012), 5, 2, PIT);
        return;
    }
    let skull = [
        (-0.118 - gasp, 0.023, -0.092, 0.019),
        (-0.109 - gasp, 0.045, -0.061, 0.057),
        (-0.095 - gasp, 0.054, -0.035, 0.084),
        (-0.077 - gasp, 0.071, -0.012, 0.113),
        (-0.063, 0.076, 0., 0.118),
        (-0.046, 0.079, 0.002, 0.121),
        (-0.031, 0.091, 0.004, 0.123),
        (-0.013, 0.104, 0.008, 0.129),
        (0.007, 0.101, 0.011, 0.119),
        (0.026, 0.097, 0.01, 0.126),
        (0.041, 0.099, 0.007, 0.133),
        (0.059, 0.103, 0.009, 0.131),
        (0.096, 0.096, 0.014, 0.115),
        (0.118, 0.078, 0.016, 0.093),
        (0.136, 0.054, 0.019, 0.059),
        (0.144, 0.009, 0.019, 0.011),
    ];
    panel(
        m,
        n,
        skull.len() - 1,
        true,
        |i, j| {
            let (a, b) = (i as f32 * TAU / n as f32).sin_cos();
            let (y, w, z, dep) = skull[j];
            let hollows =
                (a.abs() * 5.8).sin().min(0.) * 0.013 * if (3..=6).contains(&j) { 1. } else { 0. };
            v(w * a, y, z - b * dep + hollows * b)
        },
        |i, j| {
            if (7..=8).contains(&j) && i.min(n - i - 1) < n / 7 {
                SHADOW
            } else {
                age
            }
        },
    );
    m.oval(
        v(0., -0.004, -0.124),
        v(0.014, 0.047, 0.023),
        rx(0.42),
        10,
        6,
        OLD,
    );
    m.ball(v(0., -0.029, -0.148), v(0.019, 0.015, 0.021), 10, 5, age);
    let lip = v(0., -0.066 - gasp * 0.45, -0.123);
    for (dz, r, mat) in [(0., 0.033, SHADOW), (-0.003, 0.025, PIT)] {
        m.ball(lip + Vec3::Z * dz, v(r, r * 0.63 + gasp, 0.012), 12, 5, mat);
    }
    m.ball(
        lip - v(0., 0.013 + gasp, -0.001),
        v(0.023, 0.005, 0.012),
        9,
        4,
        OLD,
    );
    for s in [-1., 1.] {
        m.oval(
            v(0.101 * s, -0.019, -0.003),
            v(0.019, 0.033, 0.014),
            rz(-s * 0.23),
            8,
            5,
            OLD,
        );
        m.ball(
            v(0.109 * s, -0.015, -0.013),
            v(0.009, 0.021, 0.006),
            6,
            4,
            SHADOW,
        );
        m.oval(
            v(0.015 * s, -0.035, -0.152),
            v(0.006, 0.004, 0.005),
            rz(-s * 0.44),
            6,
            3,
            PIT,
        );
        let eye = v(s * 0.045, 0.009, -0.1);
        m.oval(eye, v(0.034, 0.023, 0.015), rz(s * 0.18), 10, 5, LIP);
        let awake = if brother {
            d.life
        } else {
            d.wind * (1. - d.bite)
        };
        let e = eye - Vec3::Z * 0.011;
        m.ball(
            e,
            v(0.022, 0.002 + 0.014 * awake, 0.01),
            9,
            5,
            Mat::eye(0xf5dabe, 0.58 * awake),
        );
        m.ball(
            e - v(0.002 * s, 0., 0.009),
            v(0.01, 0.002 + 0.011 * awake, 0.004),
            8,
            4,
            PIT,
        );
        let lid = eye + v(0., 0.009 * awake + 0.005, -0.015);
        m.oval(
            lid,
            v(0.029, 0.01 - 0.005 * awake, 0.008),
            rz(-s * 0.19),
            9,
            4,
            OLD,
        );
        if d.near {
            let line = |m: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, r: f32, mat: Mat| {
                cord(m, &[(a, r * 0.45), (b, r), (c, 0.)], 5, |_, _| mat)
            };
            line(
                m,
                v(s * 0.011, 0.03, -0.124),
                v(s * 0.04, 0.034, -0.117),
                v(s * 0.082, 0.02, -0.076),
                0.013,
                OLD,
            );
            line(
                m,
                eye + v(-s * 0.025, -0.009, -0.014),
                eye + v(0., -0.016, -0.013),
                eye + v(s * 0.033, 0., 0.015),
                0.005,
                OLD,
            );
            line(
                m,
                v(s * 0.021, -0.031, -0.129),
                v(s * 0.042, -0.058, -0.106),
                v(s * 0.048, -0.101, -0.088),
                0.005,
                SHADOW,
            );
            line(
                m,
                v(s * 0.029, -0.029, -0.126),
                v(s * 0.047, -0.056, -0.104),
                v(s * 0.055, -0.092, -0.083),
                0.006,
                OLD,
            );
            for j in 0..3 {
                let y = 0.054 + j as f32 * 0.011;
                let dz = j as f32 * 0.004;
                line(
                    m,
                    v(0., y, -0.125 + dz),
                    v(s * 0.039, y + 0.003, -0.114 + dz),
                    v(s * 0.073, y, -0.077 + dz),
                    0.0018,
                    SHADOW,
                );
            }
        }
        let count = if brother { d.n(9, 4, 0) } else { d.n(18, 7, 0) };
        for i in 0..count {
            let k = i as f32;
            let u = k / count as f32;
            let mut path = [(Vec3::ZERO, 0.); 7];
            for (j, pt) in path.iter_mut().enumerate() {
                let f = j as f32 / 6.;
                let wave = 0.014 * (k * 6.91 + f * 10. + d.t * 2.).sin();
                let x = 0.075 + 0.021 * u + 0.105 * f * (0.63 + 0.27 * (k * 8.).cos()) + wave * f;
                let y = 0.101 - 0.091 * u - f * f * (0.147 + 0.074 * u)
                    + 0.012 * (k + f * 14.).cos()
                    + d.wind * 0.072 * f;
                let z = 0.043 - 0.094 * u + 0.054 * f + wave;
                *pt = (v(s * x, y, z), (1. - f) * (0.007 + 0.004 * (k * 9.).sin()));
            }
            cord(m, &path, 4, |_, _| {
                Mat::cloth([0x857772, 0x675858, 0xb2a9a0, 0x4b4241][i % 4])
            });
        }
    }
    m.head_surface(start);
}

// Fingers hang off the front roll. The left ring is still on.
fn fingers(m: &mut Mesh, d: &Rig, s: f32) {
    m.oval(
        v(0., -0.06, -0.022),
        v(0.055, 0.085, 0.028),
        rx(0.37),
        d.n(12, 8, 5),
        d.n(6, 4, 3),
        OLD,
    );
    if d.far {
        return;
    }
    for i in 0..5 {
        let k = i as f32;
        let x = (k - 1.5) * s * 0.024;
        let f = (d.t * 4. + s * 0.46 - k * 0.73).sin();
        let curl = 0.012 * f * d.life + 0.028 * d.bite - 0.043 * d.wind;
        let len = [0.071, 0.09, 0.082, 0.062, 0.052][i];
        let a = v(x, -0.105, -0.038);
        let b = a + v(0.002 * s, -len * 0.47, -0.004 + curl * 0.36);
        let c = a + v(-s * 0.002, -len * 0.83, 0.008 + curl);
        let tip = c + v(-0.001 * s, -0.014, 0.015 + curl * 0.24);
        let path = if i == 4 {
            [
                (v(-s * 0.031, -0.032, -0.022), 0.021),
                (v(-s * 0.061, -0.074, -0.023), 0.018),
                (v(-s * 0.068, -0.107, -0.011 + curl), 0.014),
                (v(-s * 0.062, -0.128, 0.012 + curl), 0.011),
                (v(-s * 0.058, -0.134, 0.02 + curl), 0.),
            ]
        } else {
            [
                (a, 0.014),
                (b, 0.013),
                (c, 0.011),
                (tip, 0.009),
                (tip + v(0., -0.003, 0.009), 0.),
            ]
        };
        cord(m, &path, d.n(8, 5, 4), |j, _| {
            if j == 3 { Mat::flesh(0xae8072) } else { OLD }
        });
        if i == 2 && s > 0. {
            m.tube(a.lerp(b, 0.36), a.lerp(b, 0.53), 0.016, 0.016, 10, STUD);
        }
        if d.near && i != 4 {
            m.oval(
                c + v(0., -0.008, -0.008),
                v(0.007, 0.011, 0.002),
                rx(-0.48),
                6,
                3,
                Mat::skin(0xdbc0a5),
            );
            cord(
                m,
                &[
                    (v(x * 0.28, -0.027, -0.04), 0.001),
                    (v(x * 0.7, -0.068, -0.052), 0.003),
                    (a - Vec3::Z * 0.011, 0.),
                ],
                4,
                |_, _| Mat::flesh(0xdfba9d),
            );
        }
    }
}

fn passenger(m: &mut Mesh, d: &Rig) {
    let lift = 0.013 * (d.t * 2.4).sin() * d.life + 0.054 * d.wind - 0.045 * d.bite;
    let lean = 0.042 * d.wind - 0.067 * d.bite;
    let n = d.n(48, 24, 8);
    let chest = v(0., 1.24 + lift, -0.093 + lean);
    suit(
        m,
        &[
            (v(0., 0.798, -0.168), 0.27),
            (v(0., 0.913, -0.135), 0.33),
            (v(0., 0.999, -0.116), 0.264),
            (chest - v(0., 0.157, 0.), 0.282),
            (chest, 0.332),
            (chest + Vec3::Y * 0.063, 0.29),
            (chest + Vec3::Y * 0.114, 0.196),
            (chest + Vec3::Y * 0.126, 0.058),
        ],
        n,
        0.682,
    );
    let throat = chest + v(0., 0.079, -0.08);
    let head = v(
        0.021 * d.sway,
        1.572 + lift - 0.03 * d.recoil,
        -0.232 + lean - 0.033 * d.recoil,
    );
    cord(
        m,
        &[
            (throat, 0.088),
            (head + v(0., -0.088, 0.013), 0.063),
            (head, 0.07),
        ],
        d.n(14, 10, 6),
        |_, i| if i % 4 == 0 { SHADOW } else { OLD },
    );
    let tilt = rz(0.139 + 0.081 * d.sway + 0.276 * d.hurt - 0.224 * d.wind)
        * ry(0.084 * d.sway)
        * rx(0.372 + 0.112 * d.wind - 0.563 * d.bite - 0.244 * d.recoil);
    if !d.far {
        for s in [-1., 1.] {
            cord(
                m,
                &[
                    (throat + v(s * 0.026, 0., -0.075), 0.012),
                    (head + v(s * 0.047, -0.112, -0.044), 0.008),
                    (head + v(s * 0.081, -0.016, -0.023), 0.),
                ],
                6,
                |_, _| OLD,
            );
        }
    }
    m.push(head, tilt, 1.);
    face(m, d, false);
    m.pop();
    m.tri(
        chest + v(-0.102, 0.122, -0.231),
        chest + v(0.102, 0.122, -0.231),
        chest + v(0., -0.117, -0.29),
        Mat::cloth(0xe6cdb3),
    );
    m.oval(
        chest + v(0., 0.029, -0.269),
        v(0.032, 0.087, 0.034),
        rx(0.45),
        8,
        4,
        WOOL,
    );
    m.oval(
        chest + v(0., 0.084, -0.262),
        v(0.037, 0.026, 0.037),
        rx(0.38),
        8,
        4,
        Mat::cloth(0x42303b),
    );
    for s in [-1., 1.] {
        if !d.far {
            m.tri(
                chest + v(s * 0.013, 0.102, -0.261),
                chest + v(s * 0.091, 0.144, -0.227),
                chest + v(s * 0.068, 0.049, -0.276),
                Mat::cloth(0xb7a798),
            );
            let lapel = |u: f32, f: f32| {
                chest
                    + v(
                        s * (0.089 + (0.07 + 0.047 * (4. * f).sin()) * (1. - u)) * (1. - f * f)
                            - s * 0.026 * f,
                        0.142 - 0.32 * f - 0.043 * (1. - u),
                        -0.237 - 0.067 * (f * 2.17).sin() + 0.081 * (1. - u),
                    )
            };
            panel(
                m,
                3,
                9,
                false,
                |i, j| {
                    lapel(
                        if s > 0. {
                            i as f32 / 3.
                        } else {
                            1. - i as f32 / 3.
                        },
                        j as f32 / 9.,
                    )
                },
                |i, _| if i == 1 { WINE } else { Mat::cloth(0x431a29) },
            );
            let piping: [_; 10] = std::array::from_fn(|i| (lapel(1., i as f32 / 9.), 0.004));
            cord(m, &piping, 4, |_, _| STRIPE);
        }
        let shoulder = chest + v(s * 0.262, 0.002, 0.);
        let elbow = v(s * 0.499, 1.189 + lift * 0.36, -0.111);
        let hand = v(
            s * 0.487,
            1.17 + 0.076 * d.wind + lift * 0.37,
            -0.498 - 0.036 * d.bite,
        );
        suit(
            m,
            &[
                (shoulder - Vec3::X * s * 0.058, 0.097),
                (shoulder, 0.125),
                (shoulder.lerp(elbow, 0.53) + v(0., 0., -0.017), 0.119),
                (elbow, 0.137),
                (elbow.lerp(hand, 0.32), 0.115),
                (elbow.lerp(hand, 0.71), 0.123),
                (elbow.lerp(hand, 0.8), 0.129),
                (elbow.lerp(hand, 0.89), 0.106),
                (hand, 0.088),
            ],
            d.n(30, 18, 6),
            0.88,
        );
        m.ball(hand, v(0.086, 0.077, 0.019), d.n(12, 8, 5), 4, WOOL);
        m.ball(
            hand - Vec3::Z * 0.013,
            v(0.057, 0.052, 0.017),
            d.n(10, 6, 4),
            3,
            Mat::cloth(0xd6bc9e),
        );
        m.push(
            hand - Vec3::Z * 0.019,
            rz(-0.083 * s) * rx(0.062 * d.sway + 0.38 * d.wind - 0.282 * d.recoil),
            1.,
        );
        fingers(m, d, s);
        m.pop();

        let toe = v(
            0.146 * s + 0.029 * d.sway,
            0.103 + 0.029 * d.wind + 0.142 * d.bite + 0.014 * d.hurt,
            -0.704 + 0.047 * d.sway * s - 0.084 * d.wind,
        );
        let knee = v(s * 0.199, 0.884 + 0.039 * d.wind, -0.564);
        let shin = knee.lerp(toe, 0.66);
        suit(
            m,
            &[
                (v(s * 0.159, 0.91, -0.138), 0.127),
                (v(s * 0.181, 0.928, -0.332), 0.151),
                (knee + v(0., 0.039, 0.107), 0.146),
                (knee + v(0., 0.021, 0.033), 0.142),
                (knee, 0.142),
                (knee - Vec3::Y * 0.086, 0.14),
                (knee.lerp(toe, 0.29), 0.129),
                (shin, 0.101),
                (toe + v(0., 0.211, 0.025), 0.092),
                (toe + v(0., 0.154, 0.012), 0.097),
            ],
            d.n(36, 18, 6),
            0.985,
        );
        m.ball(
            toe + Vec3::Y * 0.118,
            v(0.077, 0.139, 0.076),
            d.n(12, 8, 5),
            4,
            WOOL,
        );
        m.push(toe, ry(-s * 0.103), 1.);
        m.ball(
            v(0., -0.017, -0.066),
            v(0.106, 0.061, 0.193),
            d.n(16, 10, 6),
            d.n(7, 5, 3),
            Mat::cloth(0x4a4046),
        );
        m.ball(
            v(0., -0.047, -0.066),
            v(0.109, 0.028, 0.191),
            d.n(16, 10, 6),
            3,
            Mat::skin(0x211a22),
        );
        if !d.far {
            m.oval(
                v(0., 0.022, -0.067),
                v(0.096, 0.062, 0.107),
                rx(-0.31),
                10,
                6,
                Mat::cloth(0x50494b),
            );
        }
        m.pop();
    }
    if !d.far {
        let waist = v(0., 1.012, -0.356);
        for s in [-1., 1.] {
            cord(
                m,
                &[
                    (waist, 0.034),
                    (waist + v(s * 0.151, 0.032, 0.039), 0.035),
                    (waist + v(s * 0.232, 0., 0.099), 0.033),
                    (waist + v(s * 0.25, -0.027, 0.173), 0.035),
                ],
                10,
                |_, i| stripe(i),
            );
            cord(
                m,
                &[
                    (waist, 0.025),
                    (waist + v(s * 0.038, -0.057, -0.096), 0.032),
                    (waist + v(s * 0.04, -0.068, -0.217), 0.029),
                    (waist + v(s * 0.026, -0.172, -0.279), 0.029),
                    (waist + v(s * 0.021, -0.218 - 0.037 * s, -0.315), 0.025),
                ],
                10,
                |_, i| stripe(i),
            );
        }
        m.ball(waist, v(0.059, 0.044, 0.049), 10, 6, WINE);
    }
}

// The back panel has pulled loose along an oval tear. The second occupant holds
// the wings apart, a finger pressed to his lips among the exposed coil springs.
fn torn_back(m: &mut Mesh, d: &Rig) {
    if d.far {
        return;
    }
    m.push(v(0., 0., 0.458), ry(TAU * 0.5), 1.);
    let n = d.n(48, 24, 8);
    let rim = |u: f32, j: usize| {
        let (a, b) = u.sin_cos();
        let fray = (u * 16. + 1.2).cos() * 0.017 + (u * 7.).sin() * 0.018;
        let w = [0.367, 0.396, 0.438, 0.452, 0.47, 0.62][j];
        let h = [0.711, 0.732, 0.754, 0.73, 0.748, 0.797][j];
        let depth = [-0.096, -0.129, -0.136, -0.152, -0.139, -0.006][j];
        let power = if j == 5 { 0.44 } else { 0.81 };
        let lip = if j == 3 || j == 4 { fray } else { 0.002 };
        v(
            (w + lip - 0.062 * b) * a.signum() * a.abs().powf(power),
            1.171 + (h + lip) * b.signum() * b.abs().powf(power),
            depth + lip,
        )
    };
    panel(
        m,
        n,
        5,
        true,
        |i, j| rim(i as f32 * TAU / n as f32, j),
        |i, j| match j {
            0 => Mat::skin(0x4b2624),
            1 => Mat::skin(0x986344),
            2 if i % 3 == 0 => PIPE,
            2 => DENT,
            _ => MOSS,
        },
    );
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let b = (i + 1) as f32 * TAU / n as f32;
        m.tri(rim(a, 0), rim(b, 0), v(0., 1.18, -0.067), PIT);
        if d.near {
            let root = rim(a, 3);
            let tip = root
                + v(
                    0.033 * (a * 9.).cos(),
                    -0.049 - 0.051 * (a * 17.).sin(),
                    -0.017 - 0.018 * (d.t * 3. + a * 8.).sin(),
                );
            m.tri(
                root,
                rim(a + 0.056, 3),
                tip,
                if i % 3 == 0 { PIPE } else { DENT },
            );
            taper(m, tip, tip + v(-0.012, -0.047, 0.016), 0.002, 0., PIPE);
        }
    }
    for s in [-1., 1.] {
        let rise = 0.02 * (2.4 * d.t + s).sin() * d.life + 0.068 * d.wind;
        let knee = v(s * 0.173, 0.975 + s * 0.181 + rise, -0.205);
        suit(
            m,
            &[
                (v(s * 0.11, 0.556, -0.091), 0.08),
                (knee.lerp(v(s * 0.209, 0.636, -0.147), 0.53), 0.109),
                (knee, 0.106),
                (knee + v(-s * 0.034, 0.07, 0.041), 0.109),
                (knee + v(-s * 0.118, 0.022, 0.113), 0.102),
            ],
            d.n(24, 12, 6),
            0.79,
        );
        let rows = d.n(94, 36, 12);
        let spring = |x: f32| {
            let u = x / rows as f32;
            let a = u * TAU * (if d.near { 10. } else { 6. });
            let offset = 0.046 + 0.019 * (u * 37.).sin();
            v(
                s * (0.269 + 0.064 * (u * TAU * 0.5).sin() - 0.069 * u + offset * a.sin()),
                0.566 + 1.103 * u + 0.015 * (d.t * 7. + a * 0.32).sin() * d.wind,
                -0.163 + offset * a.cos(),
            )
        };
        let coil: [_; 95] = std::array::from_fn(|i| (spring(i as f32), 0.004));
        cord(m, &coil[..=rows], 4, |_, _| Mat::metal(0xa17b5e));
        m.oval(
            v(s * 0.108, 0.554, -0.106),
            v(0.107, 0.094, 0.115),
            ry(0.55 * s),
            10,
            4,
            WOOL,
        );
        let reach = 0.032 * d.wind + 0.014 * d.sway * s;
        for i in 0..4 {
            let h = 1.791 - i as f32 * 0.063;
            let f = 0.015 * (i as f32 * 1.75).cos();
            cord(
                m,
                &[
                    (v(s * 0.516, h - 0.125, 0.11), 0.038),
                    (v(s * 0.645, h - 0.078, 0.013), 0.033),
                    (v(s * 0.741, h - 0.014, 0.03), 0.027),
                    (v(s * 0.751, h, 0.135), 0.024),
                    (v(s * (0.731 - f - reach), h - 0.011, 0.199 + reach), 0.017),
                    (v(s * (0.709 - f - reach), h - 0.019, 0.217 + reach), 0.),
                ],
                d.n(7, 5, 3),
                |j, _| if j == 1 { SHADOW } else { OLD },
            );
        }
    }
    m.oval(
        v(0., 1.054, -0.069),
        v(0.249, 0.455, 0.128),
        Quat::IDENTITY,
        10,
        6,
        WOOL,
    );
    suit(
        m,
        &[
            (v(0., 0.556, -0.078), 0.128),
            (v(0., 0.692, -0.097), 0.183),
            (v(0., 0.959, -0.064), 0.204),
            (v(0., 1.29, -0.074), 0.248),
            (v(0., 1.364, -0.074), 0.225),
            (v(0., 1.43, -0.076), 0.098),
        ],
        24,
        0.61,
    );
    let face_at = v(
        0.012 * d.sway,
        1.545 + 0.011 * (d.t * 2.4).sin(),
        -0.117 - 0.051 * d.wind,
    );
    m.push(face_at, ry(0.084 * d.sway), 0.938);
    face(m, d, true);
    m.pop();
    let hush = face_at - v(0., 0.071, 0.143);
    let hand = hush + v(0.025, -0.153, -0.016);
    let elbow = v(-0.189, 1.042, -0.169);
    suit(
        m,
        &[
            (v(-0.182, 1.369, -0.086), 0.073),
            (elbow, 0.081),
            (elbow.lerp(hand, 0.28), 0.073),
            (elbow.lerp(hand, 0.76), 0.052),
        ],
        18,
        1.,
    );
    m.ball(hand, v(0.049, 0.068, 0.031), 9, 5, OLD);
    cord(
        m,
        &[
            (elbow.lerp(hand, 0.64), 0.036),
            (hand, 0.041),
            (hand + v(-0.02, 0.054, -0.006), 0.018),
            (hush - Vec3::Y * 0.041, 0.013),
            (hush, 0.012),
            (hush + Vec3::Y * 0.011, 0.),
        ],
        8,
        |_, _| OLD,
    );
    for i in 0..3 {
        let a = hand + v(0.053, 0.05 - 0.03 * i as f32, 0.);
        cord(
            m,
            &[
                (a, 0.014),
                (a + v(-0.034, 0.007, -0.036), 0.014),
                (a + v(-0.063, 0.012, -0.041), 0.011),
                (a + v(-0.072, 0.004, -0.028), 0.),
            ],
            6,
            |_, _| OLD,
        );
    }
    m.pop();
}

fn feet(m: &mut Mesh, d: &Rig, p: &Pose, base: Vec3, rotation: Quat) {
    let walk = p.speed * d.life;
    let travel = p.travel.with_y(0.).normalize_or(Vec3::NEG_Z);
    for s in [-1., 1.] {
        for end in [-1., 1.] {
            let step = crate::gait::step(
                2. * p.stride + 0.204 * end,
                -s * end,
                p.span.max(1.24) * 0.5,
            );
            let hip = base + rotation * v(s * 0.556, 0.356, 0.356 * end);
            let foot = v(0.579 * s, 0., 0.391 * end)
                + travel * step.along * walk
                + Vec3::Y * step.lift * walk * 0.68;
            let heel = foot + Vec3::Y * 0.093;
            let arc = heel.lerp(hip, 0.4) + v(-0.018 * s, 0., -end * 0.027);
            cord(
                m,
                &[
                    (heel, 0.055),
                    (arc, 0.053),
                    (hip.lerp(arc, 0.36), 0.069),
                    (hip, 0.098),
                ],
                d.n(12, 7, 4),
                |_, i| {
                    if i % 4 == 0 {
                        SHADOW
                    } else {
                        Mat::flesh(0x996855)
                    }
                },
            );
            if !d.far {
                m.ball(
                    hip - Vec3::Y * 0.029,
                    v(0.094, 0.044, 0.093),
                    d.n(12, 8, 5),
                    4,
                    Mat::skin(0x462626),
                );
            }
            m.push(
                foot,
                ry(end * s * 0.311 + if end > 0. { TAU * 0.5 } else { 0. }),
                1.,
            );
            m.oval(
                v(0., 0.068, -0.051),
                v(0.092, 0.066, 0.168),
                rx(0.17),
                d.n(14, 8, 6),
                d.n(6, 4, 3),
                Mat::flesh(0xb67e68),
            );
            if !d.far {
                for i in 0..5 {
                    let k = i as f32;
                    let x = s * (-0.068 + 0.034 * k);
                    let nail = v(
                        x * 1.21,
                        0.025 + 0.008 * (4. - k) * d.wind,
                        -0.244 + 0.015 * k + 0.005 * (k * 2.).cos(),
                    );
                    let root = v(x, 0.057, -0.106);
                    let tip = nail + v(0., -0.008, -0.019);
                    let knuckle = nail.lerp(root, 0.45) + Vec3::Y * 0.011;
                    let width = 0.025 - 0.0025 * k;
                    cord(
                        m,
                        &[
                            (root, width),
                            (knuckle, width),
                            (nail, width * 0.86),
                            (tip, 0.),
                        ],
                        d.n(8, 5, 4),
                        |_, _| OLD,
                    );
                    if d.near {
                        m.oval(
                            nail + v(0., width * 0.7, -0.006),
                            v(width * 0.63, 0.004, width * 0.72),
                            rx(-0.51),
                            6,
                            3,
                            Mat::skin(0xd5b295),
                        );
                        cord(
                            m,
                            &[
                                (knuckle, 0.003),
                                (v(x, 0.094, -0.117), 0.006),
                                (v(0.34 * x, 0.139, -0.024), 0.),
                            ],
                            4,
                            |_, _| OLD,
                        );
                    }
                }
            }
            m.pop();
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let fall = ease(p.dead);
    let life = 1. - fall;
    let t = afterlife::time(p) + (p.id % 227) as f32 * 1.275;
    let pulse = |start: f32, peak: f32, release: f32| {
        ease((p.attack - start) / (peak - start))
            * (1. - ease((p.attack - peak) / (release - peak)))
            * life
    };
    let wind = pulse(0.035, 0.589, 0.695);
    let bite = pulse(0.594, 0.7, 0.861);
    let recoil = pulse(0.699, 0.786, 1.);
    let walk = p.speed * life;
    let d = Rig {
        near: p.distance < 8.5,
        far: p.distance > 21.,
        t,
        wind,
        bite,
        recoil,
        hurt: p.hurt * life,
        life,
        sway: life * (t * 1.42).sin() + 0.49 * (2. * p.stride + 0.7).sin() * walk,
    };
    let start = m.vertices.len();
    m.push(p.pos, ry(-p.yaw), 1.);
    let roll = 0.034 * walk * (2. * p.stride).sin() + 0.061 * d.hurt;
    let pitch = 0.046 * wind - 0.059 * bite + 0.02 * recoil;
    let rot = rz(roll) * rx(pitch);
    let base = v(
        0.,
        0.012 * walk * (4. * p.stride).sin() + 0.034 * wind - 0.084 * bite
            + 0.015 * recoil
            + 0.006 * life * (2.4 * t).sin(),
        0.047 * d.hurt - 0.059 * bite,
    );
    feet(m, &d, p, base, rot);
    m.push(base, rot, 1.);
    let begin = m.vertices.len();
    seat(m, &d);
    bridge(m, &d);
    for s in [-1., 1.] {
        wing(m, &d, s);
        watcher(m, &d, s);
    }
    torn_back(m, &d);
    m.head_surface(begin);
    passenger(m, &d);
    m.pop();
    m.pop();
    // The chair tips onto its side after its feet fold under it. Rotate about
    // the outer rail, settling the upholstery without driving it into the floor.
    if fall > 0. {
        let spin = ry(-p.yaw) * rz(1.548 * fall) * ry(p.yaw);
        let pivot = ry(-p.yaw) * v(-0.751, 0., 0.);
        for vertex in &mut m.vertices[start..] {
            let mut local = Vec3::from_array(vertex.pos) - p.pos;
            local.y *= 1. - 0.257 * fall;
            local = pivot + spin * (local - pivot);
            local.y *= 1. - 0.43 * fall;
            vertex.pos = (p.pos + local).to_array();
            let n = spin * Vec3::from_array(vertex.normal);
            vertex.normal = (n * v(1., 1. + 0.74 * fall, 1.))
                .normalize_or(Vec3::Y)
                .to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upholstery_budget_and_articulation() {
        let mut m = Mesh::default();
        for (distance, max) in [(2., 38000), (12., 24000), (26., 4000)] {
            for (attack, dead) in [(0., 0.), (0.583, 0.), (0.7, 0.), (0.84, 0.), (0., 1.)] {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        kind: 56,
                        distance,
                        dead,
                        time: 1.71,
                        speed: 0.74,
                        stride: 1.2,
                        span: 2.48,
                        attack,
                        ..Pose::default()
                    },
                );
                let count = m.vertices.len() / 3;
                let low = m
                    .vertices
                    .iter()
                    .map(|pt| pt.pos[1])
                    .fold(f32::INFINITY, f32::min);
                let high = m
                    .vertices
                    .iter()
                    .map(|pt| pt.pos[1])
                    .fold(f32::NEG_INFINITY, f32::max);
                let min_area = m
                    .vertices
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|tri| {
                        let a = Vec3::from_array(tri[0].pos);
                        let b = Vec3::from_array(tri[1].pos);
                        let c = Vec3::from_array(tri[2].pos);
                        (b - a).cross(c - a).length()
                    })
                    .fold(f32::INFINITY, f32::min);
                assert!(min_area > 1e-10);
                assert!((-0.005..0.04).contains(&low));
                assert!(if dead > 0. {
                    high < 1.
                } else {
                    (1.87..2.12).contains(&high)
                });
                assert!(count < max, "{distance}m: {count} triangles");
                assert!(
                    m.vertices
                        .iter()
                        .all(|pt| Vec3::from_array(pt.pos).is_finite()
                            && (0.97..1.03).contains(&Vec3::from_array(pt.normal).length()))
                );
            }
        }
    }

    #[test]
    fn bite_releases_without_a_jump() {
        let mut m = Mesh::default();
        let mut sample = |attack, stride| {
            m.vertices.clear();
            draw(
                &mut m,
                &Pose {
                    kind: 56,
                    time: 3.4,
                    speed: 0.7,
                    span: 2.1,
                    travel: v(0., 0., -1.),
                    attack,
                    stride,
                    distance: 4.,
                    ..Pose::default()
                },
            );
            m.vertices
                .iter()
                .map(|pt| Vec3::from_array(pt.pos))
                .collect::<Vec<_>>()
        };
        let idle = sample(0., 0.);
        let recovery = sample(1., TAU);
        assert_eq!(idle.len(), recovery.len());
        assert!(
            idle.iter()
                .zip(recovery)
                .all(|(a, b)| a.distance(b) < 0.0005)
        );
    }
}
