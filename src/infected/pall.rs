//! A false face pressed through the linen. The real one lies on its side at the hem.
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const LINEN: Mat = Mat::cloth(0xc3b6aa);
const THREAD: Mat = Mat::cloth(0x365578);
const HAND: Mat = Mat::flesh(0xa57e77);
const LIP: Mat = Mat::flesh(0x793442);

// Shared with Skim. Sample positions first so the normals follow the sculpt
// through blinking, grimacing and the moving pleats of the shroud.
pub(super) fn surface(
    m: &mut Mesh,
    nx: usize,
    ny: usize,
    mat: Mat,
    sample: impl Fn(f32, f32) -> (Vec3, f32),
) {
    let mut points = Vec::with_capacity((nx + 1) * (ny + 1));
    for j in 0..=ny {
        for i in 0..=nx {
            points.push(sample(i as f32 / nx as f32, j as f32 / ny as f32));
        }
    }
    let mut normals = Vec::with_capacity(points.len());
    let stride = nx + 1;
    for j in 0..=ny {
        for i in 0..=nx {
            let k = j * stride + i;
            let dx = points[k + usize::from(i < nx)].0 - points[k - usize::from(i > 0)].0;
            let dy = points[k + stride * usize::from(j < ny)].0
                - points[k - stride * usize::from(j > 0)].0;
            normals.push(m.normal(dy.cross(dx)).to_array());
        }
    }
    for j in 0..ny {
        for i in 0..nx {
            let a = j * stride + i;
            let (b, c, d) = (a + stride, a + stride + 1, a + 1);
            let start = m.vertices.len();
            m.quad(points[a].0, points[b].0, points[c].0, points[d].0, mat);
            for (pt, k) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, d]) {
                pt.normal = normals[k];
                for ch in &mut pt.rgba[..3] {
                    *ch = (*ch as f32 * points[k].1) as u8;
                }
                pt.data[2] = (k % stride) as f32 / nx as f32;
                pt.data[3] = (k / stride) as f32 / ny as f32;
            }
        }
    }
}

// Continuous forearm and finger surfaces, with the frame transported
// over each joint. Matching seam normals keep the tendons round in profile.
pub(super) fn limb(m: &mut Mesh, nodes: &[(Vec3, f32)], n: usize, skin: Mat) {
    let mut x = (nodes[1].0 - nodes[0].0)
        .normalize_or(Y)
        .any_orthogonal_vector();
    let mut prev = [(Vec3::ZERO, [0.; 3]); 14];
    for (j, &(p, r)) in nodes.iter().enumerate() {
        let (a, ra) = nodes[j.saturating_sub(1)];
        let (b, rb) = nodes[(j + 1).min(nodes.len() - 1)];
        let axis = (b - a).normalize_or(Y);
        let y = axis.cross(x).normalize_or(axis.any_orthogonal_vector());
        x = y.cross(axis);
        let mut row = prev;
        for (i, point) in row[..n].iter_mut().enumerate() {
            let (a1, b1) = (i as f32 * TAU / n as f32).sin_cos();
            let normal = x * a1 + y * b1;
            *point = (
                p + normal * r,
                m.normal(normal + axis * (ra - rb) / a.distance(b).max(0.001))
                    .to_array(),
            );
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let [(a, na), (b, nb), (c, nc), (d, nd)] = [prev[i], row[i], row[k], prev[k]];
                let start = m.vertices.len();
                m.quad(a, b, c, d, skin);
                for (pt, normal) in m.vertices[start..].iter_mut().zip([na, nb, nc, na, nc, nd]) {
                    pt.normal = normal;
                }
            }
        }
        prev = row;
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Visage {
    Veil,
    Hidden,
    Ray,
}
pub(super) struct Face {
    pub kind: Visage,
    pub near: bool,
    pub far: bool,
    pub t: f32,
    pub life: f32,
    pub open: f32,
    pub wind: f32,
}
fn bump(x: f32, y: f32) -> f32 {
    (-(x * x + y * y)).exp()
}

impl Face {
    // Radius of cheekbones, height above chin, and facial depth.
    fn size(&self) -> Vec3 {
        match self.kind {
            Visage::Ray => v(0.80, 0.30, 0.32),
            Visage::Hidden => v(0.251, 0.359, 0.21),
            Visage::Veil => v(0.289, 0.392, 0.242),
        }
    }
    fn skin(&self) -> Mat {
        match self.kind {
            Visage::Ray => Mat::flesh(0xc49586),
            Visage::Hidden => Mat::flesh(0xb78b83),
            Visage::Veil => LINEN,
        }
    }
    fn base(&self, x: f32, y: f32) -> Vec3 {
        let ray = self.kind == Visage::Ray;
        let z = (1. - x * x - 0.91 * y * y).max(0.).sqrt();
        let jaw = if ray { 1. } else { 1. - 0.16 * (-y).max(0.) };
        v(x * jaw, y, -z.sqrt()) * self.size()
    }
    fn sculpt(&self, x: f32, y: f32) -> (Vec3, f32) {
        let mut pt = self.base(x, y);
        let ray = self.kind == Visage::Ray;
        let eye = if ray { 0.478 } else { 0.412 };
        let r = x.abs();
        let socket = bump((r - eye) * 3.5, (y - 0.132) * 4.7);
        let brow = bump(
            (r - eye) * 2.7,
            (y - 0.393 - (r - eye) * if ray { 0.78 } else { 0.13 }) * 7.5,
        );
        let cheek = bump((r - 0.61) * 3.3, (y + 0.114) * 6.);
        let bridge = bump(r * if ray { 11. } else { 6. }, (y - 0.034) * 2.9);
        let nostril = bump(
            (r - if ray { 0.094 } else { 0.146 }) * if ray { 28. } else { 13. },
            (y + 0.165) * 13.,
        );
        let nose = bump(r * if ray { 14. } else { 7.2 }, (y + 0.144) * 8.6);
        let chin = bump(r * 2.4, (y + 0.742) * 6.);
        let fold = bump((r - 0.24 + 0.63 * (y + 0.251)) * 38., (y + 0.36) * 6.);
        let cloth = if self.kind == Visage::Veil {
            (x * 62. + y * 2.7).sin() * 0.005 * r
        } else {
            0.
        };
        pt.z += 0.025 * socket
            - 0.043 * brow
            - 0.022 * cheek
            - 0.064 * bridge
            - 0.061 * nose
            - 0.054 * nostril
            - 0.036 * chin
            + 0.009 * fold
            + cloth;
        // Roll the perimeter into the skull behind the facial plane.
        let side = ease((1. - x * x - y * y) * 9.);
        pt.z = pt.z * side + 0.019 * (1. - side);
        pt.x *= 0.941 + 0.059 * side;
        pt.y *= 0.984 + 0.016 * side;
        (
            pt,
            1. - 0.55 * socket + 0.06 * brow - 0.27 * fold - 0.15 * r * r + cloth * 23.,
        )
    }
    pub(super) fn draw(&self, m: &mut Mesh) {
        let ray = self.kind == Visage::Ray;
        let n = if self.near {
            42
        } else if self.far {
            16
        } else {
            27
        };
        surface(m, n, n * 2 / 3, self.skin(), |u, t| {
            let y = (t * 2. - 1.) * 0.999;
            let x = (u * 2. - 1.) * (1. - y * y).sqrt();
            self.sculpt(x, y)
        });
        let size = self.size();
        m.ball(
            Z * 0.012,
            size * v(0.954, 0.994, 0.86),
            n / 2,
            n / 4,
            self.skin(),
        );
        let nose = self.base(0., -0.164) - Z * 0.048;
        let nostril = if ray { 0.082 } else { 0.045 };
        m.oval(
            nose + Y * 0.018,
            v(nostril * 0.76, 0.044, 0.052),
            rx(0.55),
            n / 3,
            n / 5,
            self.skin(),
        );
        for s in [-1., 1.] {
            let wing = nose + X * s * nostril;
            m.ball(
                wing,
                v(nostril * 0.59, 0.029, 0.035),
                n / 3,
                n / 6,
                self.skin(),
            );
            m.oval(
                wing - v(s * nostril * 0.18, 0.014, 0.033),
                v(nostril * 0.42, 0.011, 0.008),
                rz(s * 0.16),
                n / 3,
                4,
                c(if self.kind == Visage::Veil {
                    0x726663
                } else {
                    0x33131d
                }),
            );
            self.eye(m, s);
        }
        self.mouth(m);
    }
    fn eye(&self, m: &mut Mesh, s: f32) {
        let ray = self.kind == Visage::Ray;
        let mask = self.kind == Visage::Veil;
        let (x, w, h) = if ray {
            (0.472, 0.243, 0.296)
        } else {
            (0.409, 0.273, 0.157)
        };
        let n = if self.near {
            20
        } else if self.far {
            7
        } else {
            14
        };
        let blink = if mask {
            0.
        } else {
            self.life.powi(2)
                * (1.
                    - 0.08 * self.wind
                    - 0.84 * ease(((self.t * 3.1 + s * 0.05 + 1.24).cos() - 0.981) * 54.))
        };
        let orbit = |u: f32, t: f32| {
            let f = 1. - u * u;
            let y = 0.148
                + u * if ray { 0.116 } else { 0.012 }
                + if mask {
                    -0.051 * f
                } else {
                    // The canthus ends in a small tear duct covered by the
                    // lid. Keep that width when blinking so its vertices
                    // never collapse into a single point at u = ±1.
                    (0.0064 + 0.9936 * f).sqrt()
                        * t
                        * h
                        * blink
                        * (if ray && t > 0. { 0.682 + 0.285 * u } else { 1. })
                };
            let mut p = self.base(s * (x + w * u), y);
            p.z -= if mask {
                -0.007 + 0.016 * f
            } else {
                0.006 + 0.048 * f * (1. - 0.45 * t * t)
            };
            p
        };
        if blink > 0.06 {
            surface(m, n, n / 2, Mat::eye(0xffddc8, 0.15 * self.life), |u, t| {
                let p = orbit(u * 2. - 1., t * 2. - 1.);
                (p, 1. - 0.57 * (u * 2. - 1.).powi(4) - 0.21 * t * t)
            });
            let gaze = 0.081 * (self.t * 2.82).sin();
            let center = orbit(s * gaze, 0.) - Z * 0.004;
            let r = if ray { 0.068 } else { 0.034 };
            let scale = v(r, r * blink, 0.015);
            m.push(center, ry(-s * if ray { 0.149 } else { 0.208 }), 1.);
            m.ball(Vec3::ZERO, scale * 1.10, n, 5, c(0x25101a));
            m.ball(
                -Z * 0.004,
                scale,
                n,
                6,
                Mat::eye(
                    if ray { 0xbc8f58 } else { 0x649ba1 },
                    0.37 + 2.7 * self.wind,
                ),
            );
            m.ball(-Z * 0.011, scale * 0.68, n, 5, c(0x050315));
            m.ball(
                v(-0.24 * r, 0.24 * r * blink, -0.022),
                Vec3::splat(0.15 * r),
                8,
                4,
                Mat::eye(0xffeca3, 2.7),
            );
            if self.near {
                m.ball(
                    v(0.33 * r, -0.29 * r * blink, -0.021),
                    Vec3::splat(0.08 * r),
                    6,
                    3,
                    glow(0xf3ffff, 1.4),
                );
                // Uneven fibres radiate from the pupil. Keep their widths
                // tangential as the iris contracts behind the lids.
                for i in 0..45 {
                    let f = i as f32;
                    let (a, b) = (f * 2.39996).sin_cos();
                    let spoke = v(a, b * blink, 0.) * r;
                    let tangent = v(b, -a * blink, 0.) * r;
                    let start = spoke * (0.62 + 0.047 * (f * 5.17).sin()) - Z * 0.018;
                    let end = spoke * (0.918 + 0.066 * (f * 4.35).cos()) - Z * 0.012;
                    let mid = start.lerp(end, 0.4) - Z * 0.002;
                    let width = tangent * (0.023 + 0.013 * (f * 7.04).cos());
                    let color = match (ray, i % 3) {
                        (true, 0) => Mat::eye(0xf1c97b, 0.62 + self.wind),
                        (true, _) => c(0x704431),
                        (false, 0) => Mat::eye(0xc3f0ee, 0.49 + self.wind),
                        (false, _) => c(0x224757),
                    };
                    m.quad(start, mid + width, end, mid - width, color);
                }
            }
            m.pop();
        }
        if !mask && self.near && blink > 0.61 {
            for i in 0..8 {
                let f = i as f32;
                let k = if i % 2 == 0 { 1. } else { -1. };
                let t = (f * 2.36 + 0.51).sin() * 0.77;
                let a = orbit(k * 0.914, t) - Z * 0.003;
                let b = orbit(k * 0.753, t * 0.74) - Z * 0.003;
                let tip = orbit(k * 0.563, t * 0.84) - Z * 0.003;
                let vein = Mat::skin(if ray { 0x9b5652 } else { 0x9d515f });
                let r = if ray { 0.0014 } else { 0.00081 };
                taper(m, a, b, 1.27 * r, r, vein);
                taper(m, b, tip, r, 0., vein);
                m.tri(b + Y * r, b - Y * r, tip + Y * 6. * r, vein);
            }
        }
        let edge = if mask { Mat::cloth(0x685b57) } else { LIP };
        for lid in [-1., 1.] {
            let mut prev = orbit(-1., lid);
            for i in 1..=n {
                let u = i as f32 * 2. / n as f32 - 1.;
                let next = orbit(u, lid);
                let r = if ray { 0.016 } else { 0.008 };
                taper(m, prev, next, r, r, edge);
                prev = next;
            }
            if mask && lid < 0. || self.far {
                continue;
            }
            // Skin rolls from the reddened eyelid into the cheek and brow.
            let fold = |q: f32, t: f32| {
                let u = q * 2. - 1.;
                let a = orbit(u, lid);
                let upper = lid > 0.;
                let furrow = if ray && upper { 0.25 } else { 0. };
                let b = self
                    .sculpt(
                        s * ((x + w * u) * 1.21 - 0.108 - furrow * (1. - q) * 0.59),
                        a.y / self.size().y + lid * if upper { 0.451 } else { 0.25 },
                    )
                    .0;
                let f = (1. - u * u).sqrt();
                let pad = if mask {
                    0.012
                } else if ray && upper {
                    0.068
                } else {
                    0.026
                };
                let ridge = (t * std::f32::consts::PI).sin() * f;
                let mut p = a.lerp(b + Z * 0.024, t) - Z * (ridge * pad + 0.008);
                p.y += lid * 0.011;
                p.z += 0.022 * (1. - f) * t;
                if ray && upper {
                    p.y -= 0.051 * ridge * (1. - q);
                }
                (
                    p,
                    0.64 + 0.34 * t + 0.13 * ridge - 0.16 * (t * 15.5).cos() * ridge,
                )
            };
            surface(m, n, if self.near { 8 } else { 4 }, self.skin(), fold);
            if self.near && !mask {
                // A thin wet line sits just inside each lower eyelid.
                if lid < 0. && blink > 0.38 {
                    for i in 0..n {
                        let u = 2. * i as f32 / n as f32 - 1.;
                        let v = u + 2. / n as f32;
                        let at = |q: f32| {
                            orbit(q, lid) + Y * if ray { 0.012 } else { 0.006 }
                                - Z * if ray { 0.015 } else { 0.008 }
                        };
                        let a = at(u);
                        let b = at(v);
                        let w = Y * if ray { 0.0026 } else { 0.0015 };
                        m.quad(
                            a,
                            b,
                            b + w * (1. - 0.92 * v * v),
                            a + w * (1. - 0.92 * u * u),
                            Mat::eye(0xeab5ae, 0.32 * self.life),
                        );
                    }
                }
                for i in 0..3 {
                    let root = orbit(0.71 + 0.076 * i as f32, lid);
                    let b = root + v(s * 0.035, lid * 0.013, 0.009);
                    let tip = b + v(s * 0.042, lid * 0.009, 0.043);
                    m.tri(root, b + Y * 0.003, tip, Mat::flesh(0x84434a));
                }
            }
        }
    }
    fn mouth(&self, m: &mut Mesh) {
        let mask = self.kind == Visage::Veil;
        let ray = self.kind == Visage::Ray;
        let n = if self.far {
            10
        } else if ray {
            44
        } else {
            20
        };
        let w = if ray {
            0.931
        } else if mask {
            0.27
        } else {
            0.509
        };
        let gap = if mask {
            0.012
        } else {
            0.089 + 0.115 * self.open
        };
        let lip = |u: f32, t: f32| {
            let f = 1. - u * u;
            let cupid = if !ray && t > 0. {
                0.028 * (u.abs() * 6.).sin()
            } else {
                0.
            };
            let mut p = self.base(
                w * u,
                -0.522
                    + u * u
                        * if mask {
                            0.
                        } else if ray {
                            0.316
                        } else {
                            0.132
                        },
            );
            p.y += self.size().y * (t * gap * (0.25 + 0.75 * f) + cupid);
            p.z -= 0.03 + 0.019 * f;
            p
        };
        surface(m, n, 2, c(0x1e0713), |u, t| {
            (lip(2. * u - 1., t * 2. - 1.), 1.)
        });
        for s in [-1., 1.] {
            let mut a = lip(-1., s);
            for i in 0..n {
                let u = 2. * i as f32 / n as f32 - 1.;
                let next = lip(u + 2. / n as f32, s);
                let r = if mask { 0.012 } else { 0.018 - 0.01 * u * u };
                taper(
                    m,
                    a,
                    next,
                    r,
                    r,
                    if mask { Mat::cloth(0x98837c) } else { LIP },
                );
                if !mask && (!ray || i != n / 2 || s > 0.) {
                    let ofs = -Z * (0.008 + 0.003 * (i as f32 * 3.1).cos());
                    let p = a.lerp(next, 0.03) + ofs;
                    let q = a.lerp(next, 0.939) + ofs;
                    let len = (0.025 - 0.011 * u * u) * (1. + 0.19 * (i as f32 * 8.84 + s).sin());
                    let tip = v(-0.004 * u, -s * len, -0.003);
                    let ivory = Mat::eye(
                        if i % 4 == 0 { 0xcaac80 } else { 0xeed8ae },
                        0.16 * self.life,
                    );
                    if self.near {
                        // Roll each incisor out of the gum. The cutting edge is
                        // chipped off centre, so adjacent teeth do not tile.
                        let f = i as f32 * 5.71 + 0.3 * s;
                        let crown = |t: f32, inset: f32, depth: f32| {
                            let at = |k: f32| p.lerp(q, k) + tip * t - Z * depth;
                            let bevel = Z * 0.004 - Y * s * 0.0017 * t;
                            [
                                at(inset),
                                at(inset + 0.173) - bevel,
                                at(0.809 - inset) - bevel,
                                at(1. - inset),
                            ]
                        };
                        let root = crown(0., 0.089, 0.001);
                        let shoulder = crown(0.57, 0.012, 0.004);
                        let mut edge = crown(0.924, 0.033 + 0.027 * f.sin(), 0.003);
                        edge[1] -= Y * s * 0.0027 * (1. + 0.76 * f.sin());
                        edge[2] -= Y * s * 0.0026 * (1. + 0.65 * f.cos());
                        let shade = Mat::eye(0xae8669, 0.097 * self.life);
                        for k in 0..3 {
                            let tint = if k == 1 { ivory } else { shade };
                            m.quad(root[k], root[k + 1], shoulder[k + 1], shoulder[k], tint);
                            m.quad(shoulder[k], shoulder[k + 1], edge[k + 1], edge[k], tint);
                        }
                        m.quad(edge[0], edge[1], edge[2], edge[3], ivory);
                    } else {
                        m.quad(p, q, q.lerp(p, 0.13) + tip, p.lerp(q, 0.11) + tip, ivory);
                    }
                }
                a = next;
            }
        }
        if ray {
            let a = lip(0., 0.);
            sweep(
                m,
                &[
                    (a, 0.032),
                    (a - v(0., 0.014, 0.07), 0.025),
                    (
                        a + v(
                            0.027 * (self.t * 6.).sin() * self.life,
                            -0.093,
                            -0.133 - self.open * 0.118,
                        ),
                        0.,
                    ),
                ],
                Mat::flesh(0x4b2135),
            );
            if self.near {
                for i in 0..12 {
                    let u = (i as f32 - 5.5) * 0.15;
                    let a = lip(u, -1.) - Z * 0.008;
                    let b = a - Y * (0.071 + 0.047 * (i as f32 * 7.62).sin())
                        + X * (0.009 * (self.t * 5.4 + u).sin());
                    taper(m, a, b, 0.0036, 0.001, c(0x867582));
                    m.ball(b, v(0.004, 0.009, 0.004), 5, 3, glow(0xe4f6ff, 0.54));
                }
            }
        }
    }
}

struct Drape {
    face: Face,
    sway: f32,
    lift: f32,
    recoil: f32,
    pull: f32,
    drag: Vec3,
}
impl Drape {
    // u is a turn around the body measured from the rear seam. Pleats
    // converge at the forehead. Snagged side panels trail behind the feet.
    fn at(&self, u: f32, h: f32) -> (Vec3, f32) {
        let d = &self.face;
        let a = (u - 0.5) * TAU;
        let (x, z) = a.sin_cos();
        // A tug at one corner carries through the pleats to the opposite side.
        let wave = (3.4 * d.t + 8. * h + 4. * a).sin() * d.life;
        let trail = (1. - h).powi(3);
        let front = ease((z - 0.686) * 6.);
        let side = ease((0.72 - z) * 2.3);
        let hem = front * (0.539 + 0.09 * x.abs() + self.lift + 0.046 * x * self.pull)
            + side * (0.328 + 0.086 * (a * 11.).cos() + 0.059 * wave);
        let gather = (a * 17. + 0.47 * (a * 7. + 6. * h).sin() + 0.29 * wave).cos();
        let ripple = (a * 36. + 1.2 * (a * 11. + h * 7.).sin()).sin();
        let pleat = (gather + 0.47 * ripple) * (1. - h * 0.74);
        let hold = bump((x.abs() - 0.529) * 9., h * 6.) * front;
        let r = (1. - h).max(0.0001).powf(0.347);
        let radius = (0.926 + 0.093 * pleat + 0.087 * (1. - h).powi(8) + 0.116 * d.open
            - 0.026 * d.wind)
            * r;
        let front_z = -0.968 + 0.061 * pleat + 0.078 * h + 0.14 * h.powi(13) + self.recoil * h
            - 0.068 * hold
            - 0.039 * (a * 11. + h * 7.2).cos() * (1. - h);
        let gather_y = 0.041 * hold + 0.022 * (a * 8. + h * 6.).cos() * h;
        let back_z = 1.39 - 1.24 * h - 0.858 * h.powi(4) + 0.093 * pleat + 0.076 * d.open;
        let y = h * (2.356 + 0.044 * d.wind - 0.184 * d.open) + hem * (1. - h).powi(4)
            - 0.213 * (1. - z) * h * (1. - h)
            + 0.023 * gather * (1. - h) * (1. - front)
            + gather_y;
        let p = v(
            radius * x + self.sway * h + 0.027 * self.pull * trail,
            y,
            front_z + (back_z - front_z) * 0.5 * (1. - z),
        ) + self.drag * trail * side;
        (
            p,
            0.889 + 0.143 * gather + 0.061 * ripple - 0.176 * (1. - h).powi(8),
        )
    }
    fn cloth(&self, m: &mut Mesh) {
        let d = &self.face;
        let (n, rows) = if d.far {
            (32, 9)
        } else if d.near {
            (120, 22)
        } else {
            (76, 16)
        };
        surface(m, n, rows, LINEN, |u, h| self.at(u, h));
        let point = |u: f32, h: f32| {
            let (x, z) = ((u - 0.5) * TAU).sin_cos();
            self.at(u, h).0 + v(x, 0., -z) * 0.009
        };
        for i in 0..n {
            let u = i as f32 / n as f32;
            let v1 = (i + 1) as f32 / n as f32;
            let a = point(u, 0.);
            let b = point(v1, 0.);
            m.quad(a, b, b - Y * 0.027, a - Y * 0.027, Mat::cloth(0x988876));
            if (u - 0.5).abs() > 0.097 && (u - 0.5).abs() < 0.151 || !(0.067..=0.933).contains(&u) {
                let foot = |mut p: Vec3| {
                    p.y = 0.011 + 0.018 * (p.x * 45.).sin();
                    p.x *= 1.103;
                    p.z += if p.z > 0. { 0.139 } else { -0.329 };
                    p
                };
                let (q, r) = (foot(a), foot(b));
                let c = a.lerp(q, 0.704) - Y * 0.069;
                let f = b.lerp(r, 0.704) - Y * 0.069;
                m.quad(a, b, f, c, LINEN);
                m.quad(c, f, r, q, Mat::cloth(0xb2a090));
            }
            let edge = if d.wind > 0.04 {
                Mat::eye(0x539ccc, d.wind * 1.26)
            } else {
                THREAD
            };
            let stripe = |k: f32, w: f32, m: &mut Mesh| {
                m.quad(
                    point(u, k),
                    point(v1, k),
                    point(v1, k + w),
                    point(u, k + w),
                    edge,
                )
            };
            stripe(0.057, 0.019, m);
            if d.far {
                continue;
            }
            stripe(0.084, 0.004, m);
            let center = point(u, 0.14);
            let dir = (point(v1, 0.14) - center).normalize_or(X);
            let loose = (i as f32 * 21.948).sin();
            if i % 6 == 0 {
                for j in 0..6 {
                    let (x, y) = (TAU * j as f32 / 6.).sin_cos();
                    let stem = dir * x + Y * y;
                    let w = (dir * y - Y * x) * 0.012;
                    let bud = center + stem * 0.031;
                    m.quad(center, bud - w, bud + stem * 0.022, bud + w, edge);
                }
            }
            if i % 3 == 0 {
                let p = (a + b) * 0.5 - Y * (0.074 + 0.061 * loose) + dir * 0.018;
                m.tri(a, b, p, LINEN);
                if d.near {
                    taper(m, p, p - Y * 0.045 + X * 0.013 * loose, 0.003, 0., LINEN);
                }
            }
            if d.near {
                let mut p = a;
                for j in 1..=12 {
                    let q = point(u, j as f32 * 0.079);
                    let w = dir * (0.0027 + 0.0016 * loose);
                    m.quad(
                        p,
                        p + w,
                        q + w,
                        q,
                        if i % 2 == 0 {
                            Mat::cloth(0xd4c3af)
                        } else {
                            Mat::cloth(0x8e827e)
                        },
                    );
                    p = q;
                }
            }
        }
    }
    fn grasp(&self, m: &mut Mesh, s: f32, upper: bool) {
        let d = &self.face;
        let grip = self.at(0.5 + s * 0.09, 0.).0;
        let hand = if upper {
            v(
                s * 0.467 + self.sway * 0.73,
                1.536 + 0.133 * s + 0.117 * d.wind - 0.18 * d.open + 0.059 * s * self.pull,
                -0.857 + self.recoil * 0.74,
            )
        } else {
            grip + v(s * 0.009, 0.071, -0.091)
        };
        let wrist = hand
            + if upper {
                v(s * 0.082, -0.163, 0.119)
            } else {
                v(s * 0.027, 0.122, 0.083)
            };
        let elbow = wrist
            + if upper {
                v(s * -0.156, -0.271, 0.518)
            } else {
                v(-s * 0.073, 0.231, 0.529)
            };
        let skin = if upper { Mat::cloth(0xbda697) } else { HAND };
        let middle = elbow.lerp(wrist, 0.65) - Z * 0.011;
        limb(
            m,
            &[
                (elbow, 0.115),
                (middle, 0.093),
                (wrist, 0.067),
                (wrist.lerp(hand, 0.43), 0.079),
                (hand, 0.082),
            ],
            if d.far { 5 } else { 10 },
            skin,
        );
        if !d.far {
            // The skin of each arm tents the veil where it presses against it.
            let axis = (wrist - elbow).normalize_or(-Z);
            let side = axis.cross(X).normalize_or(Y);
            let along = side.cross(axis);
            surface(m, 14, 6, LINEN, |u, h| {
                let (sn, cs) = (u * TAU).sin_cos();
                let radius = (0.183 - 0.095 * h) * (1. + 0.092 * (u * TAU * 5. + h * 0.51).sin());
                let mut point = elbow.lerp(wrist, h * 1.041) + (along * sn + side * cs) * radius;
                point.z -= 0.026 * (1. - h);
                (point, 0.89 + 0.08 * (u * TAU * 5.).cos())
            });
        }
        m.push(hand, rz(if upper { s * 0.43 } else { -s * 0.15 }), 1.);
        let sign = if upper { 1. } else { -1. };
        m.ball(
            Vec3::ZERO,
            v(0.109, 0.124, 0.066),
            if d.near { 14 } else { 7 },
            6,
            skin,
        );
        for i in 0..5 {
            let f = i as f32 - 2.46;
            let thumb = i == 0;
            let a = v(f * s * 0.038, if thumb { 0. } else { 0.061 * sign }, -0.011);
            let reach = if thumb {
                0.109
            } else {
                0.203 - 0.026 * f.abs()
            };
            let b = a + v(
                f * s * if upper { 0.034 } else { 0.012 },
                sign * reach * 0.52,
                -0.043,
            );
            let tip = b + v(
                f * s * 0.017,
                sign * reach * 0.53,
                if upper {
                    0.017 - 0.041 * d.open + s * 0.027 * self.pull
                } else {
                    0.037 + 0.061 * d.wind
                },
            );
            if d.far {
                taper(m, a, tip, 0.033, 0.018, skin);
                continue;
            }
            let end = tip
                + v(
                    -s * 0.009,
                    0.023 * sign,
                    0.024 + 0.016 * (d.t * 5.3 + f).cos() * d.life,
                );
            limb(
                m,
                &[
                    (a, 0.031),
                    (b, 0.026),
                    (tip, 0.019),
                    (end, 0.014),
                    (end + Z * 0.013, 0.002),
                ],
                6,
                skin,
            );
            if d.near {
                m.oval(
                    tip - Z * 0.014,
                    v(0.013, 0.026, 0.008),
                    rx(sign * 0.616),
                    8,
                    4,
                    Mat::skin(0xe1bca5),
                );
                let base = v(s * f * 0.019, -sign * 0.053, -0.046);
                taper(m, base, a - Z * 0.029, 0.009, 0.004, Mat::skin(0xc69982));
            }
        }
        m.pop();
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let dead = ease(p.dead);
    let life = 1. - dead;
    let t = p.time + (p.id % 29) as f32 * 1.716;
    let wind = ease(attack / 0.54) * (1. - ease((attack - 0.65) / 0.08)) * tension;
    let open = ease((attack - 0.632) / 0.095) * (1. - ease((attack - 0.76) / 0.24)) * tension;
    let gait = p.speed.min(1.) * life * (1. - 0.91 * wind - 0.66 * open);
    let tug = (ease((attack - 0.22) / 0.31) - ease((attack - 0.53) / 0.17) - 0.7 * open) * tension;
    let rig = Drape {
        pull: tug + 0.38 * (t * 2.3).sin() * life,
        drag: -0.104 * gait * p.travel.with_y(0.),
        face: Face {
            kind: Visage::Hidden,
            near: p.distance < 10. && dead < 0.93,
            far: p.distance > 24. || dead > 0.95,
            t,
            life,
            open,
            wind,
        },
        sway: (0.036 * (t * 2.5).sin() + 0.064 * p.speed.min(1.) * p.stride.cos()) * life,
        lift: 0.182 * wind - 0.043 * open + 0.016 * (t * 4.2).sin() * life,
        recoil: p.hurt * life * 0.125,
    };
    let d = &rig.face;
    m.push(p.pos, ry(-p.yaw), 1.);
    m.ball(
        v(0., 0.443, 0.063),
        v(0.778, 0.406, 1.099),
        if d.far { 9 } else { 22 },
        7,
        c(HAIR),
    );
    for s in [-1., 1.] {
        for i in 0..5 {
            let f = i as f32;
            let step = super::brood::scuttle(p, 3, s * 0.25 + f * 0.37, 0.56, 0.122) * gait;
            let buckle = ease((p.dead - 0.06 * f) / 0.55);
            let z = -0.613 + f * 0.339;
            let hip = v(s * 0.481, 0.466, z);
            let knee = v(
                s * (0.981 + 0.11 * open - 0.1 * wind - 0.037 * (f - 2.).abs()),
                0.653 + 0.54 * step.y - 0.26 * buckle,
                z - 0.062,
            ) + 0.29 * step.with_y(0.);
            let ankle = v(s * (1.063 + 0.12 * open), 0.261, z - 0.073) + 0.73 * step;
            let foot = v(s * (1.088 + 0.17 * open + 0.144 * buckle), 0.004, z - 0.139) + step;
            sweep(
                m,
                &[(hip, 0.082), (knee, 0.047), (ankle, 0.033), (foot, 0.)],
                Mat::skin(0x261c28),
            );
            if !d.far {
                m.ball(knee, Vec3::splat(0.051), 8, 5, Mat::skin(0x432f38));
                taper(
                    m,
                    knee + X * s * 0.029,
                    ankle + X * s * 0.031,
                    0.013,
                    0.,
                    c(0x917f82),
                );
            }
        }
        rig.grasp(m, s, true);
        rig.grasp(m, s, false);
        if !d.far {
            // More impressions of hands under the cloth, seen from behind.
            let palm = rig.at(0.5 + s * 0.437, 0.637 + 0.071 * s).0;
            m.push(palm, rz(-0.42 * s), 1.);
            let skin = Mat::cloth(0xc2b4a9);
            m.oval(Vec3::ZERO, v(0.099, 0.166, 0.079), rx(-0.47), 10, 5, skin);
            for i in 0..5 {
                let f = i as f32 - 2.;
                let a = v(f * 0.04, 0.062, 0.016);
                let b = a + v(f * 0.021, 0.085, -0.076);
                let tip = b + v(f * 0.029, 0.139 - 0.024 * f.abs(), -0.176);
                limb(m, &[(a, 0.029), (b, 0.022), (tip, 0.007)], 5, skin);
            }
            m.pop();
        }
    }
    rig.cloth(m);
    if !d.far {
        // The hand at the throat reaches up beneath the fabric on each inhale.
        let at = rig.at(0.472 + 0.008 * tug, 0.485 + 0.026 * wind).0;
        let cloth = Mat::cloth(0xb6a799);
        m.push(at, rz(-0.788 - 0.148 * wind), 1.);
        limb(
            m,
            &[
                (v(-0.063, -0.398, 0.281), 0.102),
                (v(-0.056, -0.241, 0.107), 0.073),
                (v(-0.018, -0.115, 0.029), 0.061),
                (Vec3::ZERO, 0.038),
            ],
            8,
            cloth,
        );
        m.oval(Vec3::ZERO, v(0.093, 0.154, 0.049), rx(0.224), 10, 6, cloth);
        for i in 0..5 {
            let f = i as f32 - 2.;
            let a = v(f * 0.036, 0.059, -0.012);
            let b = a + v(f * 0.028, 0.091, 0.);
            let tip = b + v(f * 0.031, 0.131 - 0.027 * f.abs() + 0.037 * wind, 0.048);
            limb(m, &[(a, 0.023), (b, 0.019), (tip, 0.004)], 6, cloth);
        }
        m.pop();
    }
    let crown = v(
        rig.sway,
        1.995 + 0.039 * wind - 0.178 * open,
        -0.816 + rig.recoil,
    );
    m.push(
        crown,
        rz(0.061 * (t * 1.72).sin() * life) * rx(0.11 * wind - 0.196 * open),
        1.,
    );
    Face {
        kind: Visage::Veil,
        ..*d
    }
    .draw(m);
    if !d.far {
        for i in -18..=18 {
            let f = i as f32 / 18.;
            let x = f * 0.291;
            let z = -0.254 * (1. - f * f).sqrt();
            let offset = X * (0.0014 + 0.007 * f.abs());
            let mut a = v(x * 0.42, 0.284, z * 0.39);
            for j in 1..=12 {
                let u = j as f32 / 12.;
                let b = v(
                    x * (0.74 + u * 0.87)
                        + 0.019 * (u * 8. + f * 11.).sin()
                        + u * u * (0.031 * (t * 3.4 - u * 4. + f).sin() * life - 0.84 * rig.sway),
                    0.304 - u * 1.271,
                    z * (0.54 + 0.594 * (u * 3.16).sin()) + 0.21 * u * u - 0.027,
                );
                m.quad(
                    a - offset,
                    a + offset,
                    b + offset,
                    b - offset,
                    if i % 4 == 0 {
                        Mat::cloth(0x766d6c)
                    } else {
                        LINEN
                    },
                );
                a = b;
            }
        }
    }
    m.pop();
    let hidden = v(
        -0.043 * rig.pull,
        0.297 + 0.052 * wind,
        -1.002 - 0.083 * open + rig.recoil * 0.4,
    );
    m.push(
        hidden,
        rx(0.214 + 0.19 * wind)
            * ry(-0.14 * tug)
            * rz(1.452 + 0.074 * (t * 3.).sin() * life - 0.236 * open),
        1.,
    );
    d.draw(m);
    m.pop();
    // Hair pools on the floor to the left of the sideways face.
    let root = hidden + v(-0.336, -0.028, 0.056);
    if !d.far {
        for i in 0..24 {
            let f = i as f32 * 2.4;
            let a = root + v(0.161 * f.cos(), 0.13, 0.035);
            let b = root + v(0.117 * f.cos(), 0.09 * f.sin(), -0.201);
            let q = hidden + v(-0.191 + 0.048 * f.cos(), 0.15 * f.sin(), -0.218);
            let tip = q + v(0.067 + 0.072 * f.sin(), -0.081, -0.008);
            let mat = if i % 4 == 0 {
                Mat::cloth(0x3a2334)
            } else {
                c(HAIR)
            };
            let w = Y * (0.003 + 0.003 * f.sin());
            let mut prev = a;
            for j in 1..=7 {
                let u = j as f32 / 7.;
                let h1 = a.lerp(b, u);
                let h2 = b.lerp(q, u);
                let h3 = q.lerp(tip, u);
                let p = h1.lerp(h2, u).lerp(h2.lerp(h3, u), u)
                    + v(
                        0.006 * (u * 11. + f).sin(),
                        0.016 * (u * 8. + f).sin(),
                        -0.037 * (u * 3.1).sin(),
                    );
                m.quad(prev - w, prev + w, p + w, p - w, mat);
                prev = p;
            }
        }
    }
    m.ball(
        root,
        v(0.193, 0.263, 0.207),
        if d.far { 6 } else { 18 },
        8,
        c(HAIR),
    );
    if !d.far {
        for i in 0..if d.near { 44 } else { 16 } {
            let f = i as f32 * 2.4;
            let a = root + v(0.147 * f.sin(), 0.124, 0.146 * f.cos());
            let b = a + v(-0.053 + 0.123 * f.cos(), -0.134, -0.121);
            let c1 = a + v(-0.033 + 0.083 * f.cos(), -0.338, -0.144);
            let end = c1 + v(0.174 * f.cos(), -0.044, -0.176);
            let mat = if i % 4 == 0 {
                Mat::cloth(0x352534)
            } else {
                c(HAIR)
            };
            let w = X * (0.011 + 0.009 * f.sin());
            m.quad(a - w, a + w, b + w, b - w, mat);
            m.quad(b - w, b + w, c1 + w, c1 - w, mat);
            m.tri(c1 - w, c1 + w, end, mat);
        }
    }
    m.pop();
    let (sin, cos) = p.yaw.sin_cos();
    for pt in &mut m.vertices[start..] {
        let mut h = (pt.pos[1] - p.pos.y).max(0.);
        if dead > 0. {
            // The high mask hangs for a fraction after the legs buckle.
            let delay = 0.21 * ease(h / 2.1);
            let settle = ease((p.dead - delay) / (1. - delay));
            pt.pos[2] += h * dead * 0.233 * cos;
            pt.pos[0] -= h * dead * 0.233 * sin;
            h *= 1. - settle * 0.908;
        }
        pt.pos[1] = p.pos.y + 0.003 + h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pall_lifts_the_hem_over_its_true_face() {
        let mut mesh = Mesh::default();
        for (distance, budget) in [(5., 95_000), (15., 53_000), (30., 14_000)] {
            let mut edge = [0.; 5];
            for (index, attack) in [0., 0.6, 0.73, 0.96, 1.].into_iter().enumerate() {
                mesh.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut mesh,
                    &Pose {
                        kind: 42,
                        time: 0.45,
                        attack,
                        distance,
                        speed: 1.,
                        stride: attack * TAU,
                        dead: if index == 4 { 1. } else { 0. },
                        ..Pose::default()
                    },
                );
                assert!((1..budget).contains(&mesh.vertices.len()));
                let mut eye = Vec3::ZERO;
                let mut n = 0;
                for tri in mesh.vertices.as_chunks::<3>().0 {
                    let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(tri[k].pos));
                    assert!(
                        (b - a).cross(c - a).length_squared() > 0.,
                        "collapsed triangle at {a:?} {b:?} {c:?}"
                    );
                }
                let mut low = f32::INFINITY;
                let mut high = 0f32;
                let mut band = f32::INFINITY;
                for pt in &mesh.vertices {
                    let p = Vec3::from_array(pt.pos);
                    assert!(p.is_finite() && Vec3::from_array(pt.normal).is_normalized());
                    low = low.min(p.y);
                    high = high.max(p.y);
                    if pt.rgba == [255, 236, 163, 255] {
                        eye += p;
                        n += 1;
                    }
                    if p.x.abs() < 0.21
                        && p.z < -0.74
                        && (pt.rgba == [54, 85, 120, 255] || pt.rgba == [83, 156, 204, 255])
                    {
                        band = band.min(p.y);
                    }
                }
                assert!((0.0..0.025).contains(&low));
                if index < 4 {
                    assert!(n > 0 && band.is_finite());
                    eye /= n as f32;
                    assert!(eye.x.abs() < 0.146 && (eye.y - 0.35).abs() < 0.119 && eye.z < -1.);
                    assert!(band > eye.y + 0.116);
                    edge[index] = band;
                } else {
                    assert!(high < 0.26 && n == 0);
                }
            }
            assert!(edge[1] > edge[0] + 0.095 && edge[2] < edge[0]);
        }
    }
}
