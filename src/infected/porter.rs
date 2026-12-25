//! The porter never breaks his bow. The welcome travels up his neck
//! before he turns the key over and strikes. Measurements in millimetres.
use super::{muzzle::strip, pall::surface, *};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const DAMASK: Mat = Mat::cloth(0x632639);
const HEM: Mat = Mat::cloth(0x351621);
const PIPING: Mat = Mat::cloth(0x884355);
const LAPEL: Mat = Mat::cloth(0x1b1620);
const GOLD: Mat = Mat::metal(0xe7bc74);
const BRONZE: Mat = Mat::metal(0x956033);
const IVORY: Mat = Mat::cloth(0xedebf3);
const SEAM: Mat = Mat::cloth(0xa3a2b6);
const SERGE: Mat = Mat::cloth(0x20212e);
const PATENT: Mat = Mat::metal(0x151521);
const ASH: Mat = Mat::skin(0xb69489);
const EAR: Mat = Mat::skin(0x996c63);
const LINE: Mat = Mat::skin(0x664141);
const SHADOW: Mat = Mat::skin(0x311b24);
const POMADE: Mat = Mat::skin(0x1b161d);
const LOCK: Mat = Mat::skin(0x352933);
const MAUVE: Mat = Mat::skin(0x895054);
const PIT: Mat = Mat::cavity();
const ENAMEL: Mat = Mat::skin(0xeee0c1);

struct Bow {
    near: bool,
    far: bool,
    time: f32,
    life: f32,
    attack: f32,
    lift: f32,
    strike: f32,
    hurt: f32,
    walk: f32,
    breath: f32,
    hips: Vec3,
    shoulders: Vec3,
}
impl Bow {
    fn n(&self, near: usize, mid: usize, far: usize) -> usize {
        if self.near {
            near
        } else if self.far {
            far
        } else {
            mid
        }
    }
}
fn spot(x: f32, y: f32) -> f32 {
    (-(x * x + y * y)).exp()
}

struct Mask {
    index: usize,
    gape: f32,
    grin: f32,
    call: f32,
    clock: f32,
}

// Common coordinate field for skin, wrinkles, eyelids, brows and lips.
// Stretch the mandible under the cheekbones, keeping the upper teeth fixed.
impl Mask {
    fn width(&self, y: f32) -> f32 {
        let h = y + self.gape;
        111. - 23. * ease((-y - 28.) / (101. + self.gape))
            - 61. * ease((-h - 76.) / 35.)
            - 28. * ease((y - 65.) / 49.)
    }
    fn sculpt(&self, x: f32, y: f32) -> (Vec3, f32) {
        let r = x.abs();
        let ratio = r / self.width(y);
        let arch = (r - 43.) / 30.;
        let lid = spot(arch, (y - 1.) / 21.);
        let socket = spot(arch * 0.9, (y + 2.) / 34.);
        let cheek = spot((r - 68.) / 32., (y + 32.) / 19.);
        let brow = spot(arch * 0.85, (y - 33. + arch * (9. - 13. * self.grin)) / 12.);
        let bridge = spot(x / 17., (y + 9.) / 35.);
        let nose = spot(x / 15., (y + 35.) / 13.);
        let jaw = y + self.gape;
        let chin = spot(x / 39., (jaw + 88.) / 17.);
        let fold = spot((r - 41. + 0.66 * (y + 51.)) / 6., (y + 57.) / 29.);
        let hollow = spot((r - 80.) / 20., (y + 66.) / 31.);
        let side = (1. - ratio * ratio).max(0.).sqrt();
        let front = 111. - 27. * ease((y - 49.) / 56.) - 36. * ease((-jaw - 95.) / 24.);
        let z = -front * side.sqrt()
            + (17. * lid + 8. * socket
                - 15. * cheek
                - 13. * brow
                - 32. * bridge
                - 20. * nose
                - 13. * chin
                + 8. * fold
                + 14. * hollow
                + 5. * spot(x / 45., (jaw + 77.) / 10.))
                * ease(side * 2.);
        let shade =
            1.02 - 0.72 * socket - 0.42 * fold - 0.32 * hollow + 0.07 * brow + 0.065 * cheek
                - 0.21 * ratio * ratio
                - 0.36 * ease((-jaw - 93.) / 28.)
                - if self.index > 0 {
                    0.37 * ease((y - 24.) / 52.)
                } else {
                    0.
                };
        (v(x, y, z), shade)
    }
    fn at(&self, x: f32, y: f32) -> Vec3 {
        self.sculpt(x, y).0
    }
    fn eyes(&self, m: &mut Mesh, b: &Bow, s: f32) {
        let center = v(43. * s, 0., -94.);
        let blind = self.index == 3;
        let blink =
            ease(((self.clock * 1.37 + 1.3).cos() - 0.981) * 57.) * (1. - self.call) * b.life;
        let height = if blind {
            13.5
        } else {
            (10.9 + 2.4 * self.call) * (1. - 0.87 * blink)
        };
        let n = b.n(12, 8, 5);
        let white = Mat::eye(
            if blind { 0xc1d5d6 } else { 0xe4e2da },
            b.life * (0.29 + 0.31 * self.call),
        );
        m.oval(
            center + Z * 1.7,
            v(27., 21., 11.),
            ry(-0.24 * s),
            n,
            b.n(6, 4, 3),
            SHADOW,
        );
        m.ball(center - Z * 3., v(16., height, 13.), n, b.n(6, 5, 3), white);
        if !blind {
            let glance =
                3.9 * (2. * ease((self.clock.sin() + 0.19) * 4.) - 1.) * (1. - self.call) * b.life;
            let iris = center
                + v(
                    glance - s * 1.5,
                    (-1.8 + 1.7 * (self.clock * 1.4).sin() * b.life) * height / 14.,
                    -15.4,
                );
            m.ball(
                iris,
                v(8., height * 0.61, 2.6),
                b.n(9, 6, 4),
                b.n(5, 3, 2),
                Mat::skin(0x354452),
            );
            if !b.far {
                m.ball(iris - Z * 2., v(4.8, height * 0.39, 1.6), 9, 4, PIT);
                m.ball(
                    iris + v(-2.1, 1.4, -3.5),
                    Vec3::splat(1.65),
                    6,
                    3,
                    Mat::eye(0xfffdeb, 2.35 * b.life),
                );
            }
        }
        if b.far {
            return;
        }
        for h in [-1., 1.] {
            let rim = std::array::from_fn::<_, 9, _>(|j| {
                let u = j as f32 / 4. - 1.;
                let a = (1. - u * u).max(0.).sqrt();
                (
                    center + v(19.5 * u * s, h * height * a, -4. - 1.6 * a + u * 5.),
                    1.4 + 1.9 * a,
                )
            });
            strip(m, &rim, b.n(4, 3, 3), if h > 0. { LINE } else { EAR });
        }
        let brow = std::array::from_fn::<_, 8, _>(|j| {
            let u = j as f32 / 7.;
            let y = 32.
                + 10. * (u * std::f32::consts::PI).sin()
                + (1. - 2. * u) * (11. - 16. * self.grin)
                - 5. * self.call;
            (self.at(s * (17. + 64. * u), y) - Z * 1.8, 5.6 - 4.9 * u * u)
        });
        strip(m, &brow, b.n(5, 4, 3), POMADE);
        if !b.near {
            return;
        }
        for i in 0..3 {
            let path = std::array::from_fn::<_, 8, _>(|j| {
                let u = j as f32 / 7.;
                let y = -12. - i as f32 * 5. - 10. * (3.5 * u).sin();
                (
                    self.at(s * (21. + 58. * u), y) - Z,
                    0.38 + 0.84 * (u * std::f32::consts::PI).sin(),
                )
            });
            strip(m, &path, 3, if i == 1 { ASH } else { LINE });
        }
        let wrinkle = std::array::from_fn::<_, 8, _>(|j| {
            let u = j as f32 / 7.;
            let y = -37. - (47. + 0.51 * self.gape) * u;
            (
                self.at(s * (26. + 38. * (u * 1.7).sin()), y) - Z,
                0.7 + 1.3 * (std::f32::consts::PI * u).sin(),
            )
        });
        strip(m, &wrinkle, 4, LINE);
    }
    fn mouth(&self, m: &mut Mesh, b: &Bow) {
        let w = 43. + 17. * self.grin + 4. * self.call;
        let lip = |u: f32, h: f32| {
            let arc = (1. - 0.993 * u * u).max(0.).sqrt();
            let y = -55. + u * u * (25. * self.grin - 8.) - 0.5 * self.gape * (1. - h * arc);
            let mut p = self.at(w * u, y);
            // The inner faces of the lips turn in towards the enamel.
            p.z -= 7.5 + 1.6 * arc;
            p
        };
        let n = b.n(20, 12, 6);
        for i in 0..n {
            let u = ((i as f32 / n as f32 - 0.5) * TAU * 0.5).sin();
            let v = (((i + 1) as f32 / n as f32 - 0.5) * TAU * 0.5).sin();
            m.quad(lip(u, -1.), lip(u, 1.), lip(v, 1.), lip(v, -1.), PIT);
        }
        for side in [-1., 1.] {
            let contour = std::array::from_fn::<_, 17, _>(|j| {
                let u = ((j as f32 / 16. - 0.5) * TAU * 0.5).sin();
                (
                    lip(u, side) + Z * 2.,
                    3.2 + (1. - u * u) * if side > 0. { 3.1 } else { 4.2 },
                )
            });
            if !b.far {
                surface(m, 16, 2, EAR, |u, t| {
                    let a = ((u - 0.5) * TAU * 0.5).sin() * side;
                    let edge = lip(a, side);
                    let face = self.at(edge.x + a * 11., edge.y + 13. * side) + Z * 5.;
                    (edge.lerp(face, t) - Z * (t * (1. - t) * 8.), 0.75 + t * 0.2)
                });
                strip(m, &contour, b.n(5, 4, 3), MAUVE);
                for i in 0..10 {
                    let k = i as f32;
                    let u = (k - 4.5) * 0.159;
                    let depth: f32 = if side > 0. { 10.4 } else { 7.3 };
                    let full = depth.min(self.gape * 0.37) * (0.93 + 0.13 * (k * 3.5).cos());
                    let at = lip(u, side) - Y * side * (2.9 + 0.5 * full) - Z * 2.6;
                    m.obox(
                        at,
                        v(0.146 * w, full, 4.6),
                        ry(-0.32 * u) * rz(0.12 * (k * 2.1).sin() + u * (0.48 * self.grin - 0.11)),
                        if i == 0 || i == 9 {
                            Mat::skin(0xac8469)
                        } else {
                            ENAMEL
                        },
                    );
                }
                if b.near {
                    for j in [-1., 1.] {
                        let x = j * 0.84;
                        let a = lip(x, 1.) - Z * 4.;
                        let d = lip(x, -1.) - Z * 4.;
                        strip(
                            m,
                            &[
                                (a, 1.34),
                                (a.lerp(d, 0.54) + X * (self.clock * 3.).sin() * b.life, 0.46),
                                (d, 1.31),
                            ],
                            4,
                            Mat::eye(0xd3adab, 0.12 * b.life),
                        );
                    }
                }
            } else {
                let a = lip(-0.7, side) - Z * 4.;
                let d = lip(0.7, side) - Z * 4.;
                let mid = lip(0., side) - Z * 6.;
                for (a, d) in [(a, mid), (mid, d)] {
                    m.quad(a, d, d - Y * side * 7., a - Y * side * 7., ENAMEL);
                }
            }
        }
        if !b.far {
            let base = lip(0., -1.);
            m.ball(
                base + v(0., self.gape * 0.16, -2.),
                v(20., self.gape * 0.09, 4.),
                10,
                4,
                Mat::flesh(0x682436),
            );
        }
    }
    fn draw(&self, m: &mut Mesh, b: &Bow) {
        let n = b.n(32, 22, 10);
        surface(m, n, b.n(22, 15, 8), ASH, |u, t| {
            let y = -109. - self.gape + t * (213. + self.gape);
            self.sculpt(self.width(y) * (2. * u - 1.) * 0.9999, y)
        });
        // Hair at the temples recedes under the cap, descending to the nape.
        let crown = if self.index == 0 { 35. } else { 14. };
        m.ball(
            v(0., crown - 20., 28.),
            v(115., 130., 109.),
            b.n(18, 10, 7),
            b.n(10, 6, 4),
            POMADE,
        );
        m.ball(
            v(0., -44., 14.),
            v(102., 96., 77.),
            b.n(12, 8, 5),
            b.n(6, 4, 3),
            ASH,
        );
        self.mouth(m, b);
        if !b.far {
            m.oval(
                v(0., -70. - 0.90 * self.gape, -44.),
                v(75., 42., 72.),
                rx(0.26),
                12,
                6,
                EAR,
            );
            m.ball(
                v(0., -35., -144.),
                v(13.1, 10.3, 13.),
                b.n(9, 6, 4),
                b.n(6, 4, 2),
                ASH,
            );
        }
        for s in [-1., 1.] {
            self.eyes(m, b, s);
            if b.far {
                continue;
            }
            m.ball(v(14.2 * s, -38., -126.), v(11., 8., 12.), 9, 5, EAR);
            m.oval(
                v(13.7 * s, -41., -136.),
                v(6.5, 3.4, 3.6),
                rz(-s * 0.21),
                8,
                4,
                SHADOW,
            );
            let ear = v(s * 111., -31., -3.);
            let rot = ry(-s * 0.87) * rz(-s * 0.27);
            m.oval(ear, v(24., 42., 13.), rot, b.n(9, 6, 4), b.n(5, 4, 3), EAR);
            m.oval(
                ear + rot * (-Z * 10. + Y * 5.),
                v(16., 29., 5.),
                rot,
                b.n(10, 6, 4),
                b.n(5, 3, 2),
                LINE,
            );
            if b.near {
                let helix = std::array::from_fn::<_, 10, _>(|i| {
                    let (si, co) = (i as f32 * 0.55 - 1.7).sin_cos();
                    (ear + rot * v(s * 17. * si, 31. * co + 4., -12.), 4.8)
                });
                strip(m, &helix, 4, ASH);
                strip(
                    m,
                    &[
                        (ear + rot * v(-7. * s, -14., -13.), 5.),
                        (ear + rot * v(5. * s, 3., -16.), 4.),
                        (ear + rot * v(1. * s, 19., -14.), 1.),
                    ],
                    6,
                    EAR,
                );
                for i in [0, 2, 3, 5] {
                    let f = i as f32;
                    let path = [
                        (
                            v(s * (43. + 9. * f), crown + 61. - 6. * f, -65. + f * 5.),
                            8.,
                        ),
                        (
                            v(s * (80. + 6. * f), crown + 44. - 9. * f, -50. + 3. * f),
                            14.,
                        ),
                        (
                            v(s * (97. + 3. * f), crown + 31. - 9. * f, -17. + 4. * f),
                            12.,
                        ),
                        (
                            v(s * (98. + 2. * f), crown - 21. - 7. * f, 43. + 7. * f),
                            11.,
                        ),
                        (v(s * (69. + 3. * f), crown - 124., 94. - 7. * f), 0.),
                    ];
                    strip(m, &path, 4, if i % 3 == 2 { LOCK } else { POMADE });
                }
            }
        }
        if b.near {
            for i in 0..3 {
                let arch = std::array::from_fn::<_, 13, _>(|j| {
                    let u = j as f32 / 6. - 1.;
                    (
                        self.at(
                            u * 69.,
                            56. + 7. * i as f32 - 6. * u * u + 1.9 * (u * 6.).cos(),
                        ) - Z,
                        1.24 - 0.9 * u * u,
                    )
                });
                strip(m, &arch, 3, EAR);
            }
        }
        if self.index == 0 {
            cap(m, b);
        }
    }
}

// Pillbox cap with a braided gold band and a rolled edge.
fn cap(m: &mut Mesh, b: &Bow) {
    m.push(v(0., 86., 8.), rz(-0.045) * rx(-0.07), 1.);
    let n = b.n(26, 18, 8);
    m.tube(Vec3::ZERO, Y * 87., 125., 120., n, DAMASK);
    m.tube(-Y * 8., Y * 9., 126., 126., n, LAPEL);
    m.tube(Y * 10., Y * 24., 126., 126., n, GOLD);
    if !b.far {
        m.tube(Y * 14., Y * 18., 127., 127., n, BRONZE);
        m.tube(Y * 81., Y * 88., 122., 119., n, PIPING);
        m.ball(Y * 88., v(119., 9., 119.), n, 4, DAMASK);
        if b.near {
            for j in 0..72 {
                let (s, c) = (j as f32 * TAU / 72.).sin_cos();
                let at = v(s * 128., 16., -c * 128.);
                let slash = v(c * 3.8, 5., s * 3.8);
                let d = v(c * 1.7, 0., s * 1.7);
                m.quad(
                    at - slash - d,
                    at + slash - d,
                    at + slash + d,
                    at - slash + d,
                    GOLD,
                );
            }
        }
    }
    m.pop();
}

fn ring(m: &mut Mesh, center: Vec3, size: Vec3, width: f32, n: usize, sides: usize, mat: Mat) {
    surface(m, n, sides, mat, |u, t| {
        let (s, c) = (u * TAU).sin_cos();
        let (a, b) = (t * TAU).sin_cos();
        let radial = v(s, c, 0.);
        (
            center + radial * size + (radial * b + Z * a) * width,
            0.85 + 0.15 * c,
        )
    });
}

fn key(m: &mut Mesh, b: &Bow, length: f32, held: bool) {
    let mat = if held {
        Mat::eye(0xf9c970, b.life * (0.075 + b.lift + 1.6 * b.strike))
    } else {
        GOLD
    };
    let r = if held { 6. } else { 4. };
    let neck = Y * -48.;
    let tip = -Y * length;
    ring(
        m,
        -Y * 24.,
        v(33., 23., 0.),
        r,
        b.n(14, 10, 6),
        b.n(6, 4, 3),
        mat,
    );
    m.tube(neck, tip, r * 1.17, r * 1.08, b.n(10, 7, 4), mat);
    if !b.far {
        for y in [54., 65., length - 6.] {
            m.tube(-Y * y, -Y * (y + 5.), r * 1.74, r * 1.74, 8, BRONZE);
        }
    }
    if held {
        m.cuboid(tip + v(15., 36., 0.), v(28., 12., 11.), mat);
        m.cuboid(tip + v(11., 22., 0.), v(17., 17., 10.), mat);
        m.cuboid(tip + v(17., 12., 0.), v(23., 8., 10.), mat);
    } else {
        m.cuboid(tip + v(13., 16., 0.), v(20., 13., 8.), mat);
    }
}

fn heads(m: &mut Mesh, b: &Bow) {
    let mut prev = b.shoulders;
    let mut back = None;
    for i in (0..4).rev() {
        let k = i as f32;
        let f = 3. - k;
        let clock = b.time * (1.7 + 0.12 * k) + k * 1.38;
        let call = ease((b.attack - 0.106 * f) / 0.217)
            * (1. - ease((b.attack - 0.69 - 0.042 * k) / 0.18))
            * b.life;
        let gape = [24., 37., 47., 91.][i]
            + [64., 56., 52., 26.][i] * call
            + (3. + k) * b.life * (clock * 1.91).sin()
            + (1. - b.life) * (21. - 9. * k)
            + b.hurt * 10.;
        let grin = if i == 0 { b.life - 0.91 * call } else { 0.03 };
        let mask = Mask {
            index: i,
            gape,
            grin,
            call,
            clock,
        };
        let base = b.shoulders
            + v(
                (5. + 3. * f) * (b.time * 1.82 + 0.4 * k).sin() * b.life
                    + 9. * (clock + 2. * k).sin() * call
                    + f * 16. * b.hurt
                    + (1. - b.life) * (57. + 69. * f),
                165. + 214. * f + f * 18. * call - 14. * b.hurt,
                -84. - (95. - 8. * f) * f - 17. * call + f * 26. * b.hurt,
            );
        let rot =
            ry((0.064 * clock.sin() * b.life + 0.127 * call * (clock * 2.1).cos()) + 0.19 * b.hurt)
                * rz(0.035 * b.life * clock.cos() + 0.073 * call * (k * 4.).cos()
                    - 0.20 * b.hurt
                    - 0.30 * (1. - b.life))
                * rx(0.13 - 0.049 * k - 0.049 * b.strike + 0.1 * call);
        let nape = base + rot * v(0., 0., 53.);
        strip(
            m,
            &[
                (prev, if i == 3 { 121. } else { 94. }),
                (prev.lerp(nape, 0.51), 97.),
                (nape, 99.),
            ],
            b.n(12, 8, 5),
            POMADE,
        );
        prev = nape;
        m.push(base, rot, 1.);
        mask.draw(m, b);
        // Paired lateral processes and the dark joint behind the vertebra.
        let spine = v(0., -48., 141.);
        if !b.far {
            m.ball(spine, v(59., 69., 30.), 12, 6, Mat::skin(0x77605a));
            for s in [-1., 1.] {
                let bone = spine + v(40. * s, -12., 17.);
                m.oval(
                    bone,
                    v(52., 24., 18.),
                    rz(0.51 * s),
                    b.n(9, 6, 4),
                    5,
                    Mat::skin(0xb1977f),
                );
                strip(
                    m,
                    &[
                        (bone - X * s * 34., 10.),
                        (bone + X * s * 14. + Y * 19., 16.),
                        (bone + X * s * 32. + Y * 31., 0.),
                    ],
                    7,
                    ASH,
                );
            }
        }
        m.pop();
        if !b.far {
            let anchor = base + rot * (spine + Z * 40.);
            let end = back.unwrap_or(b.shoulders + v(0., 120., 139.));
            let delta: Vec3 = end - anchor;
            let down = Quat::from_rotation_arc(-Y, delta.normalize_or(-Y));
            m.push(anchor, down * ry(0.065 * clock.sin() * b.life), 0.8);
            key(m, b, delta.length() / 0.8 + 8., false);
            m.pop();
            back = Some(anchor);
        }
    }
}

fn jacket(m: &mut Mesh, b: &Bow) {
    let delta = b.shoulders - b.hips;
    let axis = Quat::from_rotation_arc(Y, delta.normalize_or(Y));
    let length = delta.length();
    m.push(b.hips, axis, 1.);
    let panel = |angle: f32, t: f32| {
        let (s, c) = angle.sin_cos();
        let cut = ease((t - 0.88) / 0.27);
        let width = 229. - 37. * (3. * t + 0.6).sin() + 17. * ease(t) - 116. * cut;
        let chest = 164. + 13. * (4. * t - 1.4).sin() + 7. * b.breath - 39. * cut;
        let crease = (t * 38. + c * 2. + 3. * s).sin() * spot((t - 0.27) / 0.28, 0.);
        let fold = (angle * 12. + t * 7.).sin() * 3. + crease * 8.;
        let along = length * t + 7. * s * (10. * t + angle).sin();
        let point = v((width + fold) * s, along, -(chest + fold) * c);
        (
            point,
            0.90 + 0.105 * crease + 0.06 * (s * 5. + t * 3.).cos() - 0.18 * cut,
        )
    };
    surface(m, b.n(32, 20, 10), b.n(18, 13, 6), DAMASK, |u, v| {
        panel(u * TAU, v * 1.23 - 0.10)
    });
    m.tube(
        Y * (length * 1.067),
        Y * (length * 1.205),
        146.,
        129.,
        b.n(26, 14, 7),
        LAPEL,
    );
    m.tube(
        Y * (length * 1.159),
        Y * (length * 1.172),
        137.,
        135.,
        b.n(26, 14, 7),
        BRONZE,
    );
    for s in [-1., 1.] {
        for row in 0..5 {
            let t = 0.048 + 0.194 * row as f32;
            let a = (0.45 + t * 0.15) * s;
            let (sa, ca) = a.sin_cos();
            let pt = panel(a, t).0 + v(sa, 0., -ca) * 7.;
            m.oval(
                pt,
                v(17., 17., 10.),
                ry(-a),
                b.n(10, 7, 4),
                b.n(5, 4, 3),
                GOLD,
            );
            if b.near {
                m.oval(
                    pt + v(sa, 0., -ca) * 8.,
                    v(10., 10., 4.),
                    ry(-a),
                    9,
                    4,
                    BRONZE,
                );
                m.oval(pt + v(sa, 0., -ca) * 12., v(5., 5., 2.), ry(-a), 7, 3, GOLD);
            }
        }
        if !b.far {
            m.ball(
                panel(std::f32::consts::PI + s * 0.25, 0.009).0 + Z * 5.,
                v(16., 16., 8.),
                10,
                5,
                GOLD,
            );
        }
    }
    if !b.far {
        for a in [0., 1.57, std::f32::consts::PI, 4.71_f32] {
            let seam = std::array::from_fn::<_, 22, _>(|i| {
                let point = panel(a, -0.093 + 1.2 * i as f32 / 21.).0;
                (point + v(a.sin(), 0., -a.cos()) * 4., 3.6)
            });
            strip(m, &seam, 3, HEM);
        }
        for t in [-0.10, -0.068, 0.99] {
            let seam = std::array::from_fn::<_, 37, _>(|i| {
                let a = i as f32 * TAU / 36.;
                (panel(a, t).0 + v(a.sin(), 0., -a.cos()) * 3., 4.4)
            });
            strip(m, &seam, 3, if t < -0.08 { HEM } else { PIPING });
        }
    }
    m.pop();
}

fn legs(m: &mut Mesh, b: &Bow, p: &Pose) {
    m.ball(
        b.hips - Y * 46.,
        v(210., 148., 157.),
        b.n(22, 14, 8),
        b.n(10, 6, 4),
        SERGE,
    );
    let travel = p.travel.normalize_or(-Z);
    let fall = 1. - b.life;
    for s in [-1., 1.] {
        let step = crate::gait::step(p.stride, s, p.span.max(1.24));
        let speed = p.speed * b.life;
        let shift = (travel * step.along + Y * step.lift) * speed * 1000.;
        let climb = p.climb * speed;
        let ankle = v(s * (82. + speed * 21.), 87., 173.)
            + shift
            + v(240., 148. - 73. * s, 124. - 141. * s) * fall
            + v(0., 180. + 145. * s * p.stride.sin(), -97.) * climb;
        let hip = b.hips + X * s * 101.;
        let knee = ankle.lerp(hip, 0.46)
            + v(
                s * 8.,
                0.,
                -22. - shift.y * 0.64 - 52. * b.strike - 110. * climb - (226. - 56. * s) * fall,
            );
        let leg = |angle: f32, t: f32| {
            let (sa, ca) = angle.sin_cos();
            let at = if t < 0.46 {
                ankle.lerp(knee, t / 0.46)
            } else {
                knee.lerp(hip, (t - 0.46) / 0.54)
            };
            let crease = spot((t - 0.465) / 0.1, 0.);
            let ripple = (t * 81. + ca * 3. + 4. * sa).sin() * 5. * (crease + 0.28);
            let fold = 3.8 * (angle * 8. + t * 3.).cos() + ripple + 5.7 * spot(sa * 12., 0.);
            let width = 74. + 26. * ease((t - 0.43) / 0.38) + fold;
            let depth = 98. + 44. * ease((t - 0.53) / 0.33) + fold;
            let color = 0.88 + fold * 0.016 - 0.14 * crease - 0.09 * ca;
            (at + v(sa * width, t.cos() * sa * 6., -ca * depth), color)
        };
        surface(m, b.n(16, 10, 7), b.n(18, 10, 5), SERGE, |u, t| {
            leg(u * TAU, 0.052 + t * 0.97)
        });
        if !b.far {
            for a in [0., TAU * 0.5] {
                let path = std::array::from_fn::<_, 17, _>(|j| {
                    (leg(a, 0.053 + j as f32 * 0.055).0 - Z * a.cos() * 1.7, 2.)
                });
                strip(m, &path, 3, LAPEL);
            }
        }
        m.push(
            ankle,
            rx(step.pitch * speed - 0.53 * fall) * ry(-s * 0.045),
            1.,
        );
        let n = b.n(14, 9, 6);
        m.oval(
            v(0., -70., -62.),
            v(76., 17., 133.),
            Quat::IDENTITY,
            n,
            b.n(6, 4, 3),
            LAPEL,
        );
        m.ball(
            v(0., -34., -76.),
            v(74., 51., 120.),
            n,
            b.n(9, 5, 3),
            PATENT,
        );
        m.oval(
            v(0., 16., -14.),
            v(64., 106., 77.),
            rx(0.41),
            n,
            b.n(6, 5, 3),
            PATENT,
        );
        if !b.far {
            m.tube(-Y * 87., -Y * 66., 63., 64., 12, LAPEL);
            for i in 0..4 {
                let k = i as f32;
                let mid = v(0., 17. + k * 12., -123. + k * 11.);
                for h in [-1., 1.] {
                    m.tube(
                        mid + v(-33., h * 6. - 8., 0.),
                        mid + v(33., -h * 6. - 8., 0.),
                        2.7,
                        2.7,
                        5,
                        LOCK,
                    );
                    if b.near {
                        m.ball(
                            mid + v(h * 33., -8., 0.),
                            Vec3::splat(4.),
                            6,
                            3,
                            Mat::metal(0x534751),
                        );
                    }
                }
            }
        }
        m.pop();
    }
}

fn glove(m: &mut Mesh, b: &Bow, offer: bool) -> Vec3 {
    let n = b.n(13, 8, 5);
    m.oval(
        v(0., 0., -54.),
        v(58., 34., 74.),
        rx(0.03),
        n,
        b.n(9, 6, 4),
        IVORY,
    );
    m.oval(
        v(26., 7., -47.),
        v(35., 33., 57.),
        ry(0.33),
        n,
        b.n(5, 4, 3),
        IVORY,
    );
    m.tube(Z * 13., -Z * 13., 51., 42., n, IVORY);
    if !b.far {
        m.tube(Z * 9., Z * 13., 52., 52., n, SEAM);
    }
    let curl = if offer {
        1. + 0.38 * b.lift - 0.48 * b.strike
    } else {
        0.19 + 0.08 * b.breath
    };
    let mut hook = Vec3::ZERO;
    for i in 0..5 {
        let f = i as f32 - 1.5;
        let flex = curl + 0.08 * b.life * (b.time * 3.2 + f).sin();
        let mut x = f * 24.;
        if !offer {
            x = -x;
        }
        let root = v(x, -1., -88.);
        let (a, j, k, tip) = if i == 4 {
            let sign = if offer { 1. } else { -1. };
            let base = v(41. * sign, 6., -40.);
            let joint = base + v(17. * sign, 20., -33.);
            let knuckle = joint + v(-2. * sign, 12., -34.);
            (
                base,
                joint,
                knuckle,
                knuckle + v(-18. * sign, 2. * flex, -29.),
            )
        } else {
            let length = [0.73, 0.95, 1., 0.93][i];
            let joint = root + v(f * 1.9, -4., -42. * length);
            let knuckle = joint + v(-f * 2., 13. * flex, -32. * length);
            (
                root,
                joint,
                knuckle,
                knuckle + v(-f * 2., 17. * flex, -24. * length),
            )
        };
        if i == 3 {
            hook = tip;
        }
        let r = if i == 4 { 16. } else { 12.7 };
        let dir = (tip - k).normalize_or(-Z);
        if b.far {
            strip(
                m,
                &[(a, r), (j, r), (tip, r * 0.86), (tip + dir * r, 0.)],
                4,
                IVORY,
            );
        } else {
            strip(
                m,
                &[
                    (a, r * 1.1),
                    (a.lerp(j, 0.62), r * 0.95),
                    (j, r * 1.06),
                    (j.lerp(k, 0.51), r * 0.92),
                    (k, r),
                    (tip, r * 0.86),
                    (tip + dir * r * 0.54, r * 0.68),
                    (tip + dir * r, 0.),
                ],
                b.n(6, 5, 3),
                IVORY,
            );
            if b.near {
                strip(
                    m,
                    &[
                        (a - Y * r, 1.3),
                        (j - Y * r, 1.6),
                        (k - Y * r, 1.),
                        (tip - Y * r * 0.87, 0.),
                    ],
                    4,
                    SEAM,
                );
            }
        }
    }
    hook
}
fn arms(m: &mut Mesh, b: &Bow) {
    let fall = 1. - b.life;
    for s in [-1., 1.] {
        let offer = s < 0.;
        let shoulder = b.shoulders + v(228. * s, -12., s * 22. * b.walk);
        let elbow = if offer {
            shoulder
                + v(
                    -60. - 110. * b.lift + 183. * fall,
                    -318. + 232. * b.lift - 6. * b.strike,
                    -119. - 118. * b.lift - 92. * b.strike,
                )
        } else {
            shoulder + v(70., -161., 292.)
        };
        let wrist = if offer {
            elbow
                + v(
                    -23. + 124. * b.lift + 93. * b.strike + 231. * fall,
                    64. + 188. * b.lift - 271. * b.strike + 13. * b.breath,
                    -326. + 164. * b.lift - 43. * b.walk + 105. * fall,
                )
        } else {
            b.hips + v(82., -12. + 3. * b.breath, 218.)
        };
        let upper = (elbow - shoulder).normalize_or(-Y);
        let lower = (wrist - elbow).normalize_or(-Z);
        let cuff = shoulder.lerp(elbow, 0.63);
        let n = b.n(14, 9, 6);
        strip(
            m,
            &[
                (shoulder - upper * 79., 41.),
                (shoulder - upper * 46., 97.),
                (shoulder, 118.),
                (shoulder.lerp(cuff, 0.38), 116.),
                (shoulder.lerp(cuff, 0.71), 99.),
                (cuff - upper * 32., 103.),
                (cuff, 96.),
                (cuff + upper * 3., 72.),
            ],
            n,
            DAMASK,
        );
        m.ball(
            shoulder - X * s * 25.,
            v(115., 110., 119.),
            b.n(12, 8, 5),
            b.n(6, 5, 3),
            DAMASK,
        );
        m.tube(cuff - upper * 24., cuff + upper * 4., 104., 99., n, LAPEL);
        m.tube(cuff - upper * 18., cuff - upper * 8., 105., 103., n, GOLD);
        if b.near {
            let rot = Quat::from_rotation_arc(Y, upper);
            for j in 0..42 {
                let (sa, ca) = (j as f32 * TAU / 42.).sin_cos();
                let at = cuff + rot * v(sa * 105., -13., ca * 105.);
                let thread = rot * v(ca * 4., 4., -sa * 4.);
                let d = rot * v(ca * 2., 0., -sa * 2.);
                m.quad(
                    at - thread - d,
                    at + thread - d,
                    at + thread + d,
                    at - thread + d,
                    BRONZE,
                );
            }
        }
        let tip = wrist + lower * 12.;
        strip(
            m,
            &[
                (cuff - 35. * upper, 79.),
                (cuff + upper * 19., 76.),
                (elbow - 36. * upper, 65.),
                (elbow, 64.),
                (elbow + lower * 70., 63.),
                (elbow.lerp(tip, 0.53), 55.),
                (wrist - lower * 45., 41.),
                (tip, 38.),
            ],
            n,
            ASH,
        );
        m.ball(elbow, v(62., 64., 62.), n, b.n(5, 4, 3), EAR);
        if b.near {
            for i in [-1., 1.] {
                let normal = lower.cross(X).normalize_or(Y) * i;
                strip(
                    m,
                    &[
                        (elbow + lower * 49. + normal * 60., 3.),
                        (elbow.lerp(wrist, 0.48) + normal * 55., 4.),
                        (wrist - lower * 41. + normal * 40., 2.),
                        (wrist + normal * 37., 0.),
                    ],
                    5,
                    Mat::skin(0x98787a),
                );
            }
        }
        let palm = if offer {
            ry(-0.04 - 0.37 * b.strike)
                * rx(0.05 + 0.63 * b.lift - 0.74 * b.strike)
                * rz(0.16 - 0.24 * b.lift)
        } else {
            ry(1.49) * rz(-1.52)
        };
        m.push(wrist, palm, 1.);
        let hook = wrist + palm * glove(m, b, offer);
        m.pop();
        if offer {
            // Momentum carries the bit past vertical a beat after the wrist stops.
            let recovery = ((b.attack - 0.66) / 0.34).clamp(0., 1.);
            let recoil = 0.58 * (TAU * recovery).sin() * (TAU * 0.5 * recovery).sin() * b.life;
            let swing = b.life * (0.09 * (b.time * 3.2).cos() + 0.19 * b.walk) + b.lift * 0.77
                - 0.4 * b.strike
                - recoil
                + fall * 1.22;
            let pendulum = rz(swing)
                * rx(0.08 * b.breath + 0.96 * b.lift - 0.21 * b.strike)
                * ry(0.19 + 0.17 * b.walk + 0.29 * b.lift);
            m.push(hook, pendulum, 1.);
            ring(
                m,
                -Y * 19. - Z * 5.,
                v(7., 24., 0.),
                3.1,
                b.n(16, 9, 6),
                b.n(5, 4, 3),
                BRONZE,
            );
            m.push(-Y * 40. - Z * 5., Quat::IDENTITY, 1.);
            key(m, b, 182., true);
            m.pop();
            m.pop();
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let time = p.time + (p.id % 73) as f32 * 2.73;
    let attack = p.attack;
    let impact = ease((attack - 0.588) / 0.121);
    let lift = ease(attack / 0.56) * (1. - impact) * life;
    let strike = impact * (1. - ease((attack - 0.737) / 0.263)) * life;
    let hurt = p.hurt * life;
    let speed = p.speed * life;
    let walk = (p.stride + 0.33).sin() * speed;
    let breath = (time * 2.25).sin() * life;
    let hips = v(
        23. * walk + 154. * fall,
        1197.
            - 26. * speed * crate::gait::compression(p.stride, p.span.max(1.24))
            - 32. * strike
            - 127. * fall,
        194. + 21. * lift - 13. * strike,
    );
    let shoulders = hips
        + v(
            -37. * walk - 31. * lift + 29. * hurt - 141. * fall,
            348. + 10. * breath + 21. * lift - 52. * strike - 43. * hurt,
            -363. + 24. * lift - 66. * strike + 48. * hurt,
        );
    let b = Bow {
        near: p.distance <= 8.5,
        far: p.distance >= 24.,
        time,
        life,
        attack,
        lift,
        strike,
        hurt,
        walk,
        breath,
        hips,
        shoulders,
    };
    let yaw = ry(-p.yaw);
    m.push(p.pos, yaw, 1.);
    m.push(
        v(-0.91 * fall, 0.461 * fall, 0.),
        rz(-TAU * 0.25 * fall),
        0.001,
    );
    legs(m, &b, p);
    jacket(m, &b);
    arms(m, &b);
    heads(m, &b);
    m.pop();
    m.head_surface(start);
    m.pop();
    // Keep the support point planted as it transfers from shoe to elbow.
    if fall > 0. {
        let ground = m.vertices[start..]
            .iter()
            .map(|v| v.pos[1])
            .fold(f32::INFINITY, f32::min);
        for vertex in &mut m.vertices[start..] {
            vertex.pos[1] = p.pos.y + (vertex.pos[1] - ground);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porter_detail_and_key_strike() {
        let mut mesh = Mesh::default();
        for (distance, budget) in [(4., 38000), (13., 21000), (28., 4000)] {
            let mut rest = Vec::new();
            for attack in [0., 0.55, 0.71, 1.] {
                mesh.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut mesh,
                    &Pose {
                        distance,
                        attack,
                        ..Default::default()
                    },
                );
                let count = mesh.vertices.len() / 3;
                let key = mesh
                    .vertices
                    .iter()
                    .filter(|pt| pt.rgba[..3] == [0xf9, 0xc9, 0x70])
                    .map(|pt| pt.pos[1])
                    .fold(f32::INFINITY, f32::min);
                assert!(count < budget, "{count} triangles at {distance} m");
                if attack == 0. {
                    rest.extend(mesh.vertices.iter().map(|v| v.pos));
                    let height = rest.iter().map(|p| p[1]).fold(0., f32::max);
                    assert!((height - 2.55).abs() < 0.03);
                }
                if attack == 0.55 {
                    assert!(key > 1.34);
                }
                if attack == 0.71 {
                    assert!(key < 0.75);
                }
                if attack == 1. {
                    assert_eq!(rest.len(), mesh.vertices.len());
                    assert!(rest.iter().zip(&mesh.vertices).all(|(a, b)| {
                        Vec3::from_array(*a).distance(Vec3::from_array(b.pos)) < 0.00001
                    }));
                }
            }
        }
    }
    #[test]
    fn porter_poses() {
        muzzle::exercise(draw, 47, [141000, 69000, 12000]);
    }
}
