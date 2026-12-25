// Street furniture uses metres. Vehicles point along local +Z.
use crate::{
    district::Solid,
    geo::{Mat as M, Mesh, v},
};
use sapphire_math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const RUBBER: u32 = 0x151722;
const IRON: u32 = 0x344254;
const SILVER: u32 = 0x9faeba;
const GLASS: u32 = 0x122334;
const RED: u32 = 0xd22132;
const WHITE: u32 = 0xd2d8d4;
const YELLOW: u32 = 0xebb433;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

// Position and facing shared by the traffic-light assembly and its solids.
fn signals() -> impl Iterator<Item = (Vec3, f32, bool)> {
    [-1., 1.].into_iter().flat_map(|side| {
        [
            (v(11.97 * side, 0., -11.796), -side, true),
            (v(11.24 * side, 0., 13.568), side, false),
        ]
    })
}

pub fn colliders(id: u8) -> Vec<Solid> {
    let mut out = Vec::new();
    if !matches!(id, 0 | 3) {
        return out;
    }
    for (origin, side, north) in signals() {
        let facing = if north { 1. } else { -1. };
        let mut add = |inward: f32, front: f32, w: f32, d: f32, bottom: f32, h: f32| {
            out.push(Solid {
                x: origin.x + inward * side * facing,
                z: origin.z + front * facing,
                w,
                d,
                bottom,
                h,
            });
        };
        // Separate heights keep the pavement under each sign accessible.
        add(0., 0., 0.338, 0.416, 0., 1.706);
        add(0., 0., 0.246, 0.246, 1.706, 6.78);
        add(0.327, 0.087, 0.416, 0.336, 2.342, 3.172);
        if side > 0. {
            add(0., 0.161, 0.828, 0.046, 3.219, 3.936);
        } else {
            add(0., 0.194, 0.662, 0.078, 3.365, 4.027);
        }
        add(1.501, 0.181, 2.213, 0.11, 4.312, 5.055);
        add(2.121, 0., 4.242, 0.149, 5.246, 5.394);
        add(3.477, 0.344, 1.522, 0.531, 5.034, 5.606);
    }
    out
}
struct Rand(u32);
impl Rand {
    fn unit(&mut self) -> f32 {
        let mut a = self.0;
        a ^= a << 13;
        a ^= a >> 17;
        a ^= a << 5;
        self.0 = a;
        (a >> 8) as f32 / 16777216.
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }
    fn pick(&mut self, c: &[u32]) -> u32 {
        c[(self.unit() * c.len() as f32) as usize]
    }
}
fn radial(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}
fn yaw(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn block(m: &mut Mesh, p: Vec3, w: f32, h: f32, d: f32, t: M) {
    m.cuboid(p, v(w, h, d), t)
}
fn rect(m: &mut Mesh, p: Vec3, a: Vec3, b: Vec3, t: M) {
    let u = a * 0.5;
    let w = b * 0.5;
    m.quad(p - u - w, p - u + w, p + u + w, p + u - w, t)
}
fn slab(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, d: f32, t: M) {
    rect(m, v(x, y, z), X * w, Z * d, t)
}
fn stroke(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, t: M) {
    let u = (b - a).cross(Y).normalize_or_zero() * 0.5 * w;
    m.quad(a - u, a + u, b + u, b - u, t)
}
fn disk(m: &mut Mesh, p: Vec3, r: f32, n: usize, t: M) {
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        m.tri(p, p + radial(a + TAU / n as f32) * r, p + radial(a) * r, t);
    }
}
fn stain(m: &mut Mesh, r: &mut Rand, p: Vec3, w: f32, d: f32, n: usize, t: M) {
    let mut a = p + X * w;
    for i in 1..=n {
        let b = p + radial(TAU * i as f32 / n as f32)
            * v(w, 0., d)
            * if i == n { 1. } else { r.range(0.63, 1.18) };
        m.tri(p, b, a, t);
        a = b;
    }
}

fn asphalt(m: &mut Mesh, r: &mut Rand) {
    slab(m, 0., 0., 0., 38., 38., M::wet(0x313947));
    for i in 0..170 {
        let p = v(
            r.range(-13., 13.),
            0.0002 + i as f32 * 0.000004,
            r.range(-13., 13.),
        );
        let color = r.pick(&[0x26313e, 0x2d3540, 0x2a3340, 0x353d4b]);
        stain(
            m,
            r,
            p,
            0.45 + (i % 4) as f32 * 0.42,
            0.35 + (i % 3) as f32 * 0.4,
            18,
            M::wet(color),
        );
    }
    for i in 0..105 {
        let mut a = v(r.range(-13., 13.), 0.001, r.range(-13., 13.));
        let dir = radial(r.unit() * TAU);
        for j in 0..(4 + i % 16) {
            let b = a + dir * r.range(0.05, 0.24) + radial(r.unit() * TAU) * 0.083;
            stroke(m, a, b, r.range(0.01, 0.045), M::wet(0x1d232d));
            if j % 5 == 2 {
                stroke(
                    m,
                    b,
                    b + radial(r.unit() * TAU) * 0.23,
                    0.013,
                    M::wet(0x1d232d),
                )
            }
            a = b;
        }
    }
    let paint = M::wet(0xafb7bb);
    for flip in [0., PI] {
        m.push(Vec3::ZERO, yaw(flip), 1.);
        for i in -12..=12 {
            let x = i as f32 + 0.34;
            let z = if flip == 0. { 3.9 } else { 7.62 };
            let color = r.pick(&[0xabb5ba, 0xb4bdbe, 0xbec3bd, 0x9ba6ab]);
            slab(m, x, 0.002, z, 0.51, 3.72, M::wet(color));
            for j in 0..32 {
                let xx = x + if j % 2 == 0 {
                    r.range(-0.267, 0.267)
                } else {
                    r.range(0.206, 0.265) * if j % 3 == 0 { 1. } else { -1. }
                };
                slab(
                    m,
                    xx,
                    0.0026,
                    z + r.range(-1.87, 1.87),
                    r.range(0.007, 0.055),
                    r.range(0.015, 0.118),
                    M::wet(0x404854),
                );
            }
        }
        for i in -5..=1 {
            let z = i as f32 + 0.25;
            slab(
                m,
                10.54,
                0.002,
                if flip == 0. { z } else { -z },
                3.88,
                0.50,
                paint,
            )
        }
        let stop = if flip == 0. { 6.44 } else { 10.1 };
        slab(m, -4., 0.002, stop, 7.56, 0.31, paint);
        for s in [-1., 1.] {
            slab(
                m,
                s * 0.12,
                0.002,
                (stop + 13.) * 0.5,
                0.075,
                13. - stop,
                M::wet(0xcb8b3a),
            );
            slab(m, s * 4.04, 0.002, stop + 1.37, 0.135, 1.91, paint);
            if flip == 0. {
                slab(m, s * 4.04, 0.002, 11.89, 0.135, 1.92, paint);
                slab(m, s * 8., 0.002, 9.98, 0.135, 5.99, paint);
            }
        }
        if flip == 0. {
            slab(m, -2., 0.002, 10.17, 0.23, 2.18, paint);
            m.tri(
                v(-2.65, 0.002, 9.08),
                v(-1.35, 0.002, 9.08),
                v(-2., 0.002, 7.8),
                paint,
            );
        }
        for lane in [-6.4, -2.04, 2.04, 6.4] {
            for wheel in [-0.78, 0.78] {
                for _ in 0..25 {
                    slab(
                        m,
                        lane + wheel + r.range(-0.18, 0.18),
                        0.003,
                        r.range(0.3, 12.3),
                        r.range(0.015, 0.055),
                        r.range(0.18, 1.05),
                        M::wet(0x2d3544),
                    );
                }
            }
        }
        m.pop();
    }
    for (x, z) in [
        (-4.7, 0.3),
        (3.4, -3.28),
        (11.7, 7.53),
        (1.83, 8.04),
        (-11.2, -11.7),
    ] {
        let p = v(x, 0.0034, z);
        for (i, (radius, color)) in [
            (0.411, 0x131a21),
            (0.389, 0x5e6870),
            (0.371, 0x222e39),
            (0.34, 0x485461),
        ]
        .into_iter()
        .enumerate()
        {
            disk(m, p + Y * (i as f32 * 0.0004), radius, 32, M::wet(color));
        }
        for i in -5..=5 {
            for j in -5..=5 {
                if i * i + j * j <= 30 {
                    rect(
                        m,
                        p + v(i as f32 * 0.056, 0.0017, j as f32 * 0.056),
                        v(0.017, 0., 0.017),
                        v(0.03, 0., -0.03),
                        M::wet(0x1b242b),
                    );
                }
            }
        }
    }
}

fn sidewalks(m: &mut Mesh, r: &mut Rand) {
    for side in 0..4 {
        m.push(Vec3::ZERO, yaw(side as f32 * FRAC_PI_2), 1.);
        let n = if side % 2 == 0 { 31 } else { 22 };
        slab(m, 0., 0.007, -15.9, n as f32 * 1.2, 5.4, M::wet(0x232b36));
        for i in -n..n {
            let x = i as f32 * 0.6 + 0.3;
            for j in 0..9 {
                let z = -13.5 - j as f32 * 0.6;
                let mat = if j == 0 {
                    0x778496
                } else if j == 1 {
                    0x3b4653
                } else {
                    r.pick(&[0x576273, 0x596375, 0x536070, 0x525d6c, 0x616b7a])
                };
                slab(m, x, 0.016, z, 0.588, 0.588, M::wet(mat));
                if j == 3 && (side != 0 || x.abs() > 1.2) {
                    slab(m, x, 0.019, z, 0.585, 0.37, M::wet(0xc89931));
                    for line in -2..=2 {
                        slab(
                            m,
                            x,
                            0.021,
                            z + line as f32 * 0.072,
                            0.55,
                            0.031,
                            M::wet(0xffce52),
                        );
                    }
                }
            }
            if x.abs() <= 13.2 {
                block(m, v(x, 0.007, -13.205), 0.59, 0.014, 0.022, M::new(IRON));
                if i % 6 == 0 {
                    slab(m, x, 0.004, -13.016, 0.57, 0.32, M::wet(0x101822));
                    for j in -6..=6 {
                        slab(
                            m,
                            x + j as f32 * 0.042,
                            0.006,
                            -13.016,
                            0.016,
                            0.315,
                            M::wet(0x616976),
                        );
                    }
                }
            }
        }
        if side == 0 {
            for x in [-0.9, 0.9] {
                for j in 0..8 {
                    let z = -13.5 - 0.6 * j as f32;
                    slab(m, x, 0.0195, z, 0.42, 0.58, M::wet(0xd49f2e));
                    if j == 0 || j == 3 {
                        for a in -2..=2 {
                            for b in -3..=3 {
                                disk(
                                    m,
                                    v(x + 0.08 * a as f32, 0.021, z + 0.08 * b as f32),
                                    0.024,
                                    6,
                                    M::wet(0xffdd66),
                                );
                            }
                        }
                    } else {
                        for line in -2..=2 {
                            slab(
                                m,
                                x + line as f32 * 0.08,
                                0.021,
                                z,
                                0.036,
                                0.55,
                                M::wet(0xffcf45),
                            )
                        }
                    }
                }
            }
        }
        m.pop();
    }
}

// Loft chamfered body cross sections. Each tier ends at (height, half width, rear, front).
fn shell(m: &mut Mesh, first: (f32, f32, f32, f32), tiers: &[(f32, f32, f32, f32, M)]) {
    let ring = |h: f32, w: f32, r: f32, f: f32| {
        let k = 0.113;
        [
            v(w - k, h, f),
            v(w, h, f - k),
            v(w, h, r + k),
            v(w - k, h, r),
            v(k - w, h, r),
            v(-w, h, r + k),
            v(-w, h, f - k),
            v(k - w, h, f),
        ]
    };
    let mut a = ring(first.0, first.1, first.2, first.3);
    for &(h, w, r, f, t) in tiers {
        let b = ring(h, w, r, f);
        for i in 0..8 {
            let j = (i + 1) % 8;
            m.quad(a[i], a[j], b[j], b[i], t);
        }
        a = b;
    }
    if let Some(&(_, _, _, _, t)) = tiers.last() {
        for i in 1..7 {
            m.tri(a[0], a[i], a[i + 1], t)
        }
    }
}
fn wheels(m: &mut Mesh, w: f32) {
    for s in [-1., 1.] {
        let axis = X * s;
        for z in [-1.49, 1.49] {
            let p = v(w * s, 0.35, z);
            for (a, b, ra, rb, c) in [
                (-0.21, 0.01, 0.35, 0.35, 0x090e16),
                (0.01, 0.048, 0.35, 0.326, RUBBER),
                (0.048, 0.057, 0.25, 0.236, SILVER),
                (0.057, 0.06, 0.215, 0.215, IRON),
                (0.06, 0.09, 0.106, 0.09, SILVER),
            ] {
                m.tube(p + axis * a, p + axis * b, ra, rb, 20, M::new(c));
            }
            for j in 0..8 {
                let angle = j as f32 * PI * 0.25;
                let dir = v(0., angle.sin(), angle.cos());
                m.beam(
                    p + axis * 0.061 + dir * 0.087,
                    p + axis * 0.065 + dir * 0.221,
                    0.033,
                    0.022,
                    M::new(0xbac5ca),
                );
                if j % 2 == 0 {
                    m.tube(
                        p + axis * 0.09 + dir * 0.061,
                        p + axis * 0.1 + dir * 0.061,
                        0.013,
                        0.013,
                        6,
                        M::new(IRON),
                    )
                }
            }
        }
    }
}
fn details(m: &mut Mesh, w: f32, f: f32, b: f32, plate: &str, van: bool) {
    let chrome = M::new(SILVER);
    for s in [-1., 1.] {
        let z = if s > 0. { f } else { -b };
        block(
            m,
            v(0., 0.475, z),
            0.43,
            0.215,
            0.048,
            M::new(if van { WHITE } else { 0x0f503e }),
        );
        let ink = if van {
            M::new(IRON)
        } else {
            M::lit(WHITE, 0.31)
        };
        m.text(v(0., 0.443, z + s * 0.026), X * s, Y, plate, 0.094, ink);
        m.text(
            v(0., 0.536, z + s * 0.026),
            X * s,
            Y,
            "500   31",
            0.041,
            ink,
        );
        block(m, v(0., 0.35, z), w * 1.74, 0.046, 0.025, chrome);
        for side in [-1., 1.] {
            let x = side * (w - 0.304);
            block(m, v(x, 0.726, z), 0.389, 0.175, 0.049, M::new(IRON));
            let light = if s > 0. {
                M::lit(0xe5f8ff, if van { 3. } else { 2. })
            } else {
                M::lit(0xff162d, 1.9)
            };
            for j in -3..=3 {
                block(
                    m,
                    v(x + 0.038 * j as f32, 0.736, z + 0.027 * s),
                    0.035,
                    0.099,
                    0.021,
                    light,
                );
            }
            block(
                m,
                v(x + side * 0.154, 0.736, z + 0.029 * s),
                0.045,
                0.108,
                0.025,
                M::lit(0xff850e, 0.75),
            );
        }
    }
    block(m, v(0., 0.723, f), 0.89, 0.24, 0.027, M::new(0x0a111a));
    for j in -3..=3 {
        block(
            m,
            v(0., 0.723 + 0.034 * j as f32, f + 0.02),
            0.88,
            0.011,
            0.012,
            chrome,
        );
    }
    m.tube(
        v(0., 0.73, f + 0.022),
        v(0., 0.73, f + 0.045),
        0.067,
        0.061,
        12,
        chrome,
    );
    for s in [-1., 1.] {
        let a = v(
            s * (w - if van { 0.117 } else { 0.085 }),
            1.01,
            if van { 1.54 } else { 0.8 },
        );
        m.beam(a, a + v(s * 0.183, 0.084, 0.), 0.045, 0.056, M::new(IRON));
        block(
            m,
            a + v(s * 0.19, 0.103, 0.),
            0.18,
            0.128,
            0.104,
            M::new(RUBBER),
        );
        block(m, a + v(s * 0.19, 0.103, -0.054), 0.15, 0.1, 0.011, chrome);
    }
    wheels(m, w);
}

fn taxi(m: &mut Mesh, base: u32, stripe: u32, plate: &str, medic: bool) {
    let paint = M::new(base);
    let trim = M::new(stripe);
    let dark = M::new(RUBBER);
    let steel = M::new(SILVER);
    let glass = M::new(GLASS);
    shell(
        m,
        (0.19, 0.826, -2.26, 2.25),
        &[
            (0.305, 0.925, -2.39, 2.38, dark),
            (0.395, 0.942, -2.4, 2.4, paint),
            (0.452, 0.94, -2.39, 2.38, dark),
            (0.556, 0.935, -2.38, 2.37, paint),
            (0.582, 0.935, -2.38, 2.37, steel),
            (0.72, 0.935, -2.38, 2.37, trim),
            (0.74, 0.935, -2.38, 2.37, steel),
            (0.878, 0.925, -2.37, 2.36, paint),
            (0.936, 0.88, -2.29, 2.26, paint),
        ],
    );
    shell(
        m,
        (0.936, 0.866, -1.86, 1.29),
        &[
            (0.97, 0.858, -1.83, 1.25, steel),
            (1.445, 0.723, -1.23, 0.583, glass),
            (1.48, 0.72, -1.2, 0.545, steel),
            (1.538, 0.649, -1.093, 0.46, paint),
        ],
    );
    for s in [-1., 1.] {
        for (z, zt, w) in [
            (-1.713, -1.113, 0.136),
            (-1.28, -0.99, 0.039),
            (-0.31, -0.32, 0.097),
            (1.134, 0.47, 0.062),
        ] {
            m.beam(
                v(s * 0.859, 0.96, z),
                v(s * 0.724, 1.45, zt),
                w * 0.72,
                w,
                if w > 0.1 { paint } else { dark },
            );
        }
        for z in [-1.29, -0.28, 1.1] {
            m.beam(
                v(0.942 * s, 0.466, z),
                v(0.929 * s, 0.913, z),
                0.011,
                0.011,
                dark,
            );
        }
        for z in [-1.07, -0.091] {
            block(m, v(s * 0.94, 0.823, z), 0.034, 0.044, 0.19, steel);
        }
        for j in 0..19 {
            rect(
                m,
                v(s * 0.94, 0.613, -2.184 + j as f32 * 0.235),
                Z * 0.112,
                Y * 0.06,
                dark,
            );
            rect(
                m,
                v(s * 0.94, 0.688, -2.08 + j as f32 * 0.235),
                Z * 0.112,
                Y * 0.06,
                dark,
            );
        }
        rect(m, v(s * 0.945, 0.648, 0.417), Z * 0.89, Y * 0.179, trim);
        m.text(
            v(s * 0.948, 0.648, 0.417),
            -Z * s,
            Y,
            if medic {
                "救急医療"
            } else {
                "東京無線"
            },
            0.119,
            M::new(if stripe == YELLOW { RUBBER } else { WHITE }),
        );
        let a = v(s * 0.356, 0.984, 1.242);
        m.beam(a, a + v(0.29, 0.091, -0.113), 0.021, 0.018, dark);
        m.beam(
            a - X * 0.279 + Y * 0.082 - Z * 0.094,
            a + X * 0.373 + Y * 0.093 - Z * 0.109,
            0.026,
            0.023,
            dark,
        );
    }
    for i in 0..9 {
        let u = i as f32 * 0.048;
        let p = v(0.624, 0.99 + u, -1.81 + u * 1.263);
        m.beam(p, p - X * 1.248, 0.007, 0.007, M::new(0x263749));
    }
    let roof_width = if medic { 1.224 } else { 0.524 };
    block(
        m,
        v(0., 1.545, -0.33),
        roof_width + 0.028,
        0.026,
        0.21,
        dark,
    );
    block(
        m,
        v(0., 1.611, -0.33),
        roof_width,
        0.112,
        0.168,
        M::lit(if medic { 0xff2036 } else { 0xffd375 }, 1.62),
    );
    for s in [-1., 1.] {
        m.text(
            v(0., 1.611, -0.33 + s * 0.086),
            X * s,
            Y,
            if medic { "119" } else { "TAXI" },
            0.101,
            dark,
        );
    }
    let p = v(0.417, 1.071, 1.116);
    let up = v(0., 0.58, -0.814);
    rect(m, p, X * 0.312, up * 0.151, dark);
    m.text(
        p + Y * 0.004,
        X,
        up,
        if medic { "救急" } else { "空車" },
        0.122,
        M::lit(0xff2229, 3.4),
    );
    m.tube(
        v(-0.64, 0.954, -2.04),
        v(-0.646, 1.628, -2.314),
        0.012,
        0.003,
        6,
        dark,
    );
    details(m, 0.935, 2.37, 2.38, plate, false);
    taxi_glass(m, base, medic);
}

fn ambulance(m: &mut Mesh) {
    let paint = M::new(0xe9e7dc);
    let red = M::new(RED);
    let seal = M::new(RUBBER);
    shell(
        m,
        (0.18, 0.86, -2.32, 2.31),
        &[
            (0.31, 0.983, -2.417, 2.419, seal),
            (0.415, 0.995, -2.439, 2.457, paint),
            (0.87, 0.995, -2.44, 2.43, paint),
            (0.922, 0.997, -2.44, 2.412, red),
            (1.076, 0.997, -2.44, 2.383, red),
            (1.25, 0.998, -2.44, 2.331, paint),
            (1.962, 0.943, -2.426, 1.763, paint),
            (2.05, 0.915, -2.404, 1.714, paint),
            (2.2, 0.859, -2.334, 1.587, paint),
        ],
    );
    details(m, 0.995, 2.443, 2.441, "11-92", true);
    for s in [-1., 1.] {
        let panel = |u: f32, h: f32| v(s * (1.004 - 0.077 * h), 1.25 + h, u);
        for (rear, front, top) in [
            (-2.271, -0.975, -0.975),
            (-0.929, 0.456, 0.456),
            (0.54, 2.188, 1.61),
        ] {
            m.quad(
                panel(rear, 0.),
                panel(front, 0.),
                panel(top, 0.641),
                panel(rear, 0.641),
                M::new(GLASS),
            );
            let mid = panel((rear + front) * 0.5, 0.28) + s * X * 0.006;
            if rear < 0. {
                m.text(
                    mid,
                    -Z * s,
                    v(-0.077 * s, 1., 0.),
                    if rear < -1. {
                        "救急"
                    } else {
                        "東京消防庁"
                    },
                    0.167,
                    M::lit(WHITE, 0.22),
                );
            }
            block(
                m,
                v(1.004 * s, 1.146, rear + 0.123),
                0.03,
                0.049,
                0.178,
                seal,
            );
            m.beam(
                v(0.999 * s, 0.484, rear - 0.022),
                v(1.003 * s, 1.237, rear - 0.022),
                0.012,
                0.012,
                seal,
            );
        }
        m.text(
            v(1.002 * s, 0.991, -0.006),
            -Z * s,
            Y,
            "AMBULANCE    119",
            0.106,
            M::new(WHITE),
        );
        block(
            m,
            v(s * 0.578, 2.175, 1.436),
            0.512,
            0.195,
            0.49,
            M::lit(RED, 0.84),
        );
        block(
            m,
            v(s * 0.642, 2.167, -2.177),
            0.377,
            0.163,
            0.38,
            M::lit(RED, 0.76),
        );
        block(
            m,
            v(s * 0.59, 1.592, -2.435),
            0.51,
            0.575,
            0.055,
            M::new(GLASS),
        );
        block(
            m,
            v(s * 0.894, 1.204, -2.436),
            0.114,
            0.525,
            0.058,
            M::lit(RED, 0.68),
        );
    }
    m.quad(
        v(-0.855, 1.25, 2.34),
        v(0.855, 1.25, 2.34),
        v(0.801, 1.936, 1.79),
        v(-0.801, 1.936, 1.79),
        M::new(GLASS),
    );
    m.text(
        v(0., 0.993, -2.445),
        -X,
        Y,
        "東京消防庁",
        0.109,
        M::new(WHITE),
    );
    m.text(
        v(0., 0.989, 2.416),
        X,
        v(0., 1., -0.18),
        "AMBULANCE",
        0.131,
        M::new(WHITE),
    );
    block(m, v(0., 2.211, -0.385), 1.19, 0.172, 1.251, M::new(WHITE));
    for i in -5..=5 {
        slab(
            m,
            0.,
            2.3,
            -0.385 + 0.08 * i as f32,
            0.953,
            0.035,
            M::new(IRON),
        )
    }
}

const RESCUE: (f32, f32, f32) = (-9., -9., -1.556);
pub fn animate(m: &mut Mesh, time: f32) {
    fit_height(m, 2.30, 2.15, |m| strobes(m, time));
}
fn strobes(m: &mut Mesh, time: f32) {
    let (x, z, a) = RESCUE;
    m.push(v(x, 0., z), yaw(a), 1.);
    for s in [-1., 1.] {
        let phase = (time * 1.32 + if s > 0. { 0.5 } else { 0. }).fract();
        if phase < 0.103 || (0.172..0.283).contains(&phase) {
            let flash = M::lit(0xff0a19, 10.);
            block(m, v(s * 0.578, 2.214, 1.436), 0.508, 0.137, 0.494, flash);
            block(m, v(-s * 0.642, 2.205, -2.177), 0.382, 0.105, 0.384, flash);
            block(m, v(s * 0.36, 0.777, 2.473), 0.156, 0.077, 0.038, flash);
            for off in [-2., 2.] {
                m.light(v(s * off * 0.389, 2.41, off), 0xff1023, 6.5, 6.);
            }
        }
    }
    m.pop();
}

fn shelter(m: &mut Mesh, hospital: bool) {
    notice(m);
    let steel = M::new(IRON);
    let silver = M::new(SILVER);
    let cyan = M::lit(0xa6faff, 2.);
    // A closed shelter, with tape across the front of the solid cover.
    // The public-facing edge lines up with the collision box at local +Z.
    for s in [-1., 1.] {
        let x = s * 1.832;
        block(m, v(x, 1.181, 0.867), 0.073, 2.341, 0.073, steel);
        for h in [0.233, 0.923] {
            block(m, v(x, h, 0.156), 0.069, 0.051, 1.421, steel);
        }
        let up = v(-s * 0.173, 0.985, 0.);
        let right = v(0.985, s * 0.173, 0.);
        let p = v(0., 1.164, 0.92 + s * 0.012);
        rect(m, p, right * 3.844, up * 0.135, M::new(0xe6ba42));
        for j in -2..=2 {
            let q = p + right * (j as f32 * 0.733) + Z * 0.002;
            m.text(q, right, up, "立入禁止", 0.077, M::new(RUBBER));
            for k in [-1., 1.] {
                rect(
                    m,
                    q + right * (k * 0.264),
                    right * 0.039,
                    up * 0.135 - right * 0.062,
                    M::new(RUBBER),
                );
            }
        }
    }
    for s in [-1., 1.] {
        let x = s * 1.781;
        block(m, v(x, 1.163, -0.55), 0.116, 2.319, 0.116, steel);
        block(m, v(x, 0.117, -0.55), 0.166, 0.233, 0.166, silver);
        m.beam(v(x, 1.571, -0.55), v(x, 2.303, 0.444), 0.075, 0.075, steel);
        block(m, v(x, 2.285, 0.08), 0.105, 0.138, 1.652, silver);
    }
    for i in -1..=1 {
        let x = i as f32 * 1.098;
        block(
            m,
            v(x, 1.281, -0.574),
            1.071,
            1.827,
            0.037,
            M::new(0x253745),
        );
        for j in 0..8 {
            rect(
                m,
                v(x, 0.943 + 0.055 * j as f32, -0.55),
                X * 1.066,
                Y * 0.023,
                silver,
            );
        }
    }
    block(m, v(0., 2.372, 0.), 3.95, 0.101, 1.906, steel);
    block(m, v(0., 2.343, 0.929), 3.96, 0.204, 0.081, silver);
    block(m, v(0., 2.293, 0.413), 3.329, 0.06, 0.082, cyan);
    block(m, v(0., 2.18, 0.953), 3.317, 0.312, 0.064, M::new(0x055361));
    m.text(
        v(-0.352, 2.181, 0.987),
        X,
        Y,
        if hospital {
            "都営バス   白銀病院前"
        } else {
            "都営バス   月白駅前"
        },
        0.188,
        M::lit(0xfafffe, 0.82),
    );
    m.text(v(1.103, 2.181, 0.987), X, Y, "03", 0.239, cyan);
    for x in [-1.277, -0.563, 0.151] {
        block(m, v(x, 0.215, 0.035), 0.121, 0.401, 0.325, steel);
        block(m, v(x, 0.457, 0.034), 0.67, 0.093, 0.49, M::new(0x408689));
        block(m, v(x, 0.732, -0.201), 0.67, 0.471, 0.075, M::new(0x39787f));
    }
    block(m, v(1.124, 1.265, -0.453), 0.986, 1.759, 0.139, silver);
    block(
        m,
        v(1.124, 1.265, -0.375),
        0.904,
        1.654,
        0.032,
        M::lit(0xf0f5e4, 0.433),
    );
    m.text(v(1.12, 1.944, -0.356), X, Y, "終点  03", 0.109, steel);
    for i in 0..24 {
        let y = 1.79 - i as f32 * 0.054;
        let ink = if i % 6 == 0 { M::new(RED) } else { steel };
        rect(m, v(0.989, y, -0.354), X * 0.534, Y * 0.014, ink);
        if i % 4 != 0 {
            rect(m, v(1.426, y, -0.354), X * 0.139, Y * 0.016, ink)
        }
    }
    m.light(v(0., 2.07, 0.443), 0x81f0ff, 3.8, 4.91);
}

fn cone(m: &mut Mesh, p: Vec3) {
    let orange = M::new(0xf34d1b);
    block(m, p + Y * 0.037, 0.37, 0.068, 0.37, M::new(RUBBER));
    let mut prev = 0.073;
    let radius = |h| 0.171 - 0.193 * h;
    for (i, h) in [0.249, 0.33, 0.442, 0.508, 0.71].into_iter().enumerate() {
        m.tube(
            p + Y * prev,
            p + Y * h,
            radius(prev),
            radius(h),
            12,
            if i % 2 == 0 {
                orange
            } else {
                M::lit(WHITE, 0.338)
            },
        );
        prev = h;
    }
}
fn cordon(m: &mut Mesh) {
    let black = M::new(RUBBER);
    let white = M::lit(WHITE, 0.21);
    for x in [-1.42, 1.42] {
        for s in [-1., 1.] {
            let a = v(x, 0.064, 0.625 * s);
            m.beam(a, v(x, 1.292, -0.157 * s), 0.128, 0.107, M::new(YELLOW));
            block(m, a, 0.625, 0.099, 0.332, black);
        }
        block(m, v(x, 1.302, 0.), 0.197, 0.078, 0.213, black);
        m.tube(
            v(x, 1.35, 0.),
            v(x, 1.525, 0.),
            0.108,
            0.085,
            12,
            M::lit(0xff4614, 2.48),
        );
    }
    for (z, y) in [(0.243, 0.95), (0.482, 0.477), (-0.362, 0.695)] {
        block(m, v(0., y, z), 3.679, 0.243, 0.056, M::new(0xc8261d));
        for x in -5..=5 {
            for s in [-1., 1.] {
                rect(
                    m,
                    v(x as f32 * 0.317, y, z + 0.03 * s),
                    X * 0.153,
                    Y * 0.242 - X * 0.129,
                    white,
                );
            }
        }
    }
    block(m, v(0., 1.123, 0.302), 1.272, 0.527, 0.038, black);
    block(m, v(0., 1.123, 0.325), 1.215, 0.464, 0.03, white);
    m.text(
        v(0., 1.121, 0.342),
        X,
        Y,
        "立入禁止",
        0.25,
        M::new(0xae1012),
    );
    for x in [-1.75, 1.75] {
        cone(m, v(x, 0.016, 0.704))
    }
}

fn signal(m: &mut Mesh, s: f32, north: bool, hospital: bool) {
    let steel = M::new(0x576576);
    let dark = M::new(0x1d2532);
    let white = M::lit(0xf4ffff, 0.492);
    m.tube(Vec3::ZERO, Y * 6.78, 0.123, 0.092, 12, steel);
    for (h, r) in [
        (0.034, 0.245),
        (0.158, 0.159),
        (1.84, 0.139),
        (3.24, 0.139),
        (5.34, 0.131),
        (6.46, 0.127),
    ] {
        m.tube(Y * h, Y * (h + 0.084), r, r, 12, dark);
    }
    block(m, v(0., 1.056, 0.), 0.335, 1.281, 0.414, steel);
    for i in 0..12 {
        rect(
            m,
            v(0., 0.647 + 0.032 * i as f32, 0.209),
            X * 0.238,
            Y * 0.013,
            dark,
        );
    }
    let a = Y * 5.32;
    let b = a + X * (4.242 * s);
    m.tube(a, b, 0.074, 0.054, 10, steel);
    m.tube(Y * 6.441, a + X * (2.784 * s), 0.031, 0.031, 8, steel);
    let c = a + X * (3.477 * s) + Z * 0.199;
    block(m, c, 1.522, 0.571, 0.234, steel);
    block(m, c + Z * 0.13, 1.476, 0.525, 0.065, dark);
    for i in -1..=1 {
        let p = c + v(i as f32 * 0.469, 0., 0.16);
        m.tube(p, p + Z * 0.059, 0.204, 0.204, 18, M::new(RUBBER));
        let active = i == if north { 1 } else { -1 };
        let lens = if active {
            M::lit(if north { 0xff1520 } else { 0x21ffce }, 4.781)
        } else {
            M::new([0x13403e, 0x3b291e, 0x461b25][(i + 1) as usize])
        };
        m.tube(p + Z * 0.057, p + Z * 0.069, 0.159, 0.159, 20, lens);
        for j in 0..10 {
            let arc = |u: f32| p + v(u.cos(), u.sin(), 0.) * 0.198;
            let p0 = arc(j as f32 * PI * 0.1);
            let p1 = arc((j + 1) as f32 * PI * 0.1);
            m.quad(p0, p1, p1 + Z * 0.242, p0 + Z * 0.242, dark);
        }
    }
    let d = v(0.327 * s, 2.757, 0.041);
    m.beam(Y * 2.757, d, 0.121, 0.12, dark);
    block(m, d, 0.416, 0.83, 0.239, steel);
    block(m, d + Z * 0.139, 0.347, 0.746, 0.062, dark);
    let p = d + v(0., if north { 0.182 } else { -0.182 }, 0.176);
    let lamp = M::lit(if north { 0xff2020 } else { 0x2bfac1 }, 2.871);
    m.tube(
        p + Y * 0.073,
        p + Y * 0.073 + Z * 0.009,
        0.032,
        0.032,
        8,
        lamp,
    );
    block(m, p, 0.054, 0.083, 0.007, lamp);
    for s in [-1., 1.] {
        m.beam(
            p + v(0.029 * s, 0.034, 0.),
            p + v(0.057 * s, -0.028, 0.),
            0.018,
            0.018,
            lamp,
        );
        m.beam(
            p + v(0.014 * s, -0.037, 0.),
            p + v(0.034 * s, -0.113, 0.),
            0.019,
            0.021,
            lamp,
        );
    }
    let panel = v(1.501 * s, 4.683, 0.164);
    block(m, panel, 2.213, 0.742, 0.069, white);
    block(m, panel + Z * 0.043, 2.154, 0.683, 0.041, M::new(0x123d89));
    for off in [-0.721, 0.721] {
        block(m, panel + v(off, 0.472, -0.074), 0.049, 0.359, 0.039, steel);
    }
    m.text(
        panel + v(0.236, 0.116, 0.067),
        X,
        Y,
        if hospital {
            "白銀総合病院"
        } else {
            "月白駅"
        },
        0.25,
        white,
    );
    m.text(
        panel + v(0.236, -0.151, 0.067),
        X,
        Y,
        if hospital {
            "SHIROGANE MED"
        } else {
            "TSUKISHIRO STA"
        },
        0.125,
        white,
    );
    let q = panel + v(-0.721, -0.044, 0.066);
    rect(m, q, X * 0.075, Y * 0.279, white);
    m.tri(
        q + Y * 0.256,
        q + v(-0.177, 0.041, 0.),
        q + v(0.177, 0.041, 0.),
        white,
    );
    let sign = v(0., 3.696, 0.156);
    if s > 0. {
        for (i, (r, t)) in [(0.477, white), (0.437, M::new(RED))]
            .into_iter()
            .enumerate()
        {
            let a = sign + Z * (i as f32 * 0.004);
            m.tri(
                a - Y * r,
                a + v(0.866, 0.5, 0.) * r,
                a + v(-0.866, 0.5, 0.) * r,
                t,
            )
        }
        m.text(sign + Z * 0.011, X, Y, "止まれ", 0.132, white);
    } else {
        m.tube(sign, sign + Z * 0.064, 0.331, 0.331, 20, M::new(RED));
        m.tube(sign + Z * 0.064, sign + Z * 0.075, 0.257, 0.257, 20, white);
        m.text(sign + Z * 0.077, X, Y, "40", 0.272, M::new(0x173774));
    }
}

fn umbrella(m: &mut Mesh, p: Vec3, a: f32, col: u32) {
    m.push(p, yaw(a), 1.);
    let frame = M::new(0x85909a);
    let cap = M::new(col);
    let edge = M::new(0xc9c6b5);
    // The snapped shaft runs out through the ripped panel and lies flat.
    let joint = v(-0.094, 0.025, 0.223);
    m.tube(joint, Y * 0.205, 0.011, 0.011, 7, frame);
    let mut pt = v(-0.324, 0.014, 0.743);
    m.tube(joint, pt, 0.011, 0.011, 7, frame);
    for j in 1..=8 {
        let b = PI * j as f32 / 8.;
        let end = v(-0.266 - 0.058 * b.cos(), 0.014, 0.743 + 0.067 * b.sin());
        m.beam(pt, end, 0.025, 0.024, M::new(0x765337));
        pt = end;
    }
    let mut last = Vec3::ZERO;
    for i in 0..=8 {
        let dir = radial(i as f32 * TAU / 8.);
        let rim = dir * 0.579 + Y * if i == 2 { 0.127 } else { 0. };
        let mid = dir * 0.348 + Y * 0.138;
        m.beam(Y * 0.181, mid, 0.012, 0.013, frame);
        m.beam(mid, rim, 0.012, 0.013, frame);
        m.beam(Y * 0.104, mid, 0.009, 0.009, frame);
        if i != 0 && i != 3 {
            let prev = radial((i - 1) as f32 * TAU / 8.) * 0.348 + Y * 0.138;
            m.tri(Y * 0.182, prev, mid, cap);
            m.quad(prev, mid, mid.lerp(rim, 0.93), prev.lerp(last, 0.93), cap);
            m.quad(prev.lerp(last, 0.93), mid.lerp(rim, 0.93), rim, last, edge);
        }
        last = rim;
    }
    m.pop();
}

fn debris(m: &mut Mesh, r: &mut Rand) {
    for (x, z, a, col) in [
        (-3.453, 6.892, -1.528, 0x2a384a),
        (5.167, 2.767, 1.041, 0x9c1724),
        (2.183, -10.862, 2.373, 0xa9bccc),
        (-9.891, -4.812, 0.439, 0x107573),
        (-13.92, 10.21, 1.814, 0xc2c9d4),
    ] {
        umbrella(m, v(x, if x < -13. { 0.033 } else { 0.019 }, z), a, col);
    }
    for j in 0..193 {
        let x = r.range(-17., 17.);
        let z = r.range(-17., 17.);
        if x.abs() < 1.51 && z > 4. && z < 10. {
            continue;
        }
        let h = if x.abs() > 13. || z.abs() > 13. {
            0.028
        } else {
            0.009
        };
        let p = v(x, h + j as f32 * 0.000009, z);
        let q = yaw(r.unit() * TAU);
        let col = r.pick(&[0x929995, 0xa7adbb, 0xb7aa90, 0x7f919c]);
        if j % 8 == 0 {
            let a = p + Y * 0.038;
            let dir = q * X;
            m.tube(a, a + dir * 0.137, 0.038, 0.038, 8, M::new(SILVER));
            m.tube(
                a + dir * 0.009,
                a + dir * 0.126,
                0.039,
                0.039,
                8,
                M::new(r.pick(&[RED, 0x216fa7, 0x219071])),
            );
        } else {
            let s = r.range(0.18, 1.);
            let page = Y * 0.002;
            rect(m, p, q * X * (0.215 * s), q * Z * (0.289 * s), M::new(col));
            let ink = M::new(r.pick(&[0xa62c3b, IRON, 0x377273]));
            for i in 0..6 {
                let z = if i == 0 {
                    -0.096
                } else {
                    i as f32 * 0.024 - 0.051
                };
                let h = if i == 0 { 0.043 } else { 0.008 };
                rect(
                    m,
                    p + page + q * Z * (z * s),
                    q * X * (0.161 * s),
                    q * Z * (h * s),
                    ink,
                );
            }
        }
    }
}

// A crimson umbel with reflexed petals and filaments that curl upward.
fn flower(m: &mut Mesh, r: &mut Rand, p: Vec3, h: f32, a: f32) {
    let s = (h * 0.7 + 0.49) * r.range(0.83, 1.27);
    let bend = radial(a) * h * r.range(0.06, 0.412);
    let top = p + Y * h + bend;
    let green = M::new(0x42603d);
    let joint = p + Y * h * 0.55 + bend * 0.235;
    m.tube(p, joint, 0.008, 0.006, 4, green);
    m.tube(joint, top, 0.006, 0.005, 4, M::new(0x983932));
    for j in 0..4 {
        let d = radial(a + j as f32 * 1.71);
        let mid = p + (Y * 0.216 + d * 0.087) * s;
        let w = d.cross(Y) * 0.021 * s;
        let t = M::new(r.pick(&[0x27413a, 0x2a5047, 0x38524a]));
        m.tri(p, mid + w, mid - w, t);
        m.tri(
            mid - w,
            mid + w,
            p + (d * 0.229 + Y * r.range(0.1, 0.39)) * s,
            t,
        );
    }
    let scarlet = M::lit(
        r.pick(&[0xf3161e, 0xf7212a, 0xe20822, 0xff101e]),
        r.range(0.55, 1.35),
    );
    let hot = M::lit(0xff4435, 1.63);
    let stamen = M::lit(0xff4032, 1.38);
    let pollen = M::lit(0xffbc61, 2.04);
    for i in 0..6 {
        let angle = a + i as f32 * TAU / 6.;
        let d = radial(angle) * s;
        let w = d.cross(Y);
        let base = top + d * 0.072 + Y * (0.041 * s);
        m.tri(top, base + w * 0.017, base - w * 0.017, scarlet);
        for petal in -1..=1 {
            let t = petal as f32;
            let side = radial(angle + t * 0.719) * s;
            let width = side.cross(Y) * 0.016;
            let lift = Y * s;
            let mid = base + side * 0.047 + lift * (0.032 + t * 0.019);
            let turn = mid + side * 0.039 - lift * 0.038;
            let tip = turn - side * 0.028 - lift * 0.042;
            m.tri(base, mid - width, mid + width, scarlet);
            m.quad(
                mid - width,
                mid + width,
                turn + width * 0.537,
                turn - width * 0.537,
                scarlet,
            );
            m.tri(turn - width * 0.537, turn + width * 0.537, tip, hot);
            let u = base + side * 0.07 + lift * 0.047;
            let b = u + side * 0.038 + lift * r.range(0.056, 0.116);
            let e = width * 0.161;
            m.quad(base - e, base + e, u + e, u - e, stamen);
            m.quad(u - e, u + e, b + e, b - e, stamen);
            m.tri(b - e * 2.6, b + e * 2.6, b + lift * 0.012, pollen);
        }
    }
}

fn infest(m: &mut Mesh, r: &mut Rand) {
    for &(x, z, w, d, count) in &[
        (-2.36, 3.83, 0.619, 0.485, 9),
        (3.97, 6.47, 0.614, 0.381, 6),
        (-4.91, 8.12, 0.927, 0.552, 11),
        (5.79, -2.54, 1.37, 0.48, 19),
        (-5.78, -8.719, 1.04, 0.925, 27),
        (-6.73, -6.78, 0.599, 0.821, 12),
        (-3.51, -11.16, 0.723, 0.421, 12),
        (3.85, -12.65, 1.09, 0.717, 16),
        (-3.56, -16.63, 1.66, 0.618, 23),
        (3.56, -16.631, 1.693, 0.739, 23),
        (-13.89, 0.44, 1.165, 0.77, 17),
        (14.42, -0.233, 0.782, 0.689, 17),
        (6.94, 10.86, 1.143, 0.84, 13),
        (-8.429, 11.432, 1.153, 0.691, 13),
        (12.49, 13.162, 0.75, 0.891, 8),
        (9.241, -14.22, 0.89, 0.452, 10),
        (-11.87, -11.951, 0.756, 1.117, 15),
        (-1.04, 15.64, 0.98, 0.639, 11),
        (1.728, -0.834, 0.341, 0.326, 4),
    ] {
        let y = if f32::abs(x) > 13. || f32::abs(z) > 13. {
            0.029
        } else {
            0.011
        };
        let center = v(x, y, z);
        stain(m, r, center, w, d, 34, M::wet(0x561325));
        stain(
            m,
            r,
            center + Y * 0.0005,
            w * 0.717,
            d * 0.833,
            25,
            M::wet(0x35101b),
        );
        for i in 0..59 {
            let a = radial(r.unit() * TAU);
            let p =
                center + a * v(w, 0., d) * r.range(0.47, 2.41) + Y * (0.002 + i as f32 * 0.000023);
            if i % 2 == 0 {
                let radius = r.range(0.014, 0.077);
                stain(m, r, p, radius, radius * 1.41, 8, M::wet(0x781326));
            } else {
                let dir = radial(r.unit() * TAU);
                let side = dir.cross(Y);
                let shade = M::lit(r.pick(&[0xc41327, 0xda0711, 0xbe0b21, 0xa20626]), 0.463);
                m.quad(
                    p - dir * 0.058,
                    p + side * 0.023,
                    p + dir * 0.043 + Y * 0.015,
                    p - side * 0.019,
                    shade,
                );
            }
        }
        for _ in 0..count {
            let a = r.unit() * TAU;
            let dist = r.unit().sqrt();
            let h = (1. - dist * 0.428) * r.range(0.367, 0.911);
            let p = center + radial(a) * dist * v(w, 0., d);
            flower(m, r, p, h, a);
        }
    }
}

// Keep the roof, lights and camera occluders at the same height as the
// collision boxes. Inverse-transpose normals preserve the curved highlights.
fn fit_height(m: &mut Mesh, from: f32, to: f32, draw: impl FnOnce(&mut Mesh)) {
    let first = m.vertices.len();
    let lights = m.lights.len();
    draw(m);
    let k = to / from;
    for vertex in &mut m.vertices[first..] {
        vertex.pos[1] *= k;
        let n = Vec3::from_array(vertex.normal);
        vertex.normal = v(n.x, n.y / k, n.z).normalize_or_zero().to_array();
    }
    for (point, _) in &mut m.lights[lights..] {
        point[1] *= k;
    }
}
pub fn build(m: &mut Mesh, map_id: u8) {
    let hospital = map_id == 3;
    let mut r = Rand(0xf344ab2d);
    asphalt(m, &mut r);
    sidewalks(m, &mut r);
    debris(m, &mut r);
    infest(m, &mut r);
    if hospital {
        snow(m);
    }
    m.push(v(3.492, 0.009, 5.219), yaw(-0.472), 1.);
    luggage(m, hospital);
    m.pop();
    drag_marks(m, v(3.196, 0.018, 5.054), -0.236, 1.08);
    drag_marks(m, v(-5.841, 0.017, -8.58), -1.132, 1.11);

    for (x, z, a, base, trim, plate) in [
        (-7., 5., 0.059, 0x128776, YELLOW, "70-31"),
        (7., -5., PI - 0.066, 0x242935, 0xac282f, "10-46"),
        (10., 10., -FRAC_PI_2 - 0.072, 0xe8a72e, 0x156588, "53-65"),
    ] {
        m.push(v(x, 0., z), yaw(a), 1.);
        slab(m, 0., 0.014, 0., 2.044, 4.758, M::wet(0x10141c));
        let medic = hospital && x < 9.;
        let (base, trim) = if medic {
            (0xe5edeb, 0x118d90)
        } else {
            (base, trim)
        };
        fit_height(m, 1.667, 1.5, |m| {
            taxi(m, base, trim, plate, medic);
            if x < 0. {
                collision_traces(m);
            }
        });
        m.light(v(0., 0.852, 2.936), 0xd6eeff, 3.274, 4.94);
        if x == 7. {
            m.light(v(0., 0.843, -2.787), 0xff1429, 3.521, 4.88)
        }
        m.pop();
    }
    let (x, z, a) = RESCUE;
    m.push(v(x, 0., z), yaw(a), 1.);
    slab(m, 0., 0.014, 0., 2.077, 4.837, M::wet(0x10141c));
    fit_height(m, 2.30, 2.15, |m| {
        ambulance(m);
        ambulance_damage(m);
    });
    m.pop();
    m.push(v(-15., 0., -2.), yaw(FRAC_PI_2), 1.);
    fit_height(m, 2.445, 2.25, |m| shelter(m, hospital));
    m.pop();
    m.push(v(15., 0., 2.), yaw(-FRAC_PI_2), 1.);
    fit_height(m, 1.525, 1.05, cordon);
    m.pop();

    for (p, s, north) in signals() {
        m.push(p, yaw(if north { 0. } else { PI }), 1.);
        signal(m, s, north, hospital);
        m.pop();
    }
    for (x, z) in [
        (-11.841, -8.166),
        (-11.528, -6.24),
        (-10.313, -5.103),
        (12.17, 2.41),
        (11.14, 3.17),
        (-14.06, -4.719),
        (6.791, 11.671),
    ] {
        cone(m, v(x, 0.015, z));
    }
}

// A stone impact radiates outwards in the plane of the glass.
fn windshield(m: &mut Mesh, p: Vec3, up: Vec3) {
    let mut r = Rand(0x1971bed);
    let edge = M::lit(0x99becd, 0.157);
    let mut rings = [[Vec3::ZERO; 4]; 11];
    for (i, spoke) in rings.iter_mut().enumerate() {
        let a = i as f32 * TAU / 11.;
        let mut q = p;
        for (j, d) in [0.042, 0.082, 0.148, 0.278].into_iter().enumerate() {
            let t = a + r.range(-0.132, 0.132);
            let end = p + (X * t.cos() + up * t.sin()) * d * r.range(0.763, 1.153);
            spoke[j] = end;
            let w = (X * t.sin() - up * t.cos()) * (0.004 - 0.00093 * j as f32);
            m.quad(q - w, q + w, end + w, end - w, edge);
            q = end;
        }
    }
    for i in 0..11 {
        let next = (i + 1) % 11;
        m.tri(
            p,
            rings[i][0],
            rings[next][0],
            M::new(r.pick(&[0x8ba4b0, 0x0a131c, 0x72909f])),
        );
        for (&a, &b) in rings[i][1..3].iter().zip(&rings[next][1..3]) {
            if r.unit() > 0.37 {
                m.quad(a, b, b.lerp(p, 0.031), a.lerp(p, 0.031), edge);
            }
        }
    }
}

fn collision_traces(m: &mut Mesh) {
    let mut r = Rand(0x981a2356);
    // In taxi space, rear tyre marks veer towards the crossing.
    for x in [-0.879, 0.879] {
        let path = |u: f32| v(x + u * u * 0.035, 0.004, -1.529 - u);
        for j in 0..34 {
            let a = path(j as f32 * 0.222);
            let b = path((j + 1) as f32 * 0.222);
            stroke(m, a, b, 0.146, M::wet(0x1d2430));
            for off in [-0.077, 0.077] {
                stroke(
                    m,
                    a + X * off,
                    b + X * off,
                    r.range(0.007, 0.041),
                    M::wet(0x161e28),
                );
            }
        }
    }
    // Shattered glass and petals on the bonnet.
    for i in 0..105 {
        let center = if i < 48 {
            v(r.range(-0.791, 0.65), 0.939, r.range(1.35, 2.133))
        } else {
            v(r.range(0.954, 1.814), 0.012, r.range(-1.63, 1.83))
        };
        let dir = radial(r.unit() * TAU);
        let side = dir.cross(Y);
        let t = M::lit(
            r.pick(&[0xa9d2e4, 0x627382, 0x8fb3c9, 0xc10927, 0xfc1230]),
            0.244,
        );
        m.tri(
            center - dir * 0.05,
            center + side * 0.019,
            center + dir * 0.031 + Y * r.range(0.01, 0.038),
            t,
        );
    }
    windshield(m, v(-0.307, 1.217, 0.911), v(0., 0.58, -0.814));
}

fn ambulance_damage(m: &mut Mesh) {
    // Parallel drips under a hand dragged along the rear quarter panel.
    let mut r = Rand(0xd46e13);
    let blood = M::new(0x751725);
    let p = v(1.007, 1.19, -1.663);
    for i in 0..29 {
        let a = radial(i as f32 * TAU / 29.);
        let b = radial((i + 1) as f32 * TAU / 29.);
        let profile = |u: Vec3| Y * (u.x * 0.064) + Z * (u.z * 0.053);
        m.tri(p, p + profile(a), p + profile(b), blood);
        let q = p + Z * r.range(-0.068, 0.057);
        let end = q - Y * r.range(0.071, 0.372) - Z * 0.044;
        m.tri(q - Z * 0.006, q + Z * 0.007, end, blood);
    }
    for (z, h) in [
        (-0.041, 0.131),
        (-0.016, 0.142),
        (0.011, 0.133),
        (0.036, 0.117),
        (0.059, 0.043),
    ] {
        let end = p + Z * (1.561 * z - 0.021) + Y * h;
        let start = p + Z * z;
        m.quad(
            start - Z * 0.01,
            start + Z * 0.01,
            end + Z * 0.007,
            end - Z * 0.007,
            blood,
        );
    }
    for _ in 0..64 {
        let q = p + Z * r.range(-0.521, 0.534) - Y * r.range(-0.06, 0.354);
        let w = r.range(0.002, 0.016);
        m.tri(q - Z * w, q + Z * w, q - Y * w * 2.7, blood);
    }
    windshield(m, v(0.226, 1.596, 2.069), v(0., 0.78, -0.625));
}

/// Plaza dressing follows the function of each terminus. Keep all raised
/// geometry bound to the six colliders shared with melee and navigation.
pub fn forecourt(m: &mut Mesh, map: &crate::district::District) {
    let id = map.id;
    let mut rng = Rand(map.seed as u32 | 1);
    let base = match id {
        1 => 0x253542,
        2 => 0x392434,
        4 => 0x342429,
        _ => 0x41324d,
    };
    let warm = crate::district::COLORS[id as usize];
    let fill = M::wet(base);
    let gold = M::lit(warm, 0.95);
    let steel = M::new(0x181826);
    slab(m, 0., 0., 0., 38., 38., fill);
    let step = if id == 2 { 1. } else { 2. };
    for i in -18..=18 {
        let z = i as f32 * step;
        if z.abs() >= 19. {
            continue;
        }
        slab(m, 0., 0.001, z, 38., 0.023, steel);
        slab(m, z, 0.002, 0., 0.035, 38., steel);
        if id == 2 {
            for side in [-1., 1.] {
                slab(m, side * 3.83, 0.006, z, 0.12, 0.92, gold);
                slab(m, side * 4.08, 0.006, z, 0.13, 0.9, M::lit(0xb7331e, 0.55));
                for _ in 0..6 {
                    let p = v(rng.range(3.2, 16.) * side, 0.012, z + rng.unit());
                    rect(
                        m,
                        p,
                        X * 0.113,
                        Z * 0.047,
                        M::lit(rng.pick(&[0xef3150, 0xff8b53, 0x8e1731]), 0.56),
                    );
                }
            }
        }
    }
    if id == 5 {
        for r in [3.4, 3.55, 8., 12., 12.3, 16., 17.] {
            for i in 0..128 {
                let p = radial(i as f32 * TAU / 128.);
                let q = radial((i + 1) as f32 * TAU / 128.);
                stroke(
                    m,
                    p * r + Y * 0.009,
                    q * r + Y * 0.009,
                    0.08,
                    if i % 4 == 1 {
                        M::lit(0xa460ff, 1.3)
                    } else {
                        gold
                    },
                );
            }
        }
        for k in 0..20 {
            let p = radial(k as f32 * TAU / 20.) * 14. + Y * 0.01;
            for j in 0..10 {
                let dir = |i: i32| {
                    radial(PI * 0.5 + i as f32 * PI / 5.) * if i % 2 == 0 { 0.95 } else { 0.39 }
                };
                m.tri(p, p + dir(j), p + dir(j + 1), M::lit(0xffbe5a, 0.93));
            }
        }
    }
    if id == 1 || id == 4 {
        for side in [-1., 1.] {
            for d in [3.2, 4.46, 11.9, 13.16] {
                slab(m, side * d, 0.004, 0., 0.25, 38., steel);
                slab(m, side * d, 0.01, 0., 0.107, 38., M::lit(0x8c8985, 0.37));
            }
            for j in -16..=16 {
                let z = j as f32 * 1.12;
                let x = side * 5.38;
                stroke(
                    m,
                    v(x, 0.009, z - 0.29),
                    v(x + 0.62 * side, 0.009, z + 0.25),
                    0.33,
                    gold,
                );
                slab(m, side * 13.66, 0.012, z, 0.07, 0.92, M::lit(warm, 1.9));
            }
            for z in [-14., -3., 11.] {
                m.text(
                    v(side * 8., 0.023, z),
                    X,
                    -Z,
                    if id == 1 { "CARGO  07" } else { "DANGER" },
                    0.66,
                    gold,
                );
            }
        }
    }
    for &b in map.blocks.iter().filter(|b| b.kind == 7) {
        let mut c = b;
        c.kind = match id {
            1 => 1,
            2 => 3,
            4 => 2,
            _ => 1,
        };
        crate::districts::cover(m, c, id);
        if id == 2 {
            for j in -2..=2 {
                let p = v(b.x, 0., b.z) + if b.w > b.d { X } else { Z } * (j as f32 * 0.585);
                let y = 0.69;
                for side in [-1., 1.] {
                    let q = p + if b.w > b.d {
                        Z * (b.d - 0.305)
                    } else {
                        X * (b.w - 0.305)
                    } * (0.5 * side);
                    m.ball(
                        q + Y * y,
                        v(0.207, 0.35, 0.207),
                        9,
                        5,
                        M::lit(0xff3a19, 2.12),
                    );
                    for i in -3..=3 {
                        let r = 0.215 * (1. - (i as f32 / 3.7).powi(2)).sqrt();
                        m.tube(
                            q + Y * (y + i as f32 * 0.09),
                            q + Y * (y + i as f32 * 0.09 + 0.02),
                            r,
                            r,
                            10,
                            steel,
                        );
                    }
                }
            }
        }
        m.light(b.top() + Y * 0.3, warm, 3.3, 6.);
    }
    if id == 2 {
        infest(m, &mut rng);
    }
    if id == 4 || id == 1 {
        debris(m, &mut rng);
    }
    for (x, z, a) in [
        (-3.185, 4.873, 0.36),
        (4.715, -2.728, -1.334),
        (-8.672, -6.811, 0.772),
        (6.413, 12.186, 1.37),
    ] {
        m.push(v(x, 0.024, z), yaw(a), 1.);
        if matches!(id, 2 | 5) {
            festival_mask(m, id == 5);
        } else {
            breach(m, &mut rng, id == 4);
        }
        m.pop();
    }
    drag_marks(m, v(-3.172, 0.022, 4.859), 0.44, 1.137);
    drag_marks(m, v(5.09, 0.023, -2.675), -0.244, 0.896);
}

// Rain streaks and narrow reflections follow the pitched surfaces of the cab.
fn taxi_glass(m: &mut Mesh, base: u32, medic: bool) {
    let mut r = Rand(base ^ 0x159efa2a);
    let glass = M::new(0x2d495c);
    let bright = M::new(0x627b87);
    let rim = M::new(0x889ba8);
    for side in [-1., 1.] {
        let point = |z: f32, k: f32| v(side * (0.862 - 0.135 * k), 0.97 + 0.475 * k, z);
        for (bottom, top) in [(-1.098, -0.913), (-0.656, -0.441), (0.266, 0.471)] {
            for (i, w) in [0.054, 0.013, 0.027].into_iter().enumerate() {
                let off = i as f32 * 0.107;
                let a = point(bottom - off, 0.043);
                let b = point(top - off, 0.969);
                m.quad(
                    a,
                    a + Z * w,
                    b + Z * w,
                    b,
                    if i == 1 { bright } else { glass },
                );
            }
        }
        let toe = point(-1.07, 0.051);
        let heel = point(0.965, 0.051);
        m.beam(toe, heel, 0.012, 0.012, rim);
        for i in 0..38 {
            let z = r.range(-1.025, 0.365);
            let t = r.range(0.123, 0.959);
            let a = point(z, t) + X * side * 0.003;
            let b = point(z + r.range(-0.012, 0.012), t - r.range(0.017, 0.091)) + X * side * 0.003;
            m.tri(
                a,
                b + Z * 0.004,
                b - Z * 0.004,
                if i % 4 == 0 { bright } else { glass },
            );
        }
        // Pressed wheel-arch flares, sill trim and rain gutter.
        for z in [-1.49, 1.49] {
            for i in 0..16 {
                let a = i as f32 * PI / 16.;
                let b = (i + 1) as f32 * PI / 16.;
                let polar = |t: f32, r: f32| v(side * 0.955, 0.35 + t.sin() * r, z + t.cos() * r);
                m.quad(
                    polar(a, 0.352),
                    polar(b, 0.352),
                    polar(b, 0.382),
                    polar(a, 0.382),
                    M::new(RUBBER),
                );
                m.quad(
                    polar(a, 0.382),
                    polar(b, 0.382),
                    polar(b, 0.398),
                    polar(a, 0.398),
                    rim,
                );
            }
        }
        block(
            m,
            v(side * 0.944, 0.302, 0.),
            0.044,
            0.053,
            2.119,
            M::new(IRON),
        );
        let a = v(0.651 * side, 0.939, 1.224);
        let b = v(0.773 * side, 0.939, 2.206);
        stroke(m, a, b, 0.014, M::new(IRON));
        stroke(m, a - X * side * 0.056, b - X * side * 0.056, 0.009, rim);
    }
    if medic {
        let c = v(0., 0.942, 1.714);
        rect(m, c, X * 0.573, Z * 0.175, M::new(0xd81128));
        rect(m, c + Y * 0.001, X * 0.175, Z * 0.573, M::new(0xd81128));
    }
}

// An evacuation notice pinned over an obsolete route map.
fn notice(m: &mut Mesh) {
    let sheet = M::lit(0xe6e1cf, 0.19);
    let red = M::new(0xac1c2b);
    let ink = M::new(0x2a3b49);
    m.push(v(-0.986, 1.529, -0.533), Quat::from_rotation_z(-0.073), 1.);
    rect(m, Vec3::ZERO, X * 0.657, Y * 0.907, sheet);
    rect(m, v(0., 0.319, 0.002), X * 0.604, Y * 0.174, red);
    m.text(v(0., 0.313, 0.005), X, Y, "避難", 0.129, M::new(WHITE));
    m.text(v(0., 0.136, 0.004), X, Y, "EVACUATE", 0.091, ink);
    for j in 0..4 {
        rect(
            m,
            v(-0.021, 0.024 - 0.047 * j as f32, 0.003),
            X * (0.465 - j as f32 * 0.024),
            Y * 0.017,
            ink,
        );
    }
    m.text(v(0., -0.264, 0.004), X, Y, "23:59", 0.124, red);
    rect(m, v(0., -0.387, 0.003), X * 0.555, Y * 0.012, ink);
    for s in [-1., 1.] {
        rect(
            m,
            v(s * 0.29, 0.425, 0.007),
            v(0.107, -0.076 * s, 0.),
            Y * 0.062,
            M::new(0xbeb285),
        );
    }
    m.pop();
    // Several wet finger marks dragged down the inside of the glass.
    for (x, y, turn) in [(-0.46, 1.354, -0.233), (-0.212, 1.137, 0.18)] {
        m.push(v(x, y, -0.532), Quat::from_rotation_z(turn), 1.);
        let mark = M::new(0x6f101c);
        m.ball(Vec3::ZERO, v(0.064, 0.073, 0.009), 9, 4, mark);
        for (i, h) in [0.046, 0.122, 0.148, 0.135, 0.091].into_iter().enumerate() {
            let j = i as f32 - 2.;
            let a = v(0.023 * j, 0.017, 0.002);
            let b = v(0.033 * j, h, 0.002);
            m.quad(
                a - X * 0.011,
                a + X * 0.011,
                b + X * 0.009,
                b - X * 0.009,
                mark,
            );
            m.tri(
                a - X * 0.013,
                a + X * 0.013,
                a - Y * (h * 2.61) - X * 0.041,
                mark,
            );
        }
        m.pop();
    }
}

fn snow(m: &mut Mesh) {
    let mut r = Rand(0x433d08);
    for side in [-1., 1.] {
        for i in 0..43 {
            let x = side * r.range(2.87, 17.92);
            let z = if i < 20 {
                r.range(-17.68, -12.082)
            } else {
                r.range(-7.74, 16.46)
            };
            if i >= 20 && x.abs() < 8.4 {
                continue;
            }
            let p = v(x, 0.029 + i as f32 * 0.000052, z);
            let c = r.pick(&[0xb7c9d9, 0xd1dfe2, 0x9baebf]);
            let w = r.range(0.427, 1.217);
            let d = r.range(0.374, 1.306);
            stain(m, &mut r, p, w, d, 18, M::new(c));
            for _ in 0..23 {
                let q = p + v(r.range(-w, w), 0.003, r.range(-d, d));
                disk(m, q, r.range(0.017, 0.098), 5, M::new(0xe0edf0));
            }
        }
        // Emergency lane, broken through by two cart tracks.
        for j in 0..26 {
            let z = -15.75 + j as f32 * 1.218;
            let p = v(2.873 * side, 0.007, z);
            rect(m, p, X * 0.16, Z * 0.884, M::wet(0x4fd3bf));
        }
    }
    for z in [-11.362, -3.47, 1.23] {
        m.text(v(0., 0.009, z), X, -Z, "救急", 0.873, M::wet(0xadcfcb));
    }
}

fn handset(m: &mut Mesh) {
    let edge = M::new(0x85909f);
    let casing = M::new(RUBBER);
    let dial = M::lit(0x24516a, 1.88);
    let ink = M::lit(0xecfffc, 1.68);
    block(m, Y * 0.011, 0.113, 0.021, 0.216, edge);
    block(m, Y * 0.016, 0.111, 0.017, 0.214, casing);
    slab(m, 0., 0.025, 0., 0.101, 0.194, dial);
    m.text(v(0., 0.026, -0.057), X, -Z, "23:59", 0.027, ink);
    disk(m, v(0., 0.026, 0.003), 0.024, 12, M::lit(0x5797af, 1.1));
    disk(m, v(0., 0.027, -0.002), 0.009, 9, ink);
    rect(m, v(0., 0.027, 0.014), X * 0.024, Z * 0.005, ink);
    for s in [-1., 1.] {
        disk(
            m,
            v(s * 0.027, 0.026, 0.063),
            0.014,
            12,
            M::lit(if s > 0. { 0x51ed95 } else { 0xff3534 }, 2.1),
        )
    }
    m.light(v(0., 0.102, 0.), 0x61bfe4, 1.54, 0.879);
}

// The contents spill towards the crossing. All hard pieces sit below the
// player's step height, leaving the route to the station unobstructed.
fn luggage(m: &mut Mesh, medic: bool) {
    let shell = M::new(if medic { 0x197780 } else { 0x763d2e });
    let binding = M::new(if medic { 0xe4e2da } else { 0x351f23 });
    let clips = M::new(if medic { 0x819098 } else { 0xbb8444 });
    let dark = M::new(0x281f26);
    for side in [-1., 1.] {
        let z = side * 0.292;
        block(m, v(0., 0.031, z), 0.766, 0.059, 0.551, shell);
        block(m, v(0., 0.068, z), 0.699, 0.015, 0.489, dark);
        for sign in [-1., 1.] {
            block(m, v(sign * 0.367, 0.086, z), 0.035, 0.126, 0.557, shell);
            block(m, v(0., 0.086, z + sign * 0.26), 0.712, 0.126, 0.036, shell);
            block(m, v(sign * 0.229, 0.152, z), 0.041, 0.009, 0.561, binding);
            block(
                m,
                v(sign * 0.229, 0.154, z + side * 0.246),
                0.062,
                0.014,
                0.066,
                clips,
            );
        }
    }
    for s in [-1., 1.] {
        block(m, v(s * 0.088, 0.084, 0.597), 0.021, 0.04, 0.095, binding);
    }
    block(m, v(0., 0.084, 0.647), 0.193, 0.041, 0.033, binding);
    for i in 0..5 {
        let p = v(
            (i as f32 * 0.35).cos() * 0.15,
            0.114 + 0.009 * i as f32,
            -0.317 + 0.151 * i as f32,
        );
        m.obox(
            p,
            v(0.443, 0.051, 0.21),
            yaw(0.61 * i as f32),
            M::new([0x8d9ca7, 0x414956, 0xccac87, 0xa34550, 0xede5dc][i]),
        );
    }
    if medic {
        let p = v(0.139, 0.182, 0.197);
        block(m, p, 0.218, 0.055, 0.124, M::new(WHITE));
        rect(m, p + Y * 0.029, X * 0.083, Z * 0.027, M::new(RED));
        rect(m, p + Y * 0.03, X * 0.027, Z * 0.083, M::new(RED));
    }
    let mut r = Rand(0x87fc);
    for j in 0..12 {
        let p = v(
            r.range(0.472, 1.286),
            0.006 + j as f32 * 0.00043,
            r.range(-0.527, 0.519),
        );
        let q = yaw(r.unit() * TAU);
        rect(m, p, q * X * 0.159, q * Z * 0.098, M::new(0xc7c3a4));
        rect(
            m,
            p + Y * 0.0007,
            q * X * 0.156,
            q * Z * 0.018,
            M::new(0x1d5862),
        );
    }
    m.push(v(0.874, 0.019, 0.196), yaw(-0.678), 1.);
    handset(m);
    m.pop();
}

// A discarded lacquer mask among paper seals and a broken red cord.
fn festival_mask(m: &mut Mesh, rose: bool) {
    let shell = M::new(0xe2d9c7);
    let ochre = M::new(0xd29c45);
    let vermilion = M::new(if rose { 0xcf2f61 } else { 0x9f191a });
    let ink = M::new(0x1a1d2b);
    let mut r = Rand(0x193238);
    for _ in 0..14 {
        let a = r.unit() * TAU;
        let p = radial(a) * r.range(0.32, 1.132) + Y * r.range(0.009, 0.017);
        let q = yaw(r.unit() * TAU);
        let paper = M::new(if rose { 0xdba9ca } else { 0xdabf90 });
        rect(m, p, q * X * 0.093, q * Z * 0.285, paper);
        rect(m, p + Y * 0.002, q * X * 0.083, q * Z * 0.243, vermilion);
        rect(m, p + Y * 0.004, q * X * 0.064, q * Z * 0.231, paper);
        m.text(
            p + Y * 0.006,
            -(q * Z),
            -(q * X),
            if rose { "星海" } else { "彼岸神社" },
            0.056,
            ink,
        );
    }
    let nose = v(0., 0.134, 0.118);
    let brow = v(0., 0.142, -0.137);
    for s in [-1., 1.] {
        let tip = v(s * 0.176, 0.094, -0.258);
        let temple = v(s * 0.186, 0.026, -0.069);
        let cheek = v(s * 0.172, 0.052, 0.089);
        let chin = v(0., 0.027, 0.209);
        m.tri(brow, tip, temple, shell);
        m.tri(brow, temple, cheek, shell);
        m.tri(brow, cheek, nose, shell);
        m.tri(nose, cheek, chin, shell);
        m.tri(
            v(0.063 * s, 0.145, -0.141),
            tip + Y * 0.004,
            v(0.133 * s, 0.087, -0.095),
            vermilion,
        );
        let eye = v(s * 0.084, 0.122, -0.018);
        let left = eye + v(s * 0.059, -0.035, -0.034);
        let right = eye + v(-s * 0.061, 0.019, 0.027);
        m.quad(left, eye - Z * 0.018, right, eye + Z * 0.021, ink);
        m.tri(
            left + Y * 0.004 - Z * 0.036,
            eye + Y * 0.004 - Z * 0.047,
            right + Y * 0.004 - Z * 0.029,
            vermilion,
        );
        m.tri(
            cheek + Y * 0.004 - Z * 0.015,
            cheek + Y * 0.004 + Z * 0.018,
            nose + Y * 0.004 - Z * 0.045,
            vermilion,
        );
        m.tri(
            nose + Y * 0.006,
            nose + v(0.027 * s, 0.001, -0.031),
            nose + Y * 0.006 - Z * 0.024,
            ink,
        );
        let mut a = temple;
        for i in 0..21 {
            let u = i as f32 * 0.041;
            let b = v(s * (0.19 + u), 0.021, 0.117 * (u * 8.).sin() - 0.073);
            m.beam(
                a,
                b,
                0.011,
                0.011,
                if i % 4 == 0 { ochre } else { vermilion },
            );
            a = b;
        }
    }
    for i in -2..=2 {
        let p = v(0., 0.144, -0.057 + i as f32 * 0.017);
        m.tri(p - X * 0.011, p + X * 0.011, p + Z * 0.016, ochre);
    }
}

// Hazard tape torn loose from a damaged freight seal.
fn breach(m: &mut Mesh, r: &mut Rand, steel: bool) {
    let yellow = M::new(if steel { 0xe7b34a } else { 0xff8741 });
    let ink = M::new(0x161823);
    let mut a = -X * 0.918 + Y * 0.018;
    for i in 0..30 {
        let u = i as f32 * 0.066;
        let b = v(
            -0.872 + u,
            0.023 + 0.012 * (u * 8.).sin(),
            0.31 * (u * 3.).sin(),
        );
        let width = (b - a).cross(Y).normalize_or_zero() * 0.066;
        m.quad(a - width, b - width, b + width, a + width, yellow);
        if i % 2 == 0 {
            let c = a + Y * 0.002;
            let d = b + Y * 0.002;
            m.quad(
                c - width,
                d - width,
                d.lerp(c, 0.673) + width,
                c - 0.675 * (d - c) + width,
                ink,
            );
        }
        a = b;
    }
    for i in 0..27 {
        let p = radial(r.unit() * TAU) * r.range(0.086, 0.591) + Y * 0.016;
        let q = radial(r.unit() * TAU);
        m.tri(
            p - q * 0.073,
            p + q * 0.035,
            p + q.cross(Y) * 0.074 + Y * r.range(0.012, 0.045),
            M::new(if i % 2 == 0 { 0x89b5b4 } else { 0x66757f }),
        );
    }
    let p = v(0.468, 0.022, -0.357);
    let a = radial(0.67);
    let b = a.cross(Y);
    rect(m, p, a * 0.377, b * 0.511, M::new(0xd8d0be));
    rect(
        m,
        p + Y * 0.002 - b * 0.13,
        a * 0.356,
        b * 0.161,
        M::new(RED),
    );
    m.text(
        p + Y * 0.005 - b * 0.13,
        a,
        -b,
        "危険",
        0.111,
        M::new(WHITE),
    );
    m.text(p + Y * 0.005 + b * 0.046, a, -b, "SEALED", 0.079, ink);
    m.text(p + Y * 0.005 + b * 0.145, a, -b, "23:59", 0.074, ink);
}

fn drag_marks(m: &mut Mesh, base: Vec3, angle: f32, scale: f32) {
    m.push(base, yaw(angle), scale);
    let mut r = Rand(0x11395);
    let dark = M::wet(0x4a121d);
    let red = M::wet(0x761326);
    let mut last = Vec3::ZERO;
    for i in 0..18 {
        let u = i as f32 * 0.209;
        let q = v(0.176 * (u * 1.728).sin(), 0.0003 * i as f32, -u);
        if i > 0 {
            stroke(m, last, q, r.range(0.019, 0.097), dark);
            stroke(m, last + X * 0.164, q + X * 0.164, 0.026, red);
        }
        for _ in 0..7 {
            let p = q + v(r.range(-0.116, 0.408), 0.0004, r.range(-0.193, 0.231));
            let radius = r.range(0.011, 0.071);
            stain(m, &mut r, p, radius, radius * 0.784, 7, red);
        }
        if i % 2 == 0 {
            let s = if i % 4 == 0 { 1. } else { -1. };
            let a = q + X * (0.511 + 0.133 * s) + Y * 0.001;
            let q = yaw(-s * 0.167);
            rect(m, a, q * X * 0.099, q * Z * 0.117, red);
            rect(m, a + q * Z * 0.141, q * X * 0.082, q * Z * 0.082, dark);
            for j in 0..4 {
                rect(
                    m,
                    a + q * Z * (0.038 - j as f32 * 0.029) + Y * 0.001,
                    q * X * 0.077,
                    q * Z * 0.01,
                    dark,
                );
            }
        }
        last = q;
    }
    m.pop();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::district::District;

    #[test]
    fn pedestrian_clearance_and_traffic_lights_match_the_scene() {
        for id in 0..6 {
            let map = District::new(212, id);
            for i in -17..=10 {
                assert!(map.free(v(0., 0., i as f32), 0.74));
            }
            if !matches!(id, 0 | 3) {
                assert!(colliders(id).is_empty());
                continue;
            }
            for (origin, s, north) in signals() {
                let facing = if north { 1. } else { -1. };
                assert!(!map.free(origin, 0.33));
                assert!(map.resolve(origin + X * 0.068, 0.33).distance(origin) > 0.48);
                let below = origin + v(s * facing * 3.477, 0., 0.344 * facing);
                assert!(map.free(below, 0.33));
                assert!((map.ceiling(below, 0.1) - 5.034).abs() < 0.001);
                assert!((map.trace(below + Y, Y, 0.) - 4.034).abs() < 0.002);
                assert!((map.floor(below + Y * 6., 0.05) - 5.606).abs() < 0.001);
            }
        }
    }

    #[test]
    fn major_street_props_stop_at_their_gameplay_roofs() {
        for id in [0, 3] {
            let map = District::new(45, id);
            let mut m = Mesh::default();
            build(&mut m, id);
            animate(&mut m, 0.);
            for b in map.blocks.iter().filter(|b| b.kind == 7) {
                let high = m
                    .vertices
                    .iter()
                    .map(|v| Vec3::from_array(v.pos))
                    .filter(|&p| b.contains(p, 0.001))
                    .map(|p| p.y)
                    .fold(0_f32, f32::max);
                assert!((b.h - high).abs() < 0.002, "height {high} for {b:?}");
            }
        }
    }
}
