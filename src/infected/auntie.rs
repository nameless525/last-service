//! A housecoat doing its best to look occupied. Her two front legs carry the
//! weight. Both ordinary hands are free to keep up the pretence.
use super::lure::cord;
use super::*;
const HAIR_DARK: Mat = Mat::cloth(0x181420);
const HAIR_LIGHT: Mat = Mat::cloth(0x433038);
const SHADOW: Mat = Mat::skin(0x582c40);
const SMILE: Mat = Mat::skin(0x160c1a);
const ROSE: Mat = Mat::cloth(0xc38d93);
const PLEAT: Mat = Mat::cloth(0x865569);
const LACE: Mat = Mat::cloth(0xffe6c4);
const PALM: Mat = Mat::skin(0xd6a398);

// A common facial rig for the two human mimics. Dimensions in millimetres.
// The rings define the skull in profile. Socket, cheek and nose displacement
// also controls the eyelid, lip and wrinkle paths so they stay on the skin.
pub(super) struct Portrait {
    pub(super) guest: bool,
    pub(super) near: bool,
    pub(super) far: bool,
    pub(super) fear: f32,
    pub(super) life: f32,
    pub(super) time: f32,
}

fn spot(x: f32, y: f32) -> f32 {
    (-x * x - y * y).exp()
}

impl Portrait {
    fn skin(&self) -> Mat {
        Mat::eye(if self.guest { 0xb89b91 } else { 0xe9b9a9 }, 0.105)
    }
    fn cheek(&self, x: f32, y: f32) -> f32 {
        let x = x.abs();
        let socket = spot((x - 80.) / 54., (y - 9.) / 48.);
        let cheek = spot((x - 106.) / 55., (y + 52.) / 35.);
        let bridge = spot(x / 22., (y + 30.) / 68.);
        let fold = spot((x - 123. - 0.22 * (y + 80.)) / 14., (y + 105.) / 56.);
        (if self.guest { 39. } else { 24. }) * socket - 21. * cheek - 42. * bridge + 11. * fold
    }

    fn skull(&self, m: &mut Mesh) {
        let gaunt = if self.guest { 14. } else { 0. };
        // y, half width, projection of face, depth of occiput
        let rings = [
            (-252., 16., 109., -64.),
            (-242., 62., 154., -36.),
            (-220., 92., 178., 36.),
            (-189., 119. - gaunt, 178., 85.),
            (-158., 139. - gaunt, 164., 116.),
            (-125., 152. - gaunt, 174., 150.),
            (-89., 164. - gaunt, 178., 179.),
            (-58., 173., 175., 193.),
            (-34., 181., 170., 203.),
            (-12., 180., 167., 207.),
            (12., 176., 167., 207.),
            (36., 172., 171., 205.),
            (60., 172., 176., 201.),
            (83., 174., 173., 196.),
            (120., 172., 164., 183.),
            (164., 162., 147., 158.),
            (204., 137., 118., 129.),
            (236., 97., 76., 96.),
            (252., 51., 33., 55.),
            (258., 5., 3., 13.),
        ];
        let n = if self.near { 44 } else { 20 };
        let point = |i: usize, j: usize| {
            let (y, w, f, b) = rings[j];
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            let x = s * w;
            let z = (b - f) * 0.5 - (b + f) * 0.5 * c;
            let mut pos = v(x, y, z);
            if c > 0. {
                pos.z += self.cheek(x, y) * ease(c * 2.) - 12. * s * s * c;
            }
            pos
        };
        let pigment = |pos: Vec3| {
            let x = pos.x.abs();
            let y = pos.y;
            let socket = spot((x - 80.) / 60., (y - 8.) / 54.);
            let age = spot((x - 138.) / 34., (y + 120.) / 77.);
            let blush = spot((x - 91.) / 47., (y + 53.) / 40.);
            let mut tint = if self.guest {
                v(189., 160., 147.)
            } else {
                v(231., 185., 170.)
            };
            if pos.z < 0. {
                tint = tint.lerp(
                    v(34., 15., 34.),
                    (socket * if self.guest { 1.65 } else { 1.05 }).min(1.),
                );
                tint = tint.lerp(v(171., 71., 84.), blush * 0.48);
                tint = tint.lerp(v(69., 32., 48.), age * if self.guest { 0.74 } else { 0.42 });
            }
            tint *= 1. - 0.32 * ease((pos.z + 30.) / 180.) - 0.25 * ease((-y - 207.) / 44.);
            [tint.x as u8, tint.y as u8, tint.z as u8, 255]
        };
        let mut prev = [(Vec3::ZERO, Vec3::ZERO, [0; 4]); 44];
        for j in 0..rings.len() {
            let mut row = prev;
            for (i, pt) in row[..n].iter_mut().enumerate() {
                let at = point(i, j);
                let across = point((i + 1) % n, j) - point((i + n - 1) % n, j);
                let up = point(i, (j + 1).min(rings.len() - 1)) - point(i, j.saturating_sub(1));
                *pt = (at, m.normal(up.cross(across)), pigment(at));
            }
            if j != 0 {
                for i in 0..n {
                    let k = (i + 1) % n;
                    let (a, b, c, d) = (prev[i], row[i], row[k], prev[k]);
                    let start = m.vertices.len();
                    m.quad(a.0, b.0, c.0, d.0, self.skin());
                    for (vertex, (_, norm, color)) in
                        m.vertices[start..].iter_mut().zip([a, b, c, a, c, d])
                    {
                        vertex.normal = norm.to_array();
                        vertex.rgba = color;
                    }
                }
            }
            prev = row;
        }
    }

    fn eyes(&self, m: &mut Mesh, s: f32) {
        let n = if self.near {
            18
        } else if self.far {
            6
        } else {
            10
        };
        let g = self.guest;
        let socket = v(79. * s, 8. + s * 3., -126.);
        let globe = socket + v(0., 1., -9.);
        let bruise = if g {
            Mat::skin(0x231825)
        } else {
            Mat::skin(0x813f4e)
        };
        m.oval(
            socket,
            v(60., if g { 59. } else { 48. }, 29.),
            ry(-s * 0.34),
            n,
            6,
            bruise,
        );
        m.ball(
            globe,
            v(40., 35. + self.fear * 2., 38.),
            n,
            if self.near { 12 } else { 5 },
            Mat::eye(if g { 0xa3a39b } else { 0xfff8de }, 0.26 * self.life),
        );
        // The two portraits share a skull but glance on different beats.
        // The stare fixes itself as the smile widens.
        let scan = (self.time * if g { 1.38 } else { 1.89 }).sin();
        let focus = self.life * (1. - self.fear);
        let glance = (ease(0.5 + scan * 3.7) - 0.5) * 13. * focus;
        let stare = globe
            + v(
                -s * 3.5 + glance,
                -1.8 + 3.1 * focus * (self.time * 2.1).cos(),
                -36.,
            );
        let iris = if g { 22. } else { 18. };
        m.ball(stare, v(iris, iris, 5.), n, 5, SMILE);
        if !self.far {
            m.ball(
                stare - Vec3::Z * 2.3,
                v(iris * 0.83, iris * 0.83, 4.),
                n,
                6,
                Mat::eye(if g { 0x7ea5b2 } else { 0x789182 }, 0.29 * self.life),
            );
            let r = if g { 10. } else { 7. } - 2. * self.fear;
            m.ball(stare - Vec3::Z * 5.6, v(r, r, 2.1), n, 5, c(0x04020c));
            if self.near {
                for i in 0..19 {
                    let (si, co) = (i as f32 * TAU / 19.).sin_cos();
                    let dir = v(si, co, 0.);
                    let p = stare - Vec3::Z * 5.4;
                    m.tri(
                        p + dir * (r + 1.),
                        p + dir * iris * 0.75 + v(co, -si, 0.) * 1.4,
                        p + dir * (iris * 0.72) - v(co, -si, 0.) * 1.4,
                        c(if i % 3 == 1 { 0xc9d4b2 } else { 0x355456 }),
                    );
                }
            }
        }
        m.ball(
            stare + v(5., 7., -7.8),
            Vec3::splat(if self.far { 6. } else { 4.6 }),
            7,
            4,
            Mat::eye(0xfffded, 2.7 * self.life),
        );
        if self.far {
            return;
        }
        m.ball(
            stare + v(-5., -6., -7.4),
            Vec3::splat(1.9),
            5,
            3,
            Mat::eye(0xbbd9ff, 1.9 * self.life),
        );
        // The raised upper lid is drawn back to expose the white above the iris.
        for upper in [false, true] {
            let sign = if upper { 1. } else { -1. };
            let mut edge = [(Vec3::ZERO, 0.); 13];
            for (j, pt) in edge.iter_mut().enumerate() {
                let u = j as f32 / 6. - 1.;
                let arch = (1. - u * u).sqrt();
                let y = sign * arch * if upper { 27. + 5. * self.fear } else { 24. };
                let x = 41. * u;
                let depth = 38. * (1. - (y / 35.).powi(2) - (x / 40.).powi(2)).max(0.).sqrt();
                *pt = (
                    globe + v(x * s, y + u * 4., -depth - 4. + 8. * u),
                    3.6 + arch * 3.5,
                );
            }
            cord(m, &edge, 6, |_, i| {
                if i < 3 {
                    bruise
                } else if upper {
                    SHADOW
                } else {
                    Mat::skin(0xb16c70)
                }
            });
            for (j, pt) in edge.iter_mut().enumerate() {
                let u = j as f32 / 6. - 1.;
                pt.0.y += sign * 10.;
                pt.0.z += 3.;
                pt.1 = 2. + 6. * (1. - u * u);
            }
            cord(
                m,
                &edge,
                5,
                |_, _| if g { SHADOW } else { Mat::skin(0xc1817b) },
            );
            if self.near && !upper {
                for i in [3, 5, 8] {
                    let p = edge[i].0 + v(0., 12., -11.);
                    m.oval(
                        p,
                        v(4., 1.5, 1.8),
                        rz(s * (i as f32 - 6.) * 0.16),
                        6,
                        3,
                        Mat::eye(0xfff0da, 0.94 * self.life),
                    );
                }
            }
        }
        let up = self.fear * 10. + s * 4.;
        let brow = [
            (v(25. * s, 84. + up, -179.), 4.),
            (v(34. * s, 91. + up, -175.), 9.),
            (v(64. * s, 82. + up * 0.7, -167.), 8.),
            (v(98. * s, 74., -153.), 6.),
            (v(127. * s, 60., -129.), 5.),
            (v(146. * s, 36., -108.), 1.),
        ];
        if !g {
            cord(m, &brow, 6, |_, _| Mat::skin(0x472730));
        }
        if self.near {
            for k in 0..3 {
                let i = k as f32;
                cord(
                    m,
                    &[
                        (v(114. * s, -13. + 8. * i, -143.), 2.),
                        (v(136. * s, -26. + 11. * i, -128.), 2.),
                        (v(154. * s, -35. + 17. * i, -106.), 0.2),
                    ],
                    4,
                    |_, _| Mat::skin(0x955c63),
                );
            }
        }
    }

    fn teeth(&self, m: &mut Mesh) {
        let width = if self.guest { 135. } else { 111. };
        let rise = if self.guest { 74. } else { 43. };
        let center = |u: f32| {
            v(
                u * width,
                -128. + rise * u * u + 4. * u,
                -192. + (if self.guest { 68. } else { 38. }) * u * u,
            )
        };
        let opening = |u: f32| (1. - u * u).max(0.001).powf(0.78) * (26. + 11. * self.fear);
        let lip = if self.guest {
            Mat::skin(0x50303a)
        } else {
            Mat::skin(0x9e3345)
        };
        let n = if self.far {
            8
        } else if self.near {
            24
        } else {
            14
        };
        for side in [-1., 1.] {
            let mut rail = [(Vec3::ZERO, 0.); 25];
            for (i, pt) in rail[..=n].iter_mut().enumerate() {
                let u = 2. * i as f32 / n as f32 - 1.;
                let a = center(u);
                let edge = a + Vec3::Y * (side * opening(u));
                *pt = (edge, 4. + (1. - u * u) * if side > 0. { 6. } else { 9. });
                if i > 0 {
                    let prev = u - 2. / n as f32;
                    let b = center(prev);
                    let other = b + Vec3::Y * (side * opening(prev));
                    m.quad(a, edge, other, b, SMILE);
                    if !self.far {
                        let under = v(0., side * 12., 36.);
                        m.quad(
                            edge,
                            edge + under,
                            other + under,
                            other,
                            if side > 0. {
                                self.skin()
                            } else {
                                Mat::skin(0x985957)
                            },
                        );
                    }
                }
            }
            cord(m, &rail[..=n], if self.far { 4 } else { 7 }, |_, i| {
                if i == 3 { SHADOW } else { lip }
            });
            let count = if self.far {
                8
            } else if !self.near {
                10
            } else if self.guest {
                18
            } else {
                12
            };
            let step = 1.76 / count as f32;
            for i in 0..count {
                let u = (i as f32 + 0.5) * step - 0.88;
                let r = width * step * 0.54;
                let a = center(u)
                    + v(
                        0.,
                        side * (3. + self.fear * 8.) + (i as f32 * 7.8).cos() * 1.6,
                        -4.,
                    );
                let b = center(u) + v(0., side * opening(u) * 0.9, 0.);
                let enamel = Mat::eye(
                    if side > 0. { 0xffedcd } else { 0xd9c49f },
                    0.19 * self.life,
                );
                if self.far {
                    let w = Vec3::X * r;
                    let mid = a - Vec3::Y * side * 2.;
                    m.quad(mid - w, mid + w, b + w, b - w, enamel);
                } else {
                    let bevel = Vec3::Y * (side * 2.6);
                    cord(
                        m,
                        &[
                            (a - bevel, r * 0.53),
                            (a, r),
                            (b, r * 0.93),
                            (b + bevel, r * 0.47),
                        ],
                        6,
                        |j, _| if j == 3 { Mat::skin(0xb99580) } else { enamel },
                    );
                }
            }
        }
        if self.far {
            return;
        }
        for s in [-1., 1.] {
            let corner = center(s);
            cord(
                m,
                &[
                    (v(37. * s, -64., -189.), 1.),
                    (v(76. * s, -67., -175.), 4.),
                    (corner + v(6. * s, 7., 1.), 6.),
                    (corner + v(9. * s, -16., 4.), 4.),
                    (v(102. * s, -173., -122.), 0.5),
                ],
                6,
                |_, _| {
                    if self.guest {
                        SHADOW
                    } else {
                        Mat::skin(0xa36361)
                    }
                },
            );
            if self.near {
                for j in 0..3 {
                    let u = (j as f32 * 0.12 + 0.04) * s;
                    let p = center(u) + v(0., -opening(u) + 2., -13.);
                    m.ball(p, v(3., 1.3, 1.), 5, 3, Mat::eye(0xffc2a3, 0.25));
                }
            }
        }
    }

    pub(super) fn face(&self, m: &mut Mesh) {
        if self.far {
            m.ball(v(0., 2., 21.), v(178., 252., 178.), 9, 6, self.skin());
        } else {
            self.skull(m);
        }
        let skin = self.skin();
        let tip = v(1., -51., -213.);
        m.oval(
            v(0., -14., -184.),
            v(23., 63., 23.),
            rx(0.4),
            if self.far { 5 } else { 10 },
            5,
            skin,
        );
        m.ball(
            tip,
            v(27., 22., 27.),
            if self.far { 6 } else { 12 },
            if self.far { 3 } else { 7 },
            skin,
        );
        for s in [-1., 1.] {
            let wing = v(28. * s, -55., -193.);
            m.ball(wing, v(21., 14., 19.), 8, 5, Mat::skin(0xc38e81));
            m.oval(
                wing + v(-3. * s, -7., -15.),
                v(10., 5., 6.),
                rz(s * 0.4),
                7,
                4,
                SMILE,
            );
            let ear = v(174. * s, -28., -12.);
            m.ball(
                ear,
                v(29., 56., 22.),
                if self.far { 4 } else { 8 },
                if self.far { 3 } else { 5 },
                skin,
            );
            if !self.far {
                m.ball(
                    ear + v(7. * s, 3., -12.),
                    v(18., 38., 13.),
                    8,
                    4,
                    Mat::skin(0x9d5d60),
                );
                m.ball(ear + v(3. * s, -16., -22.), v(8., 15., 8.), 6, 4, skin);
            }
            self.eyes(m, s);
        }
        self.teeth(m);
        if !self.guest {
            m.ball(v(143., -77., -115.), Vec3::splat(6.), 6, 4, SHADOW);
        }
        if self.near {
            for j in 0..3 {
                let y = 105. + 17. * j as f32;
                let mut furrow = [(Vec3::ZERO, 0.); 13];
                for (i, pt) in furrow.iter_mut().enumerate() {
                    let u = i as f32 / 6. - 1.;
                    *pt = (
                        v(
                            u * 98.,
                            y + 7. * (u * 5. + j as f32 * 0.34).cos(),
                            -174. + (y - 105.) * 0.3 + 28. * u * u,
                        ),
                        1.8 - u * u * 1.55,
                    );
                }
                cord(m, &furrow, 4, |_, _| Mat::skin(0xba867b));
            }
        }
    }
}
fn bob(m: &mut Mesh, d: &Portrait) {
    m.ball(
        v(0., 74., 88.),
        v(217., 215., 196.),
        if d.far { 7 } else { 16 },
        if d.far { 4 } else { 9 },
        HAIR_DARK,
    );
    for s in [-1., 1.] {
        let count = if d.near {
            21
        } else if d.far {
            3
        } else {
            8
        };
        for k in 0..count {
            let u = k as f32 / count as f32;
            let (si, co) = (u * 2.98).sin_cos();
            let phase = k as f32 * 1.78 + s;
            let swing = 12. * (d.time * 4. + phase).sin() * d.life;
            let thick = if d.near {
                if k % 2 == 0 { 46. } else { 15. }
            } else {
                69.
            };
            let path = [
                (v(-26., 249., -83. + u * 171.), thick * 0.72),
                (
                    v(76. * s, 233. + phase.sin() * 9., -101. + u * 231.),
                    thick * 0.96,
                ),
                (v((144. + 34. * si) * s, 189., 41. - 148. * co), thick),
                (v((178. + 38. * si) * s, 112., 33. - 165. * co), thick),
                (
                    v(
                        (161. + 51. * si) * s,
                        44. + 16. * phase.sin(),
                        34. - 156. * co,
                    ),
                    thick,
                ),
                (
                    v((212. + 37. * si) * s + swing, -7., 40. - 152. * co),
                    thick * 1.21,
                ),
                (
                    v((213. + 17. * si) * s + swing, -84. + swing, 66. - 158. * co),
                    thick * 1.08,
                ),
                (v(169. * s, -123. + swing, 85. - 120. * co), thick * 0.94),
                (v(118. * s, -87. + swing, 104. - 78. * co), 3.),
            ];
            cord(m, &path, if d.near { 7 } else { 4 }, |_, i| {
                if i == 2 && k % 3 != 0 {
                    HAIR_LIGHT
                } else if k % 3 == 1 {
                    Mat::cloth(0x2b2028)
                } else {
                    HAIR_DARK
                }
            });
            if d.near {
                let mut loose = path;
                for (i, pt) in loose.iter_mut().enumerate() {
                    pt.0 += v(s * si, 0.7 - i as f32 * 0.13, -co) * pt.1;
                    pt.1 = 1.8;
                }
                cord(m, &loose, 3, |_, _| {
                    if k % 3 == 0 {
                        Mat::cloth(0x73474a)
                    } else {
                        HAIR_DARK
                    }
                });
            }
        }
    }
}

fn posy(m: &mut Mesh, at: Vec3, normal: Vec3, r: f32) {
    let u = normal.cross(Vec3::Y).normalize_or(Vec3::X) * r;
    let v = normal.cross(u);
    let bud = at + normal * r * 0.34;
    for i in 0..5 {
        let (a, b) = (TAU * i as f32 / 5.).sin_cos();
        let tip = bud + u * a + v * b;
        let side = (u * b - v * a) * 0.54;
        m.quad(
            bud,
            tip.lerp(bud, 0.4) + side,
            tip,
            tip.lerp(bud, 0.4) - side,
            Mat::cloth(if i % 2 == 0 { 0x9f2e4d } else { 0x782846 }),
        );
    }
    m.tri(
        bud - v * 0.5,
        bud - v * 1.6 - u * 1.3,
        bud - v * 1.3,
        Mat::cloth(0x345753),
    );
    m.tri(
        bud - v * 0.67,
        bud - v * 1.4,
        bud - v * 0.92 + u * 1.6,
        Mat::cloth(0x587063),
    );
}

fn housecoat(m: &mut Mesh, d: &Portrait, back: Vec3, shoulders: Vec3, hem: Vec3) {
    let n = if d.near {
        42
    } else if d.far {
        12
    } else {
        24
    };
    let center = back.lerp(shoulders, 0.46);
    // Rotation of each cross section follows the fold in the spine. The
    // back buttons run up the seam, then across the top of the shoulders.
    let rings = [
        (hem, 0.287, 0.249, 0.),
        (hem + Vec3::Y * 0.041, 0.283, 0.248, 0.),
        (hem.lerp(back, 0.21), 0.276, 0.246, 0.),
        (hem.lerp(back, 0.52), 0.273, 0.24, 0.),
        (hem.lerp(back, 0.76), 0.236, 0.216, -0.06),
        (back - Vec3::Y * 0.18, 0.248, 0.221, -0.17),
        (back, 0.262, 0.214, -0.65),
        (
            back.lerp(center, 0.42) + Vec3::Y * 0.025,
            0.25,
            0.206,
            -1.21,
        ),
        (center, 0.222, 0.183, -1.57),
        (center.lerp(shoulders, 0.58), 0.297, 0.213, -1.63),
        (shoulders, 0.372, 0.232, -1.57),
        (shoulders - Vec3::Z * 0.118, 0.295, 0.186, -1.57),
        (shoulders - Vec3::Z * 0.155, 0.124, 0.127, -1.57),
    ];
    let mut prev = [Vec3::ZERO; 42];
    for (j, &(at, w, h, tilt)) in rings.iter().enumerate() {
        let mut next = prev;
        for (i, pt) in next[..n].iter_mut().enumerate() {
            let a = i as f32 * TAU / n as f32;
            let (si, co) = a.sin_cos();
            let pleat = 1. + (0.8 * j as f32 + 11. * a).sin() * if j <= 5 { 0.06 } else { 0.035 };
            *pt = at
                + rx(tilt)
                    * v(
                        si * w * pleat,
                        if j < 2 { 0.01 * (4. * a).sin() } else { 0. },
                        co * h * pleat,
                    );
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let (a, b, c, d0) = (prev[i], prev[k], next[k], next[i]);
                let face = if i == n / 2 || j == 1 {
                    PLEAT
                } else if (i + j * 3) % 5 == 0 {
                    Mat::cloth(0xaf788a)
                } else {
                    ROSE
                };
                m.quad(a, b, c, d0, face);
                if !d.far && i % 2 == j % 2 && j > 1 {
                    let norm = (b - a).cross(d0 - a).normalize_or(Vec3::Z);
                    let p = a.lerp(b, 0.52).lerp(d0.lerp(c, 0.52), 0.43);
                    posy(m, p, norm, 0.014);
                    if d.near && j <= 4 {
                        posy(m, p.lerp(d0, 0.64), norm, 0.012);
                    }
                }
            }
        }
        prev = next;
    }
    for i in 0..9 {
        let u = 0.1 + i as f32 * 0.096;
        for s in [-1., 1.] {
            let p = hem.lerp(back, u) + v(0., 0., s * (0.249 - 0.037 * u));
            m.ball(
                p,
                v(0.018, 0.018, 0.021),
                if d.near { 7 } else { 4 },
                if d.near { 4 } else { 3 },
                if s < 0. { c(INK) } else { LACE },
            );
        }
    }
    for s in [-1., 1.] {
        let at = shoulders + v(s * 0.118, -0.135, -0.145);
        m.oval(at, v(0.135, 0.151, 0.039), rz(-s * 0.57), 10, 6, LACE);
        if !d.far {
            for i in 0..11 {
                let (sin, cos) = (i as f32 * 0.29).sin_cos();
                let p = at + rz(-s * 0.57) * v(0.128 * cos, -0.145 * sin, 0.);
                m.ball(p, Vec3::splat(0.025), 6, 3, LACE);
            }
        }
    }
}

fn sleeve(m: &mut Mesh, d: &Portrait, at: Vec3, joint: Vec3, cuff: Vec3, r: f32) {
    let path = [
        (at, r * 1.37),
        (at.lerp(joint, 0.23), r * 1.15),
        (at.lerp(joint, 0.62), r * 0.91),
        (at.lerp(joint, 0.88), r),
        (joint, r * 0.97),
        (joint.lerp(cuff, 0.1), r * 1.12),
        (joint.lerp(cuff, 0.19), r * 0.83),
        (joint.lerp(cuff, 0.75), r * 0.76),
        (joint.lerp(cuff, 0.81), r * 0.87),
        (cuff, r * 0.8),
    ];
    cord(
        m,
        &path,
        if d.near {
            11
        } else if d.far {
            4
        } else {
            7
        },
        |j, i| {
            if j == 6 || j == 9 || i == 3 {
                PLEAT
            } else {
                ROSE
            }
        },
    );
    m.ball(
        at,
        Vec3::splat(r * 1.41),
        if d.near { 9 } else { 6 },
        if d.near { 5 } else { 3 },
        ROSE,
    );
    if !d.near {
        return;
    }
    for pair in path.windows(2) {
        let [(a, w), (b, t)] = [pair[0], pair[1]];
        if a.distance(b) < 0.054 {
            continue;
        }
        for i in 0..5 {
            let axis = (b - a).normalize();
            let dir =
                Quat::from_axis_angle(axis, TAU * i as f32 * 0.2) * axis.any_orthogonal_vector();
            posy(m, a.lerp(b, 0.5) + dir * ((w + t) * 0.49), dir, 0.014);
        }
    }
}

fn foreleg(m: &mut Mesh, d: &Portrait, base: Vec3, s: f32, step: Vec3, reach: f32) {
    let palm = v(s * 0.716, 0.106, -0.69) + step + v(-s * 0.17, 0.74, -0.53) * reach;
    let fold = ease((1.64 - base.distance(palm)) / 0.79);
    let elbow = base.lerp(palm, 0.54) + v(s * (0.091 + 0.179 * fold), 0.01, 0.123 + 0.193 * fold);
    let cuff = elbow.lerp(palm, 0.4);
    sleeve(m, d, base, elbow, cuff, 0.092);
    let wrist = palm.lerp(cuff, 0.2);
    cord(
        m,
        &[
            (cuff, 0.047),
            (cuff.lerp(wrist, 0.45), 0.043),
            (wrist, 0.051),
            (palm, 0.081),
        ],
        9,
        |_, i| if i == 3 { Mat::skin(0xa26c68) } else { PALM },
    );
    m.push(palm, rx(1.14 * reach - step.y * 0.87), 1.);
    m.ball(Vec3::ZERO, v(0.098, 0.071, 0.086), 8, 5, PALM);
    for j in -2..=2 {
        let i = j as f32;
        let a = v(i * 0.036 * s, -0.012, -0.051);
        let b = v(i * 0.071 * s, -0.061, -0.143 + 0.016 * i * i);
        let grip = ease((reach - 0.09 * (i + 2.)) / 0.64);
        let tip = v(
            i * (0.088 - 0.025 * grip) * s,
            -0.095 - 0.088 * grip,
            -0.254 + 0.033 * i * i + 0.047 * grip,
        );
        let joint = b.lerp(tip, 0.49) + v(0., 0.035, -0.013);
        cord(
            m,
            &[
                (a, 0.026),
                (b, 0.02),
                (joint, 0.017),
                (tip, 0.011),
                (tip - Vec3::Z * 0.015, 0.),
            ],
            if d.near { 7 } else { 4 },
            |k, _| if k == 4 { SHADOW } else { PALM },
        );
        if !d.far {
            cord(
                m,
                &[
                    (v(i * 0.009, 0.073, 0.013), 0.003),
                    (a + Vec3::Y * 0.048, 0.007),
                    (b + Vec3::Y * 0.014, 0.004),
                ],
                4,
                |_, _| Mat::skin(0xeebf9c),
            );
            m.oval(
                tip + v(0., 0.008, -0.001),
                v(0.011, 0.005, 0.016),
                rx(-0.73),
                6,
                3,
                Mat::skin(0x926060),
            );
        }
    }
    m.pop();
}

fn greet(m: &mut Mesh, d: &Portrait, at: Vec3, s: f32, wave: f32, snap: f32) {
    let open = s > 0.;
    let elbow = at
        + v(s * 0.038, -0.507, 0.091)
            .lerp(v(s * 0.128, -0.177, -0.46), snap)
            .lerp(v(s * 0.18, -0.12, -0.15), 1. - d.life);
    let hand = at
        + if open {
            v(0.034 - 0.143 * wave, -0.307 + 0.081 * d.fear, -0.46)
        } else {
            v(0.137, -0.252, -0.22)
        };
    let hand = hand
        .lerp(at + v(s * 0.107, -0.184, -0.923), snap)
        .lerp(at + v(s * 0.3, -0.173, -0.42), 1. - d.life);
    let cuff = elbow.lerp(hand, 0.57);
    sleeve(m, d, at, elbow, cuff, 0.081);
    m.tube(cuff, hand, 0.046, 0.035, 7, PALM);
    m.push(
        hand,
        rz(if open { wave } else { -1.27 })
            * rx(if open { -0.12 - snap } else { -0.7 })
            * ry(-0.33 * s),
        1.,
    );
    m.ball(
        v(0., 0.058, 0.),
        v(0.065, 0.084, 0.032),
        if d.near { 10 } else { 6 },
        if d.near { 6 } else { 4 },
        PALM,
    );
    for j in 0..5 {
        let i = j as f32 - 2.;
        let x = i * 0.032 * s;
        let y = if j == 0 { 0.057 } else { 0.114 };
        let base = v(x * 0.83, y, 0.);
        let a = v(x * 1.1, y + 0.044, -0.011);
        let fold = ease((snap - 0.087 * j as f32) / 0.65) + 0.63 * (1. - d.life);
        let b = v(
            x * 1.27,
            y + 0.082 - i * i * 0.005 - 0.017 * fold,
            -0.015 + 0.043 * fold,
        );
        let tip = v(
            x * 1.39,
            y + 0.122 - i * i * 0.011 - 0.044 * fold,
            -0.012 + 0.084 * fold,
        );
        cord(
            m,
            &[
                (base, 0.019),
                (a, 0.017),
                (b, 0.015),
                (tip, 0.013),
                (tip + Vec3::Y * 0.013, 0.),
            ],
            if d.far { 4 } else { 7 },
            |_, _| PALM,
        );
        if !d.far {
            m.oval(
                a - Vec3::Z * 0.016,
                v(0.01, 0.002, 0.001),
                Quat::IDENTITY,
                5,
                3,
                SHADOW,
            );
        }
    }
    m.pop();
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let fall = ease(p.dead);
    let life = 1. - fall;
    let t = p.time - p.dead / 0.95 + (p.id % 97) as f32 * 2.23;
    let wind = ease(attack / 0.61) * (1. - ease((attack - 0.61) / 0.1)) * tension;
    let snap = ease((attack - 0.61) / 0.1) * (1. - ease((attack - 0.853) / 0.147)) * tension;
    let catch = ease((attack - 0.853) / 0.083) * (1. - ease((attack - 0.936) / 0.064)) * tension;
    let d = Portrait {
        guest: false,
        near: p.distance < 7. && fall < 0.8,
        far: p.distance > 16. || fall > 0.89,
        fear: wind + snap,
        life,
        time: t,
    };
    let speed = p.speed * (tension - 0.78 * snap);
    // The body goes still for the greeting. The wave travels from
    // shoulder through wrist and slows just before the fingers close.
    let beat = t * 4.7 + 0.49 * (t * 1.51).sin();
    let greet_weight = life * (1. - wind) * (1. - snap);
    let compression = 0.043 * speed * crate::gait::compression(p.stride, p.span.max(1.3));
    let sway = 0.032 * (p.stride + 0.1).sin() * speed;
    let back = v(sway, 1.72 - compression + 0.08 * wind, 0.534).lerp(v(0.18, 0.26, 0.67), fall);
    let shoulders = v(
        -sway,
        1.64 + 0.015 * (t * 3.).sin()
            - 0.085 * wind
            - 0.136 * snap
            - 0.126 * catch
            - 0.67 * compression,
        -0.27 - 0.21 * snap,
    )
    .lerp(v(-0.11, 0.23, -0.25), ease(p.dead / 0.75));
    let head = v(
        -sway,
        1.73 + 0.009 * (t * 3.).sin()
            - 0.047 * wind
            - 0.12 * snap
            - 0.091 * catch
            - 0.29 * compression,
        -0.79 + 0.059 * wind - 0.27 * snap,
    )
    .lerp(v(-0.33, 0.242, -0.82), ease((p.dead - 0.077) / 0.76));
    let start = m.vertices.len();
    m.push(p.pos, ry(-p.yaw), 1.);
    let hem = v(0., 0.222, 0.533 + 0.06 * speed * p.stride.sin());
    housecoat(m, &d, back, shoulders, hem);
    let travel = p.travel.try_normalize().unwrap_or(Vec3::NEG_Z);
    for s in [-1., 1.] {
        let foot = crate::gait::step(p.stride, s, p.span.max(1.3));
        let ankle = v(s * 0.124, 0.087, 0.55 + 0.22 * fall)
            + (travel * foot.along + Vec3::Y * foot.lift) * speed;
        m.tube(
            ankle,
            v(s * 0.123, 0.55, 0.52).lerp(hem + v(s * 0.082, 0.002, 0.), fall),
            0.054,
            0.076,
            8,
            PALM,
        );
        m.push(ankle, rx(foot.pitch * speed), 1.);
        m.ball(
            v(0., -0.031, -0.067),
            v(0.096, 0.06, 0.162),
            if d.far { 6 } else { 10 },
            if d.far { 4 } else { 6 },
            Mat::cloth(0xb69b84),
        );
        posy(m, v(0., 0.013, -0.166), Vec3::Y, 0.027);
        m.pop();
        let step = crate::gait::step(p.stride, -s, p.span.max(1.3));
        foreleg(
            m,
            &d,
            shoulders + v(0.358 * s, 0.048, 0.),
            s,
            (travel * step.along + Vec3::Y * step.lift) * speed,
            snap,
        );
        greet(
            m,
            &d,
            shoulders + v(0.274 * s, -0.059, -0.017),
            s,
            0.09 + (0.35 * beat.sin() + 0.058 * (beat * 2. - 0.8).sin()) * greet_weight,
            snap,
        );
    }
    cord(
        m,
        &[
            (shoulders, 0.136),
            (shoulders.lerp(head, 0.39), 0.106),
            (shoulders.lerp(head, 0.68), 0.125),
            (head, 0.167),
        ],
        11,
        |_, i| if i == 4 { Mat::skin(0xbc826e) } else { PALM },
    );
    m.push(
        head,
        rz(0.058 * (t * 1.7).sin() * life + 0.19 * wind - 0.17 * snap + 0.77 * fall)
            * ry((0.041 * (t * 1.4).sin() + p.hurt * 0.28) * life)
            * rx(-0.047 - 0.072 * wind + 0.16 * p.hurt * life),
        0.00123,
    );
    d.face(m);
    bob(m, &d);
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        pt.pos[1] = pt.pos[1].max(p.pos.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn greeting_reaches_forward_and_collapses() {
        let mut m = Mesh::default();
        for (distance, budget) in [(1., 90_000), (11., 48_000), (21., 14_000)] {
            for (attack, dead) in [(0., 0.), (0.52, 0.), (0.72, 0.), (0.89, 0.), (0., 1.)] {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        dead,
                        time: 0.8,
                        ..Pose::default()
                    },
                );
                assert!(
                    (1..budget).contains(&m.vertices.len()),
                    "{} vertices at {distance} m",
                    m.vertices.len()
                );
                assert!(m.vertices.iter().all(|pt| pt.pos[1] >= 0.
                    && Vec3::from_array(pt.pos).is_finite()
                    && Vec3::from_array(pt.normal).is_finite()));
                if dead == 1. {
                    assert!(m.vertices.iter().all(|pt| pt.pos[1] < 0.8));
                } else {
                    let gaze = m.vertices.iter().find(|pt| pt.data[0] > 2.).unwrap();
                    assert!((gaze.pos[1] - 1.73).abs() < 0.26);
                    if attack == 0.72 {
                        assert!(gaze.pos[2] < -1.21);
                    } else if attack == 0. {
                        for s in [-1., 1.] {
                            assert!(m.vertices.iter().any(|pt| pt.pos[0] * s > 0.65
                                && pt.pos[2] < -0.74
                                && pt.pos[1] < 0.02));
                        }
                    }
                }
            }
        }
    }
}
