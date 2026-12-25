//! Left luggage. The handles swing freely as the passengers prise their
//! cases apart. Each hinge carries the weight of every case above it.
use super::lure::cord;
use super::*;

const FLESH: Mat = Mat::skin(0xc2998d);
const SHADE: Mat = Mat::skin(0x855d61);
const NAIL: Mat = Mat::skin(0xe4c3ae);
const CREASE: Mat = Mat::skin(0x633339);
const HIDE: Mat = Mat::metal(0x412b29);
const BIND: Mat = Mat::metal(0x281d20);
const SCUFF: Mat = Mat::metal(0x926346);
const LOCK: Mat = Mat::metal(0xaf844c);
const RIVET: Mat = Mat::metal(0xe7c58d);
const DARK: Mat = Mat::cavity();
const HAIR_BLACK: Mat = Mat::cloth(0x100e14);

struct Rig {
    near: bool,
    far: bool,
    t: f32,
    life: f32,
    flinch: f32,
    wind: f32,
    charge: f32,
    speed: f32,
    stride: f32,
}

impl Rig {
    fn n(&self, a: usize, b: usize, c: usize) -> usize {
        if self.near {
            a
        } else if self.far {
            c
        } else {
            b
        }
    }

    // The iris moves in short bursts. Leave a layer of wet flesh over
    // the globe during a blink, even if the luggage has opened all the way.
    fn eye(&self, m: &mut Mesh, k: f32) {
        let time = self.t * (1.41 + k * 0.16) + k * 3.2;
        let blink = ease(((time + 1.31).cos() - 0.98) * 50.) * (1. - self.wind) * self.life;
        let open = 1. - 0.94 * blink;
        let n = self.n(14, 9, 5);
        m.ball(
            Vec3::ZERO,
            v(0.073, 0.054, 0.024),
            n,
            self.n(7, 4, 3),
            CREASE,
        );
        m.ball(
            v(0., 0., -0.012),
            v(0.054, 0.038 * open, 0.029),
            n,
            self.n(8, 5, 3),
            Mat::eye(0xe8d9cb, 0.28 * self.life),
        );
        let gaze = v(
            (ease(3. * (1.7 * time).sin() + 0.5) - 0.5) * 0.017,
            0.006 * (time * 1.14).cos(),
            0.,
        ) * (1. - self.wind - self.charge)
            * self.life;
        let center = v(0., 0., -0.041) + gaze;
        for (dz, r, mat) in [
            (0., 0.029, Mat::skin(0x243239)),
            (0.002, 0.025, Mat::eye(0x699196, 0.31 * self.life)),
            (0.004, 0.015 - 0.005 * self.wind, DARK),
        ] {
            m.ball(center - Vec3::Z * dz, v(r, r * open, 0.004), n, 3, mat);
        }
        m.ball(
            center + v(-0.006, 0.008 * open, -0.008),
            Vec3::splat(0.005),
            6,
            3,
            Mat::eye(0xe4fcff, 2.4 * self.life),
        );
        if self.far {
            return;
        }
        for s in [-1., 1.] {
            let mut lid = [(Vec3::ZERO, 0.); 15];
            let mut fold = lid;
            for i in 0..=n {
                let u = i as f32 * 2. / n as f32 - 1.;
                let arch = (1. - u * u).sqrt();
                let p = v(
                    0.059 * u,
                    0.035 * s * arch * open + 0.004 * u,
                    -0.009 - (0.021 + 0.027 * blink) * arch,
                );
                lid[i] = (p, 0.004 + 0.005 * arch);
                fold[i] = (p + v(0., s * 0.018 * arch, 0.012), 0.002 + 0.003 * arch);
            }
            cord(m, &lid[..=n], 6, |_, i| {
                if i == 2 { CREASE } else { Mat::skin(0xa76c66) }
            });
            if self.near {
                cord(m, &fold[..=n], 5, |_, _| SHADE);
            }
        }
    }

    // An asymmetric smile crushed against the rim. Each lip traces the
    // same curve as its tooth roots, but the jaw can move independently.
    fn grin(&self, m: &mut Mesh) {
        let pull =
            0.006 * (self.t * 4.2).sin() * self.life + 0.02 * self.wind + 0.041 * self.charge;
        let arc = |u: f32, h: f32| {
            let arch = 1. - u * u;
            v(
                0.188 - 0.026 * u - 0.047 * u * u + (0.038 * h + pull * h.max(0.)) * arch,
                0.004 + 0.128 * u,
                -0.481 - 0.056 * arch + 0.006 * h * arch,
            )
        };
        let n = self.n(20, 12, 8);
        for i in 0..n {
            let a = 2. * i as f32 / n as f32 - 1.;
            let b = 2. * (i + 1) as f32 / n as f32 - 1.;
            let lo = arc(a, -1.);
            let hi = arc(b, 1.);
            if i > 0 {
                m.tri(lo, arc(a, 1.), hi, DARK);
            }
            if i + 1 < n {
                m.tri(lo, hi, arc(b, -1.), DARK);
            }
        }
        for s in [-1., 1.] {
            let mut path = [(Vec3::ZERO, 0.); 21];
            for (i, p) in path[..=n].iter_mut().enumerate() {
                let u = 2. * i as f32 / n as f32 - 1.;
                *p = (arc(u, s), 0.004 + (1. - u * u) * (0.015 + 0.001 * s));
            }
            cord(m, &path[..=n], self.n(9, 6, 3), |_, i| {
                if i == 3 { CREASE } else { Mat::skin(0x923f43) }
            });
            for i in 0..9 {
                let u = (i as f32 - 4.) * 0.188;
                let root = arc(u, 0.92 * s);
                let tip = root + v(-s * (0.033 - 0.024 * u * u), -0.006 * s, -0.009);
                let ivory = Mat::eye(
                    if i % 3 == 1 { 0xd4b593 } else { 0xffebcd },
                    0.17 * self.life,
                );
                if self.near {
                    cord(
                        m,
                        &[
                            (root + Vec3::Z * 0.012, 0.006),
                            (root, 0.012),
                            (tip, 0.0129),
                            (tip - Vec3::X * s * 0.003, 0.),
                        ],
                        8,
                        |j, _| if j == 1 { Mat::skin(0xae7e6b) } else { ivory },
                    );
                } else {
                    let w = v(-0.003 - 0.009 * u, 0.011, 0.006 * u);
                    m.quad(tip - w, tip + w, root + w, root - w, ivory);
                }
            }
            if self.near {
                for &(p, r) in &path[3..17] {
                    m.ball(
                        p - Vec3::Z * r,
                        v(0.0016, 0.0035, 0.001),
                        5,
                        2,
                        Mat::eye(0xf6bdac, 0.17),
                    );
                }
            }
        }
    }

    fn face(&self, m: &mut Mesh) {
        let time = self.t;
        let start = m.vertices.len();
        m.push(
            v(
                0.008 * (time * 1.7).sin() * self.life,
                0.147 + 0.028 * self.wind + 0.034 * self.charge - 0.082 * (1. - self.life),
                -0.026 * self.charge + 0.027 * self.flinch + 0.058 * (1. - self.life),
            ),
            rz(0.024 * (time * 1.9).sin() * self.life + 0.18 * self.flinch - 0.082 * self.charge),
            1.,
        );
        // Displace a stretched patch of cheek between the forehead and
        // chin. Compute normals from the deformed surface, including folds.
        let skin = |x: f32, y: f32| {
            let hill = |a: f32, b: f32, w: f32, h: f32| {
                (-((x - a) / w).powi(2) - ((y - b) / h).powi(2)).exp()
            };
            let z =
                -0.481 + 0.79 * x * x + 1.15 * y * y + 0.029 * hill(-0.116, 0.009, 0.078, 0.081)
                    - 0.021 * hill(-0.203, 0.04, 0.052, 0.16)
                    - 0.034 * hill(0.028, 0.07, 0.083, 0.091)
                    - 0.079 * hill(0.018, -0.102, 0.117, 0.052)
                    - 0.06 * hill(0.064, -0.107, 0.057, 0.054)
                    - 0.045 * hill(0.078, -0.057, 0.035, 0.039)
                    - 0.061 * hill(0.228, 0., 0.157, 0.19)
                    + 0.027 * hill(0.103 + 0.46 * y, 0.051, 0.018, 0.091);
            v(x, y, z)
        };
        let n = self.n(44, 22, 9);
        let rows = self.n(25, 12, 5);
        let mut prev = [(Vec3::ZERO, Vec3::ZERO, [0u8; 4]); 45];
        for j in 0..=rows {
            let mut row = prev;
            for (i, pt) in row[..=n].iter_mut().enumerate() {
                let x = 0.79 * i as f32 / n as f32 - 0.405;
                let y =
                    (0.435 + 0.121 * (self.wind + self.charge)) * j as f32 / rows as f32 - 0.198;
                let normal = m.normal(
                    (skin(x, y + 0.003) - skin(x, y - 0.003))
                        .cross(skin(x + 0.003, y) - skin(x - 0.003, y)),
                );
                let bruise = (-((x + 0.112) * 8.).powi(2) - (y * 11.).powi(2)).exp();
                let pressure = (-((x - 0.069) * 11.).powi(2) - ((y + 0.075) * 16.).powi(2)).exp();
                let tone = v(205., 153., 139.)
                    .lerp(v(93., 49., 50.), bruise)
                    .lerp(v(175., 96., 91.), pressure * 0.58)
                    * (1.
                        - 0.54 * ease((x.abs() - 0.28) / 0.11)
                        - 0.39 * ease((y.abs() - 0.112) / 0.122));
                *pt = (
                    skin(x, y),
                    normal,
                    [tone.x as u8, tone.y as u8, tone.z as u8, 255],
                );
            }
            if j > 0 {
                for i in 0..n {
                    let (a, b, c, d) = (prev[i], row[i], row[i + 1], prev[i + 1]);
                    let at = m.vertices.len();
                    m.quad(a.0, b.0, c.0, d.0, FLESH);
                    for (pt, (_, norm, col)) in m.vertices[at..].iter_mut().zip([a, b, c, a, c, d])
                    {
                        pt.normal = norm.to_array();
                        pt.rgba = col;
                    }
                }
            }
            prev = row;
        }
        m.push(v(-0.115, 0.008, -0.466), rz(1.33), 1.06);
        self.eye(m, 0.);
        m.pop();
        self.grin(m);
        let naris = skin(0.089, -0.072);
        m.oval(
            naris - Vec3::Z * 0.006,
            v(0.008, 0.019, 0.007),
            rz(-0.36),
            8,
            4,
            CREASE,
        );
        if self.near {
            for j in 0..9 {
                let mut line = [(Vec3::ZERO, 0.); 13];
                for (i, p) in line.iter_mut().enumerate() {
                    let u = i as f32 / 6. - 1.;
                    let (x, y) = if j < 4 {
                        (
                            -0.206 - 0.022 * j as f32
                                + 0.021 * u * u
                                + 0.004 * (u * 6. + j as f32).cos(),
                            u * 0.134,
                        )
                    } else {
                        (
                            -0.104 + u * 0.044,
                            0.039 + 0.01 * (j - 4) as f32 + 0.023 * (1. - u * u),
                        )
                    };
                    *p = (skin(x, y) - Vec3::Z * 0.001, 0.0004 + 0.001 * (1. - u * u));
                }
                cord(m, &line, 4, |_, _| SHADE);
            }
        }
        m.head_surface(start);
        m.pop();
    }
}

impl Rig {
    // A continuous rounded rectangle, with separate rolled welts, lid seam,
    // brass corner guards and contrasting saddle stitches.
    fn case(&self, m: &mut Mesh, k: usize, w: f32, d: f32, h: f32) {
        let hide = [
            HIDE,
            Mat::metal(0x35272a),
            Mat::metal(0x63312c),
            Mat::metal(0x302529),
        ][k];
        let seam = if k == 0 { h - 0.046 } else { h * 0.59 };
        let r = 0.081 * w;
        if self.far {
            m.cuboid(v(0., h * 0.5, 0.), v(2. * w, h, 2. * d), hide);
            m.cuboid(v(0., seam, -d), v(2. * w, 0.014, 0.015), BIND);
        } else {
            let n = self.n(5, 3, 2);
            let mut prev = [(Vec3::ZERO, Vec3::ZERO); 20];
            for (j, (y, b, slope, mat)) in [
                (0., -0.021, -1., BIND),
                (0.009, -0.004, -0.8, SCUFF),
                (0.024, 0., 0., hide),
                (seam - 0.009, 0., 0., hide),
                (seam - 0.003, 0.006, 0., SCUFF),
                (seam + 0.006, 0.006, 0., BIND),
                (seam + 0.01, 0., 0., BIND),
                (h - 0.019, 0., 0., hide),
                (h - 0.006, -0.006, 0.9, hide),
                (h, -0.021, 1., SCUFF),
            ]
            .into_iter()
            .enumerate()
            {
                let mut next = prev;
                for (i, pt) in next[..4 * n].iter_mut().enumerate() {
                    let a = (i / n) as f32 + (i % n) as f32 / (n - 1) as f32;
                    let (s, c) = (a * TAU * 0.25).sin_cos();
                    let sx = if i / n < 2 { 1. } else { -1. };
                    let sz = if [1, 2].contains(&(i / n)) { 1. } else { -1. };
                    *pt = (
                        v(sx * (w - r) + s * (r + b), y, sz * (d - r) - c * (r + b)),
                        m.normal(v(s, slope, -c)),
                    );
                }
                for i in 0..4 * n {
                    let q = (i + 1) % (4 * n);
                    let (a, b, c, e) = (prev[i], next[i], next[q], prev[q]);
                    if j > 0 {
                        let at = m.vertices.len();
                        let guard = !q.is_multiple_of(n) && (j <= 2 || j >= 8);
                        m.quad(
                            a.0,
                            b.0,
                            c.0,
                            e.0,
                            if guard { Mat::metal(0x77523c) } else { mat },
                        );
                        for (pt, p) in m.vertices[at..].iter_mut().zip([a, b, c, a, c, e]) {
                            pt.normal = p.1.to_array();
                        }
                    }
                    if j == 0 {
                        m.tri(b.0, c.0, Vec3::ZERO, BIND);
                    }
                    if j == 9 {
                        m.tri(c.0, b.0, Vec3::Y * h, hide);
                    }
                }
                prev = next;
            }
            if self.near {
                // Worn metal heel plates wrap the front corners.
                for s in [-1., 1.] {
                    let outer = v(s * (w - r), 0.021, -d - 0.003);
                    let a = outer - Vec3::X * s * 0.078;
                    let b = outer + Vec3::Y * 0.071;
                    let mid = outer + v(-s * 0.028, 0.052, 0.);
                    m.quad(outer, a, mid, b, Mat::metal(0x674430));
                    m.beam(a, mid, 0.004, 0.004, SCUFF);
                    m.beam(mid, b, 0.004, 0.004, SCUFF);
                    for at in [a + v(s * 0.031, 0.011, 0.), b + v(-s * 0.011, -0.029, 0.)] {
                        m.ball(at, v(0.005, 0.005, 0.004), 5, 2, LOCK);
                    }
                }
                let count = (w * 69.) as usize;
                for j in 0..count {
                    let x = (w - r) * (2. * (j as f32 + 0.5) / count as f32 - 1.);
                    for y in [0.032, seam - 0.019] {
                        let p = v(x, y, -d - 0.001);
                        m.quad(
                            p,
                            p + v(0., 0.0028, 0.),
                            p + v(0.015, 0.004, 0.),
                            p + v(0.015, 0.001, 0.),
                            SCUFF,
                        );
                    }
                    if j % 3 == 0 {
                        let p = v(
                            x,
                            0.047 + (seam - 0.08) * (0.5 + 0.5 * (j as f32 * 4.32).cos()),
                            -d - 0.001,
                        );
                        m.tri(
                            p,
                            p + v(0.001, 0.004, 0.),
                            p + v(0.021, 0.015 * (x * 37.).cos(), 0.),
                            Mat::metal(0x77503a),
                        );
                    }
                }
            }
        }
        let scale = (w / 0.69).sqrt();
        for s in [-1., 1.] {
            let x = s * w * if k == 0 { 0.62 } else { 0.7 };
            m.push(v(x, seam, -d), Quat::IDENTITY, scale);
            m.cuboid(v(0., -0.041, -0.009), v(0.115, 0.07, 0.017), LOCK);
            if !self.far {
                m.cuboid(v(0., -0.028, -0.022), v(0.062, 0.092, 0.014), BIND);
                m.cuboid(v(0., -0.01, -0.032), v(0.036, 0.087, 0.013), LOCK);
                m.tube(
                    v(-0.035, 0.023, -0.035),
                    v(0.035, 0.023, -0.035),
                    0.012,
                    0.012,
                    6,
                    RIVET,
                );
                m.tube(
                    v(-0.026, -0.047, -0.035),
                    v(0.026, -0.047, -0.035),
                    0.008,
                    0.008,
                    6,
                    LOCK,
                );
                if self.near {
                    for dx in [-0.044, 0.044] {
                        for dy in [-0.017, -0.062] {
                            m.ball(v(dx, dy, -0.018), v(0.006, 0.006, 0.005), 5, 3, RIVET);
                        }
                    }
                    m.ball(v(0., -0.021, -0.04), v(0.007, 0.011, 0.003), 7, 4, BIND);
                }
            }
            m.pop();
            if !self.far {
                for z in [-d + 0.104, d - 0.104] {
                    let p = v(s * w, 0.5 * h, z);
                    m.cuboid(p, v(0.012, h - 0.024, 0.042), BIND);
                    if self.near {
                        for sy in [-1., 1.] {
                            m.ball(
                                p + v(0.006 * s, sy * (0.5 * h - 0.04), 0.),
                                Vec3::splat(0.007),
                                6,
                                3,
                                LOCK,
                            );
                        }
                    }
                }
                m.cuboid(
                    v(s * 0.143 * scale, seam - 0.028, -d - 0.016),
                    v(0.082 * scale, 0.046 * scale, 0.031),
                    LOCK,
                );
            }
        }
        let swing = 0.31
            + 0.14 * (self.t * 3. + k as f32).sin() * self.life
            + self.speed * 0.28 * (self.stride * 2. - k as f32 * 0.53).cos()
            + 0.58 * self.charge
            + 0.29 * self.flinch;
        m.push(v(0., seam - 0.022, -d - 0.03), rx(swing), scale);
        let mut path = [(Vec3::ZERO, 0.); 13];
        let n = self.n(12, 8, 4);
        for (i, p) in path[..=n].iter_mut().enumerate() {
            let u = i as f32 / n as f32 * 2. - 1.;
            let bow = 1. - u.powi(4);
            *p = (
                v(0.143 * u, -0.085 * bow, -0.018 * bow),
                0.013 + 0.009 * bow,
            );
        }
        cord(m, &path[..=n], self.n(8, 5, 3), |j, i| {
            if j == 1 || j == n {
                LOCK
            } else if i == 1 {
                Mat::metal(0x795043)
            } else {
                HIDE
            }
        });
        m.pop();
    }

    fn grip(&self, m: &mut Mesh, origin: Vec3, scale: f32, k: f32) {
        m.push(origin, Quat::IDENTITY, scale);
        let pulse = (self.t * 3.1 + k).sin() * self.life;
        if self.far {
            m.ball(v(0., 0.005, -0.013), v(0.089, 0.041, 0.039), 6, 3, SHADE);
            m.pop();
            return;
        }
        m.ball(
            v(0., 0.035, 0.056),
            v(0.104, 0.052, 0.079),
            self.n(8, 6, 5),
            4,
            SHADE,
        );
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 0.049;
            let flex = (0.008 * (self.t * 4. + i as f32 * 0.86 + k).sin() + 0.006 * pulse)
                * self.life
                - 0.014 * self.wind;
            let tip = v(1.08 * x, -0.044 + 0.39 * x.abs() + flex, -0.033);
            let joint = v(x, 0.011 + flex * 0.31, -0.042 - flex * 0.4);
            cord(
                m,
                &[
                    (v(x * 0.78, 0.033, 0.076), 0.027),
                    (v(x, 0.043 + flex * 0.6, 0.007), 0.027),
                    (joint, 0.024),
                    (joint.lerp(tip, 0.66), 0.0195),
                    (tip, 0.018),
                    (tip + v(0., -0.013, 0.005), 0.),
                ],
                self.n(6, 4, 3),
                |j, _| if j == 1 { SHADE } else { Mat::skin(0xb98479) },
            );
            if self.near {
                m.oval(
                    tip + v(0., 0.008, -0.018),
                    v(0.013, 0.017, 0.004),
                    rx(-0.19),
                    6,
                    3,
                    NAIL,
                );
            }
        }
        m.pop();
    }

    // The back of each trunk has split at its seams. Forearms reach
    // across one another, with elbows pressing against the exposed lining.
    fn rear(&self, m: &mut Mesh, w: f32, d: f32, y: f32, h: f32, k: usize) {
        m.push(v(0., y, d + 0.002), ry(TAU * 0.5), 1.);
        m.cuboid(v(0., h * 0.5, 0.02), v(w * 1.81, h, 0.045), DARK);
        if !self.far {
            let big = k == 0;
            let r = if big { 0.085 } else { 0.048 };
            for s in [-1., 1.] {
                m.beam(
                    v(w * 0.91 * s, 0., 0.),
                    v(w * 0.91 * s, h, 0.),
                    0.039,
                    0.038,
                    HIDE,
                );
                let swell = 0.025 * (2.36 * self.t + 2.7 * k as f32 + s).sin() * self.life;
                let shoulder = v(w * 0.67 * s, h * (0.57 + s * 0.15), 0.072);
                let elbow = v(
                    w * (0.16 * s + [-0.08, 0.25, -0.09, 0.04][k]),
                    h * (0.43 - s * [0.205, 0.18, -0.116, 0.16][k]) + swell,
                    -0.051,
                );
                let palm = v(
                    -w * [0.155, 0.43, 0.67, 0.34][k] * s,
                    h * (0.55 + s * [0.115, 0.153, 0.12, -0.146][k]),
                    -0.112,
                );
                cord(
                    m,
                    &[
                        (shoulder, r * 1.26),
                        (shoulder.lerp(elbow, 0.48) - Vec3::Z * 0.074, r * 1.29),
                        (elbow + Vec3::X * 0.033 * s, r * 0.94),
                        (elbow, r * 0.91),
                        (elbow.lerp(palm, 0.31), r),
                        (elbow.lerp(palm, 0.87), r * 0.58),
                        (palm, r * 0.7),
                        (palm - Vec3::X * r * s, 0.),
                    ],
                    self.n(9, 5, 4),
                    |j, _| {
                        if j <= 1 {
                            Mat::skin(0x89645f)
                        } else {
                            Mat::skin(0xa27a71)
                        }
                    },
                );
                m.oval(
                    v(s * 0.65 * w, 0.5 * h, 0.025),
                    v(w * 0.198, 0.49 * h, r * 1.32),
                    rz(-0.17 * s),
                    10,
                    6,
                    SHADE,
                );
                m.oval(
                    v(s * 0.238 * w, 0.5 * h, 0.024),
                    v(w * 0.32, h * 0.495, r * 1.28),
                    rz(s * 0.37),
                    9,
                    5,
                    Mat::skin(0x785152),
                );
                if self.near {
                    let mut strand = [(Vec3::ZERO, 0.); 8];
                    for i in 0..if big { 19 } else { 7 } {
                        let l = i as f32;
                        for (j, pt) in strand.iter_mut().enumerate() {
                            let f = j as f32 / 7.;
                            *pt = (
                                v(
                                    s * w * (0.66 - 0.213 * l.sin())
                                        + 0.027 * (2.72 * l + f * 6.).cos(),
                                    h * (1. - f * (0.65 + 0.42 * (l * 1.7).sin())),
                                    -0.11 * ease(f * 4.) + 0.036 * (f * 4. + l).sin(),
                                ),
                                0.007 * (1. - f),
                            );
                        }
                        for seg in strand.windows(2) {
                            let x = Vec3::X * seg[0].1;
                            m.quad(
                                seg[0].0 - x,
                                seg[0].0 + x,
                                seg[1].0 + x,
                                seg[1].0 - x,
                                HAIR_BLACK,
                            );
                        }
                    }
                    m.push(palm - Vec3::Z * 0.026, rz(-s * 1.7), r * 11.);
                    self.grip(m, Vec3::ZERO, 1., s * 1.7 + k as f32);
                    m.pop();
                }
            }
        }
        m.pop();
    }
}

impl Rig {
    fn palm(&self, m: &mut Mesh, s: f32, curl: f32) {
        let n = self.n(13, 8, 5);
        m.oval(
            v(0., -0.021, -0.068),
            v(0.12, 0.049, 0.122),
            rx(-0.27),
            n,
            self.n(7, 4, 3),
            FLESH,
        );
        for i in 0..5 {
            let u = i as f32 - 2.;
            let x = s * u;
            let thumb = i == 0;
            let knuckle = v(0.047 * x, -0.034, -0.151 + 0.011 * u * u);
            let p = knuckle + v(0.014 * x, 0.005, -0.044);
            let arch = 0.021 * curl * (1. + 0.15 * u);
            let q = p + v(0.031 * x, -0.015 + arch, -0.066 + 0.006 * u * u);
            let tip = q + v(0.016 * x, -0.028 + arch, -0.052 + 0.011 * u * u);
            let r = if thumb { 0.026 } else { 0.021 };
            if self.far {
                taper(m, knuckle, tip, r, 0.012, FLESH);
                continue;
            }
            let root = v(0.018 * x, 0., -0.021);
            cord(
                m,
                &[
                    (root, 0.033),
                    (knuckle, 0.032),
                    (p, 0.026),
                    (p.lerp(q, 0.61), r * 0.89),
                    (q, r * 1.04),
                    (q.lerp(tip, 0.67), r * 0.88),
                    (tip, r * 0.84),
                    (tip + v(0.005 * x, -0.008, -0.009), 0.),
                ],
                self.n(7, 4, 3),
                |j, _| if j == 7 { SHADE } else { FLESH },
            );
            let direction = (tip - q).normalize_or(Vec3::NEG_Z);
            let axis = Quat::from_rotation_arc(Vec3::NEG_Z, direction);
            let nail = tip.lerp(q, 0.26) + axis * Vec3::Y * (r * 0.82);
            m.oval(
                nail,
                v(0.0125, 0.004, 0.016),
                axis,
                self.n(7, 4, 4),
                self.n(4, 2, 2),
                NAIL,
            );
            if self.near {
                let bone = knuckle + v(0., 0.027, 0.);
                cord(
                    m,
                    &[
                        (root + v(0., 0.033, 0.), 0.003),
                        (root.lerp(bone, 0.5) + v(0., 0.021, 0.), 0.006),
                        (bone, 0.007),
                        (p + Vec3::Y * 0.02, 0.),
                    ],
                    5,
                    |_, _| Mat::skin(0xcfa498),
                );
                let ridge = q + Vec3::Y * r * 0.98;
                let across = axis * Vec3::X * 0.014;
                for u in [-0.004, 0.004] {
                    let at = ridge + direction * u;
                    m.tri(at - across, at + across, at - direction * 0.003, SHADE);
                }
            }
        }
    }

    fn leg(&self, m: &mut Mesh, p: &Pose, body: Vec3, tilt: Quat, s: f32, i: usize) {
        let (offset, rest, reach, size) = [
            (
                v(0.648, 0.406, -0.224),
                v(1.076, 0., -0.91),
                v(1.069, 1.086, -0.596),
                1.,
            ),
            (
                v(0.665, 0.385, 0.),
                v(1.423, 0., 0.084),
                v(1.351, 0.93, 0.021),
                0.85,
            ),
            (
                v(0.619, 0.423, 0.256),
                v(1.043, 0., 0.924),
                v(1.007, 1.255, 0.58),
                0.93,
            ),
        ][i];
        let side = v(s, 1., 1.);
        let shoulder = body + tilt * (offset * side);
        let phase = self.stride + TAU * (i as f32 / 3.);
        let step = crate::gait::step(phase, s, p.span.max(1.24));
        let travel = p.travel.with_y(0.).normalize_or(Vec3::NEG_Z);
        let lift = step.lift * self.speed;
        let drift = travel * (step.along * self.speed);
        let death = 1. - self.life;
        let sweep = [-0.244, 0.035, 0.173][i] * self.charge;
        let wrist = side * rest
            + drift
            + v(
                s * (0.075 * self.wind + 0.21 * death),
                (0.099 + 0.002 * death) * size + lift * 0.86,
                sweep,
            );
        let pressure = (self.t * 2.31 + i as f32 + s * 0.42).sin() * self.life;
        // The elbow follows the wrist only part way. Bending under load
        // precedes the push and leaves the planted fingers on the ground.
        let elbow = reach * side
            + drift * 0.51
            + (shoulder - offset * side - Vec3::Y * 0.22) * 0.41
            + v(
                s * (0.106 * self.wind + 0.044 * lift + 0.018 * pressure),
                lift * 0.41 - 0.122 * self.wind + 0.047 * self.charge + 0.012 * pressure,
                0.076 * self.wind + 0.49 * sweep,
            );
        let elbow = elbow.lerp(v(s * (rest.x + 0.041), 0.109, rest.z * 0.41 + 0.34), death);
        let out = (elbow - shoulder).normalize_or(Vec3::X);
        let down = (wrist - elbow).normalize_or(Vec3::NEG_Y);
        let bend = (out - down).normalize_or(Vec3::Y);
        if self.far {
            cord(
                m,
                &[
                    (shoulder, 0.138),
                    (elbow, 0.096),
                    (elbow.lerp(wrist, 0.36), 0.101),
                    (wrist, 0.066),
                ],
                5,
                |_, _| FLESH,
            );
        } else {
            let mut path = [
                (shoulder - out * 0.063, 0.125),
                (shoulder, 0.154),
                (shoulder.lerp(elbow, 0.19), 0.139),
                (
                    shoulder.lerp(elbow, 0.43) - Vec3::Y * 0.022,
                    0.136 + 0.009 * self.wind,
                ),
                (shoulder.lerp(elbow, 0.69), 0.103),
                (elbow - out * 0.089, 0.095),
                (elbow - bend * 0.012, 0.092),
                (elbow + down * 0.074, 0.093),
                (elbow.lerp(wrist, 0.19), 0.106),
                (elbow.lerp(wrist, 0.31), 0.102),
                (elbow.lerp(wrist, 0.52), 0.083),
                (elbow.lerp(wrist, 0.75), 0.063),
                (elbow.lerp(wrist, 0.88), 0.055),
                (elbow.lerp(wrist, 0.952), 0.064),
                (wrist, 0.069),
                (wrist + down * 0.034, 0.057),
            ];
            for (_, r) in &mut path {
                *r *= size;
            }
            // Blend the elbow point toward a circular fillet as the joint bends.
            let fillet = 0.029 * (1. - out.dot(down)).clamp(0., 1.);
            path[6].0 -= bend * fillet;
            let start = m.vertices.len();
            cord(m, &path, self.n(12, 7, 5), |_, _| FLESH);
            for pt in &mut m.vertices[start..] {
                let h = pt.data[3] * path.len() as f32;
                let light = 0.62 + 0.38 * ease(h / 4.) - 0.125 * (-(h - 6.).powi(2) * 0.94).exp();
                let tint = v(194., 151., 139.) * light;
                pt.rgba = [tint.x as u8, tint.y as u8, tint.z as u8, 255];
            }
            if self.near {
                let radial = down.cross(Vec3::X).normalize_or(Vec3::Z);
                let tangent = down.cross(radial);
                for j in 0..5 {
                    let mut tendon = [(Vec3::ZERO, 0.); 7];
                    for (a, pt) in tendon.iter_mut().enumerate() {
                        let (at, r) = path[8 + a];
                        let (sin, cos) =
                            (j as f32 * 1.38 + 0.13 * (a as f32 * 1.7 + j as f32).cos()).sin_cos();
                        let ray = tangent * sin + radial * cos;
                        *pt = (at + ray * (r - 0.003), if a == 6 { 0. } else { 0.005 });
                    }
                    cord(m, &tendon, 4, |_, _| {
                        if j == 2 {
                            Mat::skin(0x947576)
                        } else {
                            Mat::skin(0xcc9f94)
                        }
                    });
                }
            }
            m.head_surface(start);
        }
        let heading = [-0.21, -1.54, -2.87][i] * s;
        m.push(
            wrist,
            ry(heading) * rx(0.34 * step.pitch * self.speed),
            size * 1.105,
        );
        self.palm(m, s, lift * 1.65 + death * 0.67);
        m.pop();
    }

    fn locks(&self, m: &mut Mesh, s: f32, gap: f32) {
        let n = self.n(43, 13, 3);
        for i in 0..n {
            let u = i as f32 / n as f32;
            let k = i as f32 * 17.337 + s * 4.17;
            let length = 0.163 + 0.155 * (1. + k.cos()) + 0.28 * u * u;
            let x = (0.292 + 0.58 * u + 0.021 * k.cos()).min(0.741);
            let z = if u < 0.77 {
                -0.451 + 0.061 * (-((x - 0.53) / 0.128).powi(2)).exp()
            } else {
                -0.45 + (u - 0.77) * 3.86
            };
            let thick = if i % 4 == 0 {
                0.027
            } else if i % 4 == 1 {
                0.011
            } else {
                0.004
            };
            let mut path = [(Vec3::ZERO, 0.); 10];
            let mut prev = Vec3::ZERO;
            for (j, pt) in path.iter_mut().enumerate() {
                let f = j as f32 / 9.;
                let curl = 0.022 * (f * 5.6 + k + self.t * 1.7).sin() * f * self.life;
                let whip = 0.079 * self.speed * (self.stride - 4.3 * f + k * 0.04).sin()
                    + 0.122 * self.charge;
                let pos = v(
                    s * (x + 0.009 * (f * 6. + k).sin() + curl),
                    gap - 0.008 - f * length.min(gap + 0.309 + 0.166 * self.life),
                    z + 0.089 * (1. - ease(f * 6.)) - 0.036 + 0.024 * (k + 3. * f).cos() + f * whip,
                );
                *pt = (pos, thick * (1. - f * f));
                if j > 0 && (i % 4 != 0 || self.far) {
                    let w = v(s, 0.01, 0.28) * thick * (1.06 - f);
                    m.quad(
                        prev - w,
                        prev + w,
                        pos + w,
                        pos - w,
                        if i % 3 == 0 {
                            Mat::metal(0x2c242a)
                        } else {
                            HAIR_BLACK
                        },
                    );
                }
                prev = pos;
            }
            if i % 4 == 0 && !self.far {
                cord(m, &path, 5, |_, i| {
                    if i == 2 {
                        Mat::metal(0x251e23)
                    } else {
                        HAIR_BLACK
                    }
                });
            }
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let t = p.time - p.dead / 0.95 + (p.id % 119) as f32 * 1.732;
    let fall = ease(p.dead);
    let life = 1. - fall;
    let pulse = |a: f32, b: f32, c: f32, d: f32| {
        ease((p.attack - a) / (b - a)) * (1. - ease((p.attack - c) / (d - c))) * life
    };
    let rig = Rig {
        near: p.distance <= 8.5,
        far: p.distance > 23.,
        t,
        life,
        flinch: p.hurt * life,
        wind: pulse(0.01, 0.54, 0.57, 0.72),
        charge: pulse(0.57, 0.722, 0.798, 1.),
        speed: p.speed.clamp(0., 1.) * life,
        stride: p.stride,
    };
    let sway = p.stride.sin() * rig.speed;
    let bob = crate::gait::compression(p.stride, p.span.max(1.24)) * rig.speed;
    let body = v(
        0.032 * sway + 0.037 * rig.flinch,
        0.228 - 0.021 * bob + 0.009 * (t * 2.26).sin() * life - 0.075 * rig.wind
            + 0.038 * rig.charge
            - 0.217 * fall,
        0.075 * rig.wind - 0.128 * rig.charge + 0.064 * rig.flinch,
    );
    let tilt = rz(0.029 * sway - 0.072 * rig.flinch)
        * rx(0.022 * bob - 0.073 * rig.charge + 0.041 * rig.flinch);
    m.push(p.pos, ry(-p.yaw), 1.);
    for s in [-1., 1.] {
        for i in 0..3 {
            rig.leg(m, p, body, tilt, s, i);
        }
    }
    m.push(body, tilt, 1.);
    rig.case(m, 0, 0.73, 0.46, 0.337);
    m.push(Vec3::Y * 0.337, Quat::IDENTITY, 1.);
    rig.face(m);

    // Open from the top down, then slam the lids as the front hands
    // reach out. Every passenger remains attached to its lower rim.
    for (k, (w, d, gap, h)) in [
        (0.73, 0.46, 0.329, 0.052),
        (0.689, 0.411, 0.089, 0.225),
        (0.524, 0.338, 0.106, 0.205),
        (0.369, 0.253, 0.088, 0.21),
    ]
    .into_iter()
    .enumerate()
    {
        let u = k as f32;
        let start = 0.35 - 0.11 * u;
        let release = pulse(start, start + 0.24, 0.692 + 0.032 * u, 0.872 + 0.036 * u);
        let breath = 0.008 * (t * (2.76 + 0.41 * u) - u).sin() * life;
        let lift = gap + breath + release * if k == 0 { 0.054 } else { 0.026 }
            - if k == 0 { 0.19 * fall } else { 0.064 * fall };
        let pitch =
            release * (0.127 - 0.018 * u) + 0.008 * (p.stride * 2. - u * 0.65).cos() * rig.speed;
        let front = lift + 2. * d * pitch.sin();
        let inset = if k == 0 { 0.098 } else { 0.044 };
        m.cuboid(
            v(0., front * 0.5, 0.),
            v(2. * w - 0.052, front + 0.017, 2. * (d - inset)),
            DARK,
        );
        if k == 0 {
            rig.rear(m, w, d, -0.303, lift + 0.307, k);
            for s in [-1., 1.] {
                rig.grip(m, v(s * 0.539, 0., -d), 1.06, 2.7 * s);
                rig.locks(m, s, front);
            }
        } else {
            let scale = [1., 0.91, 0.8, 0.73][k];
            for s in [-1., 1.] {
                rig.grip(m, v(s * w * 0.67, 0., -d), scale, 2.4 * u + s);
                if !rig.far {
                    let from = v(s * w * 0.67, 0.035, -d + 0.046);
                    let to = v(s * w * 0.19, front * 0.66, -d + 0.139);
                    cord(
                        m,
                        &[(from, 0.036), (from.lerp(to, 0.4), 0.043), (to, 0.062)],
                        7,
                        |_, _| Mat::skin(0x694646),
                    );
                    m.oval(
                        v(s * (w - 0.048), front * 0.56, 0.),
                        v(0.065, front * 0.61, d * 1.003),
                        rx(0.032),
                        9,
                        5,
                        Mat::skin(0x56373b),
                    );
                }
            }
            if k < 3 {
                rig.grip(m, v(-w * 0.21, 0., -d), scale * 0.92, u);
                m.push(
                    v(w * 0.13, front * 0.45, -d + 0.021),
                    rz(-0.12 + 0.24 * release),
                    0.82 + release * 0.19,
                );
                if !rig.far {
                    m.ball(
                        v(0., 0., 0.051),
                        v(0.19, 0.119, 0.064),
                        12,
                        6,
                        Mat::skin(0x765559),
                    );
                }
                rig.eye(m, u);
                m.pop();
            }
        }

        let rock = 0.012 * (t * 2.5 - u * 0.8).sin() * life
            + 0.014 * rig.speed * (p.stride - u * 0.62).sin();
        let lean = if k == 0 {
            0.
        } else {
            [-0.02, 0.017, -0.044, 0.035][k]
        };
        let hinge = v((0.009 * rock + 0.057 * fall) * u, lift, d);
        m.push(
            hinge,
            rx(pitch) * rz(rock + 0.5 * lean * life) * ry(lean + 0.042 * rig.flinch + 0.126 * fall),
            1.,
        );
        m.push(-Vec3::Z * d, Quat::IDENTITY, 1.);
        if k == 0 {
            m.cuboid(v(0., 0.5 * h, 0.), v(1.441, h, 0.903), HIDE);
            m.cuboid(v(0., 0.009, 0.), v(1.46, 0.018, 0.923), BIND);
            if !rig.far {
                m.cuboid(v(0., 0.027, -d), v(1.438, 0.006, 0.008), SCUFF);
            }
        } else {
            rig.case(m, k, w, d, h);
            rig.rear(m, w, d, -lift + 0.009, h + lift - 0.038, k);
        }
        m.push(Vec3::Y * h, Quat::IDENTITY, 1.);
    }
    // Three root frames and three transforms per hinge.
    for _ in 0..3 + 4 * 3 {
        m.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_and_collapse_stay_in_budget() {
        let mut m = Mesh::default();
        for distance in [2., 12., 26.] {
            for (attack, dead) in [
                (0., 0.),
                (0.35, 0.),
                (0.64, 0.),
                (0.72, 0.),
                (0.85, 0.),
                (0., 1.),
            ] {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        dead,
                        time: 0.93,
                        speed: 1.,
                        stride: 1.2,
                        span: 2.2,
                        ..Pose::default()
                    },
                );
                let tris = m.vertices.len() / 3;
                let top = m.vertices.iter().map(|q| q.pos[1]).fold(0., f32::max);
                if dead > 0. {
                    assert!(top < 1.36);
                } else if attack == 0. {
                    assert!((1.80..1.98).contains(&top));
                } else if attack == 0.72 {
                    assert!(top > 2.19);
                }
                let floor = m.vertices.iter().map(|q| q.pos[1]).fold(f32::MAX, f32::min);
                assert!((-0.001..0.008).contains(&floor));
                assert!(m.vertices.as_chunks::<3>().0.iter().all(|tri| {
                    let a = Vec3::from_array(tri[0].pos);
                    let b = Vec3::from_array(tri[1].pos);
                    let c = Vec3::from_array(tri[2].pos);
                    (b - a).cross(c - a).length_squared() > 0.
                }));
                assert!(
                    tris < if distance > 25. {
                        4000
                    } else if distance > 8.5 {
                        15000
                    } else {
                        38000
                    }
                );
                assert!(
                    m.vertices
                        .iter()
                        .all(|q| Vec3::from_array(q.pos).is_finite()
                            && Vec3::from_array(q.normal).is_finite())
                );
            }
        }
    }
}
