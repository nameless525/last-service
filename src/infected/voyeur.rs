//! The photographer. Dimensions in millimetres. The big eye, locking collar
//! and both hands ride the same gimbal. The eyes on the nape are independent.
use super::lure::cord;
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

const HIDE: Mat = Mat::skin(0xb28a84);
const PALE: Mat = Mat::skin(0xc69f93);
const CREASE: Mat = Mat::skin(0x795255);
const LIP: Mat = Mat::flesh(0x803f45);
const IRON: Mat = Mat::metal(0x33282a);
const GOLD: Mat = Mat::metal(0xb08a51);
const EDGE_LIGHT: Mat = Mat::metal(0xe4bd7b);
const TWILL: Mat = Mat::cloth(0x998777);
const FOLD: Mat = Mat::cloth(0x655448);
const HEM: Mat = Mat::cloth(0xbfa992);
const SHADE: Mat = Mat::cloth(0x3f3535);

struct Rig {
    t: f32,
    near: bool,
    far: bool,
    life: f32,
    focus: f32,
    snap: f32,
    flash: f32,
    step: f32,
    flinch: f32,
}

impl Rig {
    fn lod(&self, high: usize, med: usize, low: usize) -> usize {
        if self.near {
            high
        } else if self.far {
            low
        } else {
            med
        }
    }
}

// Smooth closed cross sections. Increasing latitude followed by increasing
// azimuth gives the exterior normal. Shade is baked into the folds.
fn shell(
    m: &mut Mesh,
    n: usize,
    rows: usize,
    point: impl Fn(usize, f32) -> (Vec3, f32),
    color: impl Fn(usize, usize) -> Mat,
) {
    let ring = |j| {
        let mut row = [(Vec3::ZERO, 0.); 72];
        for (i, pt) in row[..n].iter_mut().enumerate() {
            *pt = point(j, TAU * i as f32 / n as f32);
        }
        row
    };
    let mut a = ring(0);
    let mut b = a;
    let mut last = [Vec3::ZERO; 72];
    for j in 0..rows {
        let c = if j + 1 < rows { ring(j + 1) } else { b };
        let mut normal = last;
        for i in 0..n {
            let up = (c[i].0 - b[i].0).normalize_or_zero() + (b[i].0 - a[i].0).normalize_or_zero();
            normal[i] = m.normal(
                up.cross(b[(i + 1) % n].0 - b[(i + n - 1) % n].0)
                    .normalize_or(Y),
            );
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let start = m.vertices.len();
                m.quad(a[i].0, b[i].0, b[k].0, a[k].0, color(j, i));
                let attr = |idx: usize, upper: bool| {
                    if upper {
                        (normal[idx], b[idx].1)
                    } else {
                        (last[idx], a[idx].1)
                    }
                };
                let u = attr(i, false);
                let w = attr(i, true);
                let x = attr(k, true);
                let y = attr(k, false);
                for (pt, (norm, gain)) in m.vertices[start..].iter_mut().zip([u, w, x, u, x, y]) {
                    pt.normal = norm.to_array();
                    for channel in &mut pt.rgba[..3] {
                        *channel = (*channel as f32 * gain) as u8;
                    }
                }
            }
        }
        last = normal;
        a = b;
        b = c;
    }
}

fn lens(m: &mut Mesh, d: &Rig) {
    // Turned brass barrel, a recessed black gasket and the fleshy waterline.
    let barrel = [
        (237., 111., CREASE),
        (252., 72., CREASE),
        (251., 52., IRON),
        (247., 48., GOLD),
        (245., 39., IRON),
        (250., 31., EDGE_LIGHT),
        (250., 14., GOLD),
        (245., 9., EDGE_LIGHT),
        (243., 8., IRON),
        (244., -4., GOLD),
        (239., -11., EDGE_LIGHT),
        (233., -12., IRON),
        (229., -7., IRON),
        (228., -16., GOLD),
        (223., -19., EDGE_LIGHT),
        (214., -17., IRON),
        (208., -14., LIP),
        (200., -26., CREASE),
        (192., -27., LIP),
        (187., -18., CREASE),
    ];
    let profile: &[usize] = if d.far {
        &[0, 3, 6, 10, 12, 14, 16, 19]
    } else {
        &[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
        ]
    };
    // The barrel extends as the fingertips turn. The cornea follows it.
    m.push(
        -Z * (31. * d.focus + 46. * d.snap),
        rz(0.40 * d.focus - 0.17 * d.snap),
        1.,
    );
    shell(
        m,
        d.lod(64, 36, 16),
        profile.len(),
        |j, a| {
            let (r, z, _) = barrel[profile[j]];
            let (s, c) = a.sin_cos();
            (v(-s * r, c * r, z), 0.88 + 0.11 * c + 0.06 * (a * 9.).sin())
        },
        |j, _| barrel[profile[j]].2,
    );
    if !d.far {
        for i in 0..d.lod(60, 24, 0) {
            let a = i as f32 * TAU / d.lod(60, 24, 1) as f32;
            let ray = v(a.sin(), a.cos(), 0.);
            let at = ray * 236. - Z * 12.;
            if i % 5 == 0 {
                m.oval(at, v(5., 5., 3.), rz(-a), 7, 4, GOLD);
                m.obox(at - Z * 3., v(7., 1.3, 0.6), rz(a * 3.2), IRON);
            } else {
                m.obox(
                    ray * 246. + Z * 20.,
                    v(3.2, 10., 10. + (i % 2) as f32 * 5.),
                    rz(-a),
                    IRON,
                );
            }
        }
    }
    m.push(Vec3::ZERO, rz(-0.40 * d.focus + 0.17 * d.snap), 1.);
    let free = (1. - d.focus - d.snap).max(0.) * d.life;
    let glance = v(
        24. * ((d.t * 2.33).sin() * 4. + (d.t * 5.1).cos()).tanh(),
        13. * ((d.t * 1.72).sin() * 5. - 1.).tanh(),
        0.,
    ) * free;
    let pupil =
        54. + 8. * (d.t * 3.).sin() * free - 38. * d.focus + 36. * d.snap + 29. * (1. - d.life);
    let iris = 131. + 7. * d.snap;
    let cornea = |p: Vec3| p - Z * (108. - 0.00214 * p.length_squared());
    let paint = |a: f32, r: f32| {
        let (s, c) = a.sin_cos();
        cornea(v(s * r, c * r, 0.) + glance * (1. - ease((r - iris) / 62.)))
    };
    // A continuous convex surface carries stroma spokes and the limbal ring.
    // A small triangular fan closes the pupil instead of a zero-radius band.
    let radii = [
        pupil * 0.49,
        pupil,
        pupil + 5.,
        pupil + (iris - pupil) * 0.45,
        iris - 12.,
        iris - 5.,
        iris,
        iris + 8.,
        161.,
        182.,
        199.,
    ];
    let n = d.lod(72, 40, 16);
    let power = 0.14 * d.life + 0.5 * d.focus + 2.5 * d.flash;
    let black = if d.flash > 0.001 {
        let tint = (248. * d.flash) as u32;
        Mat::eye(
            (tint + 6) << 16 | (4 + tint * 95 / 100) << 8 | (16 + tint * 83 / 100),
            6. * d.flash,
        )
    } else {
        Mat::cavity()
    };
    shell(
        m,
        n,
        radii.len(),
        |j, a| {
            let phi = a + if j == 3 { 0.025 } else { 0. };
            let r = radii[j]
                + if (2..6).contains(&j) {
                    2.3 * (43. * a).sin()
                } else {
                    0.
                };
            let streak = (a * 31. + 0.47 * j as f32).cos() + (a * 19.).sin();
            (
                paint(phi, r),
                match j {
                    0 | 1 => 1.,
                    2..=6 => 0.92 + 0.24 * streak,
                    _ => 1. - 0.20 * a.cos().max(0.) - 0.23 * ease((r - 170.) / 29.),
                },
            )
        },
        |j, i| {
            let tint = match j {
                1 => return black,
                2 => 0x2a1c19,
                3 => [0x957043, 0x65462b, 0xb8965f, 0x634b35, 0x544434][i % 5],
                4 => [0x677060, 0x504841, 0x756945, 0x433e36, 0x635135][i % 5],
                5 => 0x484037,
                6 => 0x30282b,
                7 => 0xae8275,
                8 => 0xe9cfb7,
                9 => 0xd9b4a5,
                _ => 0xbe8077,
            };
            Mat::eye(tint, power)
        },
    );
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let b = (i + 1) as f32 * TAU / n as f32;
        m.tri(
            cornea(glance),
            paint(b, radii[0]),
            paint(a, radii[0]),
            black,
        );
    }
    if !d.far {
        for i in 0..d.lod(40, 18, 0) {
            let k = i as f32;
            let a = k * 2.39996;
            let jitter = (k * 4.09).sin();
            let vein = |r, drift| paint(a + drift, r) - Z * 2.;
            let q = vein(192., 0.);
            let r = vein(180., 0.038 * jitter);
            let b = vein(169., 0.015 * jitter);
            let tip = vein(149. + 12. * jitter, 0.095 * jitter);
            let red = Mat::flesh(if i % 3 == 0 { 0x943d3d } else { 0xb9635e });
            cord(
                m,
                &[(q, 1.55), (r, 1.21), (b, 0.85), (tip, 0.)],
                3,
                |_, _| red,
            );
            if d.near {
                taper(m, r, vein(157., -0.075), 0.97, 0., red);
                let lash = |r, z| v(a.sin() * r, a.cos() * r, z);
                cord(
                    m,
                    &[
                        (lash(201., -23.), 2.),
                        (lash(205., -45.), 1.3),
                        (lash(223. + 10. * jitter, -60. + jitter * 18.), 0.),
                    ],
                    3,
                    |_, _| IRON,
                );
            }
        }
    }
    // Square window reflected in the meniscus, with a smaller catchlight.
    let window = cornea(glance * 0.56 + v(-12., 32., 0.)) - Z * 7.;
    let sparkle = Mat::eye(0xd5edff, 2.65 * d.life + 4. * d.flash);
    m.obox(window, v(24., 28., 3.), rx(-0.15), sparkle);
    m.ball(window + v(26., -7., -1.), Vec3::splat(4.), 6, 3, sparkle);
    if d.flash > 0.01 {
        m.light(-Z * 203., 0xffe5bf, 4. * d.flash, 1850.);
        m.glow(-Z * 134., 390. + 355. * d.flash, 0xfff5df, 3.8 * d.flash);
    }
    m.pop();
    m.pop();
}

fn head(m: &mut Mesh, d: &Rig) {
    let gape = 10. + 2.7 * (d.t * 5.).sin() * d.life + 9. * d.focus + 31. * d.snap + 17. * d.flinch;
    // Width, bottom to top, with distinct chin, cheeks and a high bald dome.
    let skull = [
        (-350. - gape, 8., 123., 151.),
        (-341. - gape, 56., 72., 191.),
        (-315. - gape, 91., 48., 228.),
        (-293., 126., 57., 268.),
        (-248., 165., 37., 305.),
        (-176., 204., 26., 368.),
        (-90., 233., 8., 401.),
        (6., 254., 7., 440.),
        (72., 264., 1., 451.),
        (159., 252., 8., 441.),
        (231., 211., 38., 409.),
        (293., 154., 83., 371.),
        (331., 92., 144., 318.),
        (348., 34., 197., 265.),
        (350., 2., 229., 234.),
    ];
    let start = m.vertices.len();
    shell(
        m,
        d.lod(40, 24, 10),
        skull.len(),
        |j, a| {
            let (y, w, f, b) = skull[j];
            let (s, c) = a.sin_cos();
            let wrinkle = 1. + 0.012 * (a * 15. + 0.014 * y).sin();
            (
                v(w * s * wrinkle, y, 0.5 * (b + f - (b - f) * c * wrinkle)),
                0.76 + 0.24 * ease((y + 215.) / 324.),
            )
        },
        |_, _| HIDE,
    );
    if d.near {
        for k in 0..49 {
            let a = k as f32 * 2.39996;
            let h = 0.12 + 0.72 * (a * 7.12).sin().abs();
            let n = v(a.sin() * h, (1. - h * h).sqrt(), a.cos() * h);
            let root = v(0., 68., 225.) + n * v(242., 272., 210.);
            let side = Y.cross(n) * 37.;
            let end = root + n * 44. + side * (0.86 + 0.15 * (d.t * 2. + a).cos() * d.life);
            cord(
                m,
                &[
                    (root, 1.55),
                    (root + n * 37., 1.2),
                    (end, 0.88),
                    (end + side * 0.69 - Y * 24., 0.),
                ],
                3,
                |_, _| if k % 2 == 0 { CREASE } else { PALE },
            );
        }
    }
    for s in [-1., 1.] {
        if !d.far {
            // Radial creases pressed into the temples by the palms.
            for k in 0..d.lod(8, 4, 0) {
                let h = k as f32 * 27. - 120.;
                let mut path = [(Vec3::ZERO, 0.); 8];
                for (i, (pt, r)) in path.iter_mut().enumerate() {
                    let a = 1.12 + i as f32 * 0.168;
                    let y = h + 22. * (2.4 * a + h * 0.009).sin();
                    let shrink = 1. - ((y - 66.) * 0.002).powi(2);
                    *pt = v(
                        s * (260. * shrink + 7.) * a.sin(),
                        y,
                        219. - 223. * a.cos() * shrink,
                    );
                    *r = if i == 7 {
                        0.
                    } else {
                        5.4 * (i as f32 * 0.42).sin() + 0.8
                    };
                }
                cord(m, &path, 5, |_, i| if i == 1 { CREASE } else { HIDE });
            }
            let blink = 1. - 0.93 * ease(((d.t * 1.78 + s * 0.13 + 1.1).cos() - 0.961) / 0.039);
            let socket = v(58. * s, 81., 443.);
            m.oval(socket, v(58., 47., 14.), rz(-0.17 * s), 14, 6, CREASE);
            m.oval(
                socket + Z * 8.,
                v(42., 29. * blink, 13.),
                rz(-0.17 * s),
                14,
                6,
                Mat::eye(0xdac7b7, 0.19 * d.life),
            );
            if d.near {
                for h in [-1., 1.] {
                    let mut lid = [(Vec3::ZERO, 0.); 11];
                    for (i, p) in lid.iter_mut().enumerate() {
                        let u = i as f32 * 0.2 - 1.;
                        let span = (1. - u * u).max(0.).sqrt();
                        *p = (
                            socket
                                + v(
                                    43. * u,
                                    h * (blink * 21. * span + 7.) - s * 6. * u,
                                    11. + 3. * span,
                                ),
                            6.5 + 3. * span,
                        );
                    }
                    cord(m, &lid, 6, |_, _| if h > 0. { HIDE } else { CREASE });
                }
            }
            let iris = socket + v(8. * (d.t * 1.9).sin() * d.life, 0., 20.);
            m.ball(
                iris,
                v(17., 19. * blink, 5.),
                12,
                5,
                Mat::eye(0x4e626c, 0.24),
            );
            m.ball(iris + Z * 4., v(9., 11. * blink, 3.), 10, 4, Mat::cavity());
            m.ball(
                iris + v(4., 4. * blink, 7.),
                Vec3::splat(3. * blink),
                6,
                3,
                Mat::eye(0xccf5ff, 1.8 * d.life),
            );
            cord(
                m,
                &[
                    (v(12. * s, 210., 414.), 4.),
                    (v(17. * s, 129., 445.), 12.),
                    (v(54. * s, 118., 446.), 15.),
                    (v(101. * s, 101., 418.), 11.),
                    (v(138. * s, 61., 384.), 0.),
                ],
                8,
                |_, _| HIDE,
            );
        }
    }
    let smile = |u: f32, lip: f32| {
        v(
            137. * u,
            -275. + 58. * u * u + lip * (1. - 0.76 * u * u),
            24. + 76. * u * u,
        )
    };
    let n = d.lod(24, 16, 10);
    for i in 0..n {
        let u = 2. * i as f32 / n as f32 - 1.;
        let w = u + 2. / n as f32;
        for (lip, sign) in [(26., 1.), (-15. - gape, -1.)] {
            let a = smile(u, lip);
            let b = smile(w, lip);
            let outer = |p: Vec3| p + v(0., sign * 24., 37.);
            let inner = |p: Vec3| p + v(-p.x * 0.18, sign * 29., 80.);
            m.quad(a, b, outer(b), outer(a), HIDE);
            m.quad(outer(a), outer(b), inner(b), inner(a), CREASE);
        }
        m.quad(
            smile(u, 26.),
            smile(w, 26.),
            smile(w, -15. - gape),
            smile(u, -15. - gape),
            Mat::cavity(),
        );
    }
    for h in [-1., 1.] {
        let offset = if h > 0. { 23. } else { -13. - gape };
        let mut lip = [(Vec3::ZERO, 0.); 25];
        for (i, pt) in lip[..=n].iter_mut().enumerate() {
            let u = 2. * i as f32 / n as f32 - 1.;
            *pt = (smile(u, offset), 8.5 - 4. * u * u);
        }
        cord(m, &lip[..=n], d.lod(7, 5, 3), |_, i| {
            if i == 1 { CREASE } else { LIP }
        });
        for i in 0..12 {
            let u = (i as f32 - 5.5) / 6.;
            let h0 = if h > 0. { 10. } else { -5. - gape };
            let tooth = smile(u, h0) - Z * 2.;
            m.oval(
                tooth,
                v(
                    10.8 - u * u,
                    (12.8 - 6. * u * u) * (if h > 0. { 1. } else { 0.76 }),
                    6.5,
                ),
                ry(-u * 0.7) * rz(u * 0.59 + 0.07 * (i as f32 * 5.).sin()),
                d.lod(8, 6, 4),
                d.lod(5, 4, 2),
                Mat::eye(if i % 4 == 1 { 0xc4a384 } else { 0xe5d0ae }, 0.13 * d.life),
            );
        }
    }
    m.head_surface(start);
    lens(m, d);
}

// Hands maintain a little pressure against the glass even while the barrel
// recoils. The small fingers give way first, then re-close in sequence.
fn hand(m: &mut Mesh, d: &Rig, s: f32) -> Vec3 {
    let turn = rz(0.36 * d.focus - 0.16 * d.snap + s * 0.028 * (d.t * 3. + s).sin() * d.life);
    let offset = v(
        s * (14. * d.flinch + 29. * d.snap),
        0.,
        -29. * d.focus - 38. * d.snap,
    );
    m.push(offset, turn, 1.);
    let wrist = v(296. * s, -164., 86.);
    let palm = v(294. * s, -70., 79.);
    m.oval(
        palm,
        v(43., 125., 79.),
        rz(-s * 0.084),
        d.lod(16, 9, 6),
        d.lod(10, 6, 4),
        HIDE,
    );
    cord(
        m,
        &[
            (wrist, 48.),
            (v(271. * s, -132., 17.), 29.),
            (v(246. * s, -72., -2.), 22.),
            (v(224. * s, -37., 6.), 0.),
        ],
        d.lod(8, 6, 4),
        |_, _| HIDE,
    );
    for i in 0..4 {
        let f = i as f32;
        let z = 20. + 38. * f;
        let len = [162., 194., 175., 136.][i];
        let release = 0.5 + 0.5 * (5.2 * d.t + f * 1.41 + s).sin();
        let ext = release * 8. * d.life + f * 13. * d.snap;
        let a = v((290. + 8. * f.sin()) * s, 13. - f * f, z);
        let b = v((298. + ext) * s, len * 0.40, z - 8.);
        let c = v((275. + ext) * s, len * 0.76, z + 2.);
        let e = v((233. + ext * 1.2) * s, len, z + 20.);
        let r = 18.7 - f;
        let path = [
            (a, r * 1.2),
            (a.lerp(b, 0.57), r),
            (b, r * 1.14),
            (b.lerp(c, 0.5), r * 0.91),
            (c, r),
            (c.lerp(e, 0.7), r * 0.88),
            (e, r * 0.65),
            (e + (e - c) * 0.19, 0.),
        ];
        cord(
            m,
            &path,
            d.lod(8, 6, 3),
            |j, _| if j == 5 { HIDE } else { PALE },
        );
        if !d.far {
            m.oval(
                c.lerp(e, 0.73) + v(9. * s, 10., -3.),
                v(10., 4., 11.),
                rz(-0.77 * s),
                8,
                4,
                Mat::skin(0xd6b4ab),
            );
            cord(
                m,
                &[
                    (wrist + v(s * 34., 8., -19. + f * 11.), 4.),
                    (palm + v(39. * s, 12., 0.73 * (z - 75.)), 6.),
                    (a + X * (14. * s), 8.),
                    (b, 0.),
                ],
                5,
                |_, _| PALE,
            );
        }
    }
    m.pop();
    offset + turn * wrist
}

fn button(m: &mut Mesh, d: &Rig, at: Vec3) {
    m.ball(at, v(25., 25., 12.), d.lod(12, 8, 5), d.lod(6, 4, 3), IRON);
    if d.near {
        m.ball(at - Z * 7., v(17., 17., 7.), 10, 5, Mat::metal(0x181719));
        m.beam(at + v(-5., -5., -14.), at + v(5., 5., -14.), 2.5, 2., HEM);
    }
}

fn sleeve(m: &mut Mesh, d: &Rig, s: f32, wrist: Vec3) {
    let shoulder = v(299. * s, 1402., 38.);
    let elbow = v(
        (577. - 51. * d.focus + 70. * d.snap) * s,
        1085. + 51. * d.focus - 52. * d.snap
            + 22. * s * d.step
            + 18. * (3.4 * d.t + s).cos() * d.life,
        -12. - 68. * d.focus - 78. * s * d.step,
    );
    let fore = wrist - elbow;
    let cuff = elbow + fore * 0.61;
    let n = d.lod(14, 11, 6);
    // Bias-cut sleeves bunch around the two axes of the elbow.
    for (a, b, r, rr) in [(shoulder, elbow, 136., 91.), (elbow, cuff, 94., 76.)] {
        let axis = (b - a).normalize_or(-Y);
        let u = Z.cross(axis).normalize_or(X);
        let w = u.cross(axis);
        let rows = d.lod(14, 9, 4);
        shell(
            m,
            n,
            rows,
            |j, phi| {
                let t = j as f32 / (rows - 1) as f32;
                let ridge = (phi * 5. + t * 4. + s).cos();
                let crease = (t * 23. + 2.4 * phi.cos() + s).sin();
                let (si, co) = phi.sin_cos();
                let rad =
                    r + (rr - r) * t + ridge * 7. + crease * 10. * (1. - (2. * t - 1.).powi(2));
                (
                    a.lerp(b, t) + (u * co + w * si) * rad,
                    0.91 + 0.09 * ridge + 0.076 * crease,
                )
            },
            |_, _| TWILL,
        );
        if !d.far {
            cord(
                m,
                &[
                    (a - u * r, 3.),
                    (a.lerp(b, 0.32) - u * (0.68 * r + 0.32 * rr), 4.),
                    (a.lerp(b, 0.68) - u * (0.32 * r + 0.68 * rr), 4.),
                    (b - u * rr, 3.),
                ],
                4,
                |_, _| HEM,
            );
        }
    }
    m.ball(shoulder, v(137., 123., 133.), n, d.lod(8, 5, 4), TWILL);
    m.ball(elbow, v(97., 96., 96.), n, d.lod(8, 5, 4), FOLD);
    let along = fore.normalize_or(Y);
    let end = cuff + along * 31.;
    cord(
        m,
        &[
            (cuff - along * 55., 79.),
            (cuff - along * 49., 91.),
            (cuff + along * 24., 89.),
            (end, 91.),
            (end + along * 3., 78.),
            (end - along * 14., 63.),
            (end - along * 24., 38.),
        ],
        n,
        |j, _| match j {
            1 | 4 => HEM,
            2 => FOLD,
            3 => TWILL,
            _ => SHADE,
        },
    );
    let outer = (-Z + along * along.z).normalize_or(X);
    button(m, d, cuff + outer * 90.);
    let tendon = |t: f32| cuff.lerp(wrist, t);
    cord(
        m,
        &[
            (cuff, 51.),
            (tendon(0.33), 49.),
            (tendon(0.8), 37.),
            (wrist, 44.),
            (wrist + Y * 44., 34.),
        ],
        d.lod(12, 8, 5),
        |_, _| HIDE,
    );
    if d.near {
        for r in [-1., 1.] {
            let ridge = outer * 38. + along.cross(outer) * (15. * r);
            cord(
                m,
                &[
                    (tendon(0.08) + ridge, 7.),
                    (tendon(0.5) + ridge, 5.),
                    (wrist + ridge * 0.91, 4.),
                    (wrist + Y * 42., 0.),
                ],
                5,
                |_, _| PALE,
            );
        }
    }
}

fn waist(m: &mut Mesh, d: &Rig, s: f32) {
    // Second pair of arms hides under the storm cape, plucking at the belt.
    let grab = 9. * (d.t * 5. + 2. * s).sin() * d.life + 20. * d.focus - 22. * d.snap;
    let wrist = v(261. * s, 1034. + grab, -118.);
    let palm = v((202. - grab * 0.36) * s, 1022. + grab, -159.);
    cord(
        m,
        &[
            (v(163. * s, 1026., 81.), 48.),
            (v(274. * s, 1050., 56.), 42.),
            (v(335. * s, 1063., -27.), 45.),
            (v(320. * s, 1051., -68.), 39.),
            (wrist, 34.),
            (palm, 41.),
        ],
        d.lod(11, 8, 4),
        |_, _| HIDE,
    );
    m.oval(
        palm,
        v(74., 47., 30.),
        rz(0.27 * s),
        d.lod(12, 8, 6),
        d.lod(7, 5, 3),
        HIDE,
    );
    for i in 0..4 {
        let j = i as f32;
        let a = palm + v(-40. * s, 39. - j * 23., -12.);
        let b = a + v(-50. * s, -6. - j * 2., -20.);
        let end = b + v((-37. + j * 3.) * s, -10. + 0.62 * grab, 11. + grab * 0.34);
        cord(
            m,
            &[(a, 14.), (b, 12.), (b.lerp(end, 0.77), 10.), (end, 0.)],
            d.lod(7, 5, 3),
            |_, _| PALE,
        );
        if d.near {
            cord(
                m,
                &[
                    (wrist, 4.),
                    (palm + v(0., 23. - j * 16., -27.), 4.),
                    (a - Z * 10., 4.),
                ],
                4,
                |_, _| PALE,
            );
            m.oval(
                end.lerp(b, 0.44) - Z * 8.,
                v(9., 7., 3.),
                rz(0.15 * s),
                7,
                3,
                PALE,
            );
        }
    }
    if !d.far {
        cord(
            m,
            &[
                (palm + Y * 19., 19.),
                (palm + v(-19. * s, 55., 6.), 16.),
                (palm + v(-62. * s, 64., -1.), 12.),
                (palm + v(-86. * s, 56., -4.), 0.),
            ],
            7,
            |_, _| HIDE,
        );
    }
}

fn coat(m: &mut Mesh, d: &Rig, knees: [Vec3; 2]) {
    let n = d.lod(64, 36, 14);
    // Raising the hem over each knee makes two deep vents. In between them
    // the button fly stays long and the back sweeps behind the heels.
    let rows = d.lod(24, 13, 6);
    let skirt = |t: f32, a: f32| {
        let (s, c) = a.sin_cos();
        let side = s.signum();
        let knee = knees[usize::from(s > 0.)];
        let high = knee.y.clamp(635., 843.);
        let wide = (knee.x * side).clamp(377., 610.);
        let deep = knee.z.clamp(-490., -167.);
        // The outer tucks double back under the fly. From the inner crease
        // to the outseam the pattern follows the top of the moving thigh.
        let outline = [
            (0., v(0., 166., -227.)),
            (0.35, v(164., 176., -211.)),
            (0.44, v(164., 239., -172.)),
            (0.53, v(150., high + 64., -149.)),
            (0.77, v(wide * 0.57, high + 116., deep * 0.66 - 65.)),
            (1.04, v(wide - 23., high + 73., deep - 56.)),
            (1.25, v(wide + 73., high + 28., deep + 4.)),
            (1.46, v(wide + 54., high - 36., deep + 119.)),
            (1.68, v(460., 248., 82.)),
            (1.97, v(455., 233., 240.)),
            (2.33, v(371., 215., 337.)),
            (2.75, v(197., 217., 421.)),
            (3.15, v(0., 237., 437.)),
        ];
        let u = c.acos();
        let i = outline
            .partition_point(|&(ang, _)| ang < u)
            .clamp(1, outline.len() - 1);
        let (l, lo) = outline[i - 1];
        let (r, hi) = outline[i];
        let mut bottom = lo.lerp(hi, (u - l) / (r - l));
        bottom.x *= side;
        let vent = ease((u - 0.39) / 0.22) * ease((1.72 - u) / 0.35);
        let swing =
            22. * (a * 3. + d.t * 3.26 - 2. * t).sin() * d.life + 33. * d.step + 47. * d.snap;
        let pleat = (a * 15. + 0.4 * (t * 6. + a).sin()).cos() + 0.48 * (27. * a + 3. * t).cos();
        let fold = (1. - 0.7 * vent) * (5. + 17. * t) * pleat;
        let anchor = v(s * 230., 1017., 37. - 179. * c);
        let drape = t + 0.57 * t * (1. - t);
        let point = anchor.lerp(bottom, drape);
        let x = point.x + s * (fold + 65. * (t * TAU * 0.5).sin()) + t * t * swing;
        let y =
            1017. + t * (bottom.y - 1017.) + 13. * t * (a * 9.).sin() + vent * 53. * t * (1. - t);
        let z = point.z - c * fold - 53. * c * (t * TAU * 0.5).sin() + 0.44 * swing * t;
        let mud = (0.44 * (a * 12. + t * 6.).sin()
            + 0.25 * (a * 27. - 5. * t).cos()
            + 0.23 * (57. * a + 19. * t).sin()
            + 0.29 * (a * 31. + t * 32.).sin())
        .max(0.);
        let shade = 0.89 + 0.10 * pleat
            - 0.21 * ease((t - 0.87) / 0.13)
            - mud * (0.27 + 0.39 * t)
            - 0.25 * ease((u - 0.36) / 0.08) * ease((0.63 - u) / 0.18);
        (v(x, y, z), shade)
    };
    shell(
        m,
        n,
        rows,
        |j, a| skirt(1. - j as f32 / (rows - 1) as f32, a),
        |j, _| if j == 1 { FOLD } else { TWILL },
    );
    if d.near {
        let angle = TAU / n as f32;
        for s in [-1., 1.] {
            for j in [4, 17, 27] {
                let mut path = [(Vec3::ZERO, 0.); 24];
                let a = s * angle * j as f32;
                for (i, pt) in path.iter_mut().enumerate() {
                    *pt = (skirt(i as f32 / 23., a).0, if j == 4 { 3.4 } else { 2.2 });
                }
                cord(m, &path, 4, |_, i| if i == 2 { HEM } else { FOLD });
            }
        }
        // Splashes grow denser at the fraying hem. Lay them on the same
        // triangles as the weave so that running never slides a mark.
        for i in 0..n {
            let a = angle * i as f32;
            for j in 0..9 {
                let u = i as f32 * 4.31 + j as f32 * 1.731;
                let f = (u * 11.).sin().abs();
                let t = (1. + (f * 21.9) as usize as f32) / 23.;
                let next = t + 1. / 23.;
                let l = skirt(t, a).0;
                let r = skirt(t, a + angle).0;
                let b = skirt(next, a).0;
                let normal = (r - l).cross(b - l).normalize_or(Z);
                let center = l
                    + (r - l) * (0.18 + 0.21 * (u * 3.).cos().abs())
                    + (b - l) * 0.31
                    + normal * 1.4;
                let x = (r - l) * (0.05 + 0.14 * (u * 9.).sin().abs());
                let y = (b - l) * (0.09 + 0.19 * (u * 13.).cos().abs());
                let color = if f > 0.77 { SHADE } else { FOLD };
                m.quad(center - x, center - y, center + x, center + y, color);
                if j % 2 == 0 {
                    m.tri(
                        center + x * 0.78,
                        center + y,
                        center - x * 0.2 + y * 1.63,
                        color,
                    );
                }
            }
        }
    }
    let torso = [
        (979., 207., 161., 39.),
        (1051., 235., 171., 33.),
        (1103., 272., 181., 29.),
        (1236., 329., 212., 13.),
        (1381., 356., 213., 0.),
        (1446., 319., 198., -12.),
        (1508., 223., 160., -35.),
        (1517., 140., 147., -47.),
    ];
    shell(
        m,
        n,
        torso.len(),
        |j, a| {
            let (y, w, h, z) = torso[j];
            let f = (a * 16. + y * 0.008).sin();
            (
                v((w + 11. * f) * a.sin(), y, z - (h + 9. * f) * a.cos()),
                0.78 + 0.12 * f,
            )
        },
        |_, _| TWILL,
    );
    let cape = [
        (1268., 407., 251., 14.),
        (1281., 408., 249., 15.),
        (1404., 390., 240., -6.),
        (1482., 313., 219., -27.),
        (1523., 230., 174., -46.),
        (1568., 242., 178., -31.),
    ];
    shell(
        m,
        n,
        cape.len(),
        |j, a| {
            let (y, w, h, z) = cape[j];
            let f = 0.64 * (a * 11. + 0.37 * j as f32).cos() + 0.37 * (a * 6.5).sin();
            (
                v(
                    a.sin() * (w + 7. * f),
                    y + f * 12. + 60. * a.cos(),
                    z - a.cos() * (h + 8. * f),
                ),
                0.93 + 0.07 * f,
            )
        },
        |j, _| match j {
            1 => HEM,
            5 => FOLD,
            _ => TWILL,
        },
    );
    shell(
        m,
        d.lod(36, 24, 12),
        4,
        |j, a| {
            let r = [0.975, 1., 1., 0.976][j];
            (
                v(
                    251. * r * a.sin(),
                    [976., 985., 1049., 1057.][j],
                    36. - 188. * r * a.cos(),
                ),
                0.83,
            )
        },
        |j, _| if j == 2 { FOLD } else { SHADE },
    );
    let buckle = v(0., 1016., -164.);
    m.cuboid(buckle, v(76., 83., 22.), IRON);
    if !d.far {
        for s in [-1., 1.] {
            m.cuboid(buckle + v(s * 34., 0., -13.), v(7., 75., 8.), GOLD);
            m.cuboid(buckle + v(0., s * 37., -13.), v(71., 7., 8.), GOLD);
        }
        m.cuboid(buckle + v(-9., 1., -17.), v(54., 9., 7.), GOLD);
    }
    for s in [-1., 1.] {
        let lapel = [
            v(217. * s, 1471., -179.),
            v(282. * s, 1271., -206.),
            v(210. * s, 1250., -217.),
            v(253. * s, 1188., -213.),
            v(-71. * s, 1060., -174. - 12. * s),
            v(43. * s, 1217., -246. - 12. * s),
        ];
        for i in 0..4 {
            m.tri(
                lapel[i],
                lapel[i + 1],
                lapel[5],
                if i == 1 { FOLD } else { TWILL },
            );
            if !d.far {
                m.beam(lapel[i], lapel[i + 1], 6., 5., HEM);
            }
        }
        button(m, d, v(152. * s, 1172., -223.));
        for t in [0.145, 0.35] {
            let site = skirt(t, s * 0.21).0;
            button(m, d, site - Z * 11.);
        }
        waist(m, d, s);
    }
}

fn leg(m: &mut Mesh, d: &Rig, p: &Pose, s: f32, base: Vec3) -> Vec3 {
    let foot = crate::gait::step(p.stride, s, p.span.max(1.28));
    let climbing = ease(p.climb);
    let suspended = p.motion.air.max(ease(p.vy.abs() / 4.)) * (1. - climbing);
    let gait = p.speed * d.life;
    let forward = p.travel.with_y(0.).normalize_or(-Z);
    let ground = forward * foot.along + Y * foot.lift;
    let shift = ground.lerp(v(0., 0.26 + 0.21 * s * p.stride.sin(), -0.21), climbing);
    let ankle = v(285. * s, 87., 22.) + shift * gait * 1000. + Y * (174. * suspended * d.life);
    let hip = base + v(115. * s, 888., 32.);
    let mid = hip.lerp(ankle, 0.48);
    // Outward knee pole keeps the prominent knuckles clear of the fly.
    let axis = (ankle - hip).normalize_or(-Y);
    let pole = v(s * 0.82, 0.32, -1.07);
    let offset = (pole - axis * pole.dot(axis)).normalize_or(X * s);
    let bend = (634. * 634. - mid.distance_squared(hip))
        .max(260. * 260.)
        .sqrt();
    let knee = mid + offset * bend + Y * (169. - 63. * d.focus + 66. * d.snap);
    let shin = |t: f32| ankle.lerp(knee, t);
    let n = d.lod(14, 9, 5);
    cord(
        m,
        &[
            (hip, 86.),
            (hip.lerp(knee, 0.49), 85.),
            (hip.lerp(knee, 0.87), 83.),
            (knee, 75.),
        ],
        n,
        |_, _| HIDE,
    );
    m.ball(knee, v(80., 79., 83.), n, d.lod(9, 6, 4), HIDE);
    cord(
        m,
        &[
            (ankle, 45.),
            (shin(0.09), 42.),
            (shin(0.25), 34.),
            (shin(0.48), 41.),
            (shin(0.73) + Z * 10., 60.),
            (shin(0.87), 63.),
            (knee, 66.),
        ],
        n,
        |_, i| if i == 3 { CREASE } else { HIDE },
    );
    if !d.far {
        m.ball(knee + v(24. * s, 2., -41.), v(47., 54., 44.), n, 6, PALE);
        cord(
            m,
            &[
                (ankle, 9.),
                (shin(0.2) - Z * 32., 7.),
                (shin(0.6) - Z * 44., 11.),
                (shin(0.86) - Z * 62., 12.),
                (knee - Z * 64., 0.),
            ],
            6,
            |_, _| PALE,
        );
        m.ball(ankle + X * (35. * s), v(14., 21., 19.), 9, 6, PALE);
    }
    m.push(ankle, ry(-s * 0.24) * rx(foot.pitch * gait), 1.);
    let arch = [
        (57., -50., 5., 6.),
        (49., -46., 32., 35.),
        (19., -39., 45., 48.),
        (-15., -28., 41., 54.),
        (-51., -42., 44., 37.),
        (-97., -50., 59., 34.),
        (-136., -59., 75., 27.),
        (-158., -62., 71., 19.),
        (-172., -64., 53., 8.),
    ];
    shell(
        m,
        n,
        arch.len(),
        |j, a| {
            let (z, y, w, h) = arch[j];
            (v(-w * a.sin(), y + h * a.cos(), z), 0.79 + 0.21 * a.cos())
        },
        |_, _| HIDE,
    );
    for i in 0..5 {
        let f = i as f32;
        let x = s * (30. * f - 58.);
        let r = 19. - 1.55 * f;
        let tip = v(x * 1.22, -87. + r, -202. + f * f * 2.2);
        m.oval(
            tip + Z * 16.,
            v(r, r, 34. - f * 2.),
            ry(-s * (f - 2.) * 0.082),
            d.lod(10, 7, 4),
            d.lod(6, 4, 3),
            PALE,
        );
        if !d.far {
            m.ball(
                tip + v(0., r * 0.74, -5.),
                v(r * 0.63, 4., 10.),
                8,
                4,
                Mat::skin(0xdbb8a1),
            );
            cord(
                m,
                &[
                    (v(x * 0.33, 0., -19.), 6.),
                    (v(x * 0.55, -11., -75.), 6.),
                    (v(x, -35., -132.), 5.),
                    (tip + Y * r, 0.),
                ],
                5,
                |_, _| PALE,
            );
        }
    }
    m.pop();
    knee - base
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let t = p.time - p.dead / 0.95 + (p.id % 197) as f32 * 2.39996;
    let fall = ease(p.dead);
    let life = 1. - fall;
    let attack = p.motion.attack.unwrap_or(p.attack);
    let pulse = |a: f32, b: f32, c: f32, e: f32| {
        ease((attack - a) / (b - a)) * (1. - ease((attack - c) / (e - c))) * life
    };
    let d = Rig {
        t,
        life,
        near: p.distance < 8.6 && fall < 0.7,
        far: p.distance >= 22. || fall > 0.89,
        focus: pulse(0., 0.58, 0.61, 0.711),
        snap: pulse(0.622, 0.708, 0.725, 1.),
        flash: pulse(0.675, 0.7, 0.721, 0.808),
        step: p.speed * (p.stride - 0.85).cos() * life,
        flinch: p.hurt * life,
    };
    let start = m.vertices.len();
    m.push(p.pos, ry(-p.yaw), 0.001);
    let breath = (t * 2.86).sin() * life;
    let land = p.motion.land * life;
    let turn = p.motion.turn * life;
    let limp = p.motion.limp * life;
    let squash = crate::gait::compression(p.stride, p.span.max(1.28)) * p.speed * life;
    let base = v(
        34. * d.step + 8. * breath + 19. * turn + 12. * limp,
        9. * breath - 23. * squash - 36. * d.focus + 23. * d.snap
            - 32. * d.flinch
            - 61. * land
            - 16. * limp,
        31. * d.focus - 39. * d.snap + 36. * d.flinch - 18. * land,
    );
    let knees = [-1., 1.].map(|s| leg(m, &d, p, s, base));
    m.push(base, Quat::IDENTITY, 1.);
    coat(m, &d, knees);
    let free = (life - d.focus - d.snap).max(0.);
    let tick = (t * 1.53).sin();
    let eye = v(
        14. * tick * free - 20. * d.step + 42. * d.flinch,
        1550. + 10. * breath + 12. * squash + 86. * d.focus - 48. * d.snap + 19. * d.flinch,
        -430. + 33. * d.focus - 39. * d.snap + 56. * d.flinch,
    );
    let tilt = rz(0.127 * tick * free - 0.072 * d.step + 0.29 * d.flinch + 0.34 * fall)
        * ry(0.105 * ((t * 1.16).cos() * 2.7).tanh() * free + 0.21 * d.flinch - 0.12 * turn * free)
        * rx(0.045 * breath + 0.05 * d.focus - 0.084 * d.snap + 0.18 * d.flinch - 0.09 * land);
    m.push(eye, tilt, 1.);
    head(m, &d);
    let hands = [-1., 1.].map(|s| eye + tilt * hand(m, &d, s));
    m.pop();
    sleeve(m, &d, -1., hands[0]);
    sleeve(m, &d, 1., hands[1]);
    m.pop();
    m.pop();
    if fall > 0. {
        // First buckle, then fall back onto the rolled cape. Keep the feet
        // planted and distribute the turn up the shins.
        let spin = ry(-p.yaw) * rx(1.58 * fall) * ry(p.yaw);
        for pt in &mut m.vertices[start..] {
            let mut v = Vec3::from_array(pt.pos) - p.pos;
            let bend = ease((v.y - 0.08) / 0.76);
            v.y *= 1. - 0.42 * fall;
            v = v.lerp(spin * v, bend);
            v.y = (v.y + 0.405 * fall * bend).max(0.);
            pt.pos = (p.pos + v).to_array();
            let n = Vec3::from_array(pt.normal);
            pt.normal = n.lerp(spin * n, bend).normalize_or(n).to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn feet_touch_down_on_alternate_beats() {
        let mut m = Mesh::default();
        for stride in [0.38, 0.38 + TAU * 0.5] {
            m.clear(v(0., 1.4, -4.), X, Y);
            draw(
                &mut m,
                &Pose {
                    speed: 1.,
                    travel: -Z,
                    stride,
                    span: 2.1,
                    time: 0.7,
                    kind: 50,
                    ..Pose::default()
                },
            );
            let stance = if stride < 1. { 1. } else { -1. };
            for s in [-1., 1.] {
                let floor = m
                    .vertices
                    .iter()
                    .filter(|pt| pt.pos[0] * s > 0.1)
                    .map(|pt| pt.pos[1])
                    .fold(f32::INFINITY, f32::min);
                if s == stance {
                    assert!(floor.abs() < 0.01);
                } else {
                    assert!(floor > 0.04);
                }
            }
        }
    }

    #[test]
    fn focus_cycle_and_lods() {
        let mut m = Mesh::default();
        for (distance, limit) in [(2., 47000), (12., 24000), (27., 4000)] {
            for (attack, dead) in [(0., 0.), (0.59, 0.), (0.7, 0.), (0.9, 0.), (0., 1.)] {
                m.clear(v(0., 1.4, -distance), X, Y);
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        dead,
                        time: 0.87,
                        kind: 50,
                        ..Pose::default()
                    },
                );
                let tris = m.vertices.len() / 3;
                assert!(
                    (1..limit).contains(&tris),
                    "{tris} triangles at {distance}m"
                );
                assert!(
                    m.vertices
                        .iter()
                        .all(|pt| Vec3::from_array(pt.pos).is_finite()
                            && Vec3::from_array(pt.normal).is_normalized()
                            && pt.pos[1] >= -0.001)
                );
                assert_eq!(!m.lights.is_empty(), attack == 0.7);
            }
        }
    }
}
