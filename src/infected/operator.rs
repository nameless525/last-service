//! The switchboard is still taking calls. Coordinates follow the tailor's
//! pattern, 615 units from the floor to the crown, facing -Z.
use super::lure::cord;
use super::*;

const UNIT: f32 = 2.37 / 615.;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const DARK: Mat = Mat::cloth(0x100e18);
const ENAMEL: Mat = Mat::metal(0x171522);
const STEEL: Mat = Mat::metal(0x49424a);
const BAKELITE: Mat = Mat::skin(0x1e1923);
const OCHRE: Mat = Mat::metal(0x926039);
const BRASS: Mat = Mat::metal(0xe8b56d);
const CHINA: Mat = Mat::skin(0xeed8bc);
const LACE: Mat = Mat::cloth(0xffe5c0);
const VELVET: Mat = Mat::cloth(0x322932);
const SABLE: Mat = Mat::cloth(0x211d28);
const CRACK: Mat = Mat::skin(0x6b4242);
const EYE: Mat = Mat::skin(0x170912);

struct Rig {
    t: f32,
    close: bool,
    far: bool,
    live: f32,
    move_amt: f32,
    charge: f32,
    kick: f32,
    lift: [f32; 3],
    burst: [f32; 3],
    gaze: Vec3,
    head: Vec3,
    tilt: Quat,
}

// Wrap a succession of shaped sections with smooth normals. A vertex can
// carry its own dye, used here for the glazing and the depth of the pleats.
fn wrap(
    m: &mut Mesh,
    n: usize,
    rows: usize,
    mat: Mat,
    section: impl Fn(usize, f32) -> (Vec3, Vec3),
) {
    let sample = |row: usize| {
        let mut points = [(Vec3::ZERO, Vec3::ZERO); 96];
        for (i, pt) in points[..n].iter_mut().enumerate() {
            *pt = section(row, i as f32 * TAU / n as f32);
        }
        points
    };
    let mut before = sample(0);
    let mut here = before;
    let mut prev = [(Vec3::ZERO, [0.; 3], [0; 4]); 96];
    for j in 0..rows {
        let after = if j + 1 < rows { sample(j + 1) } else { here };
        let mut row = prev;
        for i in 0..n {
            let tangent = here[(i + 1) % n].0 - here[(i + n - 1) % n].0;
            let normal = m.normal((after[i].0 - before[i].0).cross(tangent));
            let (p, c) = here[i];
            row[i] = (p, normal.to_array(), [c.x as u8, c.y as u8, c.z as u8, 255]);
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let [a, b, c, d] = [prev[i], row[i], row[k], prev[k]];
                let first = m.vertices.len();
                m.quad(a.0, b.0, c.0, d.0, mat);
                for (vert, (_, normal, tint)) in
                    m.vertices[first..].iter_mut().zip([a, b, c, a, c, d])
                {
                    vert.normal = normal;
                    vert.rgba = tint;
                }
            }
        }
        prev = row;
        before = here;
        here = after;
    }
}
fn spot(x: f32, y: f32) -> f32 {
    (-x * x - y * y).exp()
}

// Entry coordinates are height, half-width, facial depth and rear depth.
const MASK: [(f32, f32, f32, f32); 19] = [
    (-40., 3., 26., -17.),
    (-39., 10., 30., -10.),
    (-36., 15., 33., 2.),
    (-32., 19., 34., 11.),
    (-27., 23., 34., 19.),
    (-22., 26., 35., 25.),
    (-17., 29., 35., 31.),
    (-12., 31., 35., 35.),
    (-8., 33., 35., 38.),
    (-4., 34., 35., 40.),
    (0., 35., 35., 41.),
    (5., 35., 35., 42.),
    (10., 35., 36., 42.),
    (15., 35., 37., 41.),
    (21., 34., 36., 39.),
    (27., 32., 34., 36.),
    (34., 28., 30., 31.),
    (41., 20., 22., 26.),
    (46., 6., 9., 10.),
];
fn sculpt(x: f32, y: f32) -> f32 {
    let x = x.abs();
    4.3 * spot((x - 14.) / 9., (y - 2.) / 8.)
        - 4.5 * spot(x / 4.2, (y + 4.) / 13.)
        - 2.9 * spot((x - 18.) / 11., (y + 10.) / 7.)
        - 1.6 * spot(x / 8., (y + 33.) / 5.)
        - 1.8 * spot((x - 13.) / 10., (y - 12.) / 4.)
}
fn glaze(x: f32, y: f32, height: f32) -> Vec3 {
    let i = MASK.partition_point(|r| r.0 < y).clamp(1, MASK.len() - 1);
    let (a, w, f, b) = MASK[i - 1];
    let (y1, w1, f1, b1) = MASK[i];
    let t = (y - a) / (y1 - a);
    let (w, f, b) = (w + (w1 - w) * t, f + (f1 - f) * t, b + (b1 - b) * t);
    let c = (1. - (x / w).powi(2)).max(0.).sqrt();
    v(
        x,
        y,
        (b - f) * 0.5 - (b + f) * 0.5 * c + sculpt(x, y) - height,
    )
}
fn mask(m: &mut Mesh, r: &Rig) {
    let at = m.vertices.len();
    if r.far {
        m.ball(v(0., 2., 1.), v(35., 43., 36.), 10, 6, CHINA);
    } else {
        wrap(
            m,
            if r.close { 44 } else { 24 },
            MASK.len(),
            CHINA,
            |j, a| {
                let (s, c) = a.sin_cos();
                let (y, w, f, b) = MASK[j];
                let x = w * s;
                let z = (b - f) * 0.5 - (b + f) * 0.5 * c + sculpt(x, y) * ease(c * 2.);
                let d = x.abs() - 14.;
                let mut tint = v(244., 223., 196.);
                if c > 0. {
                    tint = tint.lerp(
                        v(191., 93., 88.),
                        0.6 * spot((d - 4.) / 11., (y + 10.) / 7.),
                    );
                    tint = tint.lerp(
                        v(67., 26., 38.),
                        (1.47 * spot(d / 13., (y - 1.) / 12.)).min(1.),
                    );
                    tint = tint.lerp(v(132., 63., 43.), 0.62 * spot(x / 7., (y + 14.) / 3.));
                    tint = tint.lerp(v(137., 59., 49.), 0.42 * spot(x / 12., (y + 22.) / 5.));
                }
                tint *= 1.
                    - 0.3 * ease((y - 18.) / 18.)
                    - 0.36 * ease((-28. - y) / 11.)
                    - 0.3 * ease((z + 15.) / 40.);
                (v(x, y, z), tint)
            },
        );
        m.ball(v(0., -10., -38.), v(4.2, 4.6, 5.), 10, 6, CHINA);
        for s in [-1., 1.] {
            m.ball(
                v(s * 3., -12., -37.),
                v(2.9, 2.4, 3.),
                8,
                4,
                Mat::skin(0xd5a686),
            );
            m.oval(
                v(s * 2.9, -13., -39.5),
                v(1.55, 0.8, 0.85),
                rz(s * 0.56),
                6,
                3,
                EYE,
            );
        }
    }
    // The enamel lips peel apart in the reverse order to the dial.
    let open = r.charge * 3.3 + r.kick * 3.;
    if r.far {
        m.ball(
            v(0., -21., -32.),
            v(11., 2.6 + open, 3.2),
            6,
            3,
            Mat::skin(0x8b1722),
        );
    } else {
        let smile = |u: f32| {
            let w = 1. - u * u;
            let x = u * (13. + r.charge * 3.);
            let y = -22. + u * u * (6. + r.charge * 2.) + u * 0.6;
            let up = y + 1.3 * w;
            let down = y - w * (0.52 + open);
            [
                glaze(x, up + 0.18 + w * (1.8 - 1.2 * spot(x / 1.7, 0.)), 0.72),
                glaze(x, up, 0.86 + 2.2 * w),
                glaze(x, down, 0.74 + 2.1 * w),
                glaze(x, down - 0.16 - 2.1 * w, 0.55),
            ]
        };
        let mut last = smile(-0.998);
        for j in 1..=20 {
            let next = smile(j as f32 * 0.0998 - 0.998);
            for (i, tint) in [0x942027, 0x290c1c, 0xc5343a].into_iter().enumerate() {
                m.quad(last[i], next[i], next[i + 1], last[i + 1], Mat::skin(tint));
            }
            last = next;
        }
        if r.close {
            for points in [
                &[(-8., 30.), (-7., 22.), (-3., 18.), (-5., 14.), (0., 8.)][..],
                &[(-4., 17.), (2., 19.), (6., 18.)],
                &[
                    (23., -5.),
                    (22., -9.),
                    (24., -12.),
                    (19., -14.),
                    (18., -19.),
                ],
                &[
                    (-18., -14.),
                    (-17., -20.),
                    (-12., -24.),
                    (-14., -26.),
                    (-10., -32.),
                ],
                &[(-12., -24.), (-7., -25.), (-5., -28.)],
            ] {
                for ab in points.windows(2) {
                    let [(x, y), (xx, yy)] = [ab[0], ab[1]];
                    taper(m, glaze(x, y, 0.41), glaze(xx, yy, 0.41), 0.29, 0.19, CRACK);
                }
            }
        }
    }
    // Map porcelain texture in metres despite the pattern units.
    m.push(Vec3::ZERO, Quat::IDENTITY, 1. / UNIT);
    m.head_surface(at);
    m.pop();
    for s in [-1., 1.] {
        let n = if r.close {
            15
        } else if r.far {
            6
        } else {
            9
        };
        let h = v(14. * s, 1., -30.3);
        let blink = ease(((r.t * 1.21 + 1.78 + s * 0.022).cos() - 0.993) * 152.) * (1. - r.charge);
        let wide = 1. + r.charge * 0.1 - 0.96 * blink;
        let mut g = r.gaze;
        g.x += 0.067 * (r.t * 2.4).sin().tanh();
        let iris = h + v(-s * 0.65 + 2.9 * g.x, (-0.35 + 3.6 * g.y) * wide, -8.75);
        m.oval(
            h + Z * 1.2,
            v(12.1, 6.2, 12.),
            ry(-s * 0.32) * rx(TAU / 4.),
            n,
            5,
            Mat::skin(0x391c26),
        );
        m.ball(
            h,
            v(8.9, 8.35 * wide, 9.1),
            n,
            if r.close { 9 } else { 4 },
            Mat::eye(0xffeee0, 0.32 * r.live),
        );
        m.oval(iris, v(6.4, 1.8, 6.5 * wide), rx(TAU / 4.), n, 4, EYE);
        if !r.far {
            m.oval(
                iris - Z * 0.5,
                v(5.4, 1.65, 5.5 * wide),
                rx(TAU / 4.),
                n,
                4,
                Mat::eye(0x81a9b4, (0.41 + 0.96 * r.charge) * r.live),
            );
            let size = 4.25 - 1.83 * r.charge;
            m.oval(
                iris - Z * 1.45,
                v(size, 1., size * wide),
                rx(TAU / 4.),
                n,
                4,
                Mat::skin(0x080514),
            );
            for up in [-1., 1.] {
                let edge = std::array::from_fn::<_, 13, _>(|i| {
                    let u = i as f32 / 6. - 1.;
                    let a = (1. - u * u).sqrt();
                    let y = up * 7.4 * wide * a + u * 0.92;
                    let z = -(1. - u * u - (y / (8.35 * wide)).powi(2)).max(0.).sqrt() * 9.1;
                    (h + v(9.45 * u * s, y, z - 1.2 + 1.8 * u), 0.9 + a * 0.61)
                });
                cord(m, &edge, if r.close { 5 } else { 3 }, |_, _| {
                    if up > 0. { EYE } else { CRACK }
                });
            }
            let brow = std::array::from_fn::<_, 10, _>(|i| {
                let u = i as f32 / 9.;
                (
                    glaze(
                        (5. + 20. * u) * s,
                        13. - 1.6 * u
                            + 4.2 * (u * std::f32::consts::PI).sin()
                            + r.charge * (3. - s * 2.),
                        0.77,
                    ),
                    1.16 - u,
                )
            });
            cord(m, &brow, 4, |_, _| CRACK);
        }
        m.ball(
            iris + v(1.8, 1.9 * wide, -2.3),
            v(1.53, 1.53 * wide, 0.77),
            6,
            3,
            Mat::eye(0xfffffa, 3. * r.live),
        );
        if r.close {
            m.ball(
                iris + v(-2., -2.1 * wide, -2.1),
                v(0.61, 0.61 * wide, 0.45),
                5,
                3,
                Mat::eye(0xd3edff, 2. * r.live),
            );
        }
    }
}

fn handset(m: &mut Mesh, r: &Rig, s: f32, signal: f32, fire: f32) {
    // Curved Bakelite spine, flared earpieces with living cartilage inside.
    let n = if r.close {
        10
    } else if r.far {
        5
    } else {
        8
    };
    if r.far {
        m.beam(Y * 40., -Y * 40., 14., 14., BAKELITE);
    } else {
        cord(
            m,
            &[
                (-Y * 40. - Z * 6., 11.),
                (-Y * 30. - Z * 2., 10.),
                (-Y * 20., 8.),
                (Y * 20., 8.),
                (Y * 30. - Z * 2., 10.),
                (Y * 40. - Z * 6., 11.),
            ],
            8,
            |_, i| if i == 6 { STEEL } else { BAKELITE },
        );
    }
    for top in [-1., 1.] {
        m.push(Y * (top * 39.), rx(-top * 0.14), 1.);
        let light = signal * 0.76 + 3.8 * fire;
        if r.far {
            m.ball(-Z * 9., v(18., 18., 14.), n, 4, ENAMEL);
            m.tube(-Z * 19., -Z * 25., 12., 10., n, Mat::eye(0xffaf81, light));
        } else {
            let profile = [
                (3., 5.),
                (12., 2.),
                (16., -4.),
                (18., -12.),
                (17., -18.),
                (14.5, -21.),
                (11.5, -21.5),
                (10., -16.),
            ];
            m.push(Vec3::ZERO, rx(-TAU / 4.), 1.);
            wrap(m, n, profile.len(), ENAMEL, |i, a| {
                let (w, h) = profile[i];
                let col = match i {
                    4 => v(70., 62., 62.),
                    6 => v(101., 84., 73.),
                    _ => v(24., 20., 28.),
                };
                (v(w * a.sin(), -h, -w * a.cos()), col)
            });
            m.pop();
            m.ball(Z * 4., v(8., 8., 3.), n, 3, BAKELITE);
            m.tube(-Z * 14., -Z * 18.8, 11., 10.8, n, Mat::eye(0xa74336, light));
            let ear = Mat::eye(0xeab893, light);
            if r.close {
                let fold = [
                    (-4., 1., 1.),
                    (-5., 5., 1.4),
                    (-3., 8., 1.7),
                    (1., 8., 1.7),
                    (4., 6., 1.5),
                    (5., 2., 1.7),
                    (4., -2., 1.6),
                    (1., -7., 2.2),
                    (-2., -7., 2.),
                    (-3., -4., 0.9),
                ];
                cord(
                    m,
                    &fold.map(|(x, y, w)| (v(s * x, y, -20.), w)),
                    5,
                    |_, _| ear,
                );
                let inner = [(-4., 3.), (-1., 4.), (2., 2.), (1., -1.), (-2., -4.)];
                cord(
                    m,
                    &inner.map(|(x, y)| (v(s * x, y, -20.), 1.16)),
                    4,
                    |_, _| ear,
                );
                m.ball(
                    v(-s * 1.5, -0.6, -19.),
                    v(2.8, 2.5, 1.1),
                    6,
                    3,
                    Mat::eye(0x351727, light),
                );
            } else {
                m.ball(-Z * 19., v(6.4, 8.5, 2.), 6, 3, ear);
            }
        }
        if fire > 0.001 || signal > 0.001 {
            m.glow(
                -Z * 24.,
                24. + fire * 32.,
                0xff487e,
                signal * 0.23 + fire * 1.9,
            );
        }
        m.pop();
    }
    // Four fingers wrap around the near side. The opposing thumb lies
    // behind the receiver, raised clear of the switchhook.
    let wrist = v(-s * 31., 0., 6.);
    m.oval(
        v(-s * 14., 0., 8.),
        v(21., 12., 8.2),
        ry(0.24 * s),
        if r.close { 9 } else { 6 },
        4,
        CHINA,
    );
    if r.far {
        m.ball(v(s * 5., 0., -3.), v(9., 13., 8.), 5, 3, CHINA);
        return;
    }
    let thumb = [
        (wrist, 5.),
        (v(-s * 18., 9., 6.), 5.1),
        (v(-s * 12., 16., 0.), 4.),
        (v(-s * 8., 16., -6.), 2.9),
        (v(-s * 7., 16., -8.), 1.1),
    ];
    cord(m, &thumb, 6, |_, _| CHINA);
    for j in 0..4 {
        let row = j as f32 - 1.5;
        let spread = row * (6.2 + 0.7 * signal);
        let end = [-5., -8., -6., -3.][j] + 2.4 * fire;
        let phalanges = [
            (v(-9. * s, row * 5., 10.), 4.1),
            (v(6. * s, spread, 8.), 3.4),
            (v(12. * s, spread - 0.7, 1.), 3.1),
            (v(9. * s, spread, -7.), 2.8),
            (v(2. * s, spread + 0.7, -10.), 2.76),
            (v(end * s, spread, -11.), 2.41),
            (v((end - 2.) * s, spread - 0.5, -10.), 0.71),
        ];
        cord(m, &phalanges, if r.close { 5 } else { 4 }, |i, _| {
            if i == 2 { Mat::skin(0xc4a18b) } else { CHINA }
        });
        if r.close {
            m.oval(
                v((end + 1.) * s, spread, -13.1),
                v(2.8, 1.8, 0.63),
                ry(-s * 0.15),
                5,
                3,
                Mat::skin(0xffedd2),
            );
        }
    }
}
fn arm(m: &mut Mesh, r: &Rig, p: &Pose, s: f32, k: usize) {
    let shoulder = v(45. * s, 474. - k as f32 * 13., 21. - k as f32 * 15.);
    let hinge = [
        v(138. * s, 431., 13.),
        v(129. * s, 364., 10.),
        v(66. * s, 371., -14.),
    ][k];
    let hold = [
        v(211. * s, 511., -16.),
        v(236. * s, 354., -31.),
        v(181. * s, 228., -63.),
    ][k];
    let lift = r.lift[k];
    let hit = r.burst[k];
    let fall = 1. - r.live;
    let u = k as f32;
    let beat = 2.14 * r.t - u * 0.74 + 0.63 * s;
    let stride = s * r.move_amt * (p.stride - u * 0.63).sin();
    let flinch = p.hurt * (0.25 + 0.12 * s) * r.live;
    let swing = s
        * (0.059 * beat.sin()
            + 0.08 * stride
            + 0.13 * hit
            + flinch
            + lift * [0.34, 0.43, 0.52][k]
            + p.climb * 0.32
            - fall * [0.97, 0.61, 0.15][k]);
    let upper = ry(s * (0.099 * stride + lift * 0.32 - hit * 0.21)) * rz(swing);
    let elbow = shoulder + upper * (hinge - shoulder);
    let lower = ry(s * (0.1 * stride + lift * [0.67, 0.83, 0.93][k] - hit * 0.25))
        * rx(lift * [-0.24, 0., 0.28][k])
        * rz(s
            * (0.055 * (beat - 0.52).cos() + 0.06 * stride + lift * [0.1, 0.35, 0.49][k]
                - fall * 1.04
                + flinch
                + hit * 0.23));
    let hand = elbow + lower * (hold - hinge);
    let grip = ry(s * (0.32 + 0.16 * lift - 0.1 * hit))
        * rz(s
            * ([-0.13, 0.08, -0.22][k]
                + 0.09 * (beat - 0.72).sin()
                + 0.19 * stride
                + lift * [0.18, -0.18, 0.29][k]
                + 0.33 * hit
                - 0.76 * fall))
        * rx(0.06 * beat.cos() - 0.26 * hit - 0.37 * fall);
    let wrist = hand + grip * v(-s * 31., 0., 6.);
    let dir = (wrist - elbow).normalize_or(X * s);
    let n = if r.close {
        10
    } else if r.far {
        5
    } else {
        7
    };
    if k == 2 && !r.far {
        let seam = shoulder.lerp(elbow, 0.47);
        m.push(
            shoulder,
            Quat::from_rotation_arc(-Y, (elbow - shoulder).normalize()),
            1.,
        );
        let rings = [
            (-53., 9.),
            (-49., 13.),
            (-42., 13.),
            (-39., 15.),
            (-25., 19.),
            (-8., 21.),
            (6., 19.),
            (15., 12.),
            (17., 3.),
        ];
        wrap(
            m,
            if r.close { 24 } else { 12 },
            rings.len(),
            VELVET,
            |i, a| {
                let (h, w) = rings[i];
                let fold = (a * 8. + h * 0.059).cos();
                let w = w + fold * 1.7;
                (
                    v(w * a.sin(), h, -w * a.cos()),
                    v(55., 45., 52.) * (0.83 + 0.33 * fold),
                )
            },
        );
        m.pop();
        m.tube(seam, elbow, 11., 8., n, SABLE);
        for i in [0., 0.55, 0.67, 0.89] {
            let pt = seam.lerp(elbow, i);
            m.tube(
                pt,
                pt + (elbow - seam) * 0.076,
                12.7 - i * 3.,
                12. - i * 3.,
                n,
                VELVET,
            );
        }
    } else {
        m.tube(shoulder, elbow, 5.8, 7., n, ENAMEL);
        if r.close {
            let pin = shoulder.lerp(elbow, 0.19);
            m.tube(shoulder, pin, 9.8, 8., n, STEEL);
            m.tube(pin, pin.lerp(elbow, 0.042), 8., 7.9, n, OCHRE);
        }
    }
    m.ball(elbow, Vec3::splat(9.3), n, 4, BAKELITE);
    m.tube(elbow, wrist, 7.4, 4.3, n, ENAMEL);
    if !r.far {
        m.tube(elbow - Z * 7., elbow - Z * 9.4, 5.2, 4.6, n, OCHRE);
        m.ball(elbow - Z * 9.4, v(2.4, 2.4, 1.2), 6, 3, BRASS);
        m.tube(wrist - dir * 18., wrist - dir * 15., 6.8, 6.8, n, OCHRE);
        m.tube(wrist - dir * 15., wrist - dir * 9., 7., 7., n, STEEL);
    }
    m.tube(wrist - dir * 10., wrist + dir * 4., 7.6, 10., n, LACE);
    if r.close {
        let right = dir.cross(Z).normalize_or(Y);
        let up = dir.cross(right);
        for i in 0..9 {
            let a = i as f32 * TAU / 9.;
            m.ball(
                wrist + dir * 3. + (up * a.cos() + right * a.sin()) * 8.1,
                Vec3::splat(3.4),
                4,
                2,
                LACE,
            );
        }
    }
    m.push(hand, grip, 1.);
    handset(m, r, s, lift, hit);
    m.pop();
}

fn dial(m: &mut Mesh, r: &Rig) {
    m.push(v(0., 450., -32.), rz(2.86 * r.charge - 0.36 * r.kick), 1.);
    let n = if r.close {
        32
    } else if r.far {
        10
    } else {
        16
    };
    m.tube(Z * 8., -Z * 9., 30., 32., n, ENAMEL);
    m.tube(-Z * 8., -Z * 12., 31., 29., n, BRASS);
    if !r.far {
        m.tube(-Z * 12., -Z * 12.6, 27., 27., n, OCHRE);
        m.tube(-Z * 13., -Z * 15., 14., 13., n, ENAMEL);
    }
    m.ball(-Z * 14., v(12., 12., 5.), n / 2, 4, BRASS);
    for j in 0..10 {
        let a = j as f32 * 0.567 + 0.41;
        let at = v(20.6 * a.sin(), 20.6 * a.cos(), -13.);
        if r.close {
            m.tube(at + Z, at - Z, 6., 5.9, 10, BRASS);
        }
        m.tube(
            at - Z,
            at - Z * 1.6,
            4.9,
            4.8,
            if r.far { 4 } else { 8 },
            DARK,
        );
        if !r.far {
            let power = ease(11. * r.charge - j as f32);
            m.ball(
                at - Z * 2.,
                v(2.1, 2.1, 0.6),
                5,
                3,
                Mat::eye(0xff487e, power * 2.1),
            );
        }
    }
    m.pop();
}
fn gown(m: &mut Mesh, r: &Rig, p: &Pose) {
    // Waist darts open into knife pleats. The lower fabric follows the
    // forward and rear foot separately and rolls out over the leading shin.
    let rings = [
        (45., 74., 64.),
        (49., 75., 65.),
        (55., 74., 64.),
        (102., 72., 63.),
        (170., 70., 60.),
        (236., 66., 55.),
        (308., 59., 47.),
        (350., 51., 42.),
        (376., 41., 31.),
        (388., 31., 25.),
        (391., 29., 25.),
        (393., 30., 25.),
        (399., 30., 26.),
        (401., 28., 24.),
        (413., 30., 25.),
        (434., 39., 33.),
        (453., 43., 36.),
        (469., 48., 32.),
        (486., 52., 26.),
        (496., 47., 24.),
        (504., 20., 18.),
        (508., 12., 12.),
    ];
    let n = if r.close {
        72
    } else if r.far {
        12
    } else {
        32
    };
    let axis = p.travel.normalize_or(-Z);
    let first = crate::gait::step(p.stride, -1., p.span.max(1.32));
    let next = crate::gait::step(p.stride, 1., p.span.max(1.32));
    wrap(m, n, rings.len(), SABLE, |j, a| {
        let (y, w, d) = rings[j];
        let (s, c) = a.sin_cos();
        let hem = ease((310. - y) / 260.);
        let frequency = if r.close { 16. } else { 10. };
        let wave = (a * frequency + y * 0.004 + 0.81 * hem * (r.t * 2. + a * 4.).sin()).cos();
        let fold = (4.2 - 2.4 * ease((y - 360.) / 21.)) * wave + 1.35 * (a * 9. - y * 0.014).sin();
        let ray = v(s, 0., -c);
        let dot = axis.dot(ray);
        let shin = (first.along * dot).max(next.along * dot).max(0.);
        let flare = hem * (r.move_amt * (shin / UNIT - 33.).max(0.) + 10. * r.charge);
        let swish = hem * (4. * (r.t * 2. + a * 3.).cos() + 10. * r.move_amt * p.stride.sin());
        let at = v(
            s * w + swish,
            y + hem * (wave * 1.8 + swish * 0.24) + flare * 0.28,
            -c * d,
        ) + ray * (fold + flare);
        let level = match j {
            1 | 11 | 12 => 0.53,
            2 | 10 | 13 => 1.17,
            _ => 1.,
        };
        let color =
            v(54., 46., 56.) * (0.83 + 0.26 * wave + 0.09 * (a * 7. + y * 0.015).sin()) * level;
        (at, color)
    });
    let neck = r.head + r.tilt * v(0., -16., 4.);
    m.tube(
        v(0., 495., 0.),
        neck,
        15.,
        17.,
        if r.far { 6 } else { 16 },
        CHINA,
    );
    m.tube(v(0., 501., 0.), v(0., 511., 0.), 24., 16., 14, LACE);
    if !r.far {
        for s in [-1., 1.] {
            m.oval(
                v(s * 11., 498., -19.),
                v(13., 7., 4.),
                rz(0.43 * s) * rx(0.52),
                10,
                5,
                LACE,
            );
            if r.close {
                for i in 0..7 {
                    let angle = i as f32 * 0.44 - 1.22;
                    let at = v(s * 11., 498., -19.)
                        + rz(s * 0.43) * rx(0.52) * v(11. * angle.sin(), -6. * angle.cos(), 0.);
                    m.ball(at, Vec3::splat(3.1), 6, 3, LACE);
                    m.ball(at - Z * 2.8, Vec3::splat(1.2), 5, 3, OCHRE);
                }
            }
        }
        for (y, d) in [
            (487., 28.),
            (405., 26.),
            (394., 27.),
            (374., 34.),
            (343., 44.),
            (308., 50.),
            (268., 55.),
            (227., 58.),
            (186., 61.),
            (145., 66.),
        ] {
            let at = v(0., y, -d);
            m.tube(at + Z * 8., at - Z * 4., 3.2, 3.2, 7, ENAMEL);
            m.ball(at - Z * 4., v(2., 2., 1.5), 6, 3, BRASS);
        }
    }
    dial(m, r);
}
fn footwear(m: &mut Mesh, r: &Rig, p: &Pose, s: f32) {
    let step = crate::gait::step(p.stride, s, p.span.max(1.32));
    let delta = (p.travel.normalize_or(-Z) * step.along + Y * step.lift) * r.move_amt / UNIT;
    let ankle = v(s * 16., 22., 0.) + delta;
    let n = if r.far { 5 } else { 10 };
    m.tube(
        ankle,
        v(s * 18., 172., 0.) + delta * 0.35,
        12.,
        16.,
        n,
        BAKELITE,
    );
    m.push(ankle, rx(step.pitch * r.move_amt) * ry(-s * 0.09), 1.);
    m.ball(v(0., -8., -14.), v(14., 10., 31.), n, 4, BAKELITE);
    m.ball(v(0., -18.7, -24.), v(14.6, 3.3, 22.), n, 4, DARK);
    if r.far {
        m.ball(Vec3::ZERO, v(12., 14., 14.), 5, 3, BAKELITE);
    } else {
        m.cuboid(v(0., -15., 6.), v(19., 14., 17.), ENAMEL);
        m.ball(v(0., 0., -1.), v(13., 16., 16.), n, 5, BAKELITE);
        for j in 0..4 {
            let at = v(0., j as f32 * 5. - 4., j as f32 * 1.37 - 17.);
            m.tube(at - X * 8., at + X * 8., 1., 1., 4, STEEL);
        }
    }
    m.pop();
}

fn exchange(m: &mut Mesh, r: &Rig) {
    let oak = Mat::metal(0x653d32);
    if !r.far {
        let root = r.head + r.tilt * v(0., -3., 28.);
        for s in [-1., 1.] {
            for j in 0..3 {
                let f = j as f32;
                let at = root + v(16. * s, f * 6., -7. * f);
                let guide = v(s * (34. + f * 9.), 502., 35. + f * 6.);
                let path = [
                    (at, 9.),
                    (at.lerp(guide, 0.32) + X * (s * 7.), 9.),
                    (at.lerp(guide, 0.64) + X * (s * 5.), 9.),
                    (guide, 9.),
                    (guide + v(3. * s, -37., -5.), 10.),
                    (guide + v(9. * s, -84., -1.), 8.),
                ];
                cord(
                    m,
                    &path,
                    5,
                    |i, k| if (i + k) % 5 == 3 { SABLE } else { DARK },
                );
            }
        }
    }
    m.cuboid(v(0., 354., 45.), v(86., 316., 45.), BAKELITE);
    m.ball(
        v(0., 508., 41.),
        v(44., 31., 24.),
        if r.far { 6 } else { 12 },
        4,
        DARK,
    );
    for j in 0..11 {
        let just = r.lift[j % 3];
        let row = v(0., 506. - j as f32 * 28., 70.);
        let cycle = r.t * 3.9 - j as f32 * 0.58;
        if r.far && j % 2 == 1 {
            continue;
        }
        if !r.far {
            m.cuboid(row, v(81., 26., 8.), oak);
            m.cuboid(row + Y * 12. + Z * 4., v(84., 1.3, 2.), OCHRE);
            for i in -1..=1 {
                let eye = row + X * (i as f32 * 20.) + Z * 4.;
                let scan = v((cycle + i as f32).cos() * 1.3, cycle.sin() * 1.4, 0.);
                let n = if r.close { 6 } else { 5 };
                if r.close {
                    m.tube(eye - Z, eye + Z * 3., 9.7, 8.1, n, BRASS);
                }
                let blink = 1. - 0.89 * ease((cycle.cos() - 0.955) / 0.045);
                m.ball(
                    eye + Z * 4.,
                    v(6.6, 5.7 * blink, 3.),
                    n,
                    3,
                    Mat::eye(0xe2d0b0, 0.13 * r.live),
                );
                m.ball(
                    eye + Z * 6.3 + scan,
                    v(3.9, 4.1 * blink, 1.5),
                    5,
                    3,
                    Mat::skin(0x1a2631),
                );
                if r.close {
                    m.ball(
                        eye + Z * 7.5 + scan + Y * 1.4,
                        v(1.36, 1.36 * blink, 0.72),
                        4,
                        2,
                        Mat::eye(0xc6f4ff, r.live * 1.47),
                    );
                }
            }
        }
        for s in [-1., 1.] {
            let at = row + X * (37. * s) + Z * 4.;
            let power = r.live * (1.78 + cycle.sin() * 1.21 + just * 2.1);
            if r.close {
                m.tube(at - Z, at + Z * 3., 4.8, 4., 6, BRASS);
            }
            m.ball(
                at + Z * 3.,
                Vec3::splat(2.84),
                5,
                2,
                Mat::eye(0xff3415, power),
            );
            if !r.far && r.live > 0.01 {
                m.glow(at + Z * 6., 10., 0xff3112, power * 0.31);
            }
        }
    }
    if !r.far {
        for i in 0..6 {
            let x = i as f32 * 13. - 32.5;
            let at = v(x, 205., 70.);
            m.tube(at - Z * 6., at + Z * 10., 6., 4., 7, BRASS);
            let drape = 2.8 * (r.t * 2. + x).sin();
            let path = [
                (at + Z * 8., 2.4),
                (at + Z * 15. - Y * 7., 3.),
                (v(x + drape, 170., 84.), 2.),
                (v(x - drape, 133., 80.), 2.),
                (v(x * 0.82, 100., 58.), 2.),
            ];
            cord(m, &path, 4, |_, _| ENAMEL);
        }
        m.cuboid(v(0., 127., 67.), v(49., 38., 21.), BAKELITE);
        for j in 0..6 {
            m.cuboid(v(0., 114. + 5. * j as f32, 78.), v(40., 2., 1.), STEEL);
        }
    }
}
fn plug(m: &mut Mesh, p: Vec3, dir: Vec3, detail: bool) {
    let end = p + dir * 15.;
    m.tube(p - dir * 2., end, 3.6, 3., 5, OCHRE);
    if detail {
        m.tube(p + dir * 2., p + dir * 5., 4.1, 4.1, 5, BRASS);
        m.tube(end - dir, end + dir * 8., 1.9, 1.8, 5, BRASS);
        m.tube(end + dir * 5., end + dir * 6., 2., 2., 4, ENAMEL);
    }
}

fn ringlets(m: &mut Mesh, r: &Rig, s: f32) {
    let count = if r.close {
        13
    } else if r.far {
        4
    } else {
        8
    };
    for j in 0..count {
        let seed = j as f32 * 2.39 + s * 0.25;
        let rear = (j % 4) as f32 / 3.;
        let angle = 0.44 + 0.94 * rear + seed.sin() * 0.31;
        let root = r.head + r.tilt * v(35. * s * angle.sin(), 43. * angle.cos(), 10. + rear * 22.);
        let width = 74. + 32. * (0.5 + 0.5 * seed.sin()) - 22. * rear;
        let drop = if j % 3 == 0 {
            43. + (seed.cos() + 1.) * 15.
        } else {
            91. + (seed.cos() + 1.) * 75.
        };
        let detailed = r.close && j < 3;
        let n = if detailed {
            85
        } else if r.close {
            22
        } else if r.far {
            9
        } else {
            17
        };
        let mut path = [(Vec3::ZERO, 0.); 85];
        for (i, node) in path[..n].iter_mut().enumerate() {
            let u = i as f32 / (n - 1) as f32;
            let t = seed + u * 17. + (r.t * 1.42 - u * 4.).sin();
            let phase = seed * 0.34 + r.t * 2.06 - u * 4.8;
            let hang = ease(u * 4.);
            let lead = ease(u * 10.);
            let x = width * (0.66 + 0.34 * hang)
                + 6. * t.sin()
                + 4.6 * (2.3 * t + seed).cos()
                + 4. * (t * 0.63).cos()
                + 11. * r.charge * hang;
            let y = root.y + (drop - root.y) * u;
            let z = 32. + rear * 58. + 9. * t.cos() + 0.08 * (615. - y) + r.move_amt * hang * 29.;
            let bounce = phase.cos() * (4. + 10. * u + 6. * r.move_amt) + r.kick * u * 7.;
            let guide = v(s * x, y, z);
            let start = root + v(s * (19. + 11. * seed.sin()) * lead, 0., lead * 31.);
            let mut at = start.lerp(guide, ease(u * (4.6 + 1.2 * seed.sin())))
                + v(bounce * hang, 0., 6. * (phase * 1.2).cos() * hang);
            at.y = y + 8. * (TAU * 0.5 * lead).sin();
            if detailed {
                let coil = u * TAU * 20.;
                at += v(coil.cos() * 2.1, 0., coil.sin() * 2.1);
            }
            *node = (
                at,
                if detailed {
                    4.4 + 0.67 * (i as f32 * std::f32::consts::PI).cos()
                } else if r.far {
                    18.
                } else {
                    6.8 - 2.1 * u
                },
            );
        }
        cord(m, &path[..n], 4, |i, k| {
            if (detailed || j % 4 == 0) && (i + k) % 3 == 0 {
                STEEL
            } else if j % 3 == 0 {
                ENAMEL
            } else if k == 2 {
                SABLE
            } else {
                DARK
            }
        });
        let end = path[n - 1].0;
        if !r.far {
            plug(m, end, (end - path[n - 2].0).normalize_or(-Y), r.close);
        }
    }
}

// Each temple has its own bank of short, tightly wound curls, bound with
// the same brass ferrules as the jack leads trailing below the skirt.
fn crown(m: &mut Mesh, r: &Rig) {
    let n = if r.far { 7 } else { 14 };
    m.ball(v(0., 9., 15.), v(45., 46., 42.), n, 7, DARK);
    if r.far {
        return;
    }
    for s in [-1., 1.] {
        for k in 0..if r.close { 4 } else { 3 } {
            let f = k as f32;
            let mut path = [(Vec3::ZERO, 0.); 32];
            let n = if r.close { 32 } else { 14 };
            for (i, p) in path[..n].iter_mut().enumerate() {
                let u = i as f32 / (n - 1) as f32;
                let a = u * 2.34 - 0.26;
                let phase = u * TAU * 6. + f;
                let z = -25. + f * 12. + u * 9.;
                let w = 40. + f * 1.38 + phase.cos() * 0.85;
                let x = s * w * a.sin();
                let y = w * a.cos() + 2. + f * 2.6 + 3.3 * (a * 5. + f).sin();
                *p = (v(x, y, z + phase.sin() * 1.2), 5.1 + phase.cos() * 1.1);
            }
            cord(m, &path[..n], 4, |i, j| {
                if (i + j * 2) % 4 == 0 {
                    STEEL
                } else {
                    BAKELITE
                }
            });
        }
        let ear = X * 40. * s;
        m.tube(ear - X * s * 5., ear + X * s * 7., 12., 9., 10, ENAMEL);
        m.tube(ear + X * s * 7., ear + X * s * 9., 6., 5.5, 10, OCHRE);
        m.ball(ear + X * s * 9., Vec3::splat(3.), 6, 4, BRASS);
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let begin = m.vertices.len();
    let trans = m.trans.len();
    let t = p.time - p.dead / 0.95 + (p.id % 137) as f32 * 1.917;
    let fall = ease(p.dead);
    let live = 1. - fall;
    let move_amt = p.speed * live;
    let a = p.attack;
    let pulse = |start: f32, peak: f32, hold: f32, end: f32| {
        ease((a - start) / (peak - start)) * (1. - ease((a - hold) / (end - hold))) * live
    };
    let lift = [
        pulse(0., 0.34, 0.72, 0.96),
        pulse(0.13, 0.49, 0.8, 0.98),
        pulse(0.26, 0.64, 0.88, 1.),
    ];
    let burst = [0.7, 0.78, 0.86].map(|fire| pulse(fire - 0.035, fire, fire + 0.012, fire + 0.086));
    let charge = pulse(0.05, 0.65, 0.86, 1.);
    let kick = burst.iter().sum::<f32>();
    let twitch = ease(((t * 1.37).cos() - 0.825) * 5.72) * live;
    let yaw = ry(-p.yaw);
    let lean = rz(0.016 * (t * 1.62).sin() + 0.037 * p.hurt - 0.014 * p.stride.sin() * move_amt)
        * rx(0.055 * p.hurt - 0.028 * move_amt - 0.066 * charge + 0.041 * kick);
    let shift = v(
        3.7 * p.stride.sin() * move_amt,
        2.3 * (t * 2.35).sin()
            - 5.4 * move_amt * crate::gait::compression(p.stride, p.span.max(1.32))
            + 6. * charge
            - 4. * kick,
        7. * p.hurt,
    );
    let head = v(
        22. - 19. * charge + 2.7 * (t * 1.52).sin() + 4. * twitch,
        556. + 3.2 * (t * 1.82).cos() - 5. * charge + 3. * kick,
        -4. - 13. * charge + 6. * p.hurt,
    );
    let tilt = rz(-0.586 + 0.086 * (t * 1.54).sin() - 0.19 * twitch
        + 0.68 * charge
        + 0.37 * p.hurt
        - 0.87 * fall)
        * ry(0.087 * (t * 1.27).sin() + 0.19 * (lift[1] - lift[2]) + 0.2 * fall)
        * rx(
            -0.075 + 0.046 * (t * 2.08).cos() - 0.11 * charge + 0.083 * kick + 0.15 * p.hurt
                - 0.39 * fall,
        );
    let offset = shift + Y * 302. - lean * (Y * 302.);
    let target = if p.reach.length_squared() > 0.001 {
        yaw.conjugate() * p.reach / UNIT
    } else {
        v(0., 405., -1100.)
    };
    let gaze = tilt.conjugate() * (lean.conjugate() * (target - offset) - head).normalize_or(-Z);
    let r = Rig {
        t,
        close: p.distance <= 8.5,
        far: p.distance > 23.,
        live,
        move_amt,
        charge,
        kick,
        lift,
        burst,
        gaze,
        head,
        tilt,
    };

    m.push(p.pos, yaw * rx(1.565 * fall) * ry(-0.31 * fall), UNIT);
    for s in [-1., 1.] {
        footwear(m, &r, p, s);
    }
    m.push(offset, lean, 1.);
    gown(m, &r, p);
    exchange(m, &r);
    for s in [-1., 1.] {
        ringlets(m, &r, s);
        for k in 0..3 {
            arm(m, &r, p, s, k);
        }
    }
    m.push(head, tilt, 1.);
    crown(m, &r);
    mask(m, &r);
    m.pop();
    m.pop();
    m.pop();

    // Roll onto the switchboard. Floor contact migrates from the heels to
    // the trailing cables, then the board, without flattening any triangles.
    if fall > 0. {
        let floor = m.vertices[begin..]
            .iter()
            .map(|v| v.pos[1])
            .fold(f32::INFINITY, f32::min);
        for pt in m.vertices[begin..].iter_mut().chain(&mut m.trans[trans..]) {
            pt.pos[1] += p.pos.y - floor;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn operator_calls_and_fall() {
        let mut m = Mesh::default();
        for distance in [4., 14., 27.] {
            for (i, attack) in [0., 0.45, 0.7, 0.78, 0.86, 1., 0., 0.]
                .into_iter()
                .enumerate()
            {
                m.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut m,
                    &Pose {
                        pos: v(6., 1., -4.),
                        kind: 54,
                        distance,
                        attack,
                        yaw: 0.47,
                        time: i as f32 * 0.31,
                        stride: i as f32 * 0.94,
                        speed: 1.,
                        dead: (i as f32 - 5.).max(0.) * 0.5,
                        ..Pose::default()
                    },
                );
                let count = m.vertices.len() / 3;
                assert!(
                    count < (if distance > 25. { 4000 } else { 47000 }),
                    "{distance} m, {count} tris"
                );
                let floor = m
                    .vertices
                    .iter()
                    .map(|q| q.pos[1])
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    (0.999..1.04).contains(&floor),
                    "{distance} {attack} {floor}"
                );
                for [a, b, c] in m.vertices.as_chunks::<3>().0 {
                    let [a, b, c] = [a, b, c].map(|pt| {
                        let pos = Vec3::from_array(pt.pos);
                        assert!(
                            pos.is_finite() && Vec3::from_array(pt.normal).length_squared() > 0.5,
                            "{pos:?}"
                        );
                        pos
                    });
                    assert!(
                        (b - a).cross(c - a).length_squared() > 1e-20,
                        "{a:?} {b:?} {c:?}"
                    );
                }
            }
        }
    }
}
