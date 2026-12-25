//! Tsukishiro south entrance, its viaduct, and the last train.
use crate::{
    district::Solid,
    geo::{Mat, Mesh, v},
};
use sapphire_math::Vec3;
use std::f32::consts::TAU;

const RAIL_END: f32 = 140.;
const HUB_HALF: f32 = 19.;
const RAIL_Z: f32 = -21.405;
const RAIL_DEPTH: f32 = 5.81;
const UNDERPASS: f32 = 6.98;
const ROOF: f32 = 13.86;
const PIERS: [f32; 5] = [39., 57., 75., 93., 111.];

/// The two outboard sections connect to the existing district block at ±19.
/// The train moves inside a sealed gallery. The upper deck is a traversable
/// surface, and the entire street below it stays open except at the piers.
pub fn colliders() -> Vec<Solid> {
    let mut solids = Vec::new();
    for s in [-1., 1.] {
        solids.push(Solid {
            x: s * (HUB_HALF + RAIL_END) * 0.5,
            z: RAIL_Z,
            w: RAIL_END - HUB_HALF,
            d: RAIL_DEPTH,
            bottom: UNDERPASS,
            h: ROOF,
        });
        solids.push(Solid {
            x: s * 22.5,
            z: -20.42,
            w: 7.,
            d: 3.84,
            bottom: 0.,
            h: UNDERPASS,
        });
        for x in PIERS {
            solids.push(Solid {
                x: s * x,
                z: RAIL_Z,
                w: 1.46,
                d: 2.14,
                bottom: 0.,
                h: UNDERPASS,
            });
        }
    }
    solids
}

fn paint(c: u32) -> Mat {
    Mat::new(c)
}
fn glow(c: u32, k: f32) -> Mat {
    Mat::lit(c, k)
}
fn steel() -> Mat {
    paint(0x32465a)
}
fn iron() -> Mat {
    paint(0x142232)
}
fn brass() -> Mat {
    glow(0xc48f58, 0.36)
}
fn lamp() -> Mat {
    glow(0xffbe65, 3.4)
}
fn paper() -> Mat {
    glow(0xffdfaa, 1.6)
}
fn ink() -> Mat {
    paint(0x101820)
}

fn panel(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, mat: Mat) {
    let (u, t) = (w * 0.5, h * 0.5);
    m.quad(
        v(x - u, y - t, z),
        v(x + u, y - t, z),
        v(x + u, y + t, z),
        v(x - u, y + t, z),
        mat,
    )
}
#[allow(clippy::too_many_arguments)]
fn block(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, mat: Mat) {
    m.cuboid(v(x, y, z), v(w, h, d), mat)
}
fn label(m: &mut Mesh, x: f32, y: f32, z: f32, s: &str, h: f32, mat: Mat) {
    m.text(v(x, y, z), Vec3::X, Vec3::Y, s, h, mat);
}
#[allow(clippy::too_many_arguments)]
fn disc(m: &mut Mesh, x: f32, y: f32, z: f32, r: f32, d: f32, n: usize, mat: Mat) {
    m.tube(v(x, y, z - d), v(x, y, z), r, r, n, mat)
}
#[allow(clippy::too_many_arguments)]
fn brazing(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, t: f32, mat: Mat) {
    for s in [-1., 1.] {
        block(m, x + s * w * 0.5, y, z, t, h, t, mat);
        block(m, x, y + s * h * 0.5, z, w + t, t, t, mat);
    }
}

// The tower rises out of the canopy in front of the elevated tracks.
fn tower(m: &mut Mesh) {
    let y = 10.739;
    for (w, h, z) in [
        (9.5, 11.7, -17.2),
        (8.62, 12.75, -16.95),
        (7.8, 13.72, -16.7),
        (5.5, 14.38, -16.5),
        (3., 14.92, -16.25),
        (1.1, 15.35, -16.05),
    ] {
        let h = 11.77 + (h - 11.7) * 0.786;
        block(m, 0., (h + 4.2) / 2., z - 1.1, w, h - 4.2, 2.2, iron());
        block(m, 0., h, z - 1.1, w + 0.21, 0.13, 2.49, brass());
        block(m, 0., h - 0.18, z, w, 0.14, 0.2, steel());
        for s in [-1., 1.] {
            block(
                m,
                s * (w * 0.5 - 0.16),
                (h + 4.) / 2.,
                z,
                0.18,
                h - 4.,
                0.28,
                steel(),
            );
            block(
                m,
                s * (w * 0.5 - 0.16),
                (h + 4.) / 2. - 0.11,
                z + 0.15,
                0.055,
                h - 4.22,
                0.05,
                glow(0xffab50, 1.8),
            );
        }
    }
    for i in -9..=9 {
        let x = i as f32 * 0.4;
        block(m, x, 9.2, -16.47, 0.17, 8.15, 0.54, steel());
        block(m, x, 9.2, -16.18, 0.058, 8.15, 0.065, brass());
    }
    block(m, 0., 14.761, -16.68, 0.09, 0.236, 0.09, steel());
    m.ball(
        v(0., 14.91, -16.68),
        v(0.085, 0.071, 0.085),
        10,
        6,
        glow(0xff1c20, 6.),
    );
    for (r, z, d, mat) in [
        (3.53, -15.84, 1.0, brass()),
        (3.45, -15.65, 0.22, iron()),
        (3.28, -15.52, 0.15, lamp()),
        (3.23, -15.41, 0.15, steel()),
        (3.13, -15.32, 0.12, brass()),
        (3.04, -15.24, 0.10, ink()),
        (2.93, -15.215, 0.06, glow(0xffca79, 1.52)),
        (2.78, -15.20, 0.04, glow(0xffdfab, 1.03)),
        (2.1, -15.18, 0.04, glow(0xc59566, 0.62)),
        (2.065, -15.16, 0.04, glow(0xffe8c6, 1.24)),
    ] {
        disc(m, 0., y, z, r, d, 112, mat);
    }
    for i in 0..60 {
        let a = i as f32 * TAU / 60.;
        let radial = v(a.sin(), a.cos(), 0.);
        let tangent = v(a.cos(), -a.sin(), 0.);
        let c = v(0., y, -15.12);
        let major = i % 5 == 0;
        let top = c + radial * 2.78;
        let bottom = c + radial * (if major { 2.17 } else { 2.56 });
        let edge = tangent * (if major { 0.095 } else { 0.031 });
        m.quad(top - edge, top + edge, bottom + edge, bottom - edge, ink());
        if major {
            let p = c + radial * 3.365;
            disc(m, p.x, p.y, -15.59, 0.054, 0.09, 8, brass());
        }
    }
    // Nearly overlapping hands at 23:59, with the vermilion seconds hand frozen.
    for (angle, len, w, z, mat) in [
        (-0.009_f32, 1.82, 0.15, -15.04, ink()),
        (-TAU / 60., 2.54, 0.085, -14.98, iron()),
        (2.03, 2.58, 0.035, -14.93, glow(0xe41020, 0.58)),
    ] {
        let t = v(angle.cos(), -angle.sin(), 0.) * w;
        let d = v(angle.sin(), angle.cos(), 0.);
        let c = v(0., y, z);
        m.quad(
            c - d * 0.46 - t,
            c - d * 0.46 + t,
            c + d * len + t * 0.58,
            c + d * len - t * 0.58,
            mat,
        );
    }
    disc(m, 0., y, -14.89, 0.23, 0.3, 32, ink());
    disc(m, 0., y, -14.85, 0.13, 0.06, 24, brass());
    panel(m, 0., y - 1.13, -15.09, 1.89, 0.72, iron());
    label(m, 0., y - 1.12, -15.07, "23:59", 0.53, lamp());
}

fn marquee(m: &mut Mesh) {
    block(m, 0., 5.66, -13.18, 10.8, 2.45, 0.61, iron());
    block(m, 0., 5.66, -12.866, 10.62, 2.29, 0.07, paint(0x173141));
    brazing(m, 0., 5.66, -12.786, 10.52, 2.18, 0.064, brass());
    for s in [-1., 1.] {
        for i in 0..4 {
            let w = 4.8 - i as f32 * 0.64;
            block(
                m,
                s * (5.4 + w / 2.),
                5.98 - i as f32 * 0.32,
                -13.19,
                w,
                0.23,
                0.34,
                steel(),
            );
            panel(
                m,
                s * (5.36 + w / 2.),
                5.98 - i as f32 * 0.32,
                -13.,
                w,
                0.057,
                lamp(),
            );
        }
        block(m, s * 5.37, 5.64, -12.84, 0.21, 2.6, 0.28, brass());
        block(m, s * 5.37, 5.64, -12.68, 0.061, 2.36, 0.04, lamp());
    }
    // Enamel rail emblem, a rising crescent over converging tracks.
    disc(m, -3.94, 5.66, -12.74, 0.86, 0.13, 64, lamp());
    disc(m, -3.69, 5.88, -12.69, 0.69, 0.08, 64, paint(0x173141));
    for i in 0..3 {
        let y = 5.34 + i as f32 * 0.17;
        panel(m, -3.52, y, -12.66, 1.21 - i as f32 * 0.21, 0.079, paper());
    }
    label(m, 0., 5.98, -12.68, "月 白 駅", 1.25, glow(0xffdfa6, 2.18));
    label(m, 0., 5.03, -12.68, "TSUKISHIRO STATION", 0.398, paper());
    panel(m, 3.94, 5.65, -12.78, 1.56, 1.64, glow(0xcc391d, 0.72));
    label(m, 3.94, 5.87, -12.69, "南口", 0.675, paper());
    label(m, 3.94, 5.28, -12.69, "SOUTH", 0.294, paper());
}

fn canopy(m: &mut Mesh) {
    block(m, 0., 4.28, -16., 52., 0.52, 7.76, steel());
    block(m, 0., 4.03, -16., 51.92, 0.16, 7.63, glow(0x874734, 0.38));
    for i in 0..34 {
        block(
            m,
            0.,
            3.94,
            -12.34 - i as f32 * 0.218,
            51.88,
            0.043,
            0.125,
            paint(0xb37349),
        );
    }
    for (i, h) in [4.08, 4.23, 4.43, 4.61].into_iter().enumerate() {
        block(
            m,
            0.,
            h,
            -12.11,
            51.98,
            0.115,
            0.29,
            [iron(), lamp(), iron(), brass()][i],
        );
    }
    for i in -10..=10 {
        let x = i as f32 * 2.5;
        block(m, x, 3.84, -16., 0.17, 0.29, 7.53, iron());
        block(m, x, 3.68, -16., 0.29, 0.059, 7.55, brass());
        for dz in [-13., -16.84] {
            block(m, x, 3.785, dz, 1.87, 0.21, 0.36, iron());
            block(m, x, 3.663, dz, 1.73, 0.12, 0.24, glow(0xffcd7a, 4.));
        }
        block(m, x, 4.3, -11.94, 0.075, 0.56, 0.08, brass());
        for z in [-13.51, -16.03] {
            block(m, x, 4.76, z, 0.04, 0.45, 0.04, steel());
        }
    }
    // Metal seams catch the skyline when seen from above.
    for z in [-13.51, -16.03] {
        block(m, 0., 4.99, z, 50., 0.045, 0.045, steel());
    }
    for i in -5..=5 {
        let x = i as f32 * 5.;
        if i != 0 {
            for side in [-1., 1.] {
                let top = v(x, 7.34, -18.3);
                let end = v(x + side * 0.45, 4.57, -12.35);
                m.beam(top, end, 0.065, 0.065, steel());
                m.beam(
                    top.lerp(end, 0.61),
                    top.lerp(end, 0.73),
                    0.11,
                    0.11,
                    brass(),
                );
            }
        }
    }
}

fn viaduct(m: &mut Mesh) {
    // Prefabricated spans are kept short for world-cell culling.
    let teal = glow(0x48ecec, 1.62);
    let amber = glow(0xffae48, 1.92);
    let steel_blue = glow(0x607b93, 0.237);
    let span = 5.;
    for i in -28_i32..28 {
        let x = (i as f32 + 0.5) * span;
        if x.abs() < 5. {
            continue;
        }
        block(m, x, 7.75, RAIL_Z, span, 1.54, RAIL_DEPTH - 0.272, steel());
        block(
            m,
            x,
            ROOF - 0.149,
            RAIL_Z,
            span,
            0.298,
            RAIL_DEPTH,
            steel_blue,
        );
        block(m, x, 13.545, RAIL_Z, span, 0.043, 0.084, brass());
        for s in [-1., 1.] {
            let z = RAIL_Z + s * (RAIL_DEPTH * 0.5 - 0.068);
            let front = z + s * 0.06;
            block(m, x, 7.76, z, span, 1.56, 0.096, iron());
            for y in [7.11, 8.41, 9.19, 13.13, 13.567] {
                block(m, x, y, z, span, 0.109, 0.12, steel_blue);
            }
            block(m, x, 8.338, front, 4.81, 0.049, 0.011, teal);
            block(m, x, 13.36, z, span, 0.337, 0.084, iron());
            block(
                m,
                x,
                13.379,
                front,
                3.929,
                0.063,
                0.011,
                if i % 5 == 0 { amber } else { paper() },
            );
            block(m, x, 8.845, z, span, 0.573, 0.096, steel());
            block(m, x - 2.428, 11.022, z, 0.129, 5.07, 0.134, steel());
            block(m, x, 11.14, z, 0.036, 4.038, 0.073, iron());
            for a in [-1., 1.] {
                let x = x + 1.25 * a;
                let z = z + s * 0.044;
                let p = v(x, 7.77, z);
                let d = v(1.17, 0.53 * a, 0.);
                m.beam(p - d, p + d, 0.102, 0.04, steel_blue);
                block(m, x - 1.177, 7.751, z, 0.123, 1.378, 0.04, steel_blue);
                block(
                    m,
                    x,
                    8.847,
                    z,
                    1.901,
                    0.054,
                    0.036,
                    if i % 4 == 0 { amber } else { brass() },
                );
            }
            for j in 0..3 {
                let z = RAIL_Z + s * (2.49 - j as f32 * 0.203);
                block(
                    m,
                    x,
                    ROOF + 0.002,
                    z,
                    4.978,
                    0.004,
                    0.068,
                    if j == 0 { teal } else { iron() },
                );
            }
            block(
                m,
                x,
                ROOF + 0.005,
                RAIL_Z + s * 1.97,
                1.246,
                0.009,
                0.113,
                amber,
            );
            block(m, x, 8.635, RAIL_Z + s * 0.85, 5., 0.235, 0.104, steel_blue);
            // Paired recessed underpass lighting.
            block(
                m,
                x,
                UNDERPASS + 0.045,
                RAIL_Z + s * 1.821,
                3.77,
                0.10,
                0.418,
                iron(),
            );
            block(
                m,
                x,
                UNDERPASS + 0.012,
                RAIL_Z + s * 1.821,
                3.393,
                0.047,
                0.164,
                glow(0xffd989, 3.28),
            );
        }
        if x.abs() > 19. {
            for j in 0..3 {
                let p = v(x + 0.624 * j as f32 - 0.8, ROOF + 0.009, RAIL_Z);
                for s in [-1., 1.] {
                    let q = p + v(0.501 * x.signum(), 0., s * 0.71);
                    let d = Vec3::X * 0.145;
                    m.quad(
                        p,
                        q,
                        q + d,
                        p + d,
                        if i % 3 == 0 { paper() } else { iron() },
                    );
                }
            }
        }
    }
    for s in [-1., 1.] {
        // Service wings have solid backs and bay doors facing the underpass.
        let x = s * 22.5;
        block(m, x, 3.48, -21.91, 7., 6.96, 0.858, iron());
        block(m, x, 5.50, -20.379, 7., 2.962, 3.139, iron());
        for j in -1..=1 {
            let u = x + j as f32 * 2.10;
            block(m, u, 2.196, -22.307, 1.72, 3.748, 0.061, steel());
            for k in 0..22 {
                block(
                    m,
                    u,
                    0.43 + 0.164 * k as f32,
                    -22.335,
                    1.697,
                    0.039,
                    0.009,
                    iron(),
                );
            }
            block(m, u, 4.291, -22.305, 1.663, 0.123, 0.067, amber);
        }
        m.text(
            v(x, 5.645, -22.341),
            Vec3::NEG_X,
            Vec3::Y,
            "保守   SERVICE",
            0.624,
            paper(),
        );
        // Prevent gaps in the wing ends when seen from the alleys.
        block(m, s * 25.94, 3.48, -20.57, 0.118, 6.96, 3.48, iron());
        for k in 0..10 {
            block(
                m,
                s * 25.965,
                3.48,
                -21.894 + 0.285 * k as f32,
                0.063,
                6.79,
                0.092,
                steel_blue,
            );
        }
        for (i, x) in PIERS.into_iter().enumerate() {
            pier(m, x * s, i);
        }
    }
}

fn pier(m: &mut Mesh, x: f32, n: usize) {
    let amber = glow(0xffbb58, 1.44);
    block(
        m,
        x,
        UNDERPASS * 0.5,
        RAIL_Z,
        1.37,
        UNDERPASS,
        2.041,
        steel(),
    );
    for (y, h, c) in [
        (0.31, 0.62, iron()),
        (0.654, 0.068, amber),
        (3.1, 0.14, iron()),
        (6.526, 0.90, iron()),
    ] {
        block(m, x, y, RAIL_Z, 1.46, h, 2.14, c);
    }
    for side in [-1., 1.] {
        let z = RAIL_Z + 1.052 * side;
        for dx in [-0.583, 0.583] {
            block(m, x + dx, 3.392, z, 0.085, 5.389, 0.03, brass());
        }
        block(m, x, 4.583, z, 1., 2.53, 0.025, iron());
        block(m, x, 5.559, z + side * 0.008, 0.938, 0.409, 0.018, amber);
        m.text(
            v(x, 5.56, z + side * 0.019),
            Vec3::X * side,
            Vec3::Y,
            "高架",
            0.319,
            ink(),
        );
        m.text(
            v(x, 4.667, z + side * 0.019),
            Vec3::X * side,
            Vec3::Y,
            ["01", "02", "03", "04", "05"][n],
            0.747,
            paper(),
        );
        m.text(
            v(x, 3.926, z + side * 0.019),
            Vec3::X * side,
            Vec3::Y,
            if x < 0. { "西" } else { "東" },
            0.46,
            glow(0x58eaea, 1.44),
        );
        for j in 0..6 {
            let p = v(x - 0.652 + j as f32 * 0.2, 1.15, z);
            let v = v(0.23, 0.407, 0.);
            let d = Vec3::X * 0.104;
            m.quad(p, p + d, p + d + v, p + v, amber);
        }
        for dz in [-0.757, 0.757] {
            block(
                m,
                x + side * 0.7,
                3.381,
                RAIL_Z + dz,
                0.05,
                5.229,
                0.124,
                steel(),
            );
            block(
                m,
                x + side * 0.725,
                3.79,
                RAIL_Z + dz,
                0.009,
                3.499,
                0.071,
                amber,
            );
        }
    }
    m.light(v(x - 1.28, 5.872, RAIL_Z), 0xffbd79, 3.096, 9.445);
}
fn vending(m: &mut Mesh, x: f32, kind: usize) {
    let base = glow([0xbe1620, 0x1557aa, 0xbccacf, 0x255c5a][kind], 0.46);
    let neon = glow([0xff5f37, 0x31d3ff, 0x80ffff, 0x76ffab][kind], 2.);
    block(m, x, 1., -18.98, 1.23, 1.97, 0.83, base);
    block(m, x, 0.095, -18.96, 1.18, 0.19, 0.86, iron());
    panel(m, x, 1.4, -18.55, 1.16, 1.03, ink());
    panel(m, x, 1.4, -18.54, 1.11, 0.95, paper());
    for j in 0..3 {
        let y = 1.17 + j as f32 * 0.305;
        block(m, x, y - 0.102, -18.53, 1.145, 0.086, 0.085, steel());
        for i in 0..8 {
            let u = x + (i as f32 - 3.5) * 0.131;
            let c = [0xcf1e27, 0x0576b8, 0x159045, 0x935d33, 0xe9ac2d, 0x3697d2]
                [(i / 2 + j * 2 + kind) % 6];
            let h = if (j + i / 2) % 3 == 0 { 0.154 } else { 0.19 };
            block(
                m,
                u,
                y - 0.06 + h * 0.5,
                -18.504,
                0.09,
                h,
                0.048,
                glow(c, 0.78),
            );
            panel(m, u, y + 0.014, -18.47, 0.072, 0.041, paper());
            panel(
                m,
                u,
                y - 0.1,
                -18.48,
                0.058,
                0.021,
                if j == 0 {
                    glow(0xff4433, 2.)
                } else {
                    glow(0x29baff, 2.)
                },
            );
        }
    }
    panel(m, x, 1.948, -18.548, 1.19, 0.03, neon);
    panel(m, x + 0.39, 0.696, -18.552, 0.33, 0.343, ink());
    panel(m, x + 0.397, 0.816, -18.536, 0.27, 0.045, neon);
    panel(m, x + 0.324, 0.69, -18.536, 0.095, 0.017, paper());
    disc(m, x + 0.47, 0.68, -18.51, 0.051, 0.051, 12, brass());
    label(
        m,
        x - 0.164,
        0.692,
        -18.52,
        ["珈琲", "水", "冷", "茶"][kind],
        0.205,
        paper(),
    );
    block(m, x - 0.079, 0.32, -18.54, 0.87, 0.24, 0.06, steel());
    panel(m, x - 0.079, 0.32, -18.50, 0.8, 0.195, ink());
    panel(m, x - 0.079, 0.385, -18.48, 0.75, 0.018, brass());
}

fn schedule(m: &mut Mesh, x: f32) {
    let z = -18.92;
    block(m, x, 1.69, z - 0.09, 2.73, 1.85, 0.16, iron());
    panel(m, x, 1.6, z, 2.58, 1.49, glow(0xffe5b2, 0.92));
    label(m, x, 2.468, z, "時刻表   TIMETABLE", 0.156, paper());
    for i in 0..15 {
        let y = 2.25 - 0.093 * i as f32;
        if i % 2 == 0 {
            panel(m, x, y, z + 0.01, 2.55, 0.09, glow(0x97b0b7, 0.92));
        }
        for line in 0..2 {
            let base = x - 1.18 + 1.266 * line as f32;
            label(
                m,
                base,
                y,
                z + 0.02,
                &format!("{:02}", i + 9),
                0.084,
                paint(0x9f1020),
            );
            for j in 0..8 {
                if (i * 76 + j * 13 + line) % 11 > 1 || (i == 14 && j == 7) {
                    let minute = if i == 14 && j == 7 {
                        59
                    } else {
                        j * 7 + (line * 3 + i * 2 + j) % 7
                    };
                    label(
                        m,
                        base + 0.184 + j as f32 * 0.132,
                        y,
                        z + 0.02,
                        &format!("{minute:02}"),
                        0.078,
                        ink(),
                    );
                }
            }
        }
    }
    for dx in [-1.06, 0., 0.192] {
        panel(m, x + dx, 1.6, z + 0.026, 0.012, 1.49, ink());
    }
}

fn office(m: &mut Mesh, s: f32) {
    // Recessed counter backed by shelves, doors and a high clerestory.
    let mid = 7.16 * s;
    block(m, mid, 2., -22.79, 7.82, 4., 0.44, glow(0xffae63, 0.86));
    for side in [-1., 1.] {
        block(
            m,
            mid + side * 3.76,
            1.86,
            -21.,
            0.081,
            3.69,
            3.55,
            glow(0xa46131, 0.32),
        );
    }
    block(m, mid, 0.01, -21., 7.82, 0.04, 4., brass());
    for i in 0..7 {
        let x = mid - 3.15 + i as f32 * 1.05;
        block(m, x, 1.95, -22.44, 0.91, 2.84, 0.18, glow(0x925233, 0.64));
        for j in 0..6 {
            let y = 0.7 + j as f32 * 0.424;
            block(m, x, y, -22.2, 0.94, 0.06, 0.41, brass());
            for k in 0..5 {
                let h = 0.2 + 0.023 * ((7 * j + 3 * i + k) % 6) as f32;
                let mat = glow(
                    [0x4a6166, 0x935b42, 0xbf7233, 0xffdfbb, 0xd1703e][(i + j + k) % 5],
                    0.46,
                );
                block(
                    m,
                    x - 0.34 + k as f32 * 0.17,
                    y + 0.03 + h / 2.,
                    -22.19,
                    0.14,
                    h,
                    0.3,
                    mat,
                );
            }
        }
    }
    block(m, mid, 0.49, -19.51, 7.9, 0.99, 0.56, paint(0x5b3e35));
    for i in -14..=14 {
        block(
            m,
            mid + 0.27 * i as f32,
            0.47,
            -19.2,
            0.07,
            0.91,
            0.07,
            brass(),
        );
    }
    block(m, mid, 1., -19.53, 7.94, 0.073, 1.25, steel());
    block(m, mid, 1.03, -18.88, 7.9, 0.04, 0.06, brass());
    for i in -2..=2 {
        let x = mid + i as f32 * 1.52;
        block(m, x, 2.62, -21.04, 0.026, 2.34, 0.026, iron());
        m.tube(
            v(x, 2.45, -21.04),
            v(x, 2.69, -21.04),
            0.34,
            0.11,
            20,
            paint(0x884628),
        );
        m.ball(v(x, 2.44, -21.04), v(0.26, 0.126, 0.26), 16, 8, lamp());
        // Numbered service windows with terminals behind the glass.
        block(m, x - 0.31, 1.18, -19.79, 0.089, 0.34, 0.1, iron());
        block(m, x - 0.31, 1.4, -19.78, 0.68, 0.39, 0.082, iron());
        panel(m, x - 0.31, 1.4, -19.733, 0.58, 0.298, glow(0x306567, 0.77));
        for k in 0..4 {
            panel(
                m,
                x - 0.385,
                1.49 - k as f32 * 0.055,
                -19.72,
                0.32 + 0.026 * k as f32,
                0.02,
                paper(),
            );
        }
        disc(m, x, 2.34, -19.11, 0.15, 0.07, 20, glow(0x087777, 0.83));
        label(
            m,
            x,
            2.34,
            -19.088,
            ["1", "2", "3", "4", "5"][(i + 2) as usize],
            0.194,
            paper(),
        );
        for edge in [-0.729, 0.729] {
            block(m, x + edge, 2.15, -19.19, 0.05, 2.29, 0.078, iron());
        }
        // Card reader, cash tray and a small paper fare card at each counter.
        block(m, x - 0.362, 1.061, -19.07, 0.29, 0.042, 0.239, ink());
        block(
            m,
            x - 0.362,
            1.084,
            -19.07,
            0.183,
            0.012,
            0.136,
            glow(0x54d7ed, 1.45),
        );
        block(m, x + 0.159, 1.063, -19.136, 0.419, 0.04, 0.336, steel());
        block(
            m,
            x + 0.159,
            1.084,
            -19.136,
            0.37,
            0.007,
            0.286,
            glow(0x1d807e, 0.56),
        );
        panel(m, x + 0.407, 1.44, -19.15, 0.402, 0.489, paper());
        panel(
            m,
            x + 0.407,
            1.615,
            -19.14,
            0.37,
            0.099,
            glow(0x9b301e, 0.84),
        );
        label(m, x + 0.407, 1.615, -19.128, "乗車券", 0.076, paper());
        for row in 0..4 {
            label(
                m,
                x + 0.407,
                1.504 - 0.072 * row as f32,
                -19.127,
                ["新宿  280", "渋谷  310", "上野  390", "東京  430"][row],
                0.066,
                ink(),
            );
        }
        panel(m, x, 2.76, -19.17, 1.4, 0.43, glow(0xffbb65, 1.21));
        block(m, x, 2.54, -19.15, 1.48, 0.05, 0.09, iron());
    }
    for y in [1.84, 1.89] {
        panel(m, mid, y, -19.103, 7.6, 0.019, glow(0xfbd783, 0.89));
    }
    let (name, en) = if s < 0. {
        ("乗車券", "TICKETS")
    } else {
        ("精算機", "FARE ADJUSTMENT")
    };
    block(m, mid, 3.25, -19.21, 7.8, 0.56, 0.46, glow(0x225957, 0.58));
    label(m, mid - 1.73, 3.24, -18.96, name, 0.425, paper());
    label(m, mid + 0.83, 3.24, -18.96, en, 0.256, paper());
    if s > 0. {
        for i in 0..3 {
            let x = mid - 1.47 + i as f32 * 1.47;
            block(m, x, 0.855, -18.64, 1.3, 1.71, 0.48, paint(0x87a6a6));
            block(
                m,
                x,
                1.67,
                -18.61,
                1.314,
                0.136,
                0.551,
                glow(0x008b84, 0.65),
            );
            label(
                m,
                x,
                1.672,
                -18.317,
                "精算機  FARE ADJUSTMENT",
                0.085,
                paper(),
            );
            panel(m, x, 1.25, -18.39, 0.95, 0.57, iron());
            panel(m, x - 0.12, 1.25, -18.378, 0.56, 0.44, glow(0x4399a6, 1.34));
            for j in 0..3 {
                panel(
                    m,
                    x - 0.12,
                    1.36 - j as f32 * 0.103,
                    -18.359,
                    0.46,
                    0.067,
                    paper(),
                );
            }
            panel(m, x + 0.31, 1.4, -18.37, 0.204, 0.062, glow(0x33ffc6, 2.));
            for y in [0.44, 0.78] {
                block(m, x, y, -18.36, 0.85, 0.155, 0.1, steel());
                panel(m, x, y, -18.29, 0.67, 0.07, ink());
            }
        }
    }
}

fn hanging(m: &mut Mesh, s: f32) {
    let x = s * 11.52;
    for d in [-1.9, 1.9] {
        block(m, x + d, 3.6, -14.29, 0.046, 0.76, 0.046, steel());
    }
    block(m, x, 2.994, -14.29, 5.29, 0.89, 0.24, iron());
    panel(m, x, 2.994, -14.151, 5.13, 0.76, ink());
    panel(m, x - 2.14, 2.994, -14.14, 0.72, 0.7, lamp());
    label(
        m,
        x - 2.14,
        2.994,
        -14.123,
        if s < 0. { "1" } else { "2" },
        0.58,
        ink(),
    );
    let (date, dst, train) = if s < 0. {
        ("23:59", "新宿", "急行")
    } else {
        ("00:04", "渋谷", "各停")
    };
    label(
        m,
        x - 1.04,
        3.147,
        -14.12,
        date,
        0.297,
        glow(0xffad47, 1.78),
    );
    label(
        m,
        x + 0.16,
        3.147,
        -14.12,
        train,
        0.31,
        glow(0x62ffbf, 1.45),
    );
    label(m, x + 1.55, 3.147, -14.12, dst, 0.32, paper());
    label(
        m,
        x + 0.38,
        2.79,
        -14.12,
        "運転見合せ    SUSPENDED",
        0.218,
        glow(0xff4729, 2.12),
    );
}

fn frontage(m: &mut Mesh) {
    for s in [-1., 1.] {
        block(m, 18.5 * s, 2., -20.32, 15., 4., 2.33, paint(0x605850));
        for i in 0..41 {
            let x = (11.14 + i as f32 * 0.36) * s;
            for j in 0..11 {
                block(
                    m,
                    x,
                    0.18 + j as f32 * 0.361,
                    -19.149,
                    0.35,
                    0.35,
                    0.027,
                    paint([0x725c50, 0x976958, 0x917463][(7 * i + 11 * j + i * j) % 3]),
                );
            }
        }
        for x in [314. / 100., 11.13, 18.55, 24.61] {
            block(m, x * s, 2., -20.43, 0.63, 4., 3.8, steel());
            block(m, x * s, 0.39, -18.51, 0.77, 0.78, 0.31, iron());
            for j in -2..=2 {
                block(
                    m,
                    x * s + 0.105 * j as f32,
                    2.1,
                    -18.51,
                    0.043,
                    2.97,
                    0.07,
                    brass(),
                );
            }
            block(m, x * s, 3.66, -18.59, 0.79, 0.44, 0.49, iron());
            block(m, x * s, 2.61, -18.35, 0.23, 1.31, 0.17, iron());
            block(m, x * s, 2.61, -18.23, 0.14, 1.17, 0.11, lamp());
        }
        for j in 0..3 {
            vending(
                m,
                (14.85 + j as f32 * 1.34) * s,
                if s > 0. { j } else { 3 - j },
            );
        }
        schedule(m, 12.87 * s);
        block(m, 16.13 * s, 2.36, -18.98, 3.89, 0.54, 0.48, iron());
        label(
            m,
            16.13 * s,
            2.36,
            -18.71,
            "自動販売機",
            0.36,
            glow(0x78e4ff, 1.64),
        );
        for j in 0..2 {
            let x = (20.04 + j as f32 * 2.67) * s;
            block(m, x, 1.64, -19.04, 2.51, 3.28, 0.38, iron());
            for k in 0..30 {
                let y = 0.067 + k as f32 * 0.105;
                block(m, x, y, -18.821, 2.32, 0.089, 0.065, steel());
            }
        }
        block(
            m,
            21.39 * s,
            3.32,
            -18.91,
            5.43,
            0.64,
            0.64,
            glow(0xa52324, 0.67),
        );
        label(m, 21.39 * s, 3.32, -18.56, "新聞   KIOSK", 0.417, paper());
        office(m, s);
        m.push(v(s * 1.396, 0., -3.992), sapphire_math::Quat::IDENTITY, 1.);
        hanging(m, s);
        m.pop();
        m.light(v(7.7 * s, 2.74, -17.14), 0xff9847, 3.46, 6.7);
        m.light(v(15.41 * s, 1.94, -17.45), 0x61bfff, 2.41, 4.56);
        m.light(v(4.09 * s, 3.19, -14.54), 0xffac51, 3.92, 7.37);
    }
}

fn passage(m: &mut Mesh) {
    block(m, 0., 3.52, -19.6, 5.77, 1., 1.93, steel());
    block(m, 0., 3.365, -18.45, 5.52, 0.704, 0.48, iron());
    panel(m, 0., 3.366, -18.19, 5.31, 0.562, glow(0xffb33f, 1.38));
    label(m, -1.345, 3.364, -18.167, "改札", 0.449, ink());
    label(m, 0.703, 3.364, -18.167, "TICKET GATES", 0.262, ink());
    block(m, 0., -0.054, -24., 6., 0.105, 10.2, paint(0x9dbab9));
    block(m, 0., 3.68, -24., 6., 0.17, 10., iron());
    panel(m, 0., 1.84, -28.89, 6., 3.68, glow(0xbdf7ed, 3.39));
    for s in [-1., 1.] {
        block(m, s * 2.9, 1.8, -24., 0.189, 3.62, 10., steel());
        block(
            m,
            s * 2.8,
            1.87,
            -24.,
            0.08,
            0.23,
            9.92,
            glow(0x24d4be, 1.48),
        );
        block(m, s * 2.37, 0.006, -24., 0.279, 0.01, 9.65, lamp());
        for j in 0..2 {
            let x = s * (1.096 + 1.057 * j as f32);
            block(m, x, 0.488, -21.61, 0.327, 0.975, 1.73, paint(0x929eac));
            block(m, x, 1.02, -21.61, 0.339, 0.16, 1.75, iron());
            block(m, x, 0.798, -20.719, 0.25, 0.295, 0.09, ink());
            panel(m, x, 0.797, -20.663, 0.12, 0.125, glow(0x30ffaf, 2.9));
            block(
                m,
                x,
                1.104,
                -21.039,
                0.195,
                0.019,
                0.235,
                glow(0x59d3fd, 2.25),
            );
        }
    }
    for j in 0..5 {
        let z = -20.34 - j as f32 * 1.86;
        block(m, 0., 3.49, z, 5.7, 0.22, 0.32, steel());
        block(m, 0., 3.355, z, 4.6, 0.061, 0.224, glow(0x91fff3, 4.5));
        for s in [-1., 1.] {
            block(m, 2.728 * s, 1.72, z, 0.147, 3.4, 0.34, iron());
            block(
                m,
                2.64 * s,
                1.93,
                z + 0.12,
                0.082,
                2.63,
                0.137,
                glow(0x57fedd, 3.12),
            );
        }
    }
    block(m, 0., 2.76, -23., 4.07, 0.66, 0.26, ink());
    label(
        m,
        0.,
        2.76,
        -22.85,
        "1   夜行   23:59",
        0.388,
        glow(0x70ffde, 2.),
    );
    m.light(v(0., 2.6, -22.01), 0x65f8ed, 4.23, 5.1);
}

fn shutter(m: &mut Mesh, time: f32, open: f32) {
    let open = open.clamp(0., 1.);
    let raised = open * open * (3. - 2. * open) * 3.21;
    let live = open > 0.;
    let blink = 0.5 + 0.5 * (time * 4.9).sin();
    let rgb = if live { 0x32ffd3 } else { 0xff1925 };
    let lit = glow(rgb, 2.8 + blink * 1.9);
    m.light(
        v(0., 2.14, -17.28),
        rgb,
        if live { 4.48 } else { 1.39 + blink * 0.73 },
        6.3,
    );
    for s in [-1., 1.] {
        block(m, 2.738 * s, 1.53, -18.795, 0.154, 3.06, 0.34, iron());
        block(m, 2.738 * s, 1.526, -18.607, 0.061, 2.97, 0.074, lit);
        block(m, 2.312 * s, 3.366, -18.166, 0.49, 0.487, 0.07, ink());
        for t in [-1., 1.] {
            let p = v(2.312 * s, 3.366, -18.106);
            let a = v(t * 0.147, -0.147, 0.);
            let b = if live { v(0., 0.145, 0.) } else { -a };
            m.beam(p + a, p + b, 0.06, 0.044, lit);
        }
    }
    if raised < 3.05 {
        block(
            m,
            0.,
            (raised + 3.05) / 2.,
            -19.04,
            5.47,
            3.05 - raised,
            0.11,
            iron(),
        );
        for i in 0..25 {
            let bottom = raised + i as f32 * 0.126;
            let h = (3.045 - bottom).min(0.114);
            if h <= 0. {
                break;
            }
            let mat = if i == 3 || i == 17 {
                paint(0x993230)
            } else {
                paint(0x607384)
            };
            block(m, 0., bottom + h * 0.5, -18.97, 5.41, h, 0.066, mat);
            panel(m, 0., bottom + 0.011, -18.93, 5.38, 0.018, steel());
        }
        if raised < 2.92 {
            block(m, 0., raised + 0.052, -18.958, 5.389, 0.1, 0.142, ink());
            panel(m, 0., raised + 0.047, -18.87, 5.35, 0.025, lit);
        }
        if raised < 1.37 {
            for s in [-1., 1.] {
                let u = 1.87 * s;
                disc(m, u, raised + 1.43, -18.903, 0.304, 0.05, 32, paper());
                disc(
                    m,
                    u,
                    raised + 1.43,
                    -18.882,
                    0.272,
                    0.035,
                    32,
                    glow(0xd91617, 0.93),
                );
                panel(m, u, raised + 1.43, -18.863, 0.376, 0.085, paper());
            }
            block(m, 0., raised + 1.429, -18.921, 2.343, 0.41, 0.104, ink());
            label(
                m,
                0.,
                raised + 1.43,
                -18.85,
                "運転見合せ",
                0.325,
                glow(0xff4830, 1.99),
            );
        }
        if raised < 2.61 {
            panel(m, 0., raised + 0.286, -18.915, 5.29, 0.15, ink());
            for j in -9..=9 {
                let a = v(j as f32 * 0.271, raised + 0.215, -18.90);
                let b = a + v(0.135, 0.142, 0.);
                m.quad(a, a + Vec3::X * 0.131, b + Vec3::X * 0.131, b, brass());
            }
        }
    }
}

// Side-view commuter cars. Set the rhythm of door and window bays independently
// from the carriage pitch to leave room for end cabs and bellows.
fn train_window(m: &mut Mesh, x: f32, w: f32, k: usize) {
    let glass = glow(
        [0x60dedf, 0x3dcfd7, 0x91effb, 0x53c5d8, 0x5ddfef][k % 5],
        1.49,
    );
    panel(m, x, 11.04, -19.761, w + 0.115, 1.31, ink());
    panel(m, x, 11.04, -19.749, w, 1.174, glass);
    panel(m, x, 11.529, -19.738, w - 0.02, 0.082, glow(0xd8ffff, 2.48));
    panel(m, x, 10.533, -19.738, w, 0.143, glow(0x3691ad, 0.66));
    if w > 0.9 {
        panel(m, x, 11.037, -19.717, 0.044, 1.22, iron());
        for s in [-1., 1.] {
            let u = x + w * s * 0.252;
            panel(m, u, 11.435, -19.73, 0.014, 0.31, steel());
            panel(m, u, 11.262, -19.73, 0.125, 0.069, steel());
        }
        // Uneven silhouettes of seat backs and passengers behind the mullions.
        if !k.is_multiple_of(4) {
            let px = x + if k.is_multiple_of(3) { 0.376 } else { -0.297 };
            let h = [0.359, 0.482, 0.605, 0.47, 0.561][k % 5];
            let silhouette = glow(0x1c505b, 0.22 + 0.14 * (k % 4) as f32);
            m.quad(
                v(px - 0.268, 10.46, -19.727),
                v(px + 0.267, 10.46, -19.727),
                v(px + 0.173, 10.46 + h, -19.727),
                v(px - 0.162, 10.46 + h, -19.727),
                silhouette,
            );
            disc(m, px, 10.56 + h, -19.722, 0.152, 0.01, 8, silhouette);
            if k.is_multiple_of(3) {
                let a = v(px - 0.099, 10.4 + h, -19.719);
                let b = v(px - 0.396, 10.36 + h, -19.719);
                let c = v(px - 0.246, 11.273, -19.719);
                m.quad(a, b, b + Vec3::Y * 0.097, a + Vec3::Y * 0.097, silhouette);
                m.quad(b, c, c + Vec3::X * 0.076, b + Vec3::X * 0.1, silhouette);
            }
        }
        let a = v(x - w * 0.46, 10.62, -19.715);
        let b = a + v(0.484, 0.857, 0.);
        let r = Vec3::X * 0.115;
        m.quad(a, a + r, b + r, b, glow(0x82dde3, 1.09));
    }
}

pub(crate) fn coach(m: &mut Mesh, x: f32, car: usize) {
    let alloy = glow(0x7f9cad, 0.18);
    let stripe = glow(0x119793, 0.99);
    let ice = glow(0x93fdff, 3.26);
    block(m, x, 10.75, -21.3, 16.87, 2.88, 2.88, alloy);
    block(m, x, 12.21, -21.32, 16.74, 0.26, 2.55, steel());
    block(m, x, 12.396, -21.35, 16.43, 0.158, 2.37, iron());
    block(m, x, 9.375, -21.2, 16.93, 0.203, 2.85, iron());
    block(m, x, 9.11, -21.3, 8.44, 0.457, 1.96, steel());
    panel(m, x, 11.059, -19.843, 16.85, 1.481, iron());
    for (y, h, mat) in [
        (9.789, 0.33, stripe),
        (10.031, 0.069, ice),
        (11.978, 0.144, stripe),
        (12.115, 0.035, ice),
    ] {
        panel(m, x, y, -19.821, 16.857, h, mat);
    }
    for s in [-1., 1.] {
        let u = x + 5.584 * s;
        block(m, u, 9.12, -21.33, 3., 0.49, 2.48, iron());
        for d in [-0.96, 0.96] {
            disc(m, u + d, 9.108, -19.997, 0.35, 0.22, 12, ink());
            disc(m, u + d, 9.108, -19.982, 0.143, 0.07, 8, steel());
        }
        block(m, x + 3.54 * s, 12.572, -21.34, 4.36, 0.42, 1.81, steel());
        panel(m, x + 3.54 * s, 12.62, -20.421, 3.78, 0.154, iron());
        for j in 0..15 {
            panel(
                m,
                x + 3.54 * s - 1.736 + j as f32 * 0.248,
                12.619,
                -20.414,
                0.041,
                0.162,
                alloy,
            );
        }
    }
    for i in 0..3 {
        let u = x + (i as f32 - 1.) * 5.33;
        panel(m, u, 10.751, -19.803, 1.762, 2.59, ink());
        for s in [-1., 1.] {
            let door = u + s * 0.424;
            panel(m, door, 10.757, -19.788, 0.804, 2.477, alloy);
            panel(m, door, 9.789, -19.772, 0.804, 0.33, stripe);
            panel(m, door, 10.03, -19.77, 0.804, 0.069, ice);
            train_window(m, door, 0.541, car + i);
            if (i != 0 || s > 0.) && (i != 2 || s < 0.) {
                train_window(
                    m,
                    u + 1.759 * s,
                    1.54,
                    car * 5 + i * 2 + usize::from(s > 0.),
                );
            }
        }
        panel(m, u, 12.11, -19.771, 1.15, 0.052, ice);
        panel(m, u - 1.21, 11.99, -19.764, 0.376, 0.319, iron());
        label(
            m,
            u - 1.21,
            11.99,
            -19.752,
            ["1", "2", "3", "4", "5", "6"][car],
            0.252,
            paper(),
        );
        for s in [-1., 1.] {
            let px = u + s * 0.117;
            panel(m, px, 10.338, -19.764, 0.049, 0.178, steel());
        }
    }
    for s in [-1., 1.] {
        let is_cab = (car == 0 && s > 0.) || (car == 5 && s < 0.);
        let u = x + 7.328 * s;
        train_window(m, u, 1.748, car + 9);
        if is_cab {
            block(m, x + s * 8.371, 10.74, -21.3, 0.27, 2.53, 2.823, iron());
            block(
                m,
                x + s * 8.498,
                11.06,
                -21.26,
                0.057,
                1.394,
                2.621,
                glow(0x194153, 0.63),
            );
            for d in [-1., 1.] {
                block(
                    m,
                    x + s * 8.522,
                    9.94,
                    -21.3 + d * 0.933,
                    0.12,
                    0.22,
                    0.601,
                    if car == 0 { ice } else { glow(0xff1d1d, 3.) },
                );
            }
            panel(m, u, 11.129, -19.695, 1.82, 1.028, glow(0x1f697b, 0.59));
            panel(m, u + s * 0.409, 11.129, -19.684, 0.076, 1.051, steel());
            panel(m, u, 10.38, -19.691, 1.87, 0.173, iron());
            panel(
                m,
                u + s * 0.471,
                10.38,
                -19.675,
                0.621,
                0.091,
                if car == 0 { ice } else { glow(0xff152c, 5.) },
            );
            panel(m, u, 11.882, -19.689, 1.98, 0.393, ink());
            label(m, u, 11.885, -19.677, "急行  新宿", 0.325, lamp());
        }
    }
    if car != 0 {
        block(m, x + 8.61, 10.71, -21.3, 0.451, 2.519, 2.31, ink());
        for i in 0..4 {
            panel(
                m,
                x + 8.447 + 0.096 * i as f32,
                10.78,
                -20.125,
                0.036,
                2.34,
                steel(),
            );
        }
    }
    if car % 2 == 1 {
        for z in [-20.85, -21.85] {
            let p = v(x - 0.722, 13.005, z);
            m.beam(v(x + 0.77, 12.46, z), p, 0.067, 0.067, iron());
            m.beam(p, v(x + 0.678, 13.51, z), 0.049, 0.049, iron());
        }
        block(m, x + 0.678, 13.51, -21.44, 0.168, 0.07, 1.91, iron());
    }
}

// Fold decorative relief back inside the collision plane. The upper facade
// has a much shallower reveal than the furnished ticket offices below it.
fn inset(m: &mut Mesh, first: usize, plane: f32, depth: f32) {
    for vertex in &mut m.vertices[first..] {
        if vertex.pos[2] > plane {
            vertex.pos[2] = plane + (vertex.pos[2] - plane) * depth;
            let mut n = Vec3::from_array(vertex.normal);
            n.z /= depth;
            vertex.normal = n.normalize_or_zero().to_array();
        }
    }
}

pub fn build(m: &mut Mesh) {
    viaduct(m);
    let first = m.vertices.len();
    tower(m);
    canopy(m);
    marquee(m);
    for i in -12..=12 {
        let x = i as f32 * 2.;
        block(m, x, 5.84, -18.85, 1.95, 2.15, 0.14, steel());
        panel(m, x, 5.92, -18.765, 1.79, 1.89, glow(0x9b6740, 0.68));
        for j in -2..=2 {
            panel(m, x + j as f32 * 0.36, 5.93, -18.745, 0.07, 1.97, iron());
        }
        block(m, x, 6.08, -18.695, 1.99, 0.099, 0.07, iron());
    }
    inset(m, first, -18.74, 0.034);
    let first = m.vertices.len();
    frontage(m);
    passage(m);
    inset(m, first, -19.40, 0.66);
    block(m, 0., 5.50, -20.29, 38., 3., 2.972, iron());
    block(m, 0., 7.425, -27.558, 38., 14.85, 5.716, iron());
    panel(m, 0., 1.742, -24.671, 5.645, 3.483, glow(0x8af7e9, 2.657));
    block(m, 0., 14.86, -24.5, 38., 0.28, 11.972, steel());
    // Recessed copper fascia and light strip above the gallery.
    for s in [-1., 1.] {
        block(m, 11.986 * s, 14.302, -18.777, 13.975, 0.852, 0.498, iron());
        block(
            m,
            11.986 * s,
            14.112,
            -18.522,
            13.975,
            0.074,
            0.032,
            brass(),
        );
        for i in 0..14 {
            let x = (5.451 + i as f32 * 0.99) * s;
            panel(m, x, 14.426, -18.513, 0.872, 0.344, glow(0xb57734, 0.625));
            panel(m, x, 14.435, -18.502, 0.046, 0.386, iron());
        }
    }
    for z in [-18.55, -30.4] {
        block(m, 0., 14.944, z, 37.95, 0.085, 0.1, lamp());
    }
    for x in -9..=9 {
        block(m, x as f32 * 2., 15.007, -24.5, 0.044, 0.01, 11., iron());
        for j in 0..4 {
            let p = v(x as f32 * 2., 2. + j as f32 * 3.25, -30.449);
            m.cuboid(p, v(1.72, 1.54, 0.04), steel());
            m.cuboid(
                p - Vec3::Z * 0.025,
                v(1.55, 1.3, 0.04),
                if (x * 5 + j * 7) % 3 == 0 {
                    paper()
                } else {
                    glow(0x3ea7c9, 0.71)
                },
            );
        }
    }
    for s in [-1., 1.] {
        block(m, s * 18.96, 7.4, -27.38, 0.08, 14.8, 6.12, steel());
        block(m, s * 18.96, 4.21, -21.405, 0.08, 8.42, 5.81, steel());
        block(m, s * 18.96, 14.311, -21.405, 0.08, 1.13, 5.81, steel());
        for j in 1..=4 {
            block(
                m,
                s * 18.97,
                3.4 * j as f32,
                -27.385,
                0.05,
                0.16,
                6.12,
                brass(),
            );
        }
    }
    roof(m);
}

pub fn animate(m: &mut Mesh, time: f32, open: f32) {
    let first = m.vertices.len();
    shutter(m, time, open);
    inset(m, first, -19.40, 0.66);
    glazing(m, time);
    // Six cars with a brief gap between arrivals. The wrap occurs off the viaduct.
    for i in 0..6 {
        let x = (159. + time * 6.24 - i as f32 * 17.22).rem_euclid(292.) - 146.;
        if x.abs() < 144. {
            coach(m, x, i);
        }
    }
}

fn roof(m: &mut Mesh) {
    let teal = glow(0x64ebe9, 1.54);
    let signal = glow(0xff9952, 1.27);
    // The compass rose repeats the clock's indices. Amber marks the exit side.
    m.push(
        v(0., 15.011, -24.5),
        sapphire_math::Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
        1.,
    );
    for i in 0..64 {
        let a = i as f32 * TAU / 64.;
        let center = v(a.sin(), a.cos(), 0.);
        let tangent = v(a.cos(), -a.sin(), 0.);
        let width = if i % 4 == 0 { 0.12 } else { 0.059 };
        let inner = if i % 4 == 0 { 3.697 } else { 4.115 };
        let p = center * 4.483;
        let q = center * inner;
        m.quad(
            p - tangent * width,
            p + tangent * width,
            q + tangent * width,
            q - tangent * width,
            if center.y < -0.328 { signal } else { teal },
        );
    }
    panel(m, 0., 0., 0., 6.508, 3.525, iron());
    label(m, 0., 0.512, 0.007, "月 白 駅", 1.305, paper());
    label(m, 0., -0.741, 0.007, "TSUKISHIRO", 0.713, teal);
    for s in [-1., 1.] {
        for j in 0..2 {
            let x = s * (7.91 + 6.55 * j as f32);
            for y in [-3.46, 3.46] {
                panel(m, x, y, 0., 5.912, 3.247, iron());
                panel(m, x, y, 0.002, 5.714, 3.048, steel());
                for k in 0..24 {
                    panel(
                        m,
                        x - 2.684 + k as f32 * 0.232,
                        y,
                        0.005,
                        0.162,
                        2.904,
                        iron(),
                    );
                }
                for d in [-1., 1.] {
                    panel(m, x + 2.772 * d, y, 0.007, 0.037, 3., teal);
                    panel(m, x, y + d * 1.24, 0.009, 5.691, 0.074, brass());
                }
            }
        }
        for i in 0..11 {
            let p = v(s * (6.514 + i as f32 * 1.073), 0., 0.008);
            for d in [-1., 1.] {
                let q = p + v(0.644 * s, d * 0.838, 0.);
                let u = Vec3::X * 0.254;
                m.quad(p - u, p, q, q - u, if i % 3 == 0 { signal } else { teal });
            }
        }
    }
    m.pop();
}

fn glazing(m: &mut Mesh, time: f32) {
    // Transparent surfaces must be submitted with dynamic meshes. Narrow
    // highlights on each pane make the enclosure visible even between trains.
    for s in [-1., 1.] {
        let z = RAIL_Z + s * (RAIL_DEPTH * 0.5 - 0.073);
        for i in -28..28 {
            let x = (i as f32 + 0.5) * 5.;
            if x.abs() < 5. {
                continue;
            }
            let p = v(x, 11.158, z);
            let sheen = 0.08 + 0.024 * (time * 0.68 + x * 0.296).sin();
            panel(m, x, p.y, z, 4.96, 3.794, glow(0x4d9fb9, 1.53).alpha(sheen));
            for (dx, w) in [(-1.283, 0.255), (-0.884, 0.07), (0.796, 0.158)] {
                let a = p + v(dx, -1.872, 0.);
                let q = p + v(dx + 1.112, 1.872, 0.);
                let b = Vec3::X * w;
                m.quad(a, a + b, q + b, q, glow(0xbcefee, 0.83).alpha(0.116));
            }
        }
    }
    // Emergency beacons pulse out of phase along the elevated walkway.
    for i in -11i32..=11 {
        if i.abs() < 1 {
            continue;
        }
        let p = v(i as f32 * 10. + 0.22, 13.323, -18.459);
        let strength = 0.31 + 0.69 * (time * 3.85 + i as f32).cos().max(0.).powi(4);
        panel(
            m,
            p.x,
            p.y,
            -18.505,
            0.23,
            0.173,
            glow(0xff331d, 6.53 * strength),
        );
        if (m.eye - p).length_squared() < 65. * 65. {
            m.glow(p, 1.272, 0xff3817, strength * 0.796);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::district::District;

    #[test]
    fn viaduct_keeps_its_underpass_and_anchors_the_roof() {
        let district = District::new(37, 0);
        let radius = 0.36;
        for side in [-1., 1.] {
            let p = v(33. * side, 0., RAIL_Z);
            assert!((district.ceiling(p, radius) - UNDERPASS).abs() < 0.001);
            assert_eq!(district.floor(p + Vec3::Y * 14.6, radius), ROOF);
            assert!(!district.free(v(PIERS[0] * side, 0., RAIL_Z), radius));
            assert!(!district.free(v(22.5 * side, 0., -20.42), radius));
        }
        assert!(district.free(v(0., 0., -17.), radius));
        assert_eq!(district.floor(v(0., 15.3, -19.6), radius), 15.);
    }
}
