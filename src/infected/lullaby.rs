//! An old hospital mattress on five squealing castors. The patient sleeps
//! through everything. All the buttonholes are keeping watch for her.
use super::lure::cord;
use super::*;

const DOWN: Mat = Mat::cloth(0xd6caba);
const SEAM: Mat = Mat::cloth(0xa3896b);
const WEB: Mat = Mat::cloth(0x6a5547);
const VELVET: Mat = Mat::cloth(0x292029);
const SLEEP: Mat = Mat::skin(0xe2caba);
const LASH: Mat = Mat::skin(0x422c30);
const IRON: Mat = Mat::metal(0x62452d);
const GOLD: Mat = Mat::metal(0xc0985c);

struct Rig {
    lod: usize,
    t: f32,
    life: f32,
    fold: f32,
    release: f32,
    shock: f32,
    breath: f32,
    hurt: f32,
}

type Sample = (Vec3, Vec3, Vec3);
const EMPTY: Sample = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);

fn panel(m: &mut Mesh, [a, b, c, d]: [Sample; 4], mat: Mat) {
    let first = m.vertices.len();
    m.quad(a.0, b.0, c.0, d.0, mat);
    for (pt, (_, norm, tint)) in m.vertices[first..].iter_mut().zip([a, b, c, a, c, d]) {
        pt.normal = norm.to_array();
        pt.rgba = [tint.x as u8, tint.y as u8, tint.z as u8, 255];
    }
}

fn spot(u: f32, h: f32) -> f32 {
    (-u * u - h * h).exp()
}

// One piece of fabric. The sewn eyelids, mouth and fingers sample the same
// cheek displacement so they stay in contact throughout the exhalation.
impl Rig {
    fn cheek(&self, x: f32, y: f32) -> Vec3 {
        let a = x.abs();
        let u = a / 450.;
        let h = y / 290.;
        let edge = u.powi(6) + h.powi(6);
        let tuck = (h * 20. - u * h * 13. + u * 13.).sin() * spot((u - 0.84) / 0.22, h / 0.69);
        let bridge = spot(x / 43., (y - 92.) / 104.);
        let tip = spot(x / 51., (y - 38.) / 42.);
        let wing = spot((a - 51.) / 22., (y - 22.) / 20.);
        let socket = spot((a - 133.) / 92., (y - 98.) / 58.);
        let brow = spot((a - 121.) / 82., (y - 167.) / 44.);
        let lid = spot((a - 131.) / 55., (y - 101.) / 32.);
        let cheek = spot((a - 212.) / 122., (y + 12.) / 94.);
        let chin = spot(a / 147., (y + 188.) / 68.);
        let lip = spot(a / 122., (y + 78.) / 51.);
        let crease = spot((a - 129. + (y + 83.) * 0.38) / 19., (y + 78.) / 49.);
        let pinch = spot((a - 300.) / 110., (y + 125.) / 62.);
        v(
            x * (1. + 0.116 * h + 0.048 * h * h),
            y * (1.04 - 0.35 * u * u) + 6. * u * u,
            -129. + 72. * u * u + 79. * h * h + 84. * edge + 19. * tuck
                - 65. * bridge
                - 75. * tip
                - 45. * wing
                + 43. * socket
                - 18. * brow
                - 43. * lid
                - 34. * cheek
                - 33. * chin
                - (25. + 6. * self.breath) * lip
                + 12. * crease
                + (15. + 16. * self.fold) * pinch,
        )
    }

    fn complexion(&self, x: f32, y: f32) -> Vec3 {
        let a = x.abs();
        let edge = a / 450.;
        let mut tone = v(227., 209., 194.);
        tone = tone.lerp(
            v(107., 73., 72.),
            0.8 * spot((a - 133.) / 90., (y - 103.) / 52.),
        );
        tone = tone.lerp(
            v(197., 137., 121.),
            0.43 * spot((a - 205.) / 105., (y + 24.) / 67.),
        );
        tone = tone.lerp(v(89., 65., 57.), 0.53 * spot(a / 65., (y - 8.) / 18.));
        tone = tone.lerp(
            v(85., 42., 48.),
            0.66 * spot((a - 120.) / 26., (y + 80.) / 24.),
        );
        let scuff = (x * 0.081 + y * 0.135).cos() * (y * 0.099 - x * 0.127).sin();
        tone * (1.
            - 0.27 * edge.powi(4)
            - 0.25 * (y / 290.).powi(4)
            - 0.055 * scuff * edge
            - 0.16 * ease((-y - 74.) / 146.))
    }

    fn pillow(&self, m: &mut Mesh) {
        let cols = [48, 26, 14][self.lod];
        let rows = [38, 20, 10][self.lod];
        let mut prev = [EMPTY; 49];
        for j in 0..=rows {
            let y = 290. * (j as f32 * 2. / rows as f32 - 1.);
            let mut row = prev;
            for (i, pt) in row[..=cols].iter_mut().enumerate() {
                let x = 450. * (i as f32 * 2. / cols as f32 - 1.);
                let across = self.cheek(x + 7., y) - self.cheek(x - 7., y);
                let up = self.cheek(x, y + 7.) - self.cheek(x, y - 7.);
                *pt = (
                    self.cheek(x, y),
                    m.normal(up.cross(across)),
                    self.complexion(x, y),
                );
            }
            if j > 0 {
                for i in 0..cols {
                    panel(m, [prev[i], row[i], row[i + 1], prev[i + 1]], SLEEP);
                }
            }
            prev = row;
        }

        // Gather the corners into a doubled welt around a stuffed back panel.
        for s in [-1., 1.] {
            for vertical in [true, false] {
                let mut path = [(Vec3::ZERO, 7.); 25];
                let n = [24, 13, 6][self.lod];
                for i in 0..=n {
                    let f = i as f32 * 2. / n as f32 - 1.;
                    let p = if vertical {
                        self.cheek(s * 450., f * 290.)
                    } else {
                        self.cheek(f * 450., s * 290.)
                    };
                    path[i].0 = p;
                    if i > 0 {
                        let a = path[i - 1].0;
                        let back = |q: Vec3| q * v(0.79, 0.82, 0.16) + Vec3::Z * 206.;
                        m.quad(a, p, back(p), back(a), Mat::cloth(0xa58f7e));
                        m.tri(back(a), back(p), v(0., 0., 248.), WEB);
                        if self.lod == 0 && i % 2 == 1 {
                            let u = (p - a).normalize_or(Vec3::Y);
                            let pt = p.lerp(a, 0.5) - Vec3::Z * 7.;
                            m.quad(
                                pt + u * 8.,
                                pt - u * 8.,
                                pt - u * 8. + Vec3::Z * 3.,
                                pt + u * 8. + Vec3::Z * 3.,
                                SEAM,
                            );
                        }
                    }
                }
                if self.lod < 2 {
                    cord(m, &path[..=n], [5, 3][self.lod], |_, i| {
                        if i == 0 { SEAM } else { DOWN }
                    });
                }
            }
            self.dream(m, s);
            self.hand(m, s);
        }
        self.mouth(m);
    }

    fn dream(&self, m: &mut Mesh, s: f32) {
        let count = [18, 10, 4][self.lod];
        let mut lashes = [(Vec3::ZERO, 1.); 19];
        let mut lid = lashes;
        let mut fold = lashes;
        let flutter = ((self.t * 18. + s * 0.3).sin()
            * ease(((self.t * 2.6).cos() - 0.87) / 0.13)
            * self.life
            + (s * 0.4 + self.t * 34.).cos() * self.hurt)
            * 4.;
        for i in 0..=count {
            let u = i as f32 * 2. / count as f32 - 1.;
            let x = s * (132. + 79. * u);
            let y = 86. + (4. + flutter) * (1. - u * u) - 5. * u;
            let at = self.cheek(x, y);
            lashes[i] = (at - Vec3::Z * 7., 1.4 + 2.8 * (1. - u * u));
            lid[i] = (self.cheek(x, y + 9.) - Vec3::Z * 4., 3. + 8. * (1. - u * u));
            fold[i] = (
                self.cheek(x, y + 19. + 17. * (1. - u * u)) - Vec3::Z * 3.,
                1. + 0.85 * (1. - u * u),
            );
            if self.lod == 0 && i > 0 {
                let tip = at
                    + v(
                        (6. + 5. * u) * s,
                        -13. - 5. * u.sin(),
                        -17. + 2. * (u * 21.).sin(),
                    );
                m.tri(
                    lashes[i].0 - Vec3::X * 2.,
                    lashes[i].0 + Vec3::X * 2.,
                    tip,
                    LASH,
                );
            }
        }
        if self.lod < 2 {
            cord(m, &lid[..=count], [7, 4][self.lod], |_, _| {
                Mat::skin(0xd2b9ad)
            });
            cord(m, &fold[..=count], 3, |_, _| Mat::skin(0xa9887d));
        }
        cord(m, &lashes[..=count], [5, 4, 3][self.lod], |_, _| LASH);
        let nose = self.cheek(31. * s, 24.) + Vec3::Z * 3.;
        m.oval(
            nose,
            v(16., 11., 12.),
            rz(-0.58 * s),
            [9, 6, 4][self.lod],
            [4, 3, 2][self.lod],
            LASH,
        );
        if self.lod == 0 {
            for j in 0..37 {
                let k = j as f32;
                let x = s * (236. + 114. * (k * 2.4).sin());
                let y = 55. + 86. * (k * 4.7).sin();
                let at = self.cheek(x, y) - Vec3::Z * 4.;
                m.tri(
                    at,
                    at + Vec3::X * (2.4 + 2. * k.cos()),
                    at - Vec3::Y * 3.,
                    SEAM,
                );
            }
        }
    }

    fn mouth(&self, m: &mut Mesh) {
        let n = [22, 12, 5][self.lod];
        let mut line = [(Vec3::ZERO, 1.); 23];
        let opening = 0.6 + 10. * self.release + 1.5 * (1. + self.breath);
        for s in [-1., 1.] {
            for i in 0..=n {
                let u = i as f32 * 2. / n as f32 - 1.;
                let x = 131. * u;
                let taper = (1. - u * u).powi(2);
                let y = -78. - 11. * u * u + 6. * spot((u.abs() - 0.27) / 0.25, 0.);
                let at = self.cheek(x, y) - Vec3::Z * 7.;
                line[i] = (
                    at + Vec3::Y * s * (2. + (10. + opening) * taper),
                    2. + 12. * taper,
                );
                if i > 0 && s > 0. {
                    let delta = |j: usize| Vec3::Y * line[j].1;
                    m.quad(
                        line[i - 1].0,
                        line[i].0,
                        line[i].0 - 3. * delta(i),
                        line[i - 1].0 - 3. * delta(i - 1),
                        LASH,
                    );
                }
            }
            cord(m, &line[..=n], [7, 4, 3][self.lod], |_, _| {
                Mat::skin(if s > 0. { 0xa5746d } else { 0xd4a294 })
            });
        }
    }

    fn hand(&self, m: &mut Mesh, s: f32) {
        let palm = v(310. * s, -229., -45.);
        let skin = Mat::skin(0xc2b4a9);
        let arm = [
            (v(350. * s, -78., 373.), 63.),
            (v(277. * s, -214., 238.), 61.),
            (v(264. * s, -264., 72.), 56.),
            (palm, 58.),
        ];
        cord(m, &arm, [10, 6, 4][self.lod], |j, _| {
            if j == 1 { WEB } else { skin }
        });
        m.oval(
            palm,
            v(89., 84., 55.),
            rz(s * 0.36),
            [11, 7, 5][self.lod],
            [6, 4, 2][self.lod],
            skin,
        );
        for i in 0..5 {
            if self.lod == 2 && i == 4 {
                continue;
            }
            let f = i as f32;
            let twitch = self.life * (self.t * 2.6 + s * 0.8 + f * 1.53).sin();
            let grip = self.fold + 0.14 * twitch - 0.4 * self.release;
            let tx = [223., 266., 316., 365., 410.][i] - (19. + 2. * f) * grip;
            let ty = [-151., -91., -48., -37., -81.][i] + (14. + 3. * f) * grip;
            let at = |x: f32, y: f32, r: f32| self.cheek(x * s, y) - Vec3::Z * r;
            let base = palm + v(s * (f - 2.) * 33., -10., -26.);
            let pip = at(tx + 34., ty - 84., 31.);
            let dip = at(tx + 17., ty - 36., 25.);
            let tip = at(tx, ty, 17.);
            let radius = 23. - (f - 1.8).abs() * 1.9;
            if self.lod == 2 {
                taper(m, base, tip, radius + 4., radius, skin);
                continue;
            }
            let round = (tip - dip).normalize_or(Vec3::Y);
            let path = [
                (base, 22.),
                (base.lerp(pip, 0.47) - Vec3::Z * 15., radius),
                (pip.lerp(base, 0.17) - Vec3::Z * 6., radius + 1.),
                (pip, radius + 2.),
                (pip.lerp(dip, 0.46), radius - 1.),
                (dip, radius),
                (tip, radius - 2.),
                (tip + round * 10., radius * 0.66),
                (tip + round * 15., 0.),
            ];
            cord(m, &path, [9, 5][self.lod], |j, _| {
                if j == 3 { Mat::skin(0xb7a89d) } else { skin }
            });
            if self.lod == 0 {
                let axis = round;
                m.oval(
                    tip - axis * 7. - Vec3::Z * (radius - 5.),
                    v(9., 12., 4.),
                    Quat::from_rotation_arc(Vec3::Y, axis),
                    7,
                    3,
                    DOWN,
                );
                for q in [pip, dip] {
                    let mid = q - Vec3::Z * radius;
                    m.tri(
                        mid + Vec3::X * 13.,
                        mid - Vec3::X * 13.,
                        mid - Vec3::Y * 3.,
                        WEB,
                    );
                }
            }
        }
    }

    // Polar coordinates on the quilting. Each alternating row sits at a
    // minimum of both diagonal seams, drawing stuffing away from the eyes.
    fn ticking(&self, a: f32, b: f32) -> (Vec3, f32) {
        let (sa, ca) = a.sin_cos();
        let (sb, cb) = b.sin_cos();
        let u = 14. * a;
        let w = (b - 0.245) * TAU / 0.60;
        let left = (u + w).cos();
        let right = (u - w).cos();
        let seam = (0.5 + 0.5 * left.max(right)).powi(12);
        let tuft = (0.81 * (0.5 + 0.25 * (left + right)).powi(3) + 0.19 * seam) * ease(cb * 3.);
        let wrinkle = (a * 19. + 2. * (b * 14.).sin()).sin() * 4. + (a * 11. - b * 21.).sin() * 3.;
        let rim = -(4. * a).cos() * 32. - (5. * a).cos() * 17. + (11. * a + 1.).cos() * 9.;
        let shift = (wrinkle - 57. * tuft) * cb
            + (self.breath * 8. + 39. * self.fold - 19. * self.release) * cb * cb;
        let h = 810. + self.breath * 16. - 91. * self.fold + 31. * self.release
            - 290. * (1. - self.life);
        let p = v(
            (834. + shift) * sa * cb,
            (h + shift) * sb + rim * cb.powi(8),
            -(889. + shift) * ca * cb,
        );
        (p, tuft)
    }

    fn mattress(&self, m: &mut Mesh) {
        let n = [168, 84, 32][self.lod];
        let rows = [23, 14, 8][self.lod];
        let mut prev = [EMPTY; 169];
        let mut hem = [(Vec3::ZERO, 12.); 169];
        for j in 0..=rows {
            let b = j as f32 * 1.53 / rows as f32;
            let mut row = prev;
            for i in 0..=n {
                let k = i % n;
                let u = if self.lod == 0 {
                    (k / 2) as f32 + (k % 2) as f32 * 0.085
                } else {
                    k as f32
                };
                let a = (u + 0.065 * (b * 11. + k as f32 * 0.01).sin()) * TAU
                    / [84., 84., 32.][self.lod];
                let (p, tuft) = self.ticking(a, b);
                let normal = (self.ticking(a, b + 0.031).0 - self.ticking(a, b - 0.031).0)
                    .cross(self.ticking(a + 0.026, b).0 - self.ticking(a - 0.026, b).0);
                let stain = 0.032 * (a * 16. + b * 9.).sin() + 0.041 * (a * 9. - b * 23.).sin();
                let old = 0.5 + 0.5 * (a * 12. - b * 16.).cos() * (b * 14. + a * 11.).sin();
                let tint = v(203., 193., 178.)
                    * (1. - 0.67 * tuft - 0.19 * (1. - ease(b * 5.)) + stain)
                    - v(25., 39., 44.) * old.powi(6);
                row[i] = (p, m.normal(normal), tint);
                if j == 0 {
                    hem[i].0 = p;
                }
                if i > 0 && j > 0 {
                    let mut q = [prev[i - 1], row[i - 1], row[i], prev[i]];
                    if self.lod == 0 && i % 2 == 1 {
                        for pt in &mut q {
                            pt.2 *= v(0.45, 0.59, 0.74);
                        }
                    } else if self.lod == 1 && i % 2 == 1 {
                        for pt in &mut q {
                            pt.2 *= v(0.84, 0.89, 0.93);
                        }
                    }
                    panel(m, q, DOWN);
                    if self.lod == 0 && (i * 179 + j * 67) % 11 == 0 {
                        // Broken strands of ticking lift off at the worn spots.
                        let up = normal.normalize_or(Vec3::Y);
                        let side = v(a.cos(), 0., a.sin());
                        let reach = (i * 17 + j * 59) as f32;
                        let mid = p + up * (12. + 7. * reach.cos()) + side * (6. * reach.sin());
                        let tip = mid + up * 3. + side * 11. - Vec3::Y * 9.;
                        m.quad(p - side * 1.7, p + side * 1.7, mid + side, mid - side, SEAM);
                        m.tri(mid - up * 1.6, mid + up * 1.6, tip, DOWN);
                    }
                }
                if i > 0 && j == 0 {
                    let p0 = row[i - 1].0;
                    let inner = |pt: Vec3| pt * v(0.87, 0.48, 0.87) - Vec3::Y * 73.;
                    m.quad(p0, p, inner(p), inner(p0), WEB);
                    m.tri(inner(p), inner(p0), v(0., -123., 0.), VELVET);
                }
                if i > 0 && j == rows {
                    m.tri(row[i - 1].0, p, self.ticking(0., TAU * 0.25).0, DOWN);
                }
            }
            prev = row;
        }
        if self.lod < 2 {
            cord(m, &hem[..=n], [5, 3][self.lod], |_, i| {
                if i % 3 == 1 { SEAM } else { DOWN }
            });
        }
        for j in 0..5 {
            let slots = [14, 14, 14, 9, 3][j];
            let b = 0.245 + 0.30 * j as f32;
            for i in 0..slots {
                let a = TAU * (i as f32 + 0.5 * (j % 2) as f32) / slots as f32;
                if j < 2 && a.cos() > 0.84 {
                    continue;
                }
                let seed = (j * 14 + i) as f32;
                let (sa, ca) = a.sin_cos();
                let (sb, cb) = b.sin_cos();
                let n = v(sa * cb, sb, -ca * cb);
                let at = self.ticking(a, b).0;
                m.push(
                    at + n * ([20., 18., 13., 3., 1.][j] + [0., 5., 10.][self.lod]),
                    ry(-a) * rx(b) * rz(0.069 * (seed * 4.8).cos()),
                    1. - 0.035 * j as f32,
                );
                self.eye(m, seed, a);
                m.pop();
            }
        }
    }

    fn eye(&self, m: &mut Mesh, seed: f32, a: f32) {
        let t = self.t;
        let blink = ease(((t * 1.67 + seed * 0.24 + 2. * a).cos() - 0.982) * 64.);
        let open = (0.06
            + self.life
                * (0.94
                    - 0.93 * blink * (1. - self.fold)
                    - 0.83 * self.release
                    - 0.57 * self.hurt))
            .max(0.06);
        let glance = 9. * ((t * 1.9 + 0.57 * seed).sin() * 5.).tanh() - 11. * a.sin();
        let height = (31. + self.fold * 8.) * open;
        let n = [12, 8, 6][self.lod];
        let glow = self.shock + self.fold * 0.5;
        let pupil = Mat::eye(0x100a12, 0.04);
        let iris = Mat::eye(0x965a32, 0.11 + glow * 1.3);
        let sclera = Mat::eye(0xd9b9a0, 0.07 + self.fold * 0.42);
        let mut prev = [Vec3::ZERO; 7];
        let mut previous_normal = Vec3::NEG_Z;
        for i in 0..=n {
            let (s, c) = (TAU * (i % n) as f32 / n as f32).sin_cos();
            let h = s * s.abs().sqrt();
            let normal = m.normal(v(0.17 * c, 0.31 * s, -1.));
            let look = glance * open;
            let border = v(66. * c, h * height, -12. + 9. * c * c);
            let row = [
                v(look + 15. * c, 15. * open * s, -28.),
                v(look + 26. * c, 25. * open * s, -23.),
                border,
                border + v(5. * c, 5. * s, -2.),
                border + v(11. * c, 15. * s, -9.),
                border + v(26. * c, 35. * s, -3.),
                border + v(51. * c, 56. * s, 26.),
            ];
            if i > 0 {
                let center = v(look, 0., -31.);
                if self.lod == 2 {
                    m.tri(v(0., 0., -17.), prev[3], row[3], LASH);
                    m.tri(center, prev[1], row[1], iris);
                } else {
                    m.tri(center, prev[0], row[0], pupil);
                    m.quad(prev[0], row[0], row[1], prev[1], iris);
                    m.quad(prev[1], row[1], row[2], prev[2], sclera);
                    if self.lod == 0 {
                        let mat = [
                            LASH,
                            Mat::skin(if i <= n / 2 { 0x846054 } else { 0xac7564 }),
                            SEAM,
                            Mat::cloth(0xbaab98),
                        ];
                        for j in 2..6 {
                            let first = m.vertices.len();
                            m.quad(prev[j], row[j], row[j + 1], prev[j + 1], mat[j - 2]);
                            for (pt, dir) in m.vertices[first..].iter_mut().zip([
                                previous_normal,
                                normal,
                                normal,
                                previous_normal,
                                normal,
                                previous_normal,
                            ]) {
                                let flat = Vec3::from_array(pt.normal);
                                let w = if flat.dot(dir) < 0. { -0.26 } else { 0.26 };
                                pt.normal = (dir + flat * w).normalize_or(dir).to_array();
                            }
                        }
                    } else {
                        m.quad(prev[2], row[2], row[5], prev[5], WEB);
                    }
                }
            }
            prev = row;
            previous_normal = normal;
        }
        let at = v(open * (glance + 7.), 8. * open, -32.);
        let glint = Mat::eye(0xd9fbff, (1.63 + 2. * glow) * self.life);
        let dx = Vec3::X * 6.;
        let dy = Vec3::Y * (6. * open);
        m.quad(at - dx, at + dy, at + dx, at - dy, glint);
        if self.lod == 0 {
            m.tri(
                at + dx + dy * 1.3,
                at + dx * 1.8 + dy * 1.5,
                at + dx * 1.4 + dy * 2.,
                glint,
            );
            for s in [-1., 1.] {
                let start = v(s * 68., -2., -6.);
                let end = v(s * 127., -77., 32.);
                m.tri(start, start + Vec3::Y * 4., end, WEB);
                m.tri(start, start - Vec3::Y * 3., v(s * 113., 67., 34.), WEB);
            }
        }
    }
}

fn springs(m: &mut Mesh, r: &Rig, gait: f32) {
    let count = [24, 21, 13][r.lod];
    for i in 0..count {
        let a = TAU * (i as f32 + 0.5) / count as f32;
        let seed = i as f32 * 5.53;
        let root = r.ticking(a, 0.).0;
        let hook = root * v(0.88, 0.47, 0.88) - Vec3::Y * 45.;
        let length = (159. + 47. * seed.cos())
            * (0.32 + 0.68 * r.life - 0.53 * r.fold + 0.28 * r.release)
            + r.life * (9. + 9. * (r.t * 5. + seed).sin());
        let sway = r.life
            * v(
                17. * (r.t * 2. + seed).sin(),
                0.,
                (14. + 42. * gait) * (r.t * 2.7 + a).sin() + 45. * gait,
            )
            + Vec3::X * (r.shock * 53. * seed.cos());
        let point = |u: f32| {
            let (s, c) = (u * TAU * 3.37 + seed).sin_cos();
            let radius = (40. + seed.sin() * 10.) * (1. - 0.15 * u);
            hook + v(c * radius, -length * u, s * radius) + sway * u * u
        };
        let n = [27, 19, 9][r.lod];
        let mut path = [(Vec3::ZERO, 5.55); 28];
        for (j, pt) in path[..=n].iter_mut().enumerate() {
            pt.0 = point(j as f32 / n as f32);
        }
        if r.lod == 0 {
            cord(m, &path[..=n], 3, |j, k| {
                if k == 1 || (j + 2) % 7 == 0 {
                    GOLD
                } else {
                    IRON
                }
            });
        } else {
            for j in 1..=n {
                let d = Vec3::Y * 6.;
                let p = path[j - 1].0;
                let q = path[j].0;
                m.quad(
                    p + d,
                    q + d,
                    q - d,
                    p - d,
                    if j % 3 == 0 { IRON } else { GOLD },
                );
            }
        }
        if r.lod == 2 {
            continue;
        }
        // Some of the binding has torn free. The longer threads lag behind
        // the coil whenever the mattress bounces.
        for k in 0..[4, 2][r.lod] {
            let phase = seed + k as f32;
            let mut p = root + Vec3::X * (29. * phase.cos());
            let end = p
                + sway * 1.3
                + v(
                    13. * phase.cos(),
                    -length * (1.3 + 0.52 * phase.sin()),
                    22. * phase.sin(),
                );
            let mut width = 3.2 + 2.8 * phase.cos();
            for j in 1..=4 {
                let u = j as f32 * 0.25;
                let q = p.lerp(end, 1. / (5. - j as f32))
                    + v(
                        8. * (phase + u * 6.).cos(),
                        0.,
                        4. * r.life * (r.t * 4. - u * 7.).sin(),
                    );
                let axis = v(a.cos(), 0., a.sin());
                m.quad(
                    p - width * axis,
                    p + width * axis,
                    q + width * 0.6 * axis,
                    q - width * 0.6 * axis,
                    if k == 0 { SEAM } else { WEB },
                );
                width *= 0.63;
                p = q;
            }
        }
    }
}

fn castor(m: &mut Mesh, r: &Rig, axle: Vec3, angle: f32, roll: f32) {
    let n = [11, 7, 5][r.lod];
    let first = m.vertices.len();
    m.push(axle, ry(angle), 1.);
    let hub = v(0., 55., 19.);
    let x = Vec3::X;
    m.tube(
        hub - x * 23.,
        hub + x * 23.,
        55.,
        55.,
        n,
        Mat::metal(0x352722),
    );
    if r.lod == 2 {
        m.tube(hub, Vec3::Y * 162., 17., 33., 4, IRON);
    } else {
        for s in [-1., 1.] {
            let axle = hub + x * 24. * s;
            let rim = hub + x * 30. * s;
            m.tube(axle - x * 3. * s, rim, 49., 45., n, GOLD);
            m.tube(rim, rim + x * 3. * s, 39., 35., n, IRON);
            m.tube(rim + x * 6. * s, v(28. * s, 127., -5.), 15., 19., 6, IRON);
            m.tube(rim, rim + x * 25. * s, 15., 10., 6, GOLD);
            if r.lod == 0 {
                for i in 0..3 {
                    let a = roll + i as f32 * TAU / 3.;
                    let pt = rim + v(4. * s, 26. * a.cos(), 26. * a.sin());
                    m.tri(
                        pt + Vec3::Y * 5.,
                        pt + Vec3::Z * 5.,
                        pt - Vec3::Y * 5.,
                        GOLD,
                    );
                }
            }
        }
        let y = Vec3::Y;
        m.tube(y * 116., y * 133., 45., 46., n, GOLD);
        m.tube(y * 133., y * 177., 41., 29., n, IRON);
        m.tube(y * 164., y * 182., 36., 40., n, GOLD);
    }
    m.pop();
    for pt in &mut m.vertices[first..] {
        pt.normal = Vec3::from_array(pt.normal).normalize_or(Vec3::Y).to_array();
    }
}

fn leg(m: &mut Mesh, r: &Rig, p: &Pose, center: Vec3, tilt: Quat, i: usize, gait: f32) {
    let a = [0.925, 2.52, TAU * 0.5, -2.52, -0.925][i];
    let (s, c) = a.sin_cos();
    let out = v(s, 0., -c);
    let right = v(c, 0., s);
    let fall = 1. - r.life;
    let root = center + tilt * (r.ticking(a, 0.).0 * v(0.96, 1., 0.96) - Vec3::Y * 42.);
    let crawl = 0.18 * (p.stride * 2. + a).cos() * gait;
    let pad = out * (1125. + 412. * fall + 45. * r.fold) + Vec3::Z * 118.;
    let axle = pad + right * (26. * crawl);
    let angle = 0.47 * s + 0.21 * (r.t * 2.8 + a).sin() * r.life + crawl - 1.05 * fall * c;
    castor(
        m,
        r,
        axle,
        angle,
        p.stride * (p.span.max(1.) * 1000. / (TAU * 55.)).round(),
    );
    let foot = axle + Vec3::Y * 164.;
    let knee = root.lerp(foot, 0.44)
        + out * (133. + 148. * r.fold + 55. * fall - 34. * r.release)
        + right * ((19. * (r.t * 2.91 + a).cos() + crawl * 198.) * r.life + 99. * fall)
        + Vec3::Y * (40. + fall * 48.);
    let path = [
        (root - out * 128. + Vec3::Y * 50., 92.),
        (root, 80.),
        (root.lerp(knee, 0.44), 57.),
        (root.lerp(knee, 0.87), 52.),
        (knee, 67.),
        (knee.lerp(foot, 0.17), 51.),
        (knee.lerp(foot, 0.62), 41.),
        (knee.lerp(foot, 0.88), 50.),
        (foot, 36.),
    ];
    if r.lod == 2 {
        taper(m, root, knee, 78., 56., VELVET);
        taper(m, knee, foot, 56., 40., VELVET);
        return;
    }
    cord(m, &path, [10, 6][r.lod], |j, k| {
        if k % 4 == 1 {
            Mat::flesh(0x56323a)
        } else if j == 4 {
            Mat::skin(0x381f25)
        } else {
            VELVET
        }
    });
    // Untwisted horsehair around a darker sinew core.
    for k in 0..[17, 7][r.lod] {
        let seed = k as f32 * 2.4 + a;
        let mut last = Vec3::ZERO;
        let mut along = Vec3::ZERO;
        for j in 1..=8 {
            let u = j as f32;
            let (p, radius) = path[j];
            let axis = (path[(j + 1).min(8)].0 - path[j - 1].0).normalize_or(Vec3::NEG_Y);
            let x = axis.cross(right).normalize_or(out);
            let y = x.cross(axis);
            let phase = seed + 0.36 * u + 0.22 * (u * 2.5 + seed).cos();
            let offset = x * phase.cos() + y * phase.sin();
            let w = offset.cross(axis) * (5.1 + 2. * seed.sin());
            let pt = p + offset * (radius * 1.045 + 4. * (seed * 2. + u).cos());
            let tint = if k % 5 == 0 {
                Mat::cloth(0x774d49)
            } else if k % 2 == 0 {
                VELVET
            } else {
                Mat::cloth(0x493039)
            };
            if j > 1 {
                m.quad(last - along, last + along, pt + w, pt - w, tint);
                if r.lod == 0 && (j + k) % 3 == 1 {
                    let loose = pt.lerp(last, 0.37)
                        + offset * 18.
                        + v(8. * r.life * (r.t * 4. + seed).sin(), -65., 20. * gait);
                    m.tri(last - along, last + along, loose, tint);
                }
            }
            last = pt;
            along = w;
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let fall = ease(p.dead);
    let life = 1. - fall;
    let t = afterlife::time(p) + (p.id % 157) as f32 * 2.413;
    let a = p.attack;
    let impact = ease((a - 0.67) / 0.085);
    let r = Rig {
        lod: if p.distance > 22. {
            2
        } else if p.distance > 8.5 {
            1
        } else {
            0
        },
        life,
        t,
        fold: (0.76 * ease(a / 0.58) + 0.24 * ease((a - 0.56) / 0.12)) * (1. - impact) * life,
        release: impact * (1. - ease((a - 0.75) / 0.25)) * life,
        shock: ease((a - 0.59) / 0.11) * (1. - ease((a - 0.71) / 0.16)) * life,
        breath: (t * 2.31).sin() * life,
        hurt: p.hurt * life,
    };
    let gait = p.speed.clamp(0., 1.) * life;
    let recoil = (a * TAU * 4. - TAU * 3.).cos() * r.release;
    let center = v(
        13. * gait * p.stride.sin() + 88. * fall,
        850. + 13. * r.breath + 13. * gait * (p.stride * 2.).cos() - 289. * r.fold + 127. * recoil
            - 563. * fall,
        120. + 48. * r.hurt + 31. * r.fold - 44. * r.release,
    );
    let tilt = rz(
        0.026 * (t * 1.73).sin() * life + 0.033 * gait * p.stride.sin() + 0.079 * r.hurt
            - 0.11 * fall,
    ) * rx(0.038 * r.breath + 0.084 * r.hurt + 0.052 * r.fold
        - 0.047 * r.release
        - 0.073 * fall);
    // All dimensions above are millimetres.
    m.push(p.pos, ry(-p.yaw), 0.001);
    for i in 0..5 {
        leg(m, &r, p, center, tilt, i, gait);
    }
    m.push(center, tilt, 1.);
    let start = m.vertices.len();
    r.mattress(m);
    m.push(Vec3::ZERO, Quat::IDENTITY, 1000.);
    m.head_surface(start);
    m.pop();
    springs(m, &r, gait);
    let cant = rz(0.045 * life * (t * 1.36).sin() - 0.129 * r.hurt + 0.15 * fall)
        * rx(0.04 * r.breath + 0.189 * r.fold - 0.134 * r.release - 0.15 * fall);
    m.push(
        v(
            0.,
            190. + 9. * r.breath + 54. * r.fold - 33. * recoil,
            -865. - 28. * r.fold + 42. * r.hurt,
        ),
        cant,
        1.,
    );
    let start = m.vertices.len();
    r.pillow(m);
    m.push(Vec3::ZERO, Quat::IDENTITY, 1000.);
    m.head_surface(start);
    m.pop();
    m.pop();
    m.pop();
    m.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_castors_stay_planted_as_the_bed_rebounds() {
        let mut m = Mesh::default();
        for (distance, limit) in [(3., 38_000), (13., 15_000), (28., 4_000)] {
            let mut sample = |attack, dead| {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        dead,
                        time: 0.6,
                        id: 7,
                        speed: 0.8,
                        stride: 2.3,
                        span: 1.8,
                        ..Pose::default()
                    },
                );
                assert!(m.vertices.len() < limit * 3);
                let mut contacts = Vec::<Vec3>::new();
                let mut top = 0f32;
                for pt in &m.vertices {
                    let xyz = Vec3::from_array(pt.pos);
                    assert!(xyz.is_finite() && xyz.y >= -0.001);
                    assert!(Vec3::from_array(pt.normal).is_normalized());
                    top = top.max(xyz.y);
                    if xyz.y < 0.004 && contacts.iter().all(|p| xyz.distance_squared(*p) > 0.04) {
                        contacts.push(xyz);
                    }
                }
                assert_eq!(contacts.len(), 5);
                top
            };
            let idle = sample(0., 0.);
            let loaded = sample(0.66, 0.);
            let rebound = sample(0.75, 0.);
            assert!(idle - loaded > 0.29 && rebound - idle > 0.1);
            assert_eq!(idle, sample(1., 0.));
            assert!(sample(0., 1.) < 0.92);
        }
    }
}
