//! Bisque. The split elytra part to release three porcelain mines.
//! The head, antennae, mandibles and the dolls all have independent pivots.
//! Dimensions in centimetres.
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BROW: Mat = Mat::skin(0x764649);
const LIP: Mat = Mat::skin(0xc7564b);
const INKED: Mat = Mat::cloth(0x190e1a);
const ONYX: Mat = Mat::metal(0x131828);
const EDGE: Mat = Mat::metal(0x865640);
const PEARL: Mat = Mat::skin(0xf7e1c4);
const DEEP: Mat = Mat::metal(0x113045);
const JADE: Mat = Mat::metal(0x217168);
const CHAFF: Mat = Mat::flesh(0x5e3941);

struct Motion {
    t: f32,
    lod: usize,
    wind: f32,
    spill: f32,
    life: f32,
}

fn surface(x: f32, y: f32, raise: f32) -> Vec3 {
    v(
        x,
        y,
        -35. * (1. - (x / 39.).powi(2) - (y / 46.).powi(2)).max(0.).sqrt() - raise,
    )
}

// Fractures follow the curved glaze, including the stepped black split
// running from the hairline through the left socket.
fn fracture(m: &mut Mesh, points: &[(f32, f32)], width: f32, mat: Mat) {
    for (i, pair) in points.windows(2).enumerate() {
        let (x, y) = pair[0];
        let (u, w) = pair[1];
        let a = surface(x, y, 0.58);
        let b = surface(u, w, 0.62);
        let r = (b - a).cross(Z).normalize_or_zero() * width;
        let t = if i % 2 == 0 { 0.44 } else { 1. };
        let q = if i % 2 == 0 { 1. } else { 0.44 };
        m.quad(a - r * t, a + r * t, b + r * q, b - r * q, mat);
    }
}
fn cracks(m: &mut Mesh, lod: usize) {
    fracture(
        m,
        &[
            (7., 44.),
            (9., 39.),
            (8., 37.),
            (11., 32.),
            (10., 28.),
            (14., 25.),
            (13., 21.),
            (16., 16.),
            (15., 12.),
            (18., 7.),
            (17., -2.),
            (20., -5.),
            (19., -9.),
            (23., -13.),
            (22., -18.),
            (26., -23.),
            (24., -26.),
            (25., -33.),
        ],
        1.38,
        INKED,
    );
    if lod > 0 {
        return;
    }
    let stain = Mat::skin(0xa46f5c);
    for seam in [
        &[(13., 21.), (5., 19.), (3., 16.), (-4., 16.), (-7., 12.)][..],
        &[
            (9., 38.),
            (1., 34.),
            (0., 30.),
            (-7., 27.),
            (-10., 28.),
            (-16., 25.),
            (-15., 20.),
            (-20., 17.),
        ],
        &[(10., 28.), (16., 26.), (18., 29.), (22., 28.), (24., 31.)],
        &[(20., -5.), (27., -6.), (30., -3.), (35., -2.), (38., 3.)],
        &[(27., -6.), (29., -12.), (27., -17.), (31., -20.)],
        &[
            (22., -18.),
            (20., -22.),
            (15., -23.),
            (13., -29.),
            (9., -30.),
            (8., -34.),
            (2., -37.),
            (1., -44.),
        ],
        &[
            (-37., -9.),
            (-32., -8.),
            (-31., -5.),
            (-24., -3.),
            (-20., -5.),
            (-17., -3.),
        ],
        &[
            (-31., -5.),
            (-27., -13.),
            (-22., -14.),
            (-18., -21.),
            (-11., -22.),
            (-9., -26.),
            (-5., -27.),
            (-2., -33.),
            (2., -37.),
        ],
        &[(-27., -13.), (-28., -20.), (-24., -25.), (-24., -30.)],
        &[
            (-12., -22.),
            (-17., -27.),
            (-17., -31.),
            (-11., -36.),
            (-13., -40.),
        ],
        &[(-22., -14.), (-17., -9.), (-10., -11.), (-8., -15.)],
        &[
            (-29., 18.),
            (-26., 14.),
            (-21., 14.),
            (-20., 17.),
            (-24., 24.),
            (-23., 32.),
        ],
        &[(-10., 28.), (-12., 33.), (-9., 36.), (-10., 42.)],
    ] {
        fracture(m, seam, 0.31, stain);
    }
}

fn eye(m: &mut Mesh, d: &Motion, s: f32, main: bool) {
    let n = if main { [18, 10, 6][d.lod] } else { 6 };
    let energy = d.wind + 1.4 * d.spill;
    let fire = Mat::eye(0xff5073, energy * 1.7);
    let glass = Mat::eye(0x1e3951, 0.26 * d.life);
    let glint = Mat::eye(0xeafaff, 1.8 * d.life + energy);
    m.push(
        surface(s * 16.4, 6., 0.),
        ry(-0.385 * s) * rx(0.12) * rz(s * 0.14),
        1.,
    );

    if main {
        let lid = |i| {
            let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
            v(x * 9.5, y * (5.54 - 2.1 * x.abs()), -2.)
        };
        let mut a = lid(0);
        for i in 1..=n {
            let b = lid(i);
            let highlight = |p: Vec3| p * 1.54 + Y * p.y * 0.34 + Z * 5.6;
            m.quad(
                a,
                b,
                highlight(b),
                highlight(a),
                if i <= n / 2 {
                    BROW
                } else {
                    Mat::skin(0xcc9678)
                },
            );
            if i <= n / 2 && d.lod < 2 {
                let lash = a.lerp(b, 0.64);
                let tip = lash + v(s * (2. + lash.x * s * 0.42), 3.9 + lash.x * s * 0.23, -3.3);
                m.tri(a, b, tip, INKED);
                m.quad(a - Z, b - Z, b * 1.14 - Z, a * 1.14 - Z, INKED);
            }
            a = b;
        }
        m.ball(Vec3::ZERO, v(10.5, 5.74, 3.34), n, 5, INKED);
        m.ball(
            v(0., 0.56, -1.8),
            v(6.45, 5.61, 4.33),
            n,
            6,
            if energy > 0.32 { fire } else { glass },
        );
        m.ball(v(-0.2 * s, 0.6, -5.1), v(4.41, 4.16, 1.72), 10, 4, INKED);
        m.ball(v(-2.4, 2.6, -6.6), Vec3::splat(1.19), 6, 3, glint);
        m.ball(v(1.1, 2.9, -6.8), Vec3::splat(0.51), 5, 2, glint);
    } else {
        m.ball(
            -Z,
            v(9.6, 7., 5.1) * 0.93,
            n,
            3,
            if energy > 0.45 { fire } else { INKED },
        );
        let q = v(-1.5, 1.4, -6.);
        m.tri(q - X * 2., q + X * 2., q + Y * 3.7, glint);
    }
    m.pop();
}

// The mine dolls use the same proportions and paint as the adult mask.
fn porcelain(m: &mut Mesh, d: &Motion, main: bool, tone: Mat) {
    let fine = d.lod < 2;
    let (n, k) = if main {
        [(32, 20), (20, 12), (12, 8)][d.lod]
    } else {
        [(10, 6), (7, 4), (5, 3)][d.lod]
    };
    m.ball(Vec3::ZERO, v(39., 46., 35.), n, k, tone);
    for s in [-1., 1.] {
        if main || fine {
            eye(m, d, s, main);
        } else {
            let p = surface(s * 16., 6., 1.);
            m.tri(p - X * 9. - Z * 3., p + X * 9. - Z * 3., p + Y * 9., INKED);
        }
        if main && fine {
            m.oval(
                surface(s * 23., -8.6, -1.1),
                v(9., 5.2, 1.65),
                ry(-s * 0.57) * rx(-0.15),
                10,
                4,
                Mat::skin(0xf1c9ad),
            );
            m.ball(v(s * 5., -7., -36.), v(4.2, 3.45, 4.5), 10, 5, tone);
            m.oval(
                v(4.5 * s, -8.7, -39.8),
                v(2.26, 1.32, 1.04),
                rz(0.36 * s),
                8,
                3,
                BROW,
            );
        }
    }
    if main && fine {
        m.oval(v(0., 0., -35.), v(4.85, 12.2, 5.), rx(0.54), 14, 8, tone);
        m.ball(v(0., -5., -39.), v(6., 5.45, 5.9), 16, 9, tone);
        m.ball(v(-1.5, -3.7, -44.75), v(1.61, 0.81, 0.48), 7, 3, PEARL);
        cracks(m, d.lod);
    } else if fine || main {
        m.ball(v(0., -5., -35.), v(6., 5., 6.), 6, 3, tone);
        if d.lod == 0 {
            fracture(
                m,
                &[
                    (-9., 41.),
                    (-6., 35.),
                    (-10., 29.),
                    (-4., 23.),
                    (-6., 15.),
                    (-10., 11.),
                ],
                0.98,
                BROW,
            );
            fracture(
                m,
                &[
                    (17., 2.),
                    (15., -1.),
                    (19., -5.),
                    (18., -9.),
                    (25., -16.),
                    (24., -22.),
                ],
                1.07,
                BROW,
            );
            for s in [-1., 1.] {
                let at = surface(25. * s, 7., 1.8);
                m.tri(at, at + v(s * 7., 6., 2.), at + v(-s * 7., 4., -4.), INKED);
            }
        }
    }
    let lip = |x: f32| {
        let h = if main {
            -20.4 + 5.6 * x * x
        } else {
            -18. - 1.8 * x * x
        };
        let w = 1. - x.abs();
        let u = if main { x * 18. } else { x * 12. };
        [
            surface(
                u,
                h + w * 2.8 + 2.3 * (1. - (x.abs() * 4. - 1.).abs()).max(0.),
                1.1,
            ),
            surface(u, h + 0.44, 1.75 + 3.2 * w),
            surface(u, h - 0.71, 1.72 + 3.1 * w),
            surface(u, h - 1. - 4.1 * w, 1.4),
        ]
    };
    let n = if main {
        [16, 12, 8][d.lod]
    } else {
        [4, 4, 2][d.lod]
    };
    let mut a = lip(-1.);
    for i in 1..=n {
        let b = lip(2. * i as f32 / n as f32 - 1.);
        m.quad(a[0], b[0], b[1], a[1], if main { BROW } else { LIP });
        if main {
            m.quad(a[1], b[1], b[2], a[2], INKED);
        }
        m.quad(a[2], b[2], b[3], a[3], LIP);
        a = b;
    }
    if main {
        m.tri(
            v(-5., -22., -34.4),
            v(2., -22.2, -35.2),
            v(-2., -21.4, -35.5),
            PEARL,
        );
    }
}

fn head(m: &mut Mesh, d: &Motion) {
    porcelain(m, d, true, PEARL);
    for s in [-1., 1.] {
        m.ball(v(s * 37., 3., -1.), v(7., 12., 8.), 10, 5, BROW);
        let pivot = v(33. * s, 19., 3.);
        m.push(pivot, rz(s * (-0.19 * d.wind + 0.09 * d.spill)), 1.);
        let horn = |f: f32| {
            v(
                s * (6. + 24. * (f * 2.93).sin()),
                f * 68.,
                -11. * f - 5. * (f * 4.).sin(),
            )
        };
        let n = [16, 10, 6][d.lod];
        let sides = [10, 7, 4][d.lod];
        let ring = |f: f32| {
            let mut points = [Vec3::ZERO; 10];
            let tangent = (horn(f + 0.008) - horn(f - 0.008)).normalize();
            let right = tangent.cross(Z).normalize();
            let depth = right.cross(tangent);
            let radius = 10.8 * (1. - f.powf(1.42));
            for (j, p) in points[..sides].iter_mut().enumerate() {
                let (y, x) = (TAU * j as f32 / sides as f32).sin_cos();
                *p = horn(f) + (right * x + depth * y) * radius;
            }
            points
        };
        let mut a = ring(0.);
        m.ball(horn(0.), Vec3::splat(11.3), [10, 7, 5][d.lod], 4, EDGE);
        for i in 1..=n {
            let f = i as f32 / n as f32;
            let b = ring(f);
            for j in 0..sides {
                let k = (j + 1) % sides;
                let tint = if i <= n / 8 {
                    EDGE
                } else if j == sides * 3 / 4 {
                    DEEP
                } else {
                    ONYX
                };
                if i == n {
                    m.tri(a[j], a[k], b[j], tint);
                } else {
                    m.quad(a[j], a[k], b[k], b[j], tint);
                }
            }
            if d.lod < 2 {
                let j = sides * 3 / 4;
                taper(
                    m,
                    a[j],
                    b[j],
                    0.64,
                    0.41,
                    if i > n / 2 { EDGE } else { JADE },
                );
            }
            a = b;
        }
        for f in [0.29, 0.47, 0.63, 0.78] {
            let p = horn(f);
            taper(
                m,
                p,
                p + v(-s * (22. - 11. * f), 4., -1.),
                5.6 - 3. * f,
                0.,
                ONYX,
            );
            if f < 0.65 {
                taper(m, p, p + v(s * (18. - 7. * f), 6., 1.), 3., 0., DEEP);
            }
        }
        m.pop();
        // A feeler quivers just ahead of each mandible.
        let mut last = v(37. * s, 1., -3.);
        for i in 1..=n {
            let f = i as f32 / n as f32;
            let point = v(
                (37. + 107. * f.powf(0.75)) * s,
                1. + 47. * (2.51 * f).sin() - 27. * f.powi(6)
                    + f * (9. * (d.t * 4. + s - 1.7 * f).cos() * d.life + 8. * d.wind)
                    - f * f * (17. * d.spill + 22. * (1. - d.life)),
                -3. - 23. * f + f * f * (19. * d.wind - 14. * d.spill),
            );
            taper(m, last, point, 2.41 - 2.1 * f, 2.23 - 2.1 * f, ONYX);
            last = point;
        }
    }
}

fn doll(m: &mut Mesh, d: &Motion, at: Vec3, normal: Vec3, id: usize, r: f32) {
    let n = normal.normalize();
    let f = id as f32;
    let turn = ry(-n.x.atan2(-n.z)) * rx(n.y.clamp(-1., 1.).asin());
    let rock = 0.49 * (f * 2.3).sin() + 0.11 * (d.t * 4. + f).cos() * d.life;
    // The dolls swivel towards the opening in a staggered wave.
    let peek = ease((d.wind - 0.27 * (1. + (f * 1.7).sin())) / 0.46);
    let tilt = 0.19 * d.spill - 0.14 * peek;
    m.push(
        at,
        turn * ry(-n.x * 0.31 * peek) * rz(rock) * rx(tilt),
        r / 39.,
    );
    porcelain(
        m,
        d,
        false,
        [PEARL, Mat::skin(0xe1b598), Mat::skin(0xc3947e)][id % 3],
    );
    if d.lod == 0 {
        for s in [-1., 1.] {
            let hook = v(33. * s, -17., -10.);
            taper(m, v(46. * s, -24., 36.), hook, 9., 5., CHAFF);
            taper(m, hook, v(24. * s, -14., -30.), 5.5, 0., EDGE);
        }
    }
    m.pop();
}

fn shell(m: &mut Mesh, d: &Motion, s: f32) {
    // Paired curved shells. Their brass seam follows the same parametric
    // surface as the enamel panels so it stays attached throughout the lift.
    let n = [20, 12, 7][d.lod];
    let k = [12, 8, 4][d.lod];
    let at = |i: usize, j: usize| {
        let theta = 2.58 * i as f32 / n as f32 - 1.27;
        let arc = 0.42 + 1.02 * j as f32 / k as f32;
        v(
            s * 99. * arc.sin() * theta.cos(),
            89. * arc.cos() * theta.cos(),
            119. * theta.sin(),
        )
    };
    let hinge = v(s * 86., -2., 0.);
    m.push(hinge, rz(-s * (0.32 * d.wind + 0.76 * d.spill)), 1.);
    m.push(-hinge, Quat::IDENTITY, 1.);
    for i in 0..n {
        for j in 0..k {
            let (a, b, c, e) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            // A broad petrol sheen grades through green into indigo.
            // Put the tint and ellipsoid normal on each corner so a glint
            // follows the viewer instead of breaking at the panel borders.
            let first = m.vertices.len();
            let [p, q, r, w] = if s > 0. { [a, b, c, e] } else { [a, e, c, b] };
            m.quad(p, q, r, w, DEEP);
            for (index, point) in [p, q, r, p, r, w].into_iter().enumerate() {
                let normal = m.normal(point / v(99. * 99., 89. * 89., 119. * 119.));
                let green = (1. - ((point.y - 45.) / 34.).powi(2)).max(0.)
                    * (1. - ((point.z + 14.) / 96.).powi(2)).max(0.);
                let blue = (1. - ((point.y - 57.) / 45.).powi(2)).max(0.);
                let vertex = &mut m.vertices[first + index];
                vertex.normal = normal.to_array();
                vertex.rgba = [
                    (17. + 12. * green) as u8,
                    (26. + 72. * green + 10. * blue) as u8,
                    (39. + 24. * blue + 27. * green) as u8,
                    255,
                ];
            }
            for (edge, x, y) in [
                (j == 0, a, b),
                (j + 1 == k, e, c),
                (i == 0, a, e),
                (i + 1 == n, b, c),
            ] {
                if !edge {
                    continue;
                }
                m.quad(x, y, y * 0.93, x * 0.93, ONYX);
                taper(m, x, y, 1.43, 1.43, EDGE);
            }
            if d.lod == 0 {
                // Enamel chips interrupt the glints on the flanks.
                let offset = (a + b + c + e).normalize() * 0.56;
                let t = a.lerp(c, 0.41) + offset;
                if (i * 29 + j * 17) % 7 == 0 {
                    m.tri(
                        t,
                        t + Y * 0.56,
                        b.lerp(c, 0.3) + offset,
                        if j % 2 == 0 { JADE } else { EDGE },
                    );
                }
                if j == 6 && i > 5 && i < 12 && i % 3 != 0 {
                    m.tri(t, t + Y * 0.69, c + offset, Mat::metal(0x7fb6ae));
                }
            }
        }
    }
    m.pop();
    m.pop();
}

fn abdomen(m: &mut Mesh, d: &Motion) {
    let n = [17, 12, 7][d.lod];
    m.ball(Vec3::ZERO, v(81., 67., 109.), n, n, Mat::flesh(0x492c39));
    for j in 0..if d.lod < 2 { 6 } else { 3 } {
        let f = j as f32 / if d.lod < 2 { 5. } else { 2. };
        let h = (f - 0.5) * 1.56;
        let q = (1. - h * h).sqrt();
        m.oval(
            v(0., -4., h * 100.),
            v(83. * q, 68. * q, 23.),
            rx(-h * 0.46),
            n,
            6,
            if j % 2 == 0 {
                CHAFF
            } else {
                Mat::flesh(0x372134)
            },
        );
    }
    let bulb = v(0., -47., 103.);
    m.tube(v(0., -27., 86.), bulb, 19., 13., n, ONYX);
    taper(m, bulb, v(0., -58., 119.), 13., 8., EDGE);
    taper(m, v(0., -58., 119.), v(0., -83., 132.), 8., 0., ONYX);
    if d.lod < 2 {
        for j in 0..48 {
            let a = j as f32 * 2.4;
            let b = (j % 7) as f32 * 0.16;
            let p = v(
                69. * a.cos() * b.cos(),
                -62. * b.sin(),
                91. * a.sin() * b.cos(),
            );
            taper(
                m,
                p,
                p + v(24. * a.cos(), -23., 26. * a.sin()),
                4.,
                0.,
                if j % 3 == 0 { ONYX } else { CHAFF },
            );
        }
    }
    for s in [-1., 1.] {
        shell(m, d, s);
        // Rows of small faces are pressed between the chitin and soft belly.
        let count = [6, 5, 3][d.lod];
        for j in 0..count {
            let f = j as f32 / (count - 1) as f32;
            let t = f * 2.08 - 1.03;
            let at = v(75. * t.cos() * s, 1. - 6. * f, 103. * t.sin());
            let normal = v(s * t.cos(), -0.21, t.sin());
            doll(m, d, at, normal, j + if s > 0. { 3 } else { 0 }, 14.);
        }
    }
    // Staggered crown of dolls, continuing down the exposed rear seam.
    let rings = [9, 7, 5][d.lod];
    for i in 0..rings {
        let f = i as f32 / (rings - 1) as f32;
        let t = 3.03 * f - 1.08;
        let normal = v(0., t.cos(), t.sin());
        let origin = v(0., 75. * t.cos(), 111. * t.sin());
        let paired = i % 3 != 0;
        for s in if paired { &[-1., 1.][..] } else { &[0.][..] } {
            let id = 2 * i + usize::from(*s > 0.);
            let offset = v((13. + 5. * t.cos()) * s, 0., 1.9 * s);
            let mine_lift = if matches!(id, 4..=6) {
                d.wind * 11. + d.spill * 21.
            } else {
                0.
            };
            doll(
                m,
                d,
                origin + offset + normal * mine_lift,
                normal + X * s * 0.28,
                id,
                if paired { 15.2 } else { 18.7 },
            );
        }
    }
}

fn leg(m: &mut Mesh, d: &Motion, p: &Pose, s: f32, i: usize, center: Vec3) {
    // Alternating tripods hold at least three hooked tarsi on the ground.
    let offset = if (s > 0.) ^ (i == 1) { 0.5 } else { 0. };
    let gait = p.speed.clamp(0., 1.) * d.life;
    let step = super::brood::scuttle(p, 2, offset, 0.54, 0.24) * (100. * gait);
    let fold = ease((p.dead - 0.084 * i as f32) / 0.81);
    let hip = center + v(51. * s, -23., [-58., 0., 59.][i]);
    let toe = v(
        ([102., 142., 111.][i] + 9. * fold) * s,
        11.,
        [-119., -27., 92.][i],
    ) + step;
    let knee = v(
        ([73., 104., 84.][i] + 18. * fold + 0.25 * step.y) * s,
        82. - d.wind * 9. - 38. * fold,
        [-92., -16., 80.][i],
    ) + 0.47 * step;
    let ankle = toe + v(-12. * s, 9., 8. + 0.25 * step.y);
    let mid = knee.lerp(ankle, 0.59) + v(3. * s, 2., -3.);
    let n = [9, 6, 4][d.lod];
    for (a, b, r, q) in [
        (hip, knee, 10.2, 6.6),
        (knee, mid, 7., 6.),
        (mid, ankle, 5.6, 2.7),
        (ankle, toe, 3.4, 3.),
    ] {
        m.tube(a, b, r, q, n, if a == hip { DEEP } else { ONYX });
        if d.lod == 0 {
            m.ball(b, Vec3::splat(q * 1.18), n, 4, ONYX);
            let outer = (b - a).cross(Z).normalize_or_zero();
            taper(m, a + outer * r, b + outer * q, 0.73, 0.38, EDGE);
            m.tube(b.lerp(a, 0.1), b, q * 1.19, q * 1.11, 5, EDGE);
        }
    }
    for j in 0..if d.lod == 2 { 2 } else { 6 } {
        let f = (j as f32 + 1.) / 7.;
        let base = knee.lerp(ankle, f);
        let side = if j % 2 == 0 { s } else { -s };
        taper(m, base, base + v(side * 10., -12., -5.), 3.6, 0., ONYX);
    }
    for side in [-1., 1.] {
        let hook = toe + v(side * 4., 0.7, -7.);
        let tip = hook + v(1.3 * side, -11.7, -3.);
        taper(m, toe, hook, 3.5, 2.3, ONYX);
        let arc = hook + v(side * 0.9, -4., -4.6);
        taper(m, hook, arc, 2.7, 1.9, ONYX);
        taper(m, arc, tip, 2., 0., ONYX);
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let first = m.vertices.len();
    let t = p.time + (p.id % 193) as f32 * 2.39996;
    let fall = ease(p.dead);
    let life = 1. - fall;
    let wind = ease(attack / 0.56) * (1. - ease((attack - 0.64) / 0.09)) * tension;
    let spill = ease((attack - 0.64) / 0.09) * (1. - ease((attack - 0.79) / 0.21)) * tension;
    let d = Motion {
        t,
        wind,
        spill,
        life,
        lod: if p.distance > 22. || p.dead > 0.91 {
            2
        } else if p.distance > 9. {
            1
        } else {
            0
        },
    };
    let gait = p.speed.clamp(0., 1.) * life;
    let support = (2. * p.stride).sin() * gait;
    let recoil = ease((attack - 0.72) / 0.08) * (1. - ease((attack - 0.8) / 0.2)) * tension;
    let center = v(
        2.4 * support,
        89. - 2.2 * (4. * p.stride - 0.85).cos() * gait + 2. * (t * 3.).sin() * life - 8. * wind
            + 6. * spill
            - 6. * recoil
            - 51. * fall,
        19.,
    );
    m.push(p.pos, ry(-p.yaw), 0.01);
    for s in [-1., 1.] {
        for i in 0..3 {
            leg(m, &d, p, s, i, center);
        }
    }
    m.push(
        center,
        rz(0.031 * support - 0.45 * fall) * rx(-0.042 * wind + 0.049 * spill - 0.047 * recoil),
        1.,
    );
    abdomen(m, &d);
    m.ball(
        v(0., 0., -87.),
        v(51., 49., 35.),
        [14, 9, 6][d.lod],
        [8, 6, 4][d.lod],
        CHAFF,
    );
    let at = v(
        0.,
        3. + 5. * wind - 4. * spill,
        -119. + 7. * p.hurt * life - 5. * spill,
    );
    let cant = 0.21 + 0.073 * (t * 1.93).sin() * life - 0.31 * wind + 0.1 * spill;
    m.push(
        at,
        rz(cant)
            * rx(0.121 + 0.1 * wind - 0.081 * spill + 0.16 * p.hurt * life)
            * ry((t * 1.8).sin() * 0.067 * life),
        1.,
    );
    head(m, &d);
    if wind + spill > 0.1 {
        m.light(v(0., 22., -39.), 0xff3466, (wind + spill) * 1.21, 115.);
    }
    m.pop();
    m.pop();
    m.pop();
    if fall > 0. {
        for pt in &mut m.vertices[first..] {
            let h = pt.pos[1] - p.pos.y;
            let pad = 0.02 * ease(p.dead / 0.15);
            let h = if h < pad { pad / (2. - h / pad) } else { h };
            pt.pos[1] = p.pos.y + h * (1. - 0.48 * fall);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bisque_collapse_keeps_shell_above_floor() {
        let mut m = Mesh::default();
        for i in 0..=12 {
            let dead = i as f32 / 12.;
            m.clear(Vec3::ZERO, X, Y);
            draw(
                &mut m,
                &Pose {
                    kind: 38,
                    dead,
                    attack: 0.7,
                    yaw: 1.3,
                    pos: Y * 2.,
                    ..Default::default()
                },
            );
            let max = m.vertices.iter().map(|p| p.pos[1]).fold(0., f32::max);
            assert!(m.vertices.iter().all(|p| p.pos[1] >= 2.));
            if dead == 1. {
                assert!(max < 2.9 && m.lights.is_empty());
            }
        }
    }
    #[test]
    fn bisque_tripod_and_shell() {
        let mut m = Mesh::default();
        for (distance, budget) in [(3., 72000), (12., 42000), (31., 14500)] {
            for i in 0..=20 {
                let f = i as f32 / 20.;
                m.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut m,
                    &Pose {
                        kind: 38,
                        distance,
                        attack: f,
                        time: 0.41 * i as f32,
                        stride: TAU * f,
                        speed: 1.,
                        ..Default::default()
                    },
                );
                assert!(m.vertices.len() < budget, "{distance} {}", m.vertices.len());
                assert!(
                    m.vertices
                        .iter()
                        .all(|p| Vec3::from_array(p.pos).is_finite()
                            && Vec3::from_array(p.normal).is_finite()
                            && p.pos[1] >= -0.0001)
                );
                assert!(m.vertices.iter().filter(|p| p.pos[1] < 0.001).count() >= 6);
            }
        }
    }
}
