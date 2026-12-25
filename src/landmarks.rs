//! Local Z = 0 at the plaza, -12 at the back. Shared 15 m parkour roof.
use crate::{
    district::District,
    district::Solid,
    geo::{Mat, Mesh, v},
};
use sapphire_math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const WHITE: u32 = 0xffeed7;
const INK: u32 = 0x132035;
const CYAN: u32 = 0x46f6f4;
const AMBER: u32 = 0xffb440;
const FIRE: u32 = 0xff4714;
const PINK: u32 = 0xff459e;
const MINT: u32 = 0x42ffca;
const GOLD: u32 = 0xe4a04c;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const SIDES: [f32; 2] = [-1., 1.];
const WHEEL_Y: f32 = 13.544;
const WHEEL_R: f32 = 7.352;
const WHEEL_Z: f32 = -0.673;

/// The other four facades stay inside their 38 × 12 m district block. Use the
/// wheel's swept outline for the gondolas above the Hoshimi roof. Shorter side
/// sections keep both shoulders of the roof open for mantling.
pub fn colliders(id: u8) -> Vec<Solid> {
    if id != 5 {
        return vec![];
    }
    let mut parts = Vec::with_capacity(6);
    for (left, right) in [
        (-1.96, 1.96),
        (1.96, 3.77),
        (3.77, 5.19),
        (5.19, 6.32),
        (6.32, 7.18),
        (7.18, 7.87),
    ] {
        let shoulder = (left - 0.66_f32).max(0.);
        let high = WHEEL_Y + (WHEEL_R * WHEEL_R - shoulder * shoulder).sqrt() + 0.17;
        // Nested boxes avoid snags along the joints during a running climb.
        parts.push(Solid {
            x: 0.,
            z: -18.5 + WHEEL_Z + 0.085,
            w: right * 2.,
            d: 0.946,
            h: high,
            bottom: 15.,
        });
    }
    parts
}
fn col(c: u32) -> Mat {
    Mat::new(c)
}
fn lit(c: u32, e: f32) -> Mat {
    Mat::lit(c, e)
}
fn lamp(c: u32) -> Mat {
    lit(c, 2.8)
}
fn dark() -> Mat {
    col(0x09111c)
}
#[allow(clippy::too_many_arguments)]
fn b(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: Mat) {
    m.cuboid(v(x, y, z), v(w, h, d), c)
}
fn panel(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, c: Mat) {
    let p = v(x, y, z);
    let a = X * w * 0.5;
    let q = Y * h * 0.5;
    m.quad(p - a - q, p + a - q, p + a + q, p - a + q, c);
}
fn stroke(m: &mut Mesh, p: Vec3, q: Vec3, w: f32, c: Mat) {
    let d = Z.cross(q - p).normalize_or_zero() * w * 0.5;
    m.quad(p - d, q - d, q + d, p + d, c);
}
fn rod(m: &mut Mesh, p: Vec3, q: Vec3, w: f32, c: Mat) {
    m.beam(p, q, w, w, c)
}
fn text(m: &mut Mesh, x: f32, y: f32, z: f32, s: &str, h: f32, c: Mat) {
    m.text(v(x, y, z), X, Y, s, h, c)
}
fn polar(a: f32) -> Vec3 {
    v(a.cos(), a.sin(), 0.)
}
fn disk(m: &mut Mesh, p: Vec3, r: f32, d: f32, n: usize, c: Mat) {
    m.tube(p - Z * d, p, r, r, n, c)
}
fn ring(m: &mut Mesh, p: Vec3, r: f32, w: f32, n: usize, c: Mat) {
    for i in 0..n {
        let a = polar(TAU * i as f32 / n as f32);
        let q = polar(TAU * (i + 1) as f32 / n as f32);
        m.quad(p + a * r, p + q * r, p + q * (r - w), p + a * (r - w), c)
    }
}
fn bulb(m: &mut Mesh, p: Vec3, r: f32, c: Mat) {
    m.ball(p, Vec3::splat(r), 8, 4, c)
}
#[allow(clippy::too_many_arguments)]
fn hatch(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, n: usize, c: Mat) {
    panel(m, x, y, z, w, h, dark());
    let dx = w / n as f32;
    for i in 0..n {
        let p = v(x - w * 0.5 + i as f32 * dx, y - h * 0.5, z + 0.011);
        let a = X * dx * 0.5;
        let q = a + Y * h;
        m.quad(p, p + a, p + a + q, p + q, c);
    }
}
fn handrail(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, n: usize, c: Mat) {
    for u in [0.38, 0.86] {
        b(m, x, y + u, z, w, 0.056, 0.056, c);
    }
    for i in 0..=n {
        b(
            m,
            x - w * 0.5 + i as f32 * w / n as f32,
            y + 0.435,
            z,
            0.06,
            0.87,
            0.06,
            c,
        )
    }
}
fn palette(id: u8) -> (u32, u32, u32) {
    match id {
        1 => (0x224356, 0xff6425, CYAN),
        2 => (0x452435, 0xd7311f, 0xffb545),
        3 => (0x436877, 0xc8f5fa, MINT),
        4 => (0x372c38, 0x8b4734, 0xff671c),
        _ => (0x352452, 0xc92775, 0xff6db3),
    }
}

fn exterior(m: &mut Mesh, id: u8, w: f32, n: usize) {
    let (wall, trim, accent) = palette(id);
    let pitch = w / n as f32;
    b(m, 0., 7.43, -0.31, w, 14.86, 0.5, col(wall));
    for k in 0..4 {
        let y = 1.84 + k as f32 * 3.58;
        b(m, 0., y + 1.64, -0.062, w, 0.21, 0.116, lit(trim, 0.41));
        for i in 0..n {
            let x = pitch * (i as f32 + 0.5) - w * 0.5;
            let on = (i * 7 + k * 3 + i * k) % 8;
            let glass = if on == 0 {
                lit(WHITE, 0.83)
            } else {
                lit(accent, [0.035, 0.18, 0.59, 0.04][on % 4])
            };
            panel(m, x, y, -0.055, pitch - 0.16, 2.68, dark());
            if id == 1 || id == 4 {
                for j in -4..=4 {
                    b(
                        m,
                        x + j as f32 * pitch * 0.093,
                        y - 0.35,
                        -0.032,
                        0.083,
                        1.73,
                        0.06,
                        lit(trim, 0.26),
                    );
                }
                panel(m, x, y + 0.94, -0.028, pitch - 0.38, 0.55, glass);
                if id == 4 {
                    rod(
                        m,
                        v(x - pitch * 0.405, y - 1.23, -0.05),
                        v(x + pitch * 0.405, y + 0.54, -0.05),
                        0.1,
                        col(INK),
                    )
                }
            } else {
                panel(m, x, y, -0.041, pitch - 0.38, 2.45, glass);
                for j in -2..=2 {
                    panel(
                        m,
                        x + j as f32 * pitch * 0.16,
                        y,
                        -0.029,
                        0.049,
                        2.54,
                        dark(),
                    )
                }
                panel(m, x, y + 0.58, -0.02, pitch - 0.28, 0.067, dark());
                if id == 2 {
                    for j in -4..=4 {
                        panel(
                            m,
                            x,
                            y + 0.244 * j as f32,
                            -0.015,
                            pitch - 0.29,
                            0.036,
                            col(wall),
                        )
                    }
                }
                if id == 5 {
                    disk(
                        m,
                        v(x, y + 1.06, -0.012),
                        0.124,
                        0.048,
                        10,
                        lamp(if i % 2 == 0 { AMBER } else { PINK }),
                    );
                }
            }
        }
    }
    for i in 0..=n {
        let x = -w * 0.5 + pitch * i as f32;
        b(m, x, 7.35, -0.061, 0.18, 14.7, 0.109, lit(trim, 0.27));
    }
    for y in [0.35, 14.68] {
        panel(m, 0., y, -0.004, w, 0.084, lamp(accent));
    }
}
fn shell(m: &mut Mesh, id: u8) {
    let (wall, trim, accent) = palette(id);
    b(m, 0., 9.46, -7.61, 37.76, 10.82, 8.58, col(wall));
    b(m, 0., 2.06, -10.73, 37.74, 4.12, 2.28, col(wall));
    for s in SIDES {
        b(m, 10.78 * s, 2.04, -7.61, 16.19, 4.08, 8.58, col(wall));
        m.push(
            v(s * 19., 0., -6.),
            Quat::from_rotation_y(s * FRAC_PI_2),
            1.,
        );
        exterior(m, id, 11.81, 4);
        m.pop();
        for x in [2.61, 18.71] {
            b(m, x * s, 2.14, -1.77, 0.46, 4.28, 3.49, lit(trim, 0.26));
            b(m, x * s, 2.1, -0.08, 0.28, 3.91, 0.12, dark());
            panel(m, x * s, 2.13, -0.006, 0.073, 3.66, lamp(accent));
        }
        m.light(v(s * 3.67, 2.63, 1.06), accent, 3.32, 7.72);
        m.light(
            v(s * 13.77, 3.06, 0.72),
            if id == 1 || id == 5 { accent } else { trim },
            4.12,
            8.8,
        );
    }
    m.push(v(0., 0., -12.), Quat::from_rotation_y(PI), 1.);
    exterior(m, id, 37.81, 13);
    m.pop();
    let lip = if id == 5 { 0.784 } else { 0. };
    b(
        m,
        0.,
        14.882,
        -6. - lip * 0.5,
        37.99,
        0.236,
        11.99 - lip,
        lit(wall, 0.18),
    );
    if id == 5 {
        for s in SIDES {
            b(
                m,
                s * 13.66,
                14.882,
                -0.398,
                10.66,
                0.236,
                0.782,
                lit(wall, 0.18),
            );
        }
    }
    for s in SIDES {
        b(
            m,
            0.,
            15.006,
            -6. + s * 5.71 - if s > 0. { lip } else { 0. },
            37.59,
            0.009,
            0.092,
            lamp(accent),
        );
        b(m, 18.74 * s, 15.006, -6., 0.092, 0.009, 11.49, lamp(accent));
        for i in -9i32..=9 {
            b(
                m,
                i as f32 * 1.948,
                15.004,
                -6. + s * 5.26 - if s > 0. { lip } else { 0. },
                0.67,
                0.006,
                0.12,
                lit(trim, 0.61),
            );
        }
    }
    for j in -8..=8 {
        b(
            m,
            j as f32 * 2.032,
            15.002,
            -6. - lip * 0.5,
            0.029,
            0.002,
            11.02 - lip,
            dark(),
        );
    }
    m.push(v(0., 15.012, -6.), Quat::from_rotation_x(-FRAC_PI_2), 1.);
    if id == 3 {
        ring(m, Vec3::ZERO, 4.84, 0.21, 72, lamp(WHITE));
        for s in SIDES {
            panel(m, s * 1.28, 0., 0., 0.64, 5., lamp(WHITE))
        }
        panel(m, 0., 0., 0., 2.55, 0.66, lamp(WHITE));
    } else {
        text(
            m,
            0.,
            0.,
            0.,
            [
                "",
                "KASUMI   07",
                "H I G A N",
                "",
                "KUROGANE   04",
                "HOSHIMI",
            ][id as usize],
            2.55,
            lit(trim, 0.68),
        );
    }
    // Service hatches, expansion joints and painted landing marks are flush.
    for s in SIDES {
        for x in [10.2, 14.8] {
            for y in [-2.58, 2.58] {
                panel(m, s * x, y, 0.001, 3.856, 3.196, col(wall));
                for i in -7..=7 {
                    panel(m, s * x, y + 0.186 * i as f32, 0.004, 3.522, 0.087, dark());
                }
                for d in SIDES {
                    panel(
                        m,
                        s * x + 1.836 * d,
                        y,
                        0.006,
                        0.062,
                        3.138,
                        lit(trim, 0.583),
                    );
                    for f in SIDES {
                        panel(
                            m,
                            s * x + 1.75 * d,
                            y + f * 1.469,
                            0.008,
                            0.077,
                            0.071,
                            lit(WHITE, 0.625),
                        );
                    }
                }
            }
        }
        for i in 0..3 {
            let a = v(s * (11.7 + i as f32 * 0.883), 0., 0.008);
            stroke(m, a, a + v(s * 0.492, 0.616, 0.), 0.172, lamp(accent));
            stroke(m, a, a + v(s * 0.492, -0.616, 0.), 0.172, lamp(accent));
        }
    }
    m.pop();
    b(m, 0., 4.22, -4.91, 5.48, 0.44, 9.76, dark());
    b(m, 0., 0., -4.94, 5.46, 0.013, 9.81, col(wall));
    panel(m, 0., 2.01, -9.44, 5.63, 4.12, lit(0xaaffef, 3.12));
    for i in 0..6 {
        let z = -1.5 - i as f32 * 1.49;
        for s in SIDES {
            b(m, s * 2.43, 2., z, 0.26, 4., 0.212, lit(wall, 0.57));
            b(m, s * 2.31, 2., z, 0.074, 3.94, 0.094, lamp(MINT));
        }
        b(m, 0., 3.94, z, 4.66, 0.076, 0.094, lamp(MINT));
    }
    for i in 0..5 {
        let p = v(0., 0.013, -1.614 - i as f32 * 1.664);
        for s in SIDES {
            m.quad(
                p,
                p + v(0.839 * s, 0., 0.337),
                p + v(0.839 * s, 0., 0.478),
                p + Z * 0.141,
                lamp(MINT),
            );
        }
    }
    m.light(v(0., 2.55, -4.41), MINT, 4.72, 6.);
}
fn doors(m: &mut Mesh, id: u8, open: f32, t: f32) {
    let (wall, trim, accent) = palette(id);
    let u = open.clamp(0., 1.);
    let x = 2.51 * u * u * (3. - 2. * u);
    let c = if u > 0. { MINT } else { 0xff2737 };
    let blink = 2.4 + 0.64 * (t * 5.).cos();
    for s in SIDES {
        let dx = s * (x + 1.23);
        m.push(v(0., 0., -0.812), Quat::IDENTITY, 1.);
        b(m, dx, 2., -0.42, 2.46, 4., 0.23, lit(wall, 0.2));
        for j in 0..2 {
            let y = 0.97 + j as f32 * 2.06;
            panel(m, dx, y, -0.297, 2.14, 1.68, dark());
            panel(m, dx, y, -0.29, 2.02, 1.55, lit(trim, 0.34));
            if id == 2 || id == 3 || id == 5 {
                panel(m, dx, y, -0.28, 1.91, 1.46, lit(accent, 0.46));
                for k in -4..=4 {
                    panel(m, dx + 0.19 * k as f32, y, -0.26, 0.034, 1.46, col(wall));
                }
                for k in -2..=2 {
                    panel(m, dx, y + 0.25 * k as f32, -0.25, 1.92, 0.034, col(wall));
                }
            } else {
                hatch(m, dx, y - 0.5, -0.265, 1.94, 0.22, 6, lit(GOLD, 0.78));
                for k in 0..4 {
                    panel(m, dx, y + 0.14 * k as f32, -0.271, 1.58, 0.074, dark());
                }
            }
        }
        b(
            m,
            s * (x + 0.068),
            2.,
            -0.28,
            0.048,
            3.97,
            0.076,
            lit(c, blink),
        );
        m.pop();
        let lamp_x = s * 1.9;
        b(m, lamp_x, 4.23, -0.085, 0.39, 0.405, 0.139, dark());
        for a in SIDES {
            let p = v(lamp_x, 4.23, -0.009);
            let q = v(a * 0.113, -0.113, 0.);
            stroke(
                m,
                p + q,
                p + if u > 0. { Y * 0.111 } else { -q },
                0.055,
                lit(c, blink),
            );
        }
    }
    text(
        m,
        0.,
        4.228,
        -0.009,
        if u > 0. {
            "出口   EXIT"
        } else {
            "閉鎖   LOCKED"
        },
        0.32,
        lit(c, 1.91),
    );
    m.light(v(0., 2., 0.88), c, if u > 0. { 4.86 } else { 1.5 }, 5.65);
}

// Kasumi. Ribbed freight boxes, a glazed control gallery and a traveling crane.
fn cargo(m: &mut Mesh, p: Vec3, w: f32, h: f32, c: u32, title: &str) {
    m.push(p, Quat::IDENTITY, 1.);
    let skin = lit(c, 0.49);
    b(m, 0., 0., -1.07, w, h, 1.99, skin);
    let n = (w * 3.7) as usize;
    for j in 0..n {
        b(
            m,
            w * ((j as f32 + 0.5) / n as f32 - 0.5),
            0.,
            -0.059,
            0.082,
            h - 0.22,
            0.096,
            lit(c, 0.22),
        );
    }
    for s in SIDES {
        b(m, 0., s * (h * 0.5 - 0.06), -0.043, w, 0.12, 0.081, skin);
        b(m, s * (w * 0.5 - 0.09), 0., -0.056, 0.18, h, 0.095, skin);
        for q in SIDES {
            let x = s * (w * 0.5 - 0.12);
            let y = q * (h * 0.5 - 0.088);
            panel(m, x, y, 0., 0.23, 0.143, dark());
            panel(m, x, y, 0.01, 0.131, 0.045, lit(WHITE, 0.6));
        }
    }
    text(m, -0.58, 0., 0.017, title, h * 0.333, lit(WHITE, 0.94));
    let x = w * 0.5 - 0.93;
    panel(m, x, 0., 0., 1.065, h * 0.534, col(INK));
    hatch(
        m,
        x,
        h * 0.218,
        0.012,
        1.052,
        h * 0.086,
        4,
        lit(AMBER, 1.23),
    );
    for j in 0..4 {
        panel(
            m,
            x,
            0.085 - j as f32 * 0.108,
            0.019,
            0.73 - j as f32 * 0.085,
            0.046,
            lit(WHITE, 0.78),
        )
    }
    m.pop();
}
fn docks(m: &mut Mesh) {
    let orange = lit(0xff6422, 0.63);
    let steel = lit(0x4d6a77, 0.22);
    for s in SIDES {
        for i in 0..2 {
            for j in 0..3 {
                let k = i + 2 * j + if s > 0. { 1 } else { 0 };
                cargo(
                    m,
                    v(s * (6.73 + 7.75 * i as f32), 0.99 + j as f32 * 1.99, -0.19),
                    7.68,
                    1.964,
                    [0xcf5635, 0x177388, 0x244376, 0x527566, 0xae4539][k % 5],
                    ["K-17", "MARINE", "海港", "EAST", "052"][k % 5],
                );
            }
        }
        for q in SIDES {
            let a = v(s * 17. + q * 0.6, 6., -0.73);
            let d = v(s * 14.75 + q * 0.6, 13.86, -0.73);
            rod(m, a, d, 0.49, orange);
            rod(m, a + Z * 0.24, d + Z * 0.24, 0.099, lit(AMBER, 1.2));
            for j in 0..7 {
                let p = a.lerp(d, j as f32 / 7.);
                let e = a.lerp(d, (j + 1) as f32 / 7.) - X * q * 1.2;
                rod(m, p, e, 0.118, steel);
            }
        }
        b(m, s * 14.71, 13.75, -0.7, 2.7, 1.74, 1.31, orange);
        text(
            m,
            s * 14.71,
            13.75,
            -0.03,
            if s < 0. { "07" } else { "08" },
            1.41,
            lit(WHITE, 1.47),
        );
        for j in 0..3 {
            b(
                m,
                s * (16.56 + j as f32 * 0.47),
                13.71,
                -0.312,
                0.299,
                1.26,
                0.15,
                lamp(WHITE),
            );
        }
        m.light(v(s * 13.47, 10.05, 0.4), CYAN, 3.2, 8.67);
    }
    for j in 0..2 {
        for i in -9i32..=9 {
            let x = i as f32 * 1.936;
            let y = 7.94 + 3.04 * j as f32;
            panel(m, x, y, -3.285, 1.914, 2.88, dark());
            panel(
                m,
                x,
                y,
                -3.273,
                1.72,
                2.385,
                lit(
                    CYAN,
                    [0.13, 0.71, 0.47, 0.2][((i + 19 + j * 7) * 7) as usize % 4],
                ),
            );
            panel(m, x, y + 1.04, -3.228, 1.674, 0.098, lamp(CYAN));
            b(m, x, y + 0.47, -3.13, 1.83, 0.069, 0.29, steel);
            b(m, x - 0.9, y, -3.126, 0.095, 2.97, 0.374, steel);
        }
    }
    b(m, 0., 6.14, -1.62, 37.9, 0.326, 3.16, steel);
    handrail(m, 0., 6.306, -2.43, 36.1, 32, orange);
    for y in [13.02, 14.52] {
        b(m, 0., y, -1.19, 37.81, 0.336, 1.48, orange);
        panel(m, 0., y, -0.44, 37.78, 0.083, lamp(AMBER));
    }
    for i in -13..13 {
        let x = i as f32 * 1.434;
        for s in SIDES {
            rod(
                m,
                v(x, 13.78 + s * 0.66, -1.06),
                v(x + 1.434, 13.78 - s * 0.66, -1.06),
                0.151,
                orange,
            );
        }
    }
    b(m, 0., 5.38, -0.69, 17.04, 1.78, 1.075, dark());
    hatch(m, 0., 4.618, -0.139, 16.91, 0.187, 39, orange);
    text(
        m,
        0.,
        5.49,
        -0.12,
        "霞港   KASUMI  DOCKS",
        1.194,
        lit(CYAN, 1.98),
    );
    for s in SIDES {
        b(m, s * 8.46, 5.325, -0.109, 0.127, 1.68, 0.15, lamp(CYAN));
        for i in 0..4 {
            panel(
                m,
                s * (10.45 + i as f32 * 2.13),
                6.14,
                -0.025,
                1.32,
                0.089,
                lamp(AMBER),
            );
        }
    }
}
fn crane(m: &mut Mesh, t: f32) {
    let x = (0.39 * t + 0.46).sin() * 9.07;
    let y = 8.716 + 0.59 * (t * 0.856).cos();
    b(m, x, 12.843, -1.22, 8.1, 0.743, 1.85, lit(0xe35818, 0.78));
    hatch(m, x, 12.826, -0.282, 7.98, 0.431, 17, lit(AMBER, 0.99));
    cargo(m, v(x, y, -0.165), 7.83, 2.46, 0xfc642b, "KASUMI");
    b(m, x, y + 1.37, -1.09, 7.9, 0.229, 1.82, dark());
    for s in SIDES {
        for z in [-0.56, -1.78] {
            for d in SIDES {
                rod(
                    m,
                    v(x + 3.17 * s + d * 0.275, 12.61, z),
                    v(x + 3.07 * s + d * 0.169, y + 1.48, z),
                    0.053,
                    dark(),
                );
            }
        }
        disk(m, v(x + 3.27 * s, 13.245, -0.131), 0.325, 0.25, 14, dark());
        disk(
            m,
            v(x + 3.27 * s, 13.245, -0.101),
            0.174,
            0.08,
            14,
            lit(GOLD, 0.83),
        );
        bulb(
            m,
            v(x + 3.74 * s, y + 1.43, -0.18),
            0.128,
            lit(FIRE, 3.8 + (t * 7.).cos() * 2.),
        );
    }
    m.light(v(x, y - 0.9, 0.32), AMBER, 4.83, 6.23);
}

// Higan. Each course of the tile roof rises at the tips and rolls into a ridge.
fn eaves(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) {
    let n = (w * 2.57) as usize;
    let point = |i: usize, k: usize| {
        let t = 2. * i as f32 / n as f32 - 1.;
        let u = k as f32 / 6.;
        v(
            x + t * w * 0.5 * (1. - 0.23 * u),
            y + h * (0.378 * t.powi(4) + 0.23 * u + 0.77 * u * u),
            z - d * u,
        )
    };
    for i in 0..n {
        let a = point(i, 0);
        let q = point(i + 1, 0);
        m.quad(
            a - Y * 0.377,
            q - Y * 0.377,
            q - Z * d - Y * 0.377,
            a - Z * d - Y * 0.377,
            col(0x652c2c),
        );
        rod(m, a - Y * 0.19, q - Y * 0.19, 0.388, lit(0x242033, 0.29));
        rod(
            m,
            a - Y * 0.326 + Z * 0.198,
            q - Y * 0.326 + Z * 0.198,
            0.075,
            lit(GOLD, 1.38),
        );
        disk(m, a - Z * 0.017, 0.093, 0.11, 6, lit(0x60495a, 0.51));
        disk(m, a, 0.037, 0.059, 5, lamp(AMBER));
        if i % 2 == 0 {
            rod(
                m,
                a - Y * 0.39,
                a - Y * 0.75 - Z * 0.8,
                0.107,
                lit(0xcc3721, 0.5),
            );
        }
        for k in 0..6 {
            let p = point(i, k);
            let r = point(i, k + 1);
            m.quad(
                p,
                point(i + 1, k),
                point(i + 1, k + 1),
                r,
                lit(0x293044, 0.47),
            );
            rod(m, p, r, 0.067, lit(0x594861, 0.49));
        }
        rod(m, point(i, 6), point(i + 1, 6), 0.15, lit(GOLD, 0.68));
    }
}
fn lantern(m: &mut Mesh, p: Vec3, r: f32, color: u32) {
    m.ball(p, v(r, r * 1.29, r), 12, 6, lit(color, 1.78));
    for i in -5..=5 {
        let h = i as f32 * 0.205;
        let width = r * (1. - (h / 1.29).powi(2)).sqrt() * 1.013;
        m.tube(
            p + Y * r * (h - 0.023),
            p + Y * r * (h + 0.023),
            width,
            width,
            9,
            lit(0x872525, 0.68),
        );
    }
    for s in SIDES {
        m.tube(
            p + Y * r * s * 1.048,
            p + Y * r * s * 1.36,
            r * 0.564,
            r * 0.54,
            12,
            dark(),
        );
    }
    m.tube(
        p - Y * r * 1.36,
        p - Y * r * 1.83,
        r * 0.06,
        r * 0.158,
        8,
        lit(GOLD, 0.77),
    );
}
fn shrine(m: &mut Mesh) {
    let wood = lit(0xca2d1c, 0.69);
    let gold = lit(GOLD, 0.88);
    for row in 0..3 {
        let y = 2.12 + row as f32 * 4.463;
        for i in -8..=8 {
            if row == 0 && (-1..=1).contains(&i) {
                continue;
            }
            let x = i as f32 * 2.17;
            m.push(
                v(
                    0.,
                    0.,
                    if row == 1 && (x.abs() - 5.4).abs() < 2. {
                        -0.9
                    } else {
                        0.
                    },
                ),
                Quat::IDENTITY,
                1.,
            );
            let c = if (i * 7 + row * 2) % 3 == 0 {
                0xff7454
            } else {
                0xffaf59
            };
            b(m, x, y, -1.963, 2.14, 4.4, 2.43, col(0x54272a));
            panel(
                m,
                x,
                y + 0.265,
                -0.739,
                1.94,
                2.896,
                lit(c, if i % 3 == 0 { 0.273 } else { 0.547 }),
            );
            for j in -3..=3 {
                panel(
                    m,
                    x + 0.242 * j as f32,
                    y + 0.265,
                    -0.724,
                    0.055,
                    2.9,
                    dark(),
                )
            }
            for j in -5..=5 {
                panel(
                    m,
                    x,
                    y + 0.265 + 0.26 * j as f32,
                    -0.712,
                    1.96,
                    0.046,
                    dark(),
                )
            }
            b(m, x - 1.08, y, -0.658, 0.174, 4.464, 0.24, wood);
            for j in 0..2 {
                b(
                    m,
                    x,
                    y - 1.88 + j as f32 * 0.543,
                    -0.671,
                    2.18,
                    0.176,
                    0.27,
                    wood,
                );
            }
            m.pop();
        }
        let h = 4.361 + row as f32 * 4.464;
        eaves(
            m,
            0.,
            h,
            if row == 1 { -0.426 } else { -0.255 },
            37.05,
            1.09,
            1.9,
        );
        if row > 0 {
            handrail(m, 0., h - 4.418, -0.472, 36.97, 35, wood)
        }
    }
    for s in SIDES {
        let x = 4.1 * s;
        m.tube(
            v(x, 0., -0.402),
            v(x * 0.92, 11.329, -0.402),
            0.394,
            0.328,
            18,
            wood,
        );
        for (y, r, h, c) in [
            (0., 0.46, 1.14, dark()),
            (1.14, 0.44, 0.103, gold),
            (8.22, 0.378, 0.09, gold),
            (10.5, 0.42, 0.206, gold),
        ] {
            let p = v(x * (1. - y * 0.0071), y, -0.49);
            m.tube(p, p + Y * h, r, r, 18, c);
        }
        for i in 0..5 {
            let u = (7.71 + i as f32 * 2.193) * s;
            for y in [2.63, 7.07, 11.53] {
                rod(
                    m,
                    v(u, y + 0.4, -0.412),
                    v(u, y + 1.41, -0.412),
                    0.03,
                    dark(),
                );
                lantern(
                    m,
                    v(u, y, -0.39),
                    0.348,
                    if i % 2 == 0 { 0xff4331 } else { 0xffb044 },
                );
            }
        }
        m.light(v(5.1 * s, 7.86, 1.), 0xff681a, 4.5, 7.4);
    }
    // Vermilion torii and braided shimenawa. Zigzag paper strips hang from the rope.
    b(m, 0., 9.044, -0.243, 10.57, 0.53, 0.413, wood);
    b(m, 0., 10.82, -0.266, 11.6, 0.532, 0.46, wood);
    eaves(m, 0., 11.47, -0.256, 13.36, 1.66, 1.8);
    for i in -32..32 {
        let rope = |t: f32| v(t * 3.92, 7.672 + t * t * 0.854, -0.107);
        let p = rope(i as f32 / 32.);
        rod(
            m,
            p,
            rope((i + 1) as f32 / 32.),
            0.163,
            if i % 2 == 0 {
                gold
            } else {
                lit(0xae6435, 0.55)
            },
        );
        if i % 6 == 0 {
            for k in 0..4 {
                let a = p - Y * (0.12 + 0.156 * k as f32) - X * 0.132 + Z * 0.066;
                let r = a + X * 0.259;
                let d = v(if k % 2 == 0 { 0.116 } else { -0.116 }, -0.218, 0.);
                m.quad(a, r, r + d, a + d, lit(WHITE, 1.05));
            }
        }
    }
    b(m, 0., 9.885, -0.139, 1.38, 2.287, 0.182, gold);
    panel(m, 0., 9.885, -0.032, 1.22, 2.136, col(0x271323));
    for (i, c) in ["彼", "岸", "神", "社"].iter().enumerate() {
        text(
            m,
            0.,
            10.627 - i as f32 * 0.5,
            -0.009,
            c,
            0.483,
            lamp(AMBER),
        );
    }
    b(m, 0., 5.185, -0.319, 6.777, 1.277, 0.526, col(0x321323));
    panel(m, 0., 5.734, -0.042, 6.53, 0.035, lamp(AMBER));
    text(
        m,
        0.,
        5.116,
        -0.024,
        "HIGAN SHRINE",
        0.811,
        lit(0xffc776, 1.97),
    );
}
fn festival(m: &mut Mesh, t: f32) {
    for s in SIDES {
        for j in 0..2 {
            let p = v(
                (5.624 - 3.087 * j as f32) * s,
                if j == 0 { 9.245 } else { 7.47 },
                if j == 0 { -0.811 } else { -0.47 },
            );
            let r = if j == 0 { 0.686 } else { 0.387 };
            m.push(
                p,
                Quat::from_rotation_z(0.138 * (t * 1.47 + s + j as f32).sin()),
                1.,
            );
            rod(m, Vec3::ZERO, -Y * 1.36 * r, 0.055, dark());
            lantern(m, -Y * r * 2.652, r, 0xff4324);
            m.pop();
        }
    }
    for i in 0..57 {
        let f = i as f32;
        let y = (f * 1.376 - t * (0.607 + 0.112 * (f % 6.))).rem_euclid(13.7);
        let p = v((f * 8.29) % 34. - 17. + 0.613 * (t + f).sin(), y, -0.06);
        let r = polar(f + t * 2.) * 0.086;
        let d = polar(f + t * 2. + FRAC_PI_2) * 0.053 * (f + t).cos();
        m.quad(p - r, p - d, p + r, p + d, lit(0xffaac8, 2.1));
    }
}

// Shirogane. Porcelain fins frame a black telemetry wall.
fn hospital(m: &mut Mesh) {
    let porcelain = lit(0xceeff3, 0.67);
    let trim = lit(0x6bbac5, 0.31);
    for s in SIDES {
        for k in 0..3 {
            let x = s * (8.2 + 4.13 * k as f32);
            let z = -0.45 - 0.3 * (k % 2) as f32;
            b(m, x, 8., z - 1.45, 4.117, 13.52, 2.89, porcelain);
            for j in 0..3 {
                let y = 6.21 + 3.17 * j as f32;
                panel(m, x, y, z, 3.94, 2.467, dark());
                for i in -2..=2 {
                    let u = x + i as f32 * 0.754;
                    let c = if (i + 3 * j + k) % 4 == 0 {
                        WHITE
                    } else {
                        0x64cef1
                    };
                    panel(
                        m,
                        u,
                        y,
                        z + 0.014,
                        0.673,
                        2.295,
                        lit(
                            c,
                            [0.24, 0.89, 0.04, 0.56][(i + 2 + j + k * 7) as usize % 4],
                        ),
                    );
                    if (j + i) % 3 == 0 {
                        for d in 0..7 {
                            panel(
                                m,
                                u,
                                y + 1.034 - d as f32 * 0.144,
                                z + 0.023,
                                0.674,
                                0.056,
                                trim,
                            );
                        }
                    }
                    panel(m, u, y + 0.64, z + 0.044, 0.702, 0.061, dark());
                }
                b(m, x, y - 1.22, z + 0.09, 4.084, 0.18, 0.36, porcelain);
                b(m, x, y - 1.34, z + 0.192, 3.768, 0.055, 0.082, lamp(MINT));
            }
            b(m, x - 2. * s, 9.74, -0.577, 0.24, 9.92, 0.925, porcelain);
            panel(m, x - 2. * s, 9.74, -0.106, 0.055, 9.76, lamp(WHITE));
        }
        for i in 0..8 {
            let x = s * (3.807 + 1.936 * i as f32);
            b(m, x, 2.17, -1.74, 1.918, 4.34, 2.91, trim);
            panel(m, x, 2.07, -0.268, 1.859, 3.845, col(INK));
            panel(m, x, 1.949, -0.253, 1.71, 3.52, lit(0x98e6eb, 0.66));
            for y in [0.343, 1.42, 1.53, 2.746] {
                panel(m, x, y, -0.231, 1.71, 0.071, porcelain)
            }
            panel(m, x, 3.297, -0.223, 1.739, 0.637, lit(0x2c7193, 0.56));
            text(
                m,
                x,
                3.3,
                -0.208,
                [
                    "受付", "案内", "案内", "救急", "救急", "受付", "病棟", "出口",
                ][i],
                0.372,
                lamp(WHITE),
            );
            panel(m, x, 0.989, -0.218, 0.087, 0.52, trim);
        }
        b(m, 10.72 * s, 4.397, -1.47, 15.57, 0.533, 2.86, porcelain);
        panel(m, 10.72 * s, 4.396, -0.023, 15.438, 0.138, lamp(MINT));
        let x = s * 16.23;
        b(m, x, 8.42, -0.331, 2.628, 6.928, 0.468, col(INK));
        for (i, c) in ["救", "急", "入", "口"].iter().enumerate() {
            text(
                m,
                x,
                10.565 - i as f32 * 1.447,
                -0.077,
                c,
                1.178,
                lit(0xff5c69, 2.3),
            );
        }
        m.light(v(8.54 * s, 6.3, 1.1), MINT, 3.65, 7.63);
    }
    b(
        m,
        0.,
        9.5,
        -1.923,
        12.48,
        10.763,
        2.911,
        lit(0x1c3f4f, 0.19),
    );
    for i in -15..=15 {
        panel(m, i as f32 * 0.401, 10.43, -0.451, 0.018, 8.61, trim);
    }
    for i in -10..=10 {
        panel(m, 0., 10.43 + i as f32 * 0.401, -0.45, 12.41, 0.018, trim);
    }
    let p = v(0., 11.21, -0.236);
    disk(m, p, 3.234, 0.34, 80, porcelain);
    disk(m, p + Z * 0.035, 3.062, 0.059, 80, col(0x143041));
    ring(m, p + Z * 0.055, 2.926, 0.078, 72, lamp(MINT));
    // Mint cross with split ends and negative-space star.
    for j in 0..4 {
        let dir = polar(j as f32 * FRAC_PI_2);
        let a = p + dir * 0.875 + Z * 0.095;
        let q = p + dir * 2.352 + Z * 0.095;
        stroke(m, a, q, 1.409, lit(MINT, 2.03));
        m.tri(
            a - Z.cross(dir) * 0.704,
            a + Z.cross(dir) * 0.704,
            p + dir * 0.174 + Z * 0.095,
            lit(MINT, 2.03),
        );
    }
    b(m, 0., 5.659, -0.219, 12.17, 2.286, 0.36, porcelain);
    text(m, 0., 6.045, -0.032, "白銀総合病院", 1.06, col(0x10354c));
    text(
        m,
        0.,
        5.13,
        -0.025,
        "SHIROGANE MEDICAL CENTER",
        0.531,
        col(0x184459),
    );
}
fn telemetry(m: &mut Mesh, t: f32) {
    let beat = |u: f32| {
        let k = (u + t * 0.73).fract();
        let spike = |c: f32, r: f32| (1. - (k - c).abs() / r).max(0.);
        spike(0.24, 0.05) * 0.148 - spike(0.34, 0.04) * 0.197 + spike(0.4, 0.046) * 0.78
            - spike(0.458, 0.037) * 0.335
            + spike(0.69, 0.114) * 0.207
    };
    for i in 0..240 {
        let point = |j: i32| v(j as f32 * 0.05 - 6., 7.301 + beat(j as f32 / 80.), -0.148);
        stroke(m, point(i), point(i + 1), 0.074, lamp(MINT));
    }
    for s in SIDES {
        let p = v(s * 17.17, 14.33, -0.356);
        let d = v(-s * (0.42 + 0.32 * (t * 0.476 + s).sin()), 1., 0.217).normalize();
        m.tube(
            p,
            p + d * 24.,
            0.193,
            2.63,
            18,
            lit(0xbfffff, 1.33).alpha(0.048),
        );
        bulb(m, p, 0.324, lamp(WHITE));
        m.glow(p + Z * 0.28, 1.24, WHITE, 1.89);
        for j in 0..4 {
            let q = v(s * (4.626 + 0.3 * j as f32), 11.18, -0.298);
            let dy = 1.42 + 1.17 * (t * 2. + j as f32 * 0.74).sin();
            m.cuboid(q, v(0.158, dy * 2., 0.079), lit(MINT, 1.47));
        }
    }
}

// Kurogane. Blast ducts feed a central rotary kiln above the exit.
fn foundry(m: &mut Mesh) {
    let steel = lit(0x5f5052, 0.29);
    let copper = lit(0xb44c2c, 0.6);
    for i in -9i32..=9 {
        let x = i as f32 * 1.944;
        if i.abs() > 1 {
            b(m, x, 2.21, -1.745, 1.925, 4.41, 2.859, col(0x382b35));
            for k in 0..14 {
                let y = 0.43 + k as f32 * 0.234;
                panel(m, x, y, -0.306, 1.731, 0.21, dark());
                panel(
                    m,
                    x,
                    y,
                    -0.297,
                    1.58,
                    0.038,
                    lit(0xff4515, 0.261 + 0.221 * (y * 2.753 + x).cos()),
                );
            }
            b(m, x - 0.91, 2.23, -0.27, 0.136, 4.4, 0.237, copper);
        }
        b(m, x, 9.31, -3.01, 0.246, 10.66, 0.36, steel);
        for k in 0..3 {
            let h = 4.64 + k as f32 * 3.383;
            if i == 9 {
                continue;
            }
            rod(m, v(x, h, -2.99), v(x + 1.89, h + 3.23, -2.99), 0.16, steel);
            b(m, x, h, -2.896, 2.06, 0.24, 0.42, copper);
            if i.abs() > 1 {
                panel(
                    m,
                    x + 0.934,
                    h + 1.502,
                    -3.16,
                    1.52,
                    2.689,
                    lit(0xee3612, 0.33),
                )
            }
        }
    }
    for s in SIDES {
        for j in 0..4 {
            let x = (10.87 + 1.5 * j as f32) * s;
            let p = v(x, 4.39, -2.182);
            m.tube(p, p + Y * 10.33, 0.69, 0.54, 20, steel);
            for k in 0..6 {
                let a = p + Y * (0.493 + 1.839 * k as f32);
                m.tube(a, a + Y * 0.203, 0.819, 0.819, 18, copper);
                m.tube(
                    a + Y * 0.206,
                    a + Y * 0.271,
                    0.724,
                    0.724,
                    18,
                    lit(FIRE, 1.66),
                );
            }
            let q = v(x, 6.747 + j as f32 * 2.115, -1.18);
            m.tube(p + Y * (q.y - p.y), q, 0.38, 0.39, 14, copper);
            let a = q - X * s * (x.abs() - 4.34);
            m.tube(q, a, 0.367, 0.367, 14, copper);
            for k in 0..3 {
                let p = q.lerp(a, 0.16 + k as f32 * 0.317);
                m.tube(p - X * 0.13, p + X * 0.13, 0.452, 0.452, 14, steel);
            }
        }
        let x = s * 8.71;
        b(m, x, 11.92, -0.993, 2.36, 1.9, 1.677, steel);
        hatch(m, x, 12.206, -0.149, 2.235, 0.442, 5, lit(GOLD, 0.991));
        b(m, x, 11.124, -0.989, 2.62, 0.32, 1.889, col(INK));
        b(m, x, 1.01, -0.358, 3., 1.98, 0.631, steel);
        b(m, x, 1.968, -0.42, 3.21, 0.19, 0.821, dark());
        hatch(m, x, 1.52, -0.034, 2.88, 0.253, 8, lit(GOLD, 0.99));
        for y in [4.284, 8.421, 12.578] {
            b(m, 14.58 * s, y, -0.453, 8.66, 0.224, 0.813, steel);
            handrail(m, 14.58 * s, y + 0.12, -0.154, 8.57, 9, copper);
            for k in 0..3 {
                panel(
                    m,
                    s * (11.797 + 2.745 * k as f32),
                    y,
                    -0.03,
                    1.407,
                    0.103,
                    lamp(AMBER),
                );
            }
        }
        b(m, 17.42 * s, 9.642, -0.891, 1.853, 10.223, 1.428, col(INK));
        for j in 0..25 {
            b(
                m,
                17.42 * s,
                5.24 + j as f32 * 0.364,
                -0.174,
                1.118,
                0.077,
                0.104,
                steel,
            );
        }
        for d in SIDES {
            b(
                m,
                17.42 * s + d * 0.609,
                9.594,
                -0.154,
                0.118,
                9.316,
                0.123,
                copper,
            )
        }
        m.light(v(8.461 * s, 3.186, 1.646), FIRE, 6.75, 8.092);
    }
    let p = v(0., 10.348, -1.202);
    disk(m, p, 4.273, 1.667, 80, steel);
    disk(m, p + Z * 0.146, 3.927, 0.386, 80, col(INK));
    disk(m, p + Z * 0.194, 3.236, 0.104, 80, lit(FIRE, 1.69));
    disk(m, p + Z * 0.239, 2.77, 0.127, 80, lit(0xff9a21, 2.071));
    for i in 0..24 {
        let u = polar(i as f32 * TAU / 24.);
        disk(
            m,
            p + u * 4.065 + Z * 0.093,
            0.119,
            0.144,
            6,
            lit(GOLD, 0.791),
        );
    }
    for s in SIDES {
        b(m, s * 4.876, 9.525, -0.72, 1.083, 9.84, 0.82, steel);
        for i in 0..10 {
            panel(
                m,
                s * 4.876,
                6.686 + i as f32 * 0.752,
                -0.286,
                0.684,
                0.469,
                lit(FIRE, 1.39),
            );
        }
        b(m, 6.452 * s, 5.338, -0.682, 2.412, 1.763, 1.248, copper);
        text(
            m,
            6.452 * s,
            5.336,
            -0.047,
            if s < 0. { "04" } else { "鋼" },
            1.183,
            lit(WHITE, 1.38),
        );
    }
    b(m, 0., 5.331, -0.671, 10.3, 1.723, 1.267, dark());
    text(
        m,
        0.,
        5.412,
        -0.031,
        "KUROGANE WORKS",
        1.092,
        lit(0xff922d, 2.93),
    );
    hatch(m, 0., 4.616, -0.027, 10.242, 0.177, 28, copper);
}
fn kiln(m: &mut Mesh, t: f32) {
    let p = v(0., 10.348, -0.756);
    for i in 0..12 {
        let a = t * 0.42 + TAU * i as f32 / 12.;
        let u = polar(a);
        let q = polar(a + 0.92);
        let r = polar(a + 0.278);
        let d = polar(a + 1.211);
        m.quad(
            p + u * 3.376,
            p + r * 3.376,
            p + d * 0.924,
            p + q * 0.924,
            lit(0x491c20, 0.477),
        );
        stroke(m, p + u * 3.358, p + q * 0.967, 0.051, lit(AMBER, 2.64));
    }
    ring(m, p + Z * 0.096, 3.573, 0.352, 68, lit(0x702e22, 0.681));
    disk(m, p + Z * 0.523, 1.11, 0.754, 36, col(0x222333));
    ring(m, p + Z * 0.547, 0.96, 0.072, 34, lamp(AMBER));
    text(m, 0., p.y, p.z + 0.583, "黒鋼", 0.692, lamp(AMBER));
    for s in SIDES {
        let x = s * 8.71;
        for j in -6i32..=6 {
            let a = j as f32;
            for i in 0..15 {
                let y = 2.06 + i as f32 * 0.596;
                let u = x + 0.104 * a + 0.054 * (a * 2.53 + y - t * 2.).sin();
                let c = if j.abs() > 4 {
                    FIRE
                } else if j.abs() > 2 {
                    0xff7b0c
                } else {
                    0xffcc48
                };
                b(
                    m,
                    u,
                    y + 0.288,
                    -0.112,
                    0.142,
                    0.619,
                    0.136,
                    lit(c, 1.64 + (y * 2.07 + t * 7.1 + a).sin() * 0.614),
                );
            }
        }
        m.glow(v(x, 2.08, -0.033), 3.44, FIRE, 1.34);
        for i in 0..87 {
            let f = i as f32;
            let k = (f * 0.711 + t * (0.373 + 0.094 * (f % 7.))).fract();
            let q = v(
                x + 2.663 * k * (f * 177.645).sin(),
                2. + (f % 13. + 2.5) * k * (1. - k),
                -0.36 + 0.31 * (f * 123.).cos(),
            );
            let r = q + v(0.094 * (f * 177.645).sin(), 0.086 * (1. - 2. * k), 0.);
            stroke(m, q, r, 0.043, lit(AMBER, 4.78));
        }
    }
    m.light(
        v(0., 10.376, 0.467),
        FIRE,
        7.42 + 2. * (t * 5.432).sin(),
        9.,
    );
}

// Hoshimi. Two candy-striped pavilions flank a star wheel. The cabins hang
// vertically from their pins as the truss turns.
fn star(m: &mut Mesh, p: Vec3, r: f32, c: Mat) {
    for j in 0..10 {
        let a = FRAC_PI_2 + j as f32 * PI / 5.;
        let (u, h) = if j % 2 == 0 {
            (r, r * 0.442)
        } else {
            (r * 0.442, r)
        };
        m.tri(p, p + polar(a) * u, p + polar(a + PI / 5.) * h, c);
    }
}
fn midway(m: &mut Mesh) {
    let rose = lit(0xb82773, 0.63);
    let violet = lit(0x4e2986, 0.691);
    for s in SIDES {
        let x = s * 13.519;
        b(m, x, 7.483, -2.449, 10.414, 14.48, 2.34, violet);
        for j in 0..5 {
            let u = (9.642 + j as f32 * 1.989) * s;
            b(m, u, 7.49, -1.078, 1.641, 13.764, 0.63, rose);
            panel(m, u, 7.514, -0.752, 1.339, 13.477, lit(0x411845, 0.54));
            panel(
                m,
                u,
                7.417,
                -0.745,
                0.167,
                13.164,
                lamp(if j % 2 == 0 { PINK } else { 0xab6cf8 }),
            );
            for i in 0..6 {
                star(
                    m,
                    v(u, 8.118 + i as f32 * 1.145, -0.681),
                    0.437,
                    lit(AMBER, 1.914),
                );
            }
        }
        for (y, w) in [(8.92, 9.11), (7.828, 6.49), (6.743, 4.84)] {
            b(m, x, y, -0.521, w, 0.481, 0.456, rose);
            for i in 0..15 {
                bulb(
                    m,
                    v(x + (i as f32 - 7.) * w / 15., y, -0.261),
                    0.098,
                    lamp(WHITE),
                );
            }
        }
        let p = v(x, 10.891, -0.504);
        disk(m, p, 2.921, 0.677, 52, lit(0x261346, 0.93));
        ring(m, p + Z * 0.057, 2.813, 0.148, 60, lamp(PINK));
        ring(m, p + Z * 0.065, 2.414, 0.068, 60, lamp(AMBER));
        if s < 0. {
            disk(m, p + Z * 0.116, 1.91, 0.087, 56, lamp(0xffca74));
            disk(
                m,
                p + v(0.632, 0.345, 0.175),
                1.62,
                0.09,
                56,
                lit(0x261346, 0.93),
            );
            star(m, p + v(0.775, 0.254, 0.19), 0.884, lamp(PINK));
        } else {
            star(m, p + Z * 0.131, 2.186, lamp(AMBER));
            star(m, p + Z * 0.152, 1.665, rose);
            star(m, p + Z * 0.185, 1.181, lamp(PINK));
        }
        // Faceted canopies with scalloped skirts, illuminated ticket grilles.
        for i in 0..16 {
            let a = x - 5.048 + i as f32 * 0.631;
            let q = v(a, 4.483, -0.234);
            let c = if i % 2 == 0 { lit(WHITE, 0.92) } else { rose };
            let top = |u: f32| v(x + (u - x) * 0.29, 6.667, -0.743);
            m.quad(q, q + X * 0.631, top(a + 0.631), top(a), c);
            disk(m, q + X * 0.3155, 0.315, 0.127, 12, c);
            bulb(m, q + X * 0.314 - Y * 0.141 + Z * 0.067, 0.07, lamp(AMBER));
        }
        for j in -2..=2 {
            let a = x + 1.956 * j as f32;
            b(m, a, 2.063, -0.67, 1.948, 4.125, 0.753, rose);
            panel(m, a, 2.562, -0.285, 1.693, 2.583, dark());
            panel(m, a, 2.234, -0.278, 1.533, 1.677, lit(0xffbc76, 1.26));
            for d in -4..=4 {
                panel(m, a + d as f32 * 0.161, 2.241, -0.266, 0.042, 1.69, violet);
            }
            b(m, a, 1.211, -0.254, 1.915, 0.124, 0.395, violet);
            text(m, a, 3.456, -0.253, "TICKETS", 0.312, lit(WHITE, 1.62));
            star(m, v(a, 0.654, -0.273), 0.443, lamp(AMBER));
        }
        for i in 0..8 {
            let x = s * (3.057 + i as f32 * 0.629);
            b(
                m,
                x,
                2.18,
                -1.869,
                0.602,
                4.351,
                3.261,
                if i % 2 == 0 { rose } else { violet },
            );
            panel(m, x, 2.191, -0.193, 0.09, 4.05, lamp(PINK));
        }
        let foot = v(5.6 * s, 4.933, -1.75);
        rod(m, foot, v(0., 13.544, -1.75), 0.652, rose);
        rod(
            m,
            foot + Z * 0.304,
            v(0., 13.544, -1.446),
            0.118,
            lamp(PINK),
        );
        m.light(v(s * 10.11, 6.628, 0.616), PINK, 4.979, 8.73);
    }
    for j in 0..3 {
        b(
            m,
            0.,
            5.435 + j as f32 * 0.075,
            -0.49 - j as f32 * 0.098,
            15.126 + j as f32 * 0.635,
            1.953 + j as f32 * 0.374,
            0.811,
            [violet, lamp(PINK), rose][j],
        );
    }
    for s in SIDES {
        for i in 0..32 {
            bulb(
                m,
                v((i as f32 - 15.5) * 0.495, 5.476 + s * 1.103, -0.104),
                0.082,
                lamp(0xffd270),
            );
        }
        star(m, v(6.398 * s, 5.465, -0.069), 0.754, lamp(AMBER));
    }
    text(m, -2.327, 5.448, -0.061, "HOSHIMI", 1.443, lit(WHITE, 1.99));
    text(
        m,
        3.287,
        5.448,
        -0.061,
        "星海遊園地",
        0.812,
        lit(PINK, 2.351),
    );
}
fn wheel(m: &mut Mesh, t: f32) {
    let p = v(0., WHEEL_Y, WHEEL_Z);
    let colors = [PINK, AMBER, 0xc282fe, CYAN];
    let rad = WHEEL_R;
    let a0 = t * 0.136;
    let steel = lit(0x853968, 0.903);
    for i in 0..80 {
        let a = a0 + i as f32 * TAU / 80.;
        let u = polar(a);
        let q = polar(a + TAU / 80.);
        let c = colors[((i as f32 + 4. * t) as usize / 6) % 4];
        for r in [rad, rad - 0.821] {
            rod(m, p + u * r, p + q * r, 0.106, steel);
            stroke(
                m,
                p + u * r + Z * 0.061,
                p + q * r + Z * 0.061,
                0.064,
                lamp(c),
            );
        }
        stroke(
            m,
            p + u * rad,
            p + q * (rad - 0.821),
            0.063,
            lit(WHITE, 0.83),
        );
        bulb(m, p + u * (rad - 0.41) + Z * 0.036, 0.098, lamp(c));
    }
    for i in 0..16 {
        let a = a0 + i as f32 * TAU / 16.;
        let u = polar(a);
        let c = colors[i % 4];
        let hub = p + u * rad;
        for s in SIDES {
            let end = p + polar(a + s * 0.152) * 1.497;
            stroke(m, hub, end, 0.083, lit(c, 1.52));
        }
        let win = hub - Y * 0.774 + Z * 0.151;
        m.cuboid(win, v(1.114, 1.123, 0.381), lit(c, 0.76));
        m.cuboid(win + Y * 0.485, v(1.325, 0.156, 0.448), lit(c, 1.167));
        m.cuboid(win - Y * 0.447, v(1.214, 0.184, 0.462), steel);
        panel(m, win.x, win.y, win.z + 0.207, 1.013, 0.687, dark());
        for s in SIDES {
            panel(
                m,
                win.x + s * 0.238,
                win.y,
                win.z + 0.218,
                0.423,
                0.593,
                lit(0xffdd93, 1.761),
            );
        }
        bulb(m, hub + Z * 0.199, 0.164, lamp(c));
        rod(m, hub + Z * 0.18, win, 0.084, steel);
    }
    disk(m, p + Z * 0.179, 1.865, 0.564, 48, lit(0x421856, 0.844));
    ring(m, p + Z * 0.231, 1.779, 0.088, 48, lamp(PINK));
    for j in 0..3 {
        m.push(
            p + Z * (0.264 + 0.044 * j as f32),
            Quat::from_rotation_z(a0),
            1.,
        );
        star(
            m,
            Vec3::ZERO,
            1.564 - 0.346 * j as f32,
            [lamp(AMBER), steel, lamp(PINK)][j],
        );
        m.pop();
    }
    m.glow(p + Z * 0.496, 2.72, PINK, 0.606);
}

pub fn build(m: &mut Mesh, map: &District) {
    if !(1..=5).contains(&map.id) {
        return;
    }
    m.push(v(0., 0., -18.5), Quat::IDENTITY, 1.);
    shell(m, map.id);
    match map.id {
        1 => {
            docks(m);
            dock_details(m);
        }
        2 => {
            shrine(m);
            shrine_details(m);
        }
        3 => {
            hospital(m);
            triage(m);
        }
        4 => {
            foundry(m);
            ductwork(m);
        }
        _ => {
            midway(m);
            midway_details(m);
        }
    }
    m.pop();
}
pub fn animate(m: &mut Mesh, map: &District, t: f32, open: f32) {
    if !(1..=5).contains(&map.id) {
        return;
    }
    m.push(v(0., 0., -18.5), Quat::IDENTITY, 1.);
    doors(m, map.id, open, t);
    match map.id {
        1 => crane(m, t),
        2 => festival(m, t),
        3 => telemetry(m, t),
        4 => kiln(m, t),
        _ => wheel(m, t),
    }
    atmosphere(m, map.id, t);
    m.pop();
}

// The dressing below is mounted inside the facade reveal. Only light and
// drifting particles cross the edge of the roof or spill out onto the plaza.
fn dock_details(m: &mut Mesh) {
    let brass = lit(0xdb7d29, 0.76);
    for s in SIDES {
        // A mooring winch, its guide rollers and a cage around the inspection ladder.
        let p = v(s * 16.638, 8.864, -0.636);
        disk(m, p, 1.491, 1.72, 44, col(INK));
        for i in 0..4 {
            ring(m, p + Z * 0.023, 1.403 - i as f32 * 0.088, 0.042, 44, brass);
        }
        for i in 0..12 {
            let a = i as f32 * TAU / 12.;
            let r = polar(a);
            stroke(
                m,
                p + r * 0.315 + Z * 0.045,
                p + r + Z * 0.045,
                0.116,
                lit(0x9aafa5, 0.62),
            );
            disk(m, p + r * 0.988 + Z * 0.097, 0.062, 0.083, 6, lamp(AMBER));
        }
        disk(m, p + Z * 0.316, 0.422, 0.416, 16, brass);
        disk(m, p + Z * 0.384, 0.223, 0.131, 6, dark());
        for i in 0..2 {
            rod(
                m,
                p + v(0., 1.327 + i as f32 * 0.08, 0.),
                v(s * 3., 13.072 + i as f32 * 0.076, -1.91),
                0.046,
                dark(),
            );
        }
        for x in [17.95, 18.59] {
            b(m, s * x, 9.623, -0.193, 0.101, 6.62, 0.132, brass);
        }
        for i in 0..18 {
            b(
                m,
                s * 18.27,
                6.54 + i as f32 * 0.364,
                -0.207,
                0.635,
                0.064,
                0.094,
                col(INK),
            );
        }
        for j in 0..2 {
            let x = s * (6.73 + 7.75 * j as f32) - 3.053;
            for k in 0..3 {
                let y = 0.994 + k as f32 * 1.998;
                // White corner plates, manifest seals and painted tie-downs.
                for i in 0..6 {
                    panel(
                        m,
                        x,
                        y + 0.539 + i as f32 * 0.043,
                        -0.142,
                        0.476 - i as f32 * 0.036,
                        0.024,
                        lit(WHITE, 0.81),
                    );
                }
                panel(m, x, y - 0.574, -0.156, 0.561, 0.31, lit(AMBER, 0.84));
                text(m, x, y - 0.57, -0.142, "24T", 0.193, dark());
            }
        }
    }
}

fn shrine_details(m: &mut Mesh) {
    let gold = lit(0xffbf67, 1.574);
    let silk = lit(0x421737, 0.51);
    for s in SIDES {
        // Long brocade banners frame the torii. Five lobes and a star of stamens.
        for i in 0..2 {
            let x = s * (8.798 + 6.574 * i as f32);
            let p = v(x, 11.421, -0.124);
            b(m, x, 12.548, -0.173, 1.886, 0.097, 0.15, gold);
            panel(m, x, 8.984, -0.127, 1.591, 7.071, silk);
            for q in SIDES {
                let a = v(x + q * 0.796, 5.455, -0.127);
                m.tri(a, v(x, 5.455, -0.127), a - Y * 0.692, silk);
                panel(m, x + q * 0.689, 8.947, -0.108, 0.044, 7.047, gold);
                panel(m, x + q * 0.571, 8.98, -0.104, 0.011, 7.024, gold);
                stroke(
                    m,
                    v(x, 5.465, -0.092),
                    a - Z * (a.z + 0.092) - Y * 0.602,
                    0.034,
                    gold,
                );
            }
            ring(m, p + Z * 0.019, 0.536, 0.035, 36, gold);
            for j in 0..5 {
                let a = FRAC_PI_2 + TAU * j as f32 / 5.;
                let r = polar(a);
                m.oval(
                    p + r * 0.252 + Z * 0.041,
                    v(0.203, 0.1, 0.021),
                    Quat::from_rotation_z(a),
                    9,
                    4,
                    gold,
                );
            }
            for (j, c) in ["彼", "岸", "神", "社"].iter().enumerate() {
                text(
                    m,
                    x,
                    10.281 - j as f32 * 1.197,
                    -0.081,
                    c,
                    0.944,
                    lit(0xffdec2, 1.38),
                );
            }
            for j in 0..4 {
                let y = 6.102 + j as f32 * 0.116;
                for q in SIDES {
                    stroke(
                        m,
                        v(x, y, -0.091),
                        v(x + q * 0.492, y - 0.327, -0.091),
                        0.031,
                        gold,
                    );
                }
            }
        }
        // Bright paper votive slips tied along the lower arcade.
        for i in 0..20 {
            let x = s * (5.31 + i as f32 * 0.65);
            let p = v(x, 1.188 + (i as f32 * 0.683).cos() * 0.119, -0.242);
            let q = p + v(0.042 * (x * 3.).sin(), -0.287, -0.03);
            let a = v(0.12, 0., 0.);
            m.tri(p, p + v(-0.12, -0.086, 0.), p + v(0.12, -0.086, 0.), gold);
            m.quad(
                p - a - Y * 0.085,
                p + a - Y * 0.085,
                q + a,
                q - a,
                lit(0xe09748, 0.83),
            );
            stroke(
                m,
                p - Y * 0.093 + Z * 0.008,
                q + Y * 0.02 + Z * 0.035,
                0.031,
                col(0xae1918),
            );
            let k = x + s * 0.65;
            rod(
                m,
                p,
                v(k, 1.188 + ((i + 1) as f32 * 0.683).cos() * 0.119, -0.242),
                0.025,
                dark(),
            );
        }
    }
}

fn triage(m: &mut Mesh) {
    let red = lit(0xdb2c43, 1.124);
    let paper = lit(WHITE, 1.332);
    for s in SIDES {
        for j in 0..8 {
            let x = s * (3.807 + j as f32 * 1.936);
            let p = v(x, 1.97, -0.178);
            // Etched frosted observation windows and a small ward directory.
            for u in [-0.744, 0.744] {
                b(
                    m,
                    x + u,
                    1.573,
                    -0.213,
                    0.064,
                    2.361,
                    0.079,
                    lit(0x426273, 0.647),
                );
            }
            if j % 2 == 0 {
                panel(m, x, 1.968, -0.202, 1.056, 1.075, lit(0x295263, 0.53));
                panel(m, x, 2.334, -0.193, 1.002, 0.232, red);
                text(
                    m,
                    x,
                    2.332,
                    -0.174,
                    ["受付", "救急", "病棟", "出口"][j / 2],
                    0.183,
                    paper,
                );
                for k in 0..4 {
                    let y = 2.086 - k as f32 * 0.147;
                    panel(m, x - 0.316, y, -0.165, 0.174, 0.097, lit(MINT, 0.896));
                    panel(
                        m,
                        x + 0.074,
                        y,
                        -0.158,
                        0.446 - k as f32 * 0.043,
                        0.052,
                        paper,
                    );
                }
            } else {
                ring(m, p, 0.442, 0.035, 32, lit(0x54a3b3, 0.49));
                panel(m, x, p.y, -0.155, 0.559, 0.14, paper);
                panel(m, x, p.y, -0.151, 0.14, 0.559, paper);
            }
            for k in -3..=3 {
                panel(
                    m,
                    x + k as f32 * 0.188,
                    0.598,
                    -0.195,
                    0.1,
                    0.332,
                    lit(0x457d98, 0.55),
                );
            }
        }
        for k in 0..3 {
            let x = (7.714 + k as f32 * 2.73) * s;
            b(m, x, 14.171, -0.247, 2.456, 0.326, 0.278, col(INK));
            panel(m, x, 14.17, -0.098, 2.191, 0.176, red);
        }
        panel(m, s * 10.302, 8.081, -0.072, 2.86, 0.833, col(INK));
        text(
            m,
            s * 10.302,
            8.09,
            -0.051,
            if s < 0. { "西病棟" } else { "東病棟" },
            0.602,
            lamp(WHITE),
        );
    }
}

fn ductwork(m: &mut Mesh) {
    let steel = lit(0xb38b71, 0.4);
    for s in SIDES {
        for j in 0..2 {
            let x = s * (6.145 + j as f32 * 1.039);
            for i in 0..15 {
                let p = v(x, 14.44 - 0.492 * i as f32, -0.451);
                if i % 2 == 0 {
                    ring(m, p, 0.316, 0.081, 16, steel);
                    ring(m, p + Z * 0.015, 0.267, 0.032, 16, lit(0xff892b, 0.767));
                } else {
                    rod(m, p - Y * 0.324, p + Y * 0.324, 0.124, steel);
                }
            }
            let p = v(x, 6.863, -0.449);
            disk(m, p, 0.441, 0.272, 20, dark());
            ring(m, p + Z * 0.04, 0.391, 0.084, 16, steel);
            disk(m, p + Z * 0.106, 0.193, 0.132, 6, lit(GOLD, 0.92));
        }
        for i in 0..3 {
            let x = (11.37 + 2.337 * i as f32) * s;
            panel(m, x, 2.039, -0.192, 1.644, 1.431, dark());
            hatch(m, x, 2.568, -0.183, 1.537, 0.234, 6, lit(GOLD, 1.19));
            text(m, x, 2.04, -0.155, "危険", 0.516, lamp(AMBER));
            text(m, x, 1.557, -0.149, "KEEP OUT", 0.198, lit(WHITE, 1.076));
        }
    }
}

fn midway_details(m: &mut Mesh) {
    for s in SIDES {
        for j in 0..5 {
            let x = (9.605 + j as f32 * 1.956) * s;
            panel(m, x, 1.884, -0.205, 0.937, 0.676, col(INK));
            panel(m, x, 1.878, -0.187, 0.839, 0.552, lit(0xb31d61, 0.92));
            text(
                m,
                x,
                1.886,
                -0.156,
                ["01", "02", "03", "04", "05"][j],
                0.384,
                lamp(WHITE),
            );
        }
        for j in 0..3 {
            let p = v(s * (3.815 + j as f32 * 1.552), 2.582, -0.127);
            disk(m, p, 0.674, 0.154, 28, lit(0x3b134e, 0.82));
            ring(m, p + Z * 0.046, 0.612, 0.063, 32, lamp(PINK));
            text(
                m,
                p.x,
                p.y,
                -0.061,
                ["遊", "園", "地"][if s > 0. { j } else { 2 - j }],
                0.756,
                lit(WHITE, 1.77),
            );
        }
    }
}
fn beacon(m: &mut Mesh, p: Vec3, c: u32, k: f32) {
    m.glow(p + Z * 0.16, 1.266, c, 0.685 * k);
    m.glow(p + Z * 0.18, 0.364, c, 1.91 * k);
}
fn atmosphere(m: &mut Mesh, id: u8, t: f32) {
    let distance = (m.eye - v(0., 7., -18.5)).length();
    if distance > 89. {
        return;
    }
    let fade = ((89. - distance) / 23.).clamp(0., 1.);
    for s in SIDES {
        match id {
            1 => {
                // Paired marine warning lamps and thin sodium-lit mist.
                let flash = (t * 3.4 + s * 1.684).cos().max(0.).powi(6);
                let p = v(s * 17.35, 13.72, 0.056);
                beacon(m, p, 0xff771e, (0.18 + flash) * fade);
                for i in 0..12 {
                    let f = i as f32;
                    let w = (t * 0.064 + f * 0.457).fract();
                    let a = f * 2.2 + t * 0.188;
                    let p = v(
                        s * (4.8 + 12.7 * w),
                        0.76 + 0.22 * a.cos(),
                        1.275 + 0.56 * a.sin(),
                    );
                    m.glow(p, 2.1 + w * 2.88, CYAN, 0.052 * (PI * w).sin() * fade);
                }
            }
            2 => {
                for j in 0..5 {
                    let p = v(s * (7.71 + j as f32 * 2.193), 2.625, 0.02);
                    let flicker = 0.92 + 0.08 * (t * 3.673 + j as f32).cos();
                    m.glow(p, 1.71, 0xff5f22, 0.502 * flicker * fade);
                    m.glow(p + Y * 8.9, 1.82, 0xff6c23, 0.336 * flicker * fade);
                }
                for i in 0..34 {
                    let f = i as f32;
                    let w = (t * (0.058 + 0.044 * (f % 3.)) + f * 0.679).fract();
                    let a = t * 1.324 + f;
                    let p = v(
                        s * (4.42 + (f * 8.17) % 12.91) + a.sin() * 1.083,
                        w * 6.477,
                        0.731 + (f * 1.255) % 3.32 + a.cos() * 0.433,
                    );
                    let k = fade * (w * PI).sin();
                    m.glow(p, 0.093, AMBER, 1.88 * k);
                    m.glow(p, 0.482, 0xff4f1b, 0.251 * k);
                }
            }
            3 => {
                let flash = (t * 5.768 + s * 1.514).cos().max(0.).powi(3);
                for k in 0..3 {
                    let p = v((7.714 + k as f32 * 2.73) * s, 14.173, 0.132);
                    beacon(m, p, 0xff1831, (0.076 + flash) * fade);
                }
                let p = v(13.694 * s, 4.331, 0.079);
                m.glow(p, 3.936, MINT, 0.224 * fade);
                m.light(p + v(0., 0.434, 1.398), 0xff1a3a, flash * 4.862, 6.424);
            }
            4 => {
                // Furnace gas drifts up the facade and over the roofline.
                for i in 0..28 {
                    let f = i as f32;
                    let w = (f * 0.484 + t * (0.116 + 0.016 * (f % 3.))).fract();
                    let a = t * 0.716 + f * 1.592;
                    let p = v(
                        s * (8.711 + 0.316 * a.sin() + w * 1.723),
                        2.077 + w * 7.666,
                        0.608 + 0.266 * a.cos(),
                    );
                    let c = if i % 3 == 0 { 0xffbc59 } else { 0xff4c18 };
                    m.glow(p, 0.736 + 1.586 * w, c, 0.102 * fade * (1. - w));
                    let q = v(
                        s * (12.084 + 1.5 * (f % 4.)) + (0.26 + w) * a.sin() + 2.809 * w,
                        14.307 + 9.118 * w,
                        -0.992 + a.cos() * 0.471,
                    );
                    m.glow(
                        q,
                        1.08 + w * 3.826,
                        0xfd6639,
                        (1. - w).powi(2) * 0.073 * fade,
                    );
                }
                m.glow(
                    v(0., 10.38, 0.075),
                    6.58,
                    FIRE,
                    fade * (0.408 + 0.119 * (t * 3.478).sin()),
                );
            }
            _ => {
                for i in 0..16 {
                    let a = t * 0.136 + i as f32 * TAU / 16.;
                    let p = v(0., WHEEL_Y, 0.) + polar(a) * WHEEL_R;
                    if (p.x * s) > 0. && p.y > 6.742 {
                        let c = [PINK, AMBER, 0xc282fe, CYAN][i % 4];
                        m.glow(p - Y * 0.51, 1.708, c, fade * 0.369);
                    }
                    let p = v(s * (i as f32 + 0.5) * 0.495, 6.573, 0.018);
                    let k = (i as f32 * 0.843 - t * 4.144).cos().max(0.).powi(4);
                    m.glow(p, 0.806, AMBER, k * fade);
                }
                let p = v(13.519 * s, 10.891, 0.158);
                m.glow(p, 4.506, if s < 0. { AMBER } else { PINK }, 0.225 * fade);
                for i in 0..24 {
                    let f = i as f32;
                    let h = (f * 0.467 - t * (0.122 + 0.024 * (f % 3.))).rem_euclid(1.);
                    let a = t + f;
                    let p = v(
                        (3. + (f * 3.824) % 14.) * s + a.sin(),
                        h * 13.2,
                        1.42 + a.cos(),
                    );
                    let d = polar(a * 4.) * (0.037 + 0.011 * (f % 4.));
                    let q = Z.cross(d) * (a * 3.).sin() * 0.456;
                    let c = [AMBER, CYAN, PINK][i % 3];
                    m.quad(
                        p - d - q,
                        p + d - q,
                        p + d + q,
                        p - d + q,
                        lit(c, 1.629).alpha((h * PI).sin() * fade * 0.88),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ferris_wheel_stays_inside_the_rooftop_collision_shape() {
        let solids = colliders(5);
        let mut mesh = Mesh::default();
        // One spoke interval covers every gondola position.
        for i in 0..16 {
            mesh.clear(Vec3::ZERO, X, Y);
            mesh.push(v(0., 0., -18.5), Quat::IDENTITY, 1.);
            wheel(&mut mesh, TAU * i as f32 / (16. * 16. * 0.136));
            mesh.pop();
            for vertex in &mesh.vertices {
                let p = Vec3::from_array(vertex.pos);
                if p.y > 15. {
                    assert!(
                        solids
                            .iter()
                            .any(|s| s.contains(p, 0.001) && p.y <= s.h + 0.001),
                        "{p:?}"
                    );
                }
            }
        }
    }
}
