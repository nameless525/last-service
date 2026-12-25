//! Clean linen. The little passenger in her back holds both corners of the smile.
//! Measurements in millimetres. The two faces share a sculpt and have separate muscles.
use super::lure::cord;
use super::*;

const TEAL: Mat = Mat::cloth(0x577a76);
const PIPING: Mat = Mat::cloth(0x92a69b);
const SHADE: Mat = Mat::cloth(0x304a4b);
const APRON: Mat = Mat::cloth(0xdad8c9);
const STITCH: Mat = Mat::cloth(0xf3eedc);
const SKIN_TONE: Mat = Mat::skin(0xc09787);
const ASH: Mat = Mat::skin(0xa39896);
const CREASE: Mat = Mat::skin(0x75444b);
const HAIRPIN: Mat = Mat::cloth(0x241b1d);
const LEMON: Mat = Mat::metal(0xeac254);
const LATEX: Mat = Mat::skin(0xc39833);
const DARK: Mat = Mat::skin(0x190e19);

struct Rig {
    t: f32,
    life: f32,
    wind: f32,
    pulse: f32,
    pull: f32,
    near: bool,
    far: bool,
    swing: f32,
}

impl Rig {
    fn lod(&self, hi: usize, med: usize, lo: usize) -> usize {
        if self.far {
            lo
        } else if self.near {
            hi
        } else {
            med
        }
    }
}

// Surface normals shared across the rolling three-row window, including closed seams.
fn sheet(
    m: &mut Mesh,
    n: usize,
    h: usize,
    closed: bool,
    point: impl Fn(usize, usize) -> Vec3,
    tint: impl Fn(usize, usize) -> Mat,
) {
    let sample = |j| {
        let mut pts = [Vec3::ZERO; 65];
        for (i, p) in pts[..=n].iter_mut().enumerate() {
            *p = point(i, j);
        }
        if closed {
            pts[n] = pts[0];
        }
        pts
    };
    let mut prev = sample(0);
    let mut now = prev;
    let mut normals = [Vec3::ZERO; 65];
    for j in 0..=h {
        let next = if j == h { now } else { sample(j + 1) };
        let mut row = normals;
        for i in 0..=n {
            let left = if closed && i == 0 {
                n - 1
            } else {
                i.saturating_sub(1)
            };
            let right = if closed && i == n { 1 } else { (i + 1).min(n) };
            let du = now[right] - now[left];
            let dv = next[i] - prev[i];
            row[i] = m.normal(dv.cross(du).normalize_or(Vec3::NEG_Z));
        }
        if j > 0 {
            for i in 0..n {
                let k = i + 1;
                let at = m.vertices.len();
                m.quad(prev[i], now[i], now[k], prev[k], tint(i, j));
                let attrs = [
                    (normals[i], i, j - 1),
                    (row[i], i, j),
                    (row[k], k, j),
                    (normals[i], i, j - 1),
                    (row[k], k, j),
                    (normals[k], k, j - 1),
                ];
                for (pt, (normal, u, w)) in m.vertices[at..].iter_mut().zip(attrs) {
                    pt.normal = normal.to_array();
                    pt.data[2] = u as f32 / n as f32;
                    pt.data[3] = w as f32 / h as f32;
                }
            }
        }
        prev = now;
        now = next;
        normals = row;
    }
}

fn ridge(m: &mut Mesh, path: &[(Vec3, f32)], n: usize, mat: Mat) {
    cord(m, path, n, |_, _| mat)
}

fn soft(x: f32, y: f32) -> f32 {
    (-x * x - y * y).exp()
}

// Height above the eyes, half-width, front plane, back of the skull.
const PROFILE: [(f32, f32, f32, f32); 30] = [
    (-248., 4., 122., -111.),
    (-244., 44., 151., -79.),
    (-229., 77., 173., -13.),
    (-208., 103., 183., 60.),
    (-184., 125., 172., 104.),
    (-164., 138., 164., 127.),
    (-143., 149., 166., 151.),
    (-125., 158., 173., 167.),
    (-108., 166., 176., 178.),
    (-90., 173., 176., 188.),
    (-76., 178., 174., 195.),
    (-66., 180., 172., 198.),
    (-58., 182., 172., 201.),
    (-47., 183., 172., 204.),
    (-32., 183., 171., 206.),
    (-15., 182., 170., 207.),
    (5., 181., 170., 207.),
    (23., 180., 171., 205.),
    (40., 179., 174., 204.),
    (57., 178., 177., 201.),
    (72., 177., 177., 198.),
    (90., 177., 174., 193.),
    (113., 175., 170., 187.),
    (140., 170., 162., 174.),
    (166., 161., 149., 157.),
    (190., 147., 132., 140.),
    (215., 127., 109., 118.),
    (237., 97., 79., 88.),
    (252., 53., 41., 49.),
    (258., 4., 3., 7.),
];

struct Face {
    rear: bool,
    tension: f32,
    gape: f32,
    stare: f32,
}
impl Face {
    fn lip(&self, u: f32, h: f32) -> Vec3 {
        let k = u * u;
        let width = if self.rear {
            108.
        } else {
            111. + 29. * self.tension
        };
        let rise = if self.rear {
            37.
        } else {
            23. + 29. * self.tension
        };
        let gap = if self.rear {
            7. + 10. * self.gape
        } else {
            23. + 9. * self.tension + 11. * self.gape
        };
        v(
            width * u,
            -138. + rise * k + u * 2. + h * gap * (1. - 0.94 * k),
            -188. + (44. + 21. * self.tension) * k + 1.6 * h * h,
        )
    }
    fn sculpt(&self, x: f32, y: f32, z: f32, front: f32) -> Vec3 {
        let a = x.abs();
        let orbit = soft((a - 78.) / 48., (y - 14.) / 36.);
        let brow = soft(
            (a - 64.) / 62.,
            (y - 79. + a * 0.23 - 13. * self.stare) / 17.,
        );
        let cheek = soft((a - 113.) / 40., (y + 51. + 10. * self.tension) / 32.);
        let bridge = soft(x / 22., (y + 8.) / 68.);
        let tip = soft(x / 31., (y + 55.) / 20.);
        let wing = soft((a - 31.) / 18., (y + 63.) / 13.);
        let fold = soft((a - 49. + (y + 61.) * 1.08) / 13., (y + 102.) / 43.);
        let chin = soft(x / 40., (y + 185.) / 12.);
        let d = 27. * orbit - 12. * brow - 24. * cheek - 43. * bridge - 55. * tip - 32. * wing
            + 9. * fold
            + 7. * chin;
        v(x, y, z + d * ease(front * 2.))
    }
    fn skin(&self, x: f32, y: f32) -> Vec3 {
        let j = PROFILE
            .partition_point(|row| row.0 < y)
            .clamp(1, PROFILE.len() - 1);
        let (ya, wa, fa, ba) = PROFILE[j - 1];
        let (yb, wb, fb, bb) = PROFILE[j];
        let s = (y - ya) / (yb - ya);
        let q = x / (wa + (wb - wa) * s);
        let c = (1. - q * q).max(0.).sqrt();
        let b = ba + (bb - ba) * s;
        let f = fa + (fb - fa) * s;
        self.sculpt(x, y, 0.5 * (b - f - (b + f) * c), c)
    }
    fn skull(&self, m: &mut Mesh, d: &Rig) {
        let n = if self.rear {
            d.lod(30, 16, 8)
        } else {
            d.lod(64, 32, 12)
        };
        let h = if d.far {
            10
        } else if self.rear {
            19
        } else {
            29
        };
        let start = m.vertices.len();
        sheet(
            m,
            n,
            h,
            true,
            |i, j| {
                let (y, w, f, b) = PROFILE[j * 29 / h];
                // Concentrate samples on the nose and the pulled skin below the eyes.
                let u = TAU * i as f32 / n as f32;
                let (s, c) = (u - 0.54 * u.sin()).sin_cos();
                self.sculpt(s * w, y, 0.5 * (b - f - (b + f) * c), c)
            },
            |_, _| SKIN_TONE,
        );
        let base = if self.rear {
            v(173., 164., 161.)
        } else {
            v(215., 175., 155.)
        };
        // The tilt is deliberately applied after baking these anatomical shadows.
        let mut colors = [[0u8; 4]; 65];
        for j in 0..=h {
            let (y, w, _, _) = PROFILE[j * 29 / h];
            let prev = colors;
            for (i, col) in colors[..=n].iter_mut().enumerate() {
                let u = TAU * i as f32 / n as f32;
                let (s, c) = (u - 0.54 * u.sin()).sin_cos();
                let x = w * s.abs();
                let mut t = base * (0.76 + 0.24 * c.max(0.));
                if c > 0. {
                    let bag = soft((x - 79.) / 55., (y - 8.) / 43.);
                    let lip = soft(x / 115., (y + 137.) / 36.);
                    let flush = soft((x - 114.) / 43., (y + 52.) / 41.);
                    let blush = soft((x - 16.) / 35., (y + 63.) / 19.);
                    t = t.lerp(v(41., 19., 33.), (1.37 * bag + 0.51 * lip).min(1.));
                    t = t.lerp(v(177., 84., 90.), 0.43 * flush + 0.39 * blush);
                }
                *col = [t.x as u8, t.y as u8, t.z as u8, 255];
            }
            if j > 0 {
                for i in 0..n {
                    let at = start + 6 * ((j - 1) * n + i);
                    let k = i + 1;
                    for (pt, t) in m.vertices[at..at + 6]
                        .iter_mut()
                        .zip([prev[i], colors[i], colors[k], prev[i], colors[k], prev[k]])
                    {
                        pt.rgba = t;
                    }
                }
            }
        }
        for s in [-1., 1.] {
            let nose = v(s * 27., -69., -212.);
            m.oval(
                nose,
                v(13., 7., 6.),
                rz(0.23 * s) * ry(-0.4 * s),
                d.lod(10, 7, 4),
                d.lod(5, 4, 3),
                DARK,
            );
            if d.far {
                continue;
            }
            let ear = v(s * 175., -35., -4.);
            let skin = if self.rear { ASH } else { SKIN_TONE };
            m.oval(ear, v(22., 51., 29.), rx(-0.27), 10, 6, skin);
            m.oval(
                ear + v(s * 14., 3., -9.),
                v(11., 34., 17.),
                rx(-0.28),
                8,
                5,
                CREASE,
            );
            m.oval(
                ear + v(s * 20., -5., -16.),
                v(9., 24., 9.),
                rx(0.43),
                8,
                4,
                skin,
            );
        }
    }

    fn eye(&self, m: &mut Mesh, d: &Rig, s: f32) {
        let n = if self.rear {
            d.lod(10, 7, 4)
        } else {
            d.lod(18, 10, 6)
        };
        let blink = ease(
            ((d.t * 2.27 + 1.3 + s * 0.029 + if self.rear { 2. } else { 0. }).cos() - 0.983)
                / 0.017,
        ) * (1. - self.stare);
        let open = (if self.rear {
            12.
        } else {
            18. + 7. * self.stare
        }) * (1. - 0.94 * blink);
        let eye = |u: f32, h: f32| {
            let arc = (1.01 - u * u).sqrt();
            let y = h * arc * open;
            v(
                s * (78. + u * 40.),
                14. + s * 2.5 - 4. * u + y,
                -172. + 19. * u + 24. * u * u + 0.024 * y * y,
            )
        };
        let white = Mat::eye(if self.rear { 0xa09085 } else { 0xf8e5d9 }, 0.22 * d.life);
        let iris = Mat::eye(if self.rear { 0x301d23 } else { 0x63878a }, 0.19 * d.life);
        let gaze =
            (4. * (d.t * 1.63).sin() + 3. * (9. * (d.t * 2.41).cos()).tanh()) * (1. - self.stare);
        let h = d.lod(8, 4, 2);
        sheet(
            m,
            n,
            h,
            false,
            |i, j| {
                let u = 2. * i as f32 / n as f32 - 1.;
                eye(s * u, 2. * j as f32 / h as f32 - 1.)
            },
            |_, _| white,
        );
        // Project the iris onto the eye, compressing it with the lids on a blink.
        let iris_r = if self.rear { 12. } else { 14. };
        let pupil = iris_r * (0.57 - 0.22 * self.stare);
        let center = eye((s * gaze - 3.) / 40., 0.);
        let squash = (open / iris_r).min(1.);
        let disk = |a: f32, r: f32, z: f32| {
            let (si, co) = a.sin_cos();
            let u = (s * gaze - 3. + co * r) / 40.;
            eye(u, si * r * squash / open) + v(0., 0., z)
        };
        for i in 0..n {
            let a = TAU * i as f32 / n as f32;
            let b = TAU * (i + 1) as f32 / n as f32;
            let at = |u, r| disk(u, r, -2.2);
            m.tri(center - v(0., 0., 2.2), at(b, pupil), at(a, pupil), DARK);
            m.quad(
                at(a, pupil),
                at(b, pupil),
                at(b, iris_r),
                at(a, iris_r),
                if i % 3 == 0 {
                    Mat::skin(0x3c565a)
                } else {
                    iris
                },
            );
            m.quad(
                at(a, iris_r),
                at(b, iris_r),
                at(b, iris_r + 2.),
                at(a, iris_r + 2.),
                DARK,
            );
        }
        m.ball(
            center + v(5., 6. * squash, -5.),
            v(4., 4. * squash, 3.),
            d.lod(7, 5, 4),
            d.lod(4, 3, 2),
            Mat::eye(0xe0f9ff, 2.45 * d.life),
        );
        if d.far {
            return;
        }
        for sign in [-1., 1.] {
            let mut path = [(Vec3::ZERO, 0.); 19];
            for (i, p) in path[..=n].iter_mut().enumerate() {
                let u = 2. * i as f32 / n as f32 - 1.;
                let edge = eye(u, sign);
                let width = 5. + 4. * (1. - u * u);
                *p = (edge + v(0., sign * width * 0.61, 0.), width);
                if i > 0 {
                    let a = eye(u - 2. / n as f32, sign);
                    let under = |q: Vec3| q + v(0., sign * 12., 29.);
                    m.quad(a, edge, under(edge), under(a), CREASE);
                }
            }
            cord(m, &path[..=n], d.lod(7, 4, 3), |_, i| {
                if i <= 1 {
                    DARK
                } else if sign > 0. {
                    Mat::skin(0x6c4144)
                } else {
                    Mat::skin(0xaa6864)
                }
            });
        }
        // The outer tip hangs down even when the inner brow pulls up in panic.
        let mut brow = [(Vec3::ZERO, 0.); 10];
        for (i, p) in brow.iter_mut().enumerate() {
            let u = i as f32 / 9.;
            let y = if self.rear {
                60. + u * 9. - 24. * u * u
            } else {
                86. - 43. * u - 8. * u * u
                    + 4. * (u * 7.).cos()
                    + (1. - u) * (14. * self.stare + 4. * s)
            };
            *p = (
                self.skin(s * (25. + 116. * u), y) - Vec3::Z * 2.,
                (1. - u) * 6. + 1. + 2. * (u * std::f32::consts::PI).sin(),
            );
        }
        ridge(
            m,
            &brow,
            5,
            if self.rear {
                Mat::skin(0x705656)
            } else {
                HAIRPIN
            },
        );
        if !d.near || self.rear {
            return;
        }
        let tear = Mat::eye(0xa9c8d2, 0.22 * d.life);
        let length = 49. + s * 10. + 13. * (d.t * 1.17 + s).sin();
        let mut path = [(Vec3::ZERO, 0.); 9];
        for (i, p) in path.iter_mut().enumerate() {
            let u = i as f32 / 8.;
            let x = s * (87. + u * 16. + 2. * (u * 8.).sin());
            *p = (
                self.skin(x, 8. - open - u * length) - Vec3::Z * 1.9,
                1.3 + 0.7 * (u * 9.).sin(),
            );
        }
        ridge(m, &path, 5, tear);
        m.ball(
            path[8].0,
            v(3.6, 6., 3.2),
            8,
            4,
            Mat::eye(0xd6edf2, 0.41 * d.life),
        );
        for j in 0..3 {
            let k = j as f32;
            for (i, p) in path.iter_mut().enumerate() {
                let u = i as f32 / 8.;
                let x = s * (43. + u * 99.);
                let y = -3. - k * 5. - (u * 3.3).sin() * 16. - (u * 10. + k).sin() * 2.;
                *p = (self.skin(x, y) - Vec3::Z * 1.4, 0.42 + 1.1 * (u * 3.).sin());
            }
            ridge(m, &path, 4, Mat::skin(0x935d59));
        }
    }

    fn teeth(&self, m: &mut Mesh, d: &Rig) {
        let n = d.lod(28, 16, 8);
        for i in 0..n {
            let a = i as f32 * 2. / n as f32 - 1.;
            let b = (i + 1) as f32 * 2. / n as f32 - 1.;
            m.quad(
                self.lip(a, -1.),
                self.lip(a, 1.),
                self.lip(b, 1.),
                self.lip(b, -1.),
                Mat::cavity(),
            );
        }
        for s in [-1., 1.] {
            let mut lip = [(Vec3::ZERO, 0.); 29];
            for i in 0..=n {
                let u = i as f32 * 2. / n as f32 - 1.;
                let pt = self.lip(u, s);
                lip[i] = (pt, 3. + (1. - u * u) * (if s > 0. { 4. } else { 6. }));
                if i > 0 {
                    let prev = lip[i - 1].0;
                    let into = |a: Vec3| {
                        let y = a.y + 27. * s;
                        self.skin(a.x * 0.97, y) + v(0., 0., 4.)
                    };
                    let start = m.vertices.len();
                    m.quad(prev, pt, into(pt), into(prev), SKIN_TONE);
                    let outside = if self.rear {
                        [154, 138, 132, 255]
                    } else {
                        [206, 155, 140, 255]
                    };
                    let inside = if self.rear {
                        [107, 65, 69, 255]
                    } else {
                        [158, 89, 87, 255]
                    };
                    let normals = [
                        (prev, false),
                        (pt, false),
                        (pt, true),
                        (prev, false),
                        (pt, true),
                        (prev, true),
                    ]
                    .map(|(at, outer)| {
                        (
                            m.normal(v(at.x / 167., if outer { 0. } else { 0.31 * s }, -1.))
                                .to_array(),
                            outer,
                        )
                    });
                    for (vertex, (normal, outer)) in m.vertices[start..].iter_mut().zip(normals) {
                        vertex.normal = normal;
                        vertex.rgba = if outer { outside } else { inside };
                    }
                }
            }
            ridge(
                m,
                &lip[..=n],
                d.lod(7, 5, 3),
                if s > 0. {
                    Mat::skin(0x79353b)
                } else {
                    Mat::skin(0xb06568)
                },
            );
            if self.rear {
                continue;
            }
            let count = if d.far { 8 } else { 14 };
            for i in 0..count {
                let step = 1.68 / count as f32;
                let u = step * (i as f32 + 0.5) - 0.84;
                let a = u - step * 0.478;
                let b = u + step * 0.478;
                let tint = Mat::eye(
                    if s < 0. {
                        0xd2bc9e
                    } else if i % 4 == 0 {
                        0xe8d1b4
                    } else {
                        0xfcebd0
                    },
                    0.15 * d.life,
                );
                let gap = 0.052 + 0.044 * (i as f32 * 2.95).sin() + self.gape * 0.27;
                let edge = |x, t, z| self.lip(x, s * t) - Vec3::Z * z;
                if d.far {
                    m.quad(
                        edge(a, gap, 3.),
                        edge(b, gap, 3.),
                        edge(b, 0.9, 3.),
                        edge(a, 0.9, 3.),
                        tint,
                    );
                } else {
                    // Rounded enamel shoulders and a narrow bevel on the biting edge.
                    let shape = [
                        (0.14, gap),
                        (0., gap + 0.12),
                        (0.025, 0.77),
                        (0.18, 0.92),
                        (0.82, 0.92),
                        (0.975, 0.77),
                        (1., gap + 0.12),
                        (0.86, gap),
                    ];
                    let at = |j: usize, z| {
                        let (x, y) = shape[j % 8];
                        let scale = if z > 4. { 0.82 } else { 1. };
                        edge(
                            u + ((a + (b - a) * x) - u) * scale,
                            0.5 + (y - 0.5) * scale,
                            z,
                        )
                    };
                    for j in 0..8 {
                        let start = m.vertices.len();
                        m.tri(edge(u, 0.51, 10.), at(j, 8.), at(j + 1, 8.), tint);
                        let normal = m.normal(v(0.67 * u, -s * 0.08, -1.));
                        for p in &mut m.vertices[start..] {
                            p.normal = normal.to_array();
                        }
                        m.quad(
                            at(j, 8.),
                            at(j + 1, 8.),
                            at(j + 1, 2.),
                            at(j, 2.),
                            Mat::skin(0xb89780),
                        );
                    }
                }
            }
        }
        if !d.near || self.rear {
            return;
        }
        for s in [-1., 1.] {
            let corner = self.lip(s, 0.);
            let mut trace = [(Vec3::ZERO, 0.); 11];
            for (i, p) in trace.iter_mut().enumerate() {
                let t = i as f32 / 10.;
                let x = s * 46. + (corner.x - s * 38.) * t;
                let y = -69. + (corner.y + 68.) * t + 7. * (t * 3.).sin();
                *p = (self.skin(x, y) - Vec3::Z * 1.8, 1. + 2.3 * (t * 3.).sin());
            }
            ridge(m, &trace, 5, CREASE);
            let u = 0.69 * s;
            let drop = self.lip(u, -1.) - Vec3::Z * 9.;
            let wet = Mat::eye(0xedd7cc, 0.42 * d.life);
            ridge(
                m,
                &[
                    (self.lip(u, 1.) - Vec3::Z * 9., 1.7),
                    (self.lip(u, 0.) - Vec3::Z * 10., 0.73),
                    (drop, 2.),
                ],
                5,
                wet,
            );
            m.ball(drop, v(2., 3., 2.), 5, 3, wet);
        }
        for i in 0..4 {
            let mut arch = [(Vec3::ZERO, 0.); 17];
            for (j, p) in arch.iter_mut().enumerate() {
                let u = j as f32 / 8. - 1.;
                let y = 103.
                    + 14. * i as f32
                    + 8. * (3.5 * u).cos()
                    + 3. * (11. * u).cos()
                    + 6. * self.stare;
                *p = (
                    self.skin(u * (93. + i as f32 * 6.), y) - Vec3::Z,
                    1.8 - 1.6 * u * u,
                );
            }
            ridge(m, &arch, 4, Mat::skin(0x965f58));
            for (pt, r) in &mut arch {
                pt.y += 4.;
                *r *= 1.45;
            }
            ridge(m, &arch, 4, Mat::skin(0xe3b798));
        }
    }
    fn draw(&self, m: &mut Mesh, d: &Rig) {
        self.skull(m, d);
        for s in [-1., 1.] {
            self.eye(m, d, s);
        }
        self.teeth(m, d);
    }
}

fn hair(m: &mut Mesh, d: &Rig) {
    let n = d.lod(26, 16, 8);
    let h = d.lod(12, 8, 4);
    let lock = |a: f32, u: f32| {
        let (s, c) = a.sin_cos();
        let arc = u * (1.84 - 1.02 * c.max(0.).sqrt() - 0.23 * c.min(0.)) + 0.012;
        let (x, y) = arc.sin_cos();
        let wave = 5. * (18. * a + u * 6.).sin();
        v(
            s * x * (206. + wave),
            y * 249. + 22.,
            7. - c * x * (235. + wave),
        )
    };
    sheet(
        m,
        n,
        h,
        true,
        |i, j| lock(i as f32 * TAU / n as f32, 1. - j as f32 / h as f32),
        |_, _| HAIRPIN,
    );
    let bun = v(0., 104. + 3. * d.swing, 227.);
    m.oval(bun, v(101., 96., 77.), rx(-0.3), n, d.lod(9, 6, 4), HAIRPIN);
    if !d.far {
        for s in [-1., 1.] {
            for j in 0..d.lod(21, 8, 2) {
                let u = j as f32 / d.lod(21, 8, 2) as f32;
                let a = s * (0.12 + u * 1.9);
                let p = lock(a, 1. + 0.023 * (j as f32 * 1.68).sin());
                let q = lock(a + s * 0.5, 0.81);
                let k = lock(a + s * 1.06, 0.69);
                let t = if j % 4 == 0 { 9. } else { 5. };
                ridge(
                    m,
                    &[
                        (p, 1.),
                        (p.lerp(q, 0.42) + v(11. * s, 9., -12.), t),
                        (q, t * 1.4),
                        (k, t),
                        (bun + v(s * 63., 34. - u * 103., -37.), 2.),
                    ],
                    5,
                    [Mat::cloth(0x45312b), HAIRPIN, Mat::cloth(0x302425)][j % 3],
                );
            }
            for i in 0..5 {
                let x = s * (147. + 7. * i as f32);
                let drift = d.life * (d.t * 3.3 + i as f32).sin();
                ridge(
                    m,
                    &[
                        (v(x, 133., -83.), 3.),
                        (v(x + s * 6., 74., -106.), 2.5),
                        (v(x + s * 8., 32., -97.), 1.8),
                        (v(x + s * drift * 9., -23., -90. - 6. * drift), 0.),
                    ],
                    4,
                    HAIRPIN,
                );
            }
        }
        for i in 0..8 {
            let a = i as f32 * 0.785;
            let mut knot = [(Vec3::ZERO, 0.); 8];
            for (j, k) in knot.iter_mut().enumerate() {
                let u = j as f32 / 7.;
                let (s, c) = (a + u * 1.43).sin_cos();
                let r = 93. * (1. - u * u);
                *k = (bun + v(s * r, c * r, 20. + 57. * u), 12. - 6. * u);
            }
            ridge(
                m,
                &knot,
                5,
                if i % 2 == 0 {
                    Mat::cloth(0x3c2922)
                } else {
                    HAIRPIN
                },
            );
        }
    }
    // Stiff curved white cap, rolled rim and stitched centre dart.
    let brim = |u: f32, w: f32| {
        v(
            123. * u * (0.71 + w * 0.29),
            228. + 76. * w - 30. * u * u,
            12. + 68. * w + 48. * u * u,
        )
    };
    sheet(
        m,
        n,
        3,
        false,
        |i, j| brim(i as f32 * 2. / n as f32 - 1., j as f32 / 3.),
        |_, j| if j == 1 { APRON } else { STITCH },
    );
    if !d.far {
        let mut rim = [(Vec3::ZERO, 0.); 17];
        for (j, p) in rim.iter_mut().enumerate() {
            *p = (brim(j as f32 / 8. - 1., 1.), 4.);
        }
        ridge(m, &rim, 5, APRON);
        m.beam(brim(0., 0.), brim(0., 1.), 3., 6., PIPING);
    }
}

// The passenger's forearms are in the nurse's frame, but fingers use the
// transformed lip anchors. The grip follows the jaw through even a violent recoil.
fn puppeteer(m: &mut Mesh, d: &Rig, s: f32, head: Vec3, tilt: Quat, face: &Face, back: Vec3) {
    let anchor = |p| head + tilt * p;
    let lip = face.lip(s, 0.);
    let palm = lip + v(s * (119. - 18. * d.pull), 1., 88.);
    let wrist = anchor(palm + v(s * 29., 8., 45.));
    let shoulder = back + v(s * 48., -94., -39.);
    let elbow = v(
        s * (299. + 20. * d.wind),
        1473. + 53. * d.pull + 11. * (d.t * 2.7 + s).sin(),
        42. - 31. * d.pulse,
    );
    let knuckle = elbow.lerp(wrist, 0.44) + v(s * 12., 120. + 19. * d.wind, 0.);
    if d.far {
        ridge(
            m,
            &[
                (shoulder, 43.),
                (elbow, 44.),
                (knuckle, 36.),
                (wrist, 22.),
                (anchor(palm), 38.),
                (anchor(lip), 13.),
            ],
            5,
            ASH,
        );
        return;
    }
    let path = [
        (shoulder, 47.),
        (shoulder.lerp(elbow, 0.42) + v(0., -6., 19.), 33.),
        (elbow + v(-14. * s, -8., 22.), 37.),
        (elbow, 44.),
        (elbow.lerp(knuckle, 0.29) + v(s * 10., 14., -2.), 31.),
        (elbow.lerp(knuckle, 0.68) + v(s * 11., 14., 0.), 39.),
        (knuckle, 41.),
        (knuckle.lerp(wrist, 0.25) + Vec3::Y * 13., 36.),
        (knuckle.lerp(wrist, 0.62), 26.),
        (wrist, 23.),
        (anchor(palm), 28.),
    ];
    cord(m, &path, d.lod(13, 8, 5), |_, i| {
        if i == 2 { Mat::skin(0x94817d) } else { ASH }
    });
    if d.near {
        for j in 0..3 {
            let dz = (j as f32 - 1.) * 13.;
            let mut vein = path;
            for (i, k) in vein.iter_mut().enumerate() {
                k.0 += v(
                    s * (k.1 - 3. - dz.abs() * 0.12),
                    dz + 1.9 * (i as f32 * 3.).sin(),
                    0.,
                );
                k.1 = 2.6;
            }
            ridge(m, &vein[3..], 4, Mat::skin(0xb7a59c));
        }
    }
    m.push(head, tilt, 1.);
    m.oval(
        palm,
        v(40., 48., 29.),
        ry(-s * 0.64),
        d.lod(12, 7, 4),
        d.lod(6, 4, 3),
        ASH,
    );
    for j in 0..5 {
        let k = j as f32;
        let curl = (d.t * 4.5 + s * 0.8 + k * 0.58).sin() * d.life * (1. - d.pull);
        let root = palm + v(-s * 16., 26. - k * 17., -13.);
        let tip = if j == 1 {
            lip + v(-s * 3., -2., -4.)
        } else if j == 0 {
            lip + v(s * 31., 11. + curl * 3., 18.)
        } else {
            lip + v(
                s * (8. + k * 4. + (k - 1.) * (k - 1.) * 2.8),
                -10. - (k - 1.) * 14. + curl * 3.,
                3. + k * 8.,
            )
        };
        let middle = root.lerp(tip, 0.44) + v(7. * s, 4. - k * 6. + 4. * curl, -18.);
        let end = middle.lerp(tip, 0.72) + v(-s * 3., 1., -8.);
        let width = if j == 1 { 14. } else { 11. };
        let path = [
            (root, width + 1.),
            (middle, width),
            (middle.lerp(end, 0.43), width - 2.),
            (end, width - 1.),
            (tip, width - 2.),
            (tip + v(-s * 7., 0., 1.), 0.),
        ];
        ridge(m, &path, d.lod(8, 5, 3), ASH);
        m.oval(
            tip + v(5. * s, 1., -width + 2.),
            v(11., width * 0.52, 3.),
            ry(-s * 0.22),
            7,
            4,
            Mat::metal(0xd4beb1),
        );
        if d.near {
            ridge(
                m,
                &[
                    (root + v(s * 35., 5., 1.), 2.),
                    (root - v(0., 0., 11.), 3.),
                    (middle - v(0., 0., width), 2.),
                    (end - v(0., 0., width), 0.),
                ],
                5,
                Mat::skin(0xc0afa0),
            );
        }
    }
    m.pop();
}

fn foot(m: &mut Mesh, p: &Pose, d: &Rig, s: f32, hip: Vec3) -> (Vec3, Vec3) {
    let step = crate::gait::step(p.stride, s, p.span.max(1.3));
    let blend = p.speed * d.life;
    let travel = p.travel.normalize_or(Vec3::NEG_Z);
    let delta = (travel * step.along + Vec3::Y * step.lift) * 1000. * blend;
    let ankle = v(s * (53. + 15. * blend), 87., 9.) + delta;
    let knee =
        ankle.lerp(hip + v(s * 77., 866., 0.), 0.55) + v(0., 2., -22. - step.lift * 494. * blend);
    let calf = ankle.lerp(knee, 0.69);
    let skin = Mat::skin(0xa48272);
    let n = d.lod(13, 9, 5);
    ridge(
        m,
        &[
            (ankle - v(0., 22., 0.), 32.),
            (ankle, 40.),
            (ankle.lerp(knee, 0.19), 35.),
            (ankle.lerp(knee, 0.44) + Vec3::Z * 6., 44.),
            (calf + Vec3::Z * 9., 55.),
            (knee, 56.),
            (knee.lerp(hip + v(s * 76., 902., 0.), 0.55), 68.),
            (hip + v(s * 76., 902., 0.), 72.),
        ],
        n,
        skin,
    );
    m.push(ankle, rx(step.pitch * blend) * ry(-0.083 * s), 1.);
    if d.far {
        m.ball(v(0., -40., -57.), v(57., 46., 127.), 7, 4, APRON);
    } else {
        let profile = [
            (-86., 49., 120., -59.),
            (-81., 55., 124., -59.),
            (-69., 56., 124., -59.),
            (-62., 55., 122., -59.),
            (-42., 53., 117., -58.),
            (-29., 50., 108., -49.),
            (-12., 48., 77., -18.),
            (6., 45., 55., -6.),
            (9., 45., 54., -5.),
        ];
        let n = d.lod(20, 12, 6);
        sheet(
            m,
            n,
            profile.len() - 1,
            true,
            |i, j| {
                let (y, w, r, z) = profile[j];
                let (sn, cs) = (i as f32 * TAU / n as f32).sin_cos();
                v(
                    w * sn * (1.06 + 0.08 * cs),
                    y - (j as f32 / 8.).powi(2) * 15. * cs,
                    z - r * cs,
                )
            },
            |_, j| match j {
                1 | 2 => Mat::skin(0x786153),
                3 | 8 => STITCH,
                _ => Mat::metal(0xe2e2d8),
            },
        );
        // Close the sole and line the throat of the shoe around the ankle.
        for j in [0usize, 8] {
            let (y, w, r, z) = profile[j];
            let edge = |i: usize| {
                let (sn, cs) = (TAU * i as f32 / n as f32).sin_cos();
                v(
                    w * sn * (1.06 + 0.08 * cs),
                    y - (j as f32 / 8.).powi(2) * 15. * cs,
                    z - r * cs,
                )
            };
            for i in 0..n {
                let (a, b) = (edge(i), edge(i + 1));
                if j == 0 {
                    m.tri(a, b, v(0., y, z), Mat::skin(0x67544c));
                } else {
                    m.tri(b, a, v(0., -26., z), Mat::cloth(0x806756));
                }
            }
        }
        let mut trim = [(Vec3::ZERO, 0.); 13];
        for (i, p) in trim.iter_mut().enumerate() {
            let u = i as f32 / 6. - 1.;
            *p = (v(u * 48., -28. - 19. * u * u, -124. + 40. * u * u), 2.);
        }
        ridge(m, &trim, 4, APRON);
    }
    m.pop();
    (knee - hip, ankle - hip)
}

// Tailored panels end at two rolled seams. Their return edges go down into
// the cavity instead of stretching a flat shadow across the open back.
fn dress(m: &mut Mesh, d: &Rig, legs: [(Vec3, Vec3); 2]) {
    let knees = legs.map(|l| l.0);
    // height, half width, depth, centre, angle of the opening
    let rows = [
        (521., 206., 165., 0., 0.),
        (534., 207., 166., 0., 0.),
        (554., 205., 165., 0., 0.),
        (674., 204., 161., 2., 0.),
        (764., 207., 164., 6., 0.15),
        (854., 210., 165., 8., 0.24),
        (978., 198., 156., 9., 0.35),
        (1054., 180., 131., 3., 0.39),
        (1072., 178., 128., 0., 0.4),
        (1102., 177., 128., -4., 0.41),
        (1113., 187., 131., -6., 0.405),
        (1142., 185., 132., -12., 0.37),
        (1226., 196., 139., -30., 0.32),
        (1306., 209., 150., -65., 0.35),
        (1392., 232., 150., -92., 0.44),
        (1450., 230., 126., -106., 0.51),
        (1494., 188., 105., -121., 0.6),
        (1515., 112., 92., -141., 0.32),
        (1517., 67., 64., -153., 0.12),
    ];
    let n = d.lod(44, 26, 10);
    let point = |u: f32, j: usize| {
        let (h, w, r, z, gap) = rows[j];
        let a = u * (TAU * 0.5 - gap);
        let (s, c) = a.sin_cos();
        let bend = (1. - ease((h - 522.) / 351.)) * (0.96 + 0.04 * c);
        let k = knees[0].lerp(knees[1], 0.5 + 0.5 * (s * 2.3).tanh());
        // Allow the trailing shin to push the cloth out as the heel rises.
        let shin = legs.map(|(knee, ankle)| {
            let u = ((knee.y - h + 33.) / (knee.y - ankle.y).max(70.)).clamp(0., 1.);
            knee.lerp(ankle, u)
        });
        let forward = shin[0].z.min(shin[1].z).min(knees[0].z.min(knees[1].z));
        let rear = shin[0].z.max(shin[1].z).max(knees[0].z.max(knees[1].z));
        let dz =
            (rear - k.z - 79.).max(0.) * (-c).max(0.) - (k.z - forward - 65.).max(0.) * c.max(0.);
        let fold = 1.
            + 0.023 * (13. * a + 0.004 * h).sin()
            + 0.018 * (20. * a + 0.014 * h + 0.21 * d.swing).sin();
        let motion = (d.t * 2.3 + 6. * a).sin() * d.life;
        v(
            w * s * fold + (k.x - 77. * s).clamp(-183., 183.) * bend,
            h + bend * (4. * motion + 9. * (a * 3.).sin() + 0.17 * (k.y - 491.)),
            z - r * c * fold + (k.z + dz + 17. + 10. * motion) * bend,
        )
    };
    sheet(
        m,
        n,
        rows.len() - 1,
        false,
        |i, j| point(i as f32 * 2. / n as f32 - 1., j),
        |i, j| {
            if j == 9 {
                APRON
            } else if j == 1 || j == 8 || j == 10 {
                PIPING
            } else if i == 0 || i == n - 1 || (i == n / 2 && j > 10) {
                SHADE
            } else if i % 9 == 3 {
                Mat::cloth(0x4e706c)
            } else {
                TEAL
            }
        },
    );
    let linen = |u: f32, j: usize| {
        let mut p = point(u * (0.331 + 0.018 * (j as f32).sin()), j + 2);
        let (s, c) = (u * 1.12).sin_cos();
        let furrow = 13. + 3. * (u * 19. + j as f32 * 0.77).cos() + 4. * (u * 31.).sin();
        p += v(
            s * furrow,
            if j == 0 { -21. * (1. - u * u) } else { 0. },
            -c * furrow,
        );
        p
    };
    let panel = |u: f32, j: usize| {
        // The shorter front apron hangs just below the kneecaps.
        if j == 0 {
            linen(u, 2).lerp(linen(u, 1), 0.62)
        } else if j == 1 {
            linen(u, 2).lerp(linen(u, 1), 0.48)
        } else {
            linen(u, j)
        }
    };
    let strips = d.lod(24, 14, 6);
    sheet(
        m,
        strips,
        7,
        false,
        |i, j| panel(i as f32 * 2. / strips as f32 - 1., j),
        |i, j| {
            if j == 1 || i == 0 || i + 1 == strips {
                STITCH
            } else if i % 7 == 3 {
                Mat::cloth(0xc4c3b7)
            } else {
                APRON
            }
        },
    );
    for s in [-1., 1.] {
        let inside = |j| {
            let p = point(s, j);
            v(s * 4., p.y, p.z - 76.)
        };
        for j in 4..rows.len() {
            let a = point(s, j - 1);
            let b = point(s, j);
            m.quad(a, b, inside(j), inside(j - 1), Mat::cavity());
            if d.far {
                continue;
            }
            m.beam(a, b, 9., 10., PIPING);
            if d.near {
                for k in 0..5 {
                    let u = k as f32 * 0.2;
                    let z = v(s * 6., 0., 3.);
                    m.beam(a.lerp(b, u) + z, a.lerp(b, u + 0.09) + z, 2., 2., APRON);
                }
            }
        }
        // White bow at the back, split at the wound.
        let knot = point(s, 9) + v(s * 4., -13., 4.);
        m.oval(
            knot,
            v(20., 17., 13.),
            rz(s * 0.44),
            d.lod(9, 6, 4),
            4,
            STITCH,
        );
        let mut a = knot;
        for i in 1..=6 {
            let t = i as f32 / 6.;
            let b = knot
                + v(
                    s * (69. * t + 21. * (5. * t).sin()),
                    -t * (225. + 27. * s),
                    34. * t + 14. * (t * 4. + d.t * 4. + s).sin() * t * d.life + 12.,
                );
            m.beam(a, b, 31., 5., APRON);
            a = b;
        }
        if d.far {
            continue;
        }
        let a = knot + v(s * 65., 24., 39.);
        let b = knot + v(s * 45., -19., 28.);
        for (u, w) in [(knot, a), (a, b), (b, knot)] {
            m.beam(u, w, 21., 7., STITCH);
        }
        if s < 0. {
            for j in [2, 5, 8, 11, 12, 13, 14, 15] {
                let p = point(0., j) - Vec3::Z * 5.;
                m.ball(p, v(10., 10., 4.), 9, 4, STITCH);
                if d.near {
                    for k in [-1., 1.] {
                        m.ball(p + v(k * 3., 0., -4.), v(1.7, 1.7, 1.), 4, 2, SHADE);
                    }
                }
                if j < 5 {
                    let a = point(s, j) + Vec3::Z * 2.;
                    m.ball(a, v(10., 10., 5.), 8, 4, APRON);
                }
            }
        }
        // Short Peter Pan collar lying against the bent chest.
        let flap = |u: f32, t: f32| {
            let a = 1.52 * u;
            let (sn, cs) = a.sin_cos();
            let depth = 57. + 83. * (u * TAU * 0.5).sin();
            v(
                s * (6. + (113. + 46. * t) * sn),
                1479. + 37. * sn - t * depth,
                -143. - 132. * cs - t * 15. + t * 12. * sn,
            )
        };
        sheet(
            m,
            12,
            4,
            false,
            |i, j| flap(i as f32 / 12., j as f32 / 4.),
            |_, j| if j == 4 { STITCH } else { APRON },
        );
    }
}

fn passenger(m: &mut Mesh, d: &Rig, back: Vec3) {
    let base = v(0., 735., 141.);
    let top = back + v(0., -64., -14.);
    let core = |u: f32| {
        base.lerp(top, u)
            + v(
                5. * (u * 13. + 2. * d.t).sin() * d.life,
                0.,
                -55. * u * u + 19. * (u * 6.2).sin(),
            )
    };
    ridge(
        m,
        &[
            (base, 9.),
            (core(0.34), 24.),
            (core(0.56), 33.),
            (core(0.79), 55.),
            (top - Vec3::Z * 30., 66.),
            (back, 48.),
        ],
        d.lod(13, 8, 5),
        Mat::skin(0x574246),
    );
    for s in [-1., 1.] {
        ridge(
            m,
            &[
                (core(0.62), 29.),
                (core(0.76) + v(s * 19., 0., 23.), 41.),
                (top + v(s * 66., -46., 0.), 55.),
                (top + v(s * 77., -22., -23.), 41.),
            ],
            d.lod(11, 7, 4),
            ASH,
        );
        for j in 0..2 {
            let k = j as f32;
            let y = 1210. - k * 219.;
            let root = v(21. * s, y, 111. + k * 44.);
            let corner = v(
                s * (164. + 35. * d.wind),
                y + 83. + 26. * (d.t * 4. + s + k).sin() * d.life,
                236.,
            );
            let joint = corner + v(s * 13., -133. + 29. * d.pull, 24.);
            let tip = v(
                s * (111. - 27. * k),
                y - 111. - k * 42. + 17. * d.swing,
                132. + 23. * k,
            );
            ridge(
                m,
                &[
                    (root, 13.),
                    (root.lerp(corner, 0.81), 9.),
                    (corner, 17.),
                    (corner.lerp(joint, 0.28), 11.),
                    (joint, 12.),
                    (joint.lerp(tip, 0.65), 8.),
                    (tip, 0.),
                ],
                d.lod(8, 5, 3),
                Mat::skin(0xa39180),
            );
            if !d.far {
                m.ball(corner, v(16., 16., 16.), 7, 4, Mat::skin(0xc9b69f));
                m.ball(joint, v(12., 14., 12.), 6, 4, CREASE);
                for k in 0..3 {
                    let start = joint.lerp(tip, 0.65);
                    ridge(
                        m,
                        &[
                            (start, 6.),
                            (start.lerp(tip, 0.54) + v(k as f32 * 7., 7., 10.), 5.),
                            (tip + v(k as f32 * 11., 11., -6.), 0.),
                        ],
                        5,
                        ASH,
                    );
                }
            }
        }
    }
    if !d.far {
        for j in 0..18 {
            let u = (j as f32 + 0.6) / 19.;
            let p = core(u);
            let r = 10. + 24. * u;
            m.oval(
                p + v(0., 0., r),
                v(r * 0.81, 15., r * 0.87),
                rx(-0.17),
                8,
                4,
                Mat::skin(0x785550),
            );
            for s in [-1., 1.] {
                let bend = if j > 12 { 1.8 } else { 1. };
                let a = p + v(0., 0., r + 13. + 54. * ease((u - 0.57) / 0.32));
                let b = p + v(
                    s * r * 1.14 * bend,
                    17.,
                    r + 15. + 46. * ease((u - 0.57) / 0.32),
                );
                let c = p + v(s * r * 1.74 * bend, 33., r - 19.);
                ridge(
                    m,
                    &[(a, 6.), (b, 10.), (c, 2.)],
                    d.lod(7, 4, 3),
                    if j > 11 { ASH } else { Mat::skin(0x956d63) },
                );
            }
        }
    }
    let rot = ry(TAU * 0.5 + 0.19 * (d.t * 1.29).sin() * d.life)
        * rz(-0.29 + 0.44 * d.pull + 0.13 * (d.t * 2.).sin() * d.life)
        * rx(0.12 * d.pulse);
    let start = m.vertices.len();
    m.push(back, rot, 0.455);
    Face {
        rear: true,
        tension: 0.,
        gape: d.pull,
        stare: d.wind,
    }
    .draw(m, d);
    m.pop();
    if d.near {
        m.push(back, rot, 1000.);
        m.head_surface(start);
        m.pop();
    }
}

fn arm(m: &mut Mesh, d: &Rig, s: f32, tray: Vec3, roll: Quat) {
    let shoulder = v(s * 202., 1412., -91.);
    let elbow = v(
        s * (244. + 17. * d.wind),
        1111. + 9. * d.swing * s,
        -27. - 29. * d.pulse,
    );
    let wrist = tray + roll * v(204. * s, -56., 53.);
    let hand = tray + roll * v(185. * s, -73., -21.);
    let cuff = elbow.lerp(wrist, 0.66);
    let n = d.lod(13, 8, 5);
    let sleeve = shoulder.lerp(elbow, 0.59);
    ridge(
        m,
        &[
            (shoulder, 63.),
            (sleeve, 53.),
            (elbow.lerp(sleeve, 0.31), 47.),
            (elbow, 49.),
            (elbow.lerp(wrist, 0.22), 53.),
            (cuff, 38.),
            (wrist, 31.),
        ],
        n,
        SKIN_TONE,
    );
    let top = shoulder + v(-s * 19., 63., -12.);
    cord(
        m,
        &[
            (top, 31.),
            (shoulder + Vec3::Y * 43., 61.),
            (shoulder, 78.),
            (shoulder.lerp(sleeve, 0.53), 72.),
            (shoulder.lerp(sleeve, 0.71), 67.),
            (shoulder.lerp(sleeve, 0.81), 72.),
            (sleeve, 70.),
            (sleeve.lerp(shoulder, 0.09), 53.),
        ],
        n,
        |j, i| {
            if j == 7 {
                SHADE
            } else if j == 6 {
                PIPING
            } else if i % 6 == 1 {
                Mat::cloth(0x476461)
            } else {
                TEAL
            }
        },
    );
    let gauntlet = [
        (cuff.lerp(elbow, 0.06), 39.),
        (cuff, 46.),
        (cuff.lerp(wrist, 0.1), 47.),
        (cuff.lerp(wrist, 0.2), 39.),
        (cuff.lerp(wrist, 0.69), 35.),
        (wrist, 41.),
        (hand, 39.),
    ];
    cord(m, &gauntlet, n, |j, _| {
        if j == 1 || j == 4 { LATEX } else { LEMON }
    });
    m.push(tray, roll, 1.);
    let palm = v(s * 176., -73., -38.);
    m.oval(
        palm,
        v(48., 33., 69.),
        ry(s * 0.23),
        n,
        d.lod(7, 5, 3),
        LEMON,
    );
    for i in 0..5 {
        let k = i as f32;
        if d.far && i > 0 && i < 4 {
            continue;
        }
        let (a, b, c) = if i == 4 {
            (
                v(s * 208., -60., -65.),
                v(s * 209., -36., -98.),
                v(s * 171., -27. + 6. * d.wind, -123.),
            )
        } else {
            let z = -86. + 26. * k;
            (
                v(s * 166., -84., z),
                v(s * 129., -98., z - 16.),
                v(s * (91. + 5. * k), -83. + 7. * d.wind, z - 23.),
            )
        };
        let r = if i == 4 { 16. } else { 13. };
        let tip = c + v(-s * 9., 5., -2.);
        cord(
            m,
            &[
                (a, r + 2.),
                (a.lerp(b, 0.4), r),
                (b, r + 1.),
                (b.lerp(c, 0.6), r - 1.),
                (c, r - 2.),
                (tip, 0.),
            ],
            d.lod(8, 5, 3),
            |j, _| if j == 2 { LATEX } else { LEMON },
        );
        if d.near {
            let edge = if i == 4 {
                v(s * 8., 4., -11.)
            } else {
                v(0., -8., -9.)
            };
            ridge(
                m,
                &[(b + edge, 2.), (b.lerp(c, 0.72) + edge, 2.), (tip, 0.)],
                4,
                Mat::metal(0xffe598),
            );
        }
    }
    m.pop();
}

fn towels(m: &mut Mesh, d: &Rig, tray: Vec3, roll: Quat) {
    m.push(tray, roll, 1.);
    let n = d.lod(32, 16, 8);
    for j in 0..3 {
        let k = j as f32;
        let beat = (d.pulse * (1. - 0.32 * (k - 1.).abs()) + d.wind * 0.18).min(1.);
        let pos = v(
            3. * (k * 3.5).cos(),
            (k - 1.) * 53. + k * k * 6. * d.pulse,
            3. * k,
        );
        m.push(pos, ry(0.038 * (k * 4.1).sin() + d.swing * k * 0.012), 1.);
        let rows = [
            (-27., 0.1),
            (-27., 0.82),
            (-24., 0.95),
            (-15., 0.992),
            (-4., 1.),
            (3., 0.987),
            (8., 1.),
            (21., 0.97),
            (27., 0.89),
            (27., 0.1),
        ];
        let at = |a: f32, i: usize| {
            let (y, r) = rows[i];
            let (s, c) = a.sin_cos();
            let curve = |x: f32| x.signum() * x.abs().powf(0.39);
            let u = curve(s);
            let w = curve(c);
            v(
                (196. - k * 4.) * r * u,
                y * (1. + 0.17 * beat) + 6. * u * u + 2.5 * (u * 7. + k * 5. + w * 3.).sin(),
                -r * (119. + 4. * (u * 5. + k).cos()) * w,
            )
        };
        let terry = Mat::eye(0xe3e4df, 0.05 + 0.49 * beat);
        let stripe = Mat::eye(0x86e5db, 0.14 + 1.72 * beat);
        let shadow = Mat::eye(0x939e9c, 0.09 + beat * 0.62);
        if d.far {
            m.ball(Vec3::ZERO, v(205., 32., 124.), 8, 4, terry);
        } else {
            sheet(
                m,
                n,
                9,
                true,
                |i, r| at(i as f32 * TAU / n as f32, r),
                |i, r| {
                    if r == 5 && (i > n / 8 && i < 3 * n / 8 || i > 5 * n / 8 && i < 7 * n / 8) {
                        shadow
                    } else if r == 2 || r == 1 {
                        Mat::eye(0xb3bebb, 0.34 * beat)
                    } else if r == 3 || r == 8 {
                        Mat::eye(0xfefbf3, 0.13 + 0.6 * beat)
                    } else {
                        terry
                    }
                },
            );
            for (row, y) in [(0, -27.), (9, 27.)] {
                for i in 0..n {
                    let a = TAU * i as f32 / n as f32;
                    let b = TAU * (i + 1) as f32 / n as f32;
                    m.tri(at(a, row), at(b, row), v(0., y, 0.), terry);
                }
            }
            for s in [-1., 1.] {
                let mut seam = [(Vec3::ZERO, 0.); 15];
                for (i, p) in seam.iter_mut().enumerate() {
                    let u = i as f32 / 7. - 1.;
                    let a = s * (TAU * 0.25 + 0.77 * u);
                    *p = (at(a, 5) + v(s * 3., 0., 0.), 2.);
                }
                ridge(m, &seam, 4, shadow);
            }
            if d.near {
                for i in 0..n {
                    let a = at(TAU * i as f32 / n as f32, 4);
                    let b = at(TAU * (i + 1) as f32 / n as f32, 4);
                    let out = (a + b).with_y(0.).normalize_or(Vec3::NEG_Z);
                    for t in [0.12, 0.47, 0.78] {
                        let p = a.lerp(b, t) + out;
                        m.tri(
                            p,
                            p + v(2., 3., 1.) + out * 1.7,
                            p + v(-1., 6., -2.),
                            STITCH,
                        );
                    }
                }
            }
            let mut braid = [(Vec3::ZERO, 0.); 17];
            for (i, p) in braid.iter_mut().enumerate() {
                let a = i as f32 / 8. - 1.;
                *p = (at(a, 3) - Vec3::Z * 3., 1.7 + 1.5 * beat);
            }
            ridge(m, &braid, 4, stripe);
        }
        m.pop();
    }
    if d.pulse > 0.01 {
        m.light(v(0., 7., -141.), 0x62e4ce, 1.65 * d.pulse, 1230.);
    }
    m.pop();
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let t = afterlife::time(p) + (p.id % 113) as f32 * 0.871;
    let phase = p.attack;
    let wind = ease(phase / 0.62) * (1. - ease((phase - 0.58) / 0.14)) * life;
    let pulse = ease((phase - 0.59) / 0.115) * (1. - ease((phase - 0.72) / 0.28)) * life;
    let pull = ease((phase - 0.064) / 0.54) * (1. - ease((phase - 0.73) / 0.27)) * life;
    let hurt = p.hurt * life;
    let walk = p.speed * life;
    let swing = (p.stride - 0.36).sin() * walk;
    let d = Rig {
        t,
        life,
        wind,
        pulse,
        pull,
        near: p.distance <= 8.6,
        far: p.distance > 22.,
        swing,
    };
    let breath = (t * 2.31).sin() * life;
    let hip = v(
        20. * swing + 4. * breath,
        6. * breath - 21. * (2. * p.stride - 1.88).cos() * walk - 21. * wind - 48. * hurt,
        19. * wind - 18. * pulse,
    );
    m.push(p.pos, ry(-p.yaw), 0.001);
    let legs = [-1., 1.].map(|s| foot(m, p, &d, s, hip));
    m.push(hip, Quat::IDENTITY, 1.);
    dress(m, &d, legs);
    let tray = v(
        8. * swing + 4. * breath,
        1097. + 8. * breath + 33. * wind + 75. * pulse + 6. * (p.stride * 2. - 1.5).sin() * walk,
        -299. + 12. * wind - 108. * pulse - 22. * hurt,
    );
    let roll = rz(-0.033 * swing + 0.011 * breath + 0.21 * hurt)
        * rx(0.034 * breath - 0.11 * wind + 0.12 * pulse);
    towels(m, &d, tray, roll);
    let back = v(
        8. * (1.7 * t).cos() * life,
        1605. + 7. * breath + 31. * wind,
        124. + 26. * wind - 16. * pulse,
    );
    passenger(m, &d, back);
    let head = v(
        -11. * swing + 9. * (1.41 * t).sin() * life + 22. * hurt,
        1651. + 4. * breath + 37. * wind - 23. * pulse + 23. * hurt,
        -407. + 45. * wind - 49. * pulse + 52. * hurt,
    );
    let tilt = ry(0.045 * (1.54 * t).sin() * life + 0.042 * swing - 0.19 * hurt)
        * rz(0.059 * (t * 1.25).sin() * life - 0.038 * swing + 0.114 * wind - 0.37 * hurt)
        * rx(0.011 + 0.024 * breath + 0.082 * wind - 0.089 * pulse + 0.16 * hurt);
    let chin = head + tilt * v(0., -141., 0.);
    let neck = v(0., 1450., -131.);
    let path = [
        (neck, 103.),
        (neck.lerp(chin, 0.23), 94.),
        (neck.lerp(chin, 0.54), 72.),
        (neck.lerp(chin, 0.82), 77.),
        (chin, 93.),
    ];
    ridge(m, &path, d.lod(14, 9, 6), SKIN_TONE);
    if d.near {
        for s in [-1., 1.] {
            for k in 0..4 {
                let mut muscle = path;
                let a = k as f32 * 0.29 - 0.52;
                for (i, (p, r)) in muscle.iter_mut().enumerate() {
                    *p += v(a.cos() * s, -a.sin(), 0.) * (*r - 3.);
                    *r = if i == 0 || i == 4 { 1. } else { 6. };
                }
                ridge(
                    m,
                    &muscle,
                    6,
                    if k % 2 == 0 {
                        Mat::skin(0xcb9f8c)
                    } else {
                        Mat::skin(0x99766f)
                    },
                );
            }
        }
    }
    let face = Face {
        rear: false,
        tension: 0.1 + 0.046 * breath + 0.85 * pull,
        gape: 0.04 + 0.04 * (t * 5.5).cos() * life + 0.76 * pulse + 0.24 * hurt,
        stare: pull,
    };
    for s in [-1., 1.] {
        arm(m, &d, s, tray, roll);
        puppeteer(m, &d, s, head, tilt, &face, back);
    }
    let mask = m.vertices.len();
    m.push(head, tilt, 1.);
    face.draw(m, &d);
    hair(m, &d);
    m.pop();
    if d.near {
        m.push(head, tilt, 1000.);
        m.head_surface(mask);
        m.pop();
    }
    m.pop();
    m.pop();
    if fall > 0. {
        // Crumple at the knee and roll onto one side so the face remains visible.
        let turn = ry(-p.yaw) * rz(1.51 * fall) * rx(0.39 * fall) * ry(p.yaw);
        for pt in &mut m.vertices[start..] {
            let mut local = Vec3::from_array(pt.pos) - p.pos;
            let bend = ease(local.y / 0.76);
            local.y *= 1. - 0.44 * fall;
            local = local.lerp(turn * local, bend);
            local.y = (local.y + 0.221 * fall * bend).max(0.);
            pt.pos = (local + p.pos).to_array();
            let n = Vec3::from_array(pt.normal);
            pt.normal = n.lerp(turn * n, bend).normalize_or(n).to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_faces_and_one_pulse() {
        let mut m = Mesh::default();
        for (distance, budget) in [(2., 38_000), (14., 22_000), (26., 4_000)] {
            for phase in [0., 0.51, 0.7, 1.] {
                m.clear(v(0., 1.6, -distance), Vec3::X, Vec3::Y);
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack: phase,
                        time: 0.66,
                        ..Default::default()
                    },
                );
                assert!(m.vertices.len() < 3 * budget);
                assert_eq!(!m.lights.is_empty(), phase == 0.7);
                assert!(
                    m.vertices
                        .iter()
                        .all(|p| Vec3::from_array(p.normal).is_normalized())
                );
                let mut eyes = m.vertices.iter().filter(|p| p.data[0] > 2.);
                assert!(eyes.clone().any(|p| p.pos[2] > 0.14));
                assert!(eyes.any(|p| p.pos[2] < -0.45 && p.pos[1] > 1.5));
            }
        }
    }
}
