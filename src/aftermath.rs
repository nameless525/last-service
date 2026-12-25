//! What was left at the cordon. Projected details sit just above the painted
//! pavement. Raised pieces stay outside the five-metre camera corridor.
use crate::{
    district::District,
    game::Game,
    geo::{Mat as M, Mesh, v},
};
use sapphire_math::{Pcg32, Quat, Vec3};
use std::f32::consts::{PI, TAU};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BLOOD: M = M::wet(0x76101b);
const CLOT: M = M::wet(0x370e19);
const INK: M = M::new(0x17202c);
const BONE: M = M::wet(0xd4c9aa);
const STEEL: M = M::metal(0x818684);

fn yaw(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn radial(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}
fn strip(m: &mut Mesh, a: Vec3, b: Vec3, width: f32, mat: M) {
    let side = (b - a).cross(Y).normalize_or_zero() * (width * 0.5);
    m.quad(a - side, a + side, b + side, b - side, mat);
}
fn patch(m: &mut Mesh, center: Vec3, width: f32, depth: f32, mat: M) {
    let half = X * (width * 0.5);
    strip(m, center - half, center + half, depth, mat);
}
fn blot(m: &mut Mesh, p: Vec3, w: f32, d: f32, count: i32, mat: M) {
    let edge = |i: i32| {
        let angle = (i % count) as f32 * TAU / count as f32;
        p + radial(angle) * v(w, 0., d) * (0.89 + 0.15 * (angle * 7. + w * 14.).sin())
    };
    for i in 0..count {
        m.tri(p, edge(i + 1), edge(i), mat);
    }
}

// A palm and separate fingertips, with drying streaks following the heel.
fn print(m: &mut Mesh, p: Vec3, a: f32, scale: f32) {
    m.push(p, yaw(a), scale);
    blot(m, Vec3::ZERO, 0.062, 0.071, 11, BLOOD);
    for (i, length) in [0.057, 0.142, 0.158, 0.145, 0.117].into_iter().enumerate() {
        let x = i as f32 - 2.5;
        let tip = v(x * 0.041, 0.0006, -length);
        let base = v(x * 0.022, 0.0006, -0.027);
        strip(m, base, tip, 0.016, BLOOD);
        blot(m, tip, 0.011, 0.017, 6, BLOOD);
        m.tri(
            base + X * 0.012,
            base - X * 0.009,
            base + v(0.044, 0., length * 2.1),
            BLOOD,
        );
    }
    m.pop();
}

// A ragged fan of fabric streaks ends abruptly, followed by attempts to crawl.
fn smear(m: &mut Mesh, r: &mut Pcg32) {
    blot(m, Vec3::ZERO, 0.56, 0.42, 26, BLOOD);
    blot(m, Y * 0.001, 0.4, 0.29, 19, CLOT);
    for i in 0..23 {
        let length = 1. + r.unit_f32() * 2.46;
        let w = 0.005 + 0.033 * r.unit_f32();
        let offset = (i as f32 - 11.) * 0.027;
        let path = |t: f32| {
            v(
                offset + (t * 1.58).sin() * 0.144,
                0.002 + i as f32 * 0.00013,
                -t,
            )
        };
        let ink = if i % 4 == 0 { CLOT } else { BLOOD };
        for j in 0..8 {
            let a = j as f32 / 8.;
            let b = a + 0.125;
            let u = X * (w * (1. - a));
            let v = X * (w * (1. - b));
            let start = path(length * a);
            let end = path(length * b);
            if j == 7 {
                m.tri(start - u, start + u, end, ink);
            } else {
                m.quad(start - u, start + u, end + v, end - v, ink);
            }
        }
    }
    for _ in 0..77 {
        let q = v(r.unit_f32() * 1.6 - 0.64, 0.0056, 0.47 - r.unit_f32() * 4.1);
        let size = 0.007 + r.unit_f32().powi(4) * 0.059;
        blot(m, q, size, size * 1.28, 6, BLOOD);
    }
    for (x, z, a) in [
        (0.49, -2.7, -0.49),
        (-0.3, -3.2, 0.51),
        (0.35, -3.66, -0.24),
    ] {
        print(m, v(x, 0.0063, z), a, 1.13);
    }
}

fn badge(m: &mut Mesh, p: Vec3, a: f32, dye: M) {
    m.push(p, yaw(a), 1.);
    // The strap has snapped at the clasp.
    let mut link = -Z * 0.093;
    for i in 1..=13 {
        let t = i as f32 / 13.;
        let q = v(0.066 * (t * 6.).sin() - 0.18 * t, 0.0004, -0.093 - t * 0.3);
        strip(m, link, q, 0.022, dye);
        link = q;
    }
    patch(m, Vec3::ZERO, 0.143, 0.198, INK);
    patch(m, Y * 0.001, 0.133, 0.185, BONE);
    patch(m, v(0., 0.002, -0.074), 0.131, 0.033, dye);
    patch(m, v(0., 0.003, -0.102), 0.051, 0.025, STEEL);
    patch(m, v(-0.024, 0.002, -0.012), 0.064, 0.077, M::wet(0x71969e));
    blot(m, v(-0.024, 0.003, -0.021), 0.018, 0.022, 7, INK);
    blot(m, v(-0.024, 0.003, 0.013), 0.031, 0.014, 7, INK);
    for j in 0..4 {
        patch(
            m,
            v(0.035, 0.002, -0.038 + j as f32 * 0.018),
            0.037,
            0.007,
            INK,
        );
    }
    for j in 0..15 {
        let w = if j % 3 == 0 { 0.006 } else { 0.003 };
        patch(m, v(j as f32 * 0.007 - 0.049, 0.002, 0.06), w, 0.03, INK);
    }
    blot(m, v(-0.047, 0.004, 0.041), 0.017, 0.044, 9, BLOOD);
    m.pop();
}

fn mask(m: &mut Mesh, p: Vec3, a: f32) {
    m.push(p, yaw(a), 1.);
    let gauze = M::cloth(0xcbd4cb);
    for s in [-1., 1.] {
        let rim = |t: f32| v(s * (0.113 + 0.086 * t.sin()), 0., 0.068 * t.cos());
        for j in 0..10 {
            strip(
                m,
                rim(j as f32 * PI / 10.),
                rim((j + 1) as f32 * PI / 10.),
                0.007,
                gauze,
            );
        }
    }
    for i in 0..4 {
        let z = -0.079 + i as f32 * 0.039;
        let p = v(0., 0.007, z);
        patch(
            m,
            p + Z * 0.019 - Y * 0.001,
            0.234,
            0.039,
            M::cloth(0x778988),
        );
        strip(
            m,
            p - X * 0.116 + Z * 0.018,
            p + X * 0.116 + Z * 0.018,
            0.031,
            gauze,
        );
    }
    for x in [-0.112, 0.112] {
        patch(m, v(x, 0.008, 0.), 0.013, 0.157, BONE);
    }
    blot(m, v(0.032, 0.009, 0.022), 0.074, 0.046, 16, BLOOD);
    blot(m, v(0.072, 0.01, -0.019), 0.023, 0.026, 9, CLOT);
    m.pop();
}

fn rail(m: &mut Mesh) {
    // A station guard's shattered stop paddle and discarded mask.
    m.cuboid(
        v(0.39, 0.024, 0.),
        v(0.55, 0.046, 0.067),
        M::metal(0x2b3034),
    );
    m.tube(Vec3::ZERO, Y * 0.057, 0.286, 0.284, 8, STEEL);
    for j in 0..8 {
        let edge = |i: i32| radial(i as f32 * PI / 4.) * 0.264 + Y * 0.058;
        m.tri(Y * 0.058, edge(j + 1), edge(j), M::wet(0xb7111f));
    }
    patch(m, Y * 0.059, 0.341, 0.098, BONE);
    for j in 0..5 {
        let tip = radial(0.94 + 0.23 * j as f32) * 0.249 + Y * 0.06;
        m.tri(tip + X * 0.008, tip - X * 0.01, v(0.06, 0.06, 0.013), INK);
    }
    print(m, v(-0.11, 0.061, 0.056), -0.48, 0.92);
    mask(m, v(-0.124, 0.003, 0.464), 0.3);
    badge(m, v(0.41, 0.005, 0.44), 0.21, M::wet(0xc08e31));
}

fn docks(m: &mut Mesh) {
    // Four faded white patches on the torn lifebuoy, with a slack grab line.
    for j in 0..31 {
        let ring = |i: i32, r: f32, y: f32| radial(i as f32 * TAU / 32.) * r + Y * y;
        let color = if j % 8 < 2 { BONE } else { M::wet(0xc34514) };
        let wall = [
            (0.212, 0.002),
            (0.226, 0.104),
            (0.323, 0.126),
            (0.385, 0.054),
            (0.37, 0.),
        ];
        for pair in wall.windows(2) {
            let [(r, y), (s, h)] = [pair[0], pair[1]];
            m.quad(
                ring(j, r, y),
                ring(j + 1, r, y),
                ring(j + 1, s, h),
                ring(j, s, h),
                color,
            );
        }
        let grab = |k: i32| ring(k, 0.384 + 0.092 * (k as f32 * PI / 8.).sin().abs(), 0.018);
        strip(m, grab(j), grab(j + 1), 0.021, M::cloth(0xc4b898));
    }
    // Torn mesh net drifting from the split.
    for j in 0..9 {
        let s = j as f32 / 8.;
        let net = M::cloth(0x698377);
        strip(
            m,
            v(0.08 + s * 0.47, 0., -0.56),
            v(0.33 + s * 0.48, 0., 0.44 - s * 0.18),
            0.009,
            net,
        );
        strip(
            m,
            v(0.08 + s * 0.25, 0., s - 0.56),
            v(0.55 + s * 0.26, 0., s * 0.82 - 0.56),
            0.009,
            net,
        );
    }
}

fn shrine(m: &mut Mesh) {
    let cord = |i: i32| {
        let t = i as f32 / 28.;
        v(t * 1.51 - 0.78, 0.048, 0.088 * (t * 9.).sin())
    };
    for j in 0..28 {
        let a = cord(j);
        // Lay the straw in diagonal bands around the visible arc. The
        // underside is pressed flat on the paving.
        let strand = |k: i32, side: i32| {
            let angle = side as f32 * PI / 4.;
            cord(k)
                + v(
                    side as f32 * 0.012,
                    (angle.sin() - 0.5) * 0.091,
                    angle.cos() * 0.053,
                )
        };
        for side in 0..4 {
            let mat = M::cloth(if j % 2 == 0 { 0xb18a51 } else { 0x7e552f });
            m.quad(
                strand(j, side),
                strand(j + 1, side),
                strand(j + 1, side + 1),
                strand(j, side + 1),
                mat,
            );
            if j == 0 || j == 27 {
                let k = if j == 0 { 0 } else { 28 };
                m.tri(
                    cord(k) + v(0.024, -0.045, 0.),
                    strand(k, side),
                    strand(k, side + 1),
                    M::cloth(0x977445),
                );
            }
        }
        if j % 8 == 1 {
            let mut q = a - Y * 0.039;
            for i in 0..4 {
                let p = q + v(if i % 2 == 0 { 0.122 } else { -0.075 }, 0.001, 0.091);
                strip(m, q, p, 0.093, if i == 3 && j == 9 { BLOOD } else { BONE });
                q = p;
            }
        }
    }
    for i in 0..8 {
        let end = v(0.94, 0.006, i as f32 * 0.027 - 0.032);
        strip(m, cord(28), end, 0.013, M::cloth(0xb69756));
    }
    for (x, z, a) in [
        (-0.48, -0.32, -0.34),
        (0.17, -0.44, 0.63),
        (0.71, 0.38, 0.4),
    ] {
        m.push(v(x, 0.003, z), yaw(a), 1.);
        patch(m, Vec3::ZERO, 0.115, 0.313, BONE);
        patch(m, v(0., 0.001, -0.085), 0.078, 0.079, M::wet(0xb82519));
        for j in 0..4 {
            let p = v(0., 0.001, j as f32 * 0.035 - 0.018);
            patch(m, p, 0.052, 0.008, INK);
            patch(m, p, 0.009, 0.022, INK);
        }
        m.pop();
    }
}

fn ward(m: &mut Mesh) {
    // A punctured blood bag and a line pulled out of its clamp.
    m.cuboid(Y * 0.027, v(0.257, 0.054, 0.368), M::wet(0xacc3bd));
    m.cuboid(Y * 0.039, v(0.231, 0.043, 0.317), BLOOD);
    patch(m, Y * 0.062, 0.18, 0.195, BONE);
    m.text(v(0., 0.063, -0.036), X, -Z, "AB-", 0.062, BLOOD);
    for i in 0..4 {
        patch(m, v(0., 0.063, i as f32 * 0.016 + 0.013), 0.137, 0.006, INK);
    }
    let line = |i: i32| {
        let u = i as f32 / 24.;
        v(
            u * 0.71,
            0.009 + 0.02 * (-u * 9.).exp(),
            0.18 + 0.268 * (u * 4.21).sin(),
        )
    };
    for i in 0..24 {
        strip(m, line(i), line(i + 1), 0.024, BONE);
        strip(
            m,
            line(i) + Y * 0.001,
            line(i + 1) + Y * 0.001,
            0.011,
            BLOOD,
        );
    }
    for (x, z, a) in [(0.33, -0.24, 0.63), (-0.48, 0.24, -0.22)] {
        m.push(v(x, 0.018, z), yaw(a), 1.);
        m.tube(-Z * 0.08, Z * 0.071, 0.018, 0.018, 6, M::wet(0xb0c6c9));
        m.tube(Z * 0.071, Z * 0.092, 0.018, 0.012, 6, M::wet(0x237e84));
        m.tube(Z * 0.092, Z * 0.176, 0.003, 0.001, 4, STEEL);
        m.cuboid(-Z * 0.104, v(0.016, 0.019, 0.067), BONE);
        m.cuboid(-Z * 0.141, v(0.051, 0.018, 0.009), BONE);
        m.pop();
    }
    mask(m, v(-0.43, 0.002, -0.17), -0.71);
}

fn works(m: &mut Mesh) {
    let rust = M::metal(0x70442a);
    m.tube(Vec3::ZERO, Y * 0.071, 0.293, 0.293, 16, rust);
    for i in 0..16 {
        let a = i as f32 * TAU / 16.;
        let p = radial(a);
        if i != 2 && i != 3 {
            m.obox(
                p * 0.316 + Y * 0.034,
                v(0.091, 0.067, 0.063),
                yaw(-a),
                STEEL,
            );
        }
        if i % 2 == 0 {
            blot(m, p * 0.208 + Y * 0.073, 0.047, 0.047, 8, INK);
        }
    }
    m.tube(Y * 0.071, Y * 0.112, 0.103, 0.096, 8, STEEL);
    blot(m, Y * 0.114, 0.068, 0.068, 8, INK);
    m.push(v(0.505, 0.021, 0.17), yaw(-0.52), 1.);
    m.cuboid(Vec3::ZERO, v(0.077, 0.04, 0.605), STEEL);
    m.cuboid(Z * 0.137, v(0.084, 0.045, 0.308), M::wet(0xca6718));
    for s in [-1., 1.] {
        m.beam(-Z * 0.278, v(s * 0.092, 0., -0.362), 0.04, 0.04, STEEL);
        m.cuboid(v(s * 0.092, 0., -0.418), v(0.043, 0.041, 0.125), STEEL);
    }
    m.pop();
}

fn midway(m: &mut Mesh) {
    // A star-shaped foil balloon, split along a seam. Bent foil catches
    // highlights at different angles to the rain-slick entrance tickets.
    for i in 0..9 {
        let point =
            |j: i32| radial(j as f32 * PI / 5. - 0.26) * if j % 2 == 0 { 0.467 } else { 0.211 };
        let a = point(i);
        let b = point(i + 1);
        let mat = M::metal(if i % 2 == 0 { 0x962053 } else { 0xd95484 });
        m.tri(Y * 0.121, b, a, mat);
        strip(m, a + Y * 0.005, b + Y * 0.005, 0.023, M::metal(0xffba73));
    }
    for j in 0..23 {
        let thread = |i: i32| {
            v(
                0.53 + 0.081 * (i as f32 * 0.47).sin(),
                0.004,
                i as f32 * 0.028 - 0.111,
            )
        };
        strip(m, thread(j), thread(j + 1), 0.008, BONE);
    }
    for j in 0..7 {
        let f = j as f32;
        m.push(
            v(
                -0.575 + 0.073 * f,
                0.002 + f * 0.0007,
                0.41 + 0.081 * (f * 0.79).cos(),
            ),
            yaw((f * 0.79).sin() * 0.64),
            1.,
        );
        patch(m, Vec3::ZERO, 0.082, 0.154, M::wet(0xd2963b));
        patch(m, Y * 0.001, 0.058, 0.115, M::wet(0x9f1b56));
        m.text(Y * 0.002, X, -Z, "1", 0.06, BONE);
        m.pop();
    }
}

const FLARES: [Vec3; 2] = [v(-3.85, 0.018, 5.62), v(4.37, 0.019, -10.74)];

// A ripped length of barrier tape lies beside the crossing. Its
// loose end twists over and exposes the unprinted backing.
fn cordon(m: &mut Mesh, id: u8) {
    let (label, dye, ink) = match id {
        0 => ("NO ENTRY", 0xc79a39, INK),
        1 => ("PIER 07", 0xb56529, INK),
        2 => ("SEALED", 0x8f201b, BONE),
        3 => ("ISOLATION", 0xc6c1ad, BLOOD),
        4 => ("HIGH VOLTAGE", 0xc6902e, INK),
        _ => ("RIDE CLOSED", 0x852551, BONE),
    };
    m.push(v(2.34, 0.021, 6.23), yaw(-0.55), 1.);
    let tape = M::cloth(dye);
    patch(m, Vec3::ZERO, 1.73, 0.175, tape);
    m.text(Y * 0.001, X, -Z, label, 0.105, ink);
    for side in [-1., 1.] {
        for j in 0..4 {
            let p = v(side * (0.472 + j as f32 * 0.099), 0.001, 0.);
            let d = v(0.043, 0., 0.081);
            strip(m, p - d, p + d, 0.041, ink);
        }
    }
    for j in 0..7 {
        let p = v(-0.865, 0., -0.0875 + j as f32 * 0.025);
        m.tri(
            p,
            p + Z * 0.025,
            p + v(-0.02 - 0.016 * (j % 3) as f32, 0.003, 0.016),
            tape,
        );
    }
    let end = |i: i32, side: f32| {
        let t = i as f32 / 10.;
        let arc = (t * PI).sin();
        v(
            0.865 + t * 0.67,
            arc * (0.05 + 0.037 * side),
            side * 0.0875 * (t * PI).cos() - 0.27 * t * t,
        )
    };
    for i in 0..10 {
        m.quad(
            end(i, -1.),
            end(i, 1.),
            end(i + 1, 1.),
            end(i + 1, -1.),
            if i < 5 { tape } else { M::cloth(0x857a68) },
        );
    }
    blot(m, v(-0.54, 0.002, 0.024), 0.123, 0.064, 11, BLOOD);
    m.pop();
}

fn remains(m: &mut Mesh, id: u8, p: Vec3, a: f32) {
    m.push(p, yaw(a), 1.);
    blot(m, Vec3::ZERO, 0.84, 0.54, 23, M::wet(0x161420));
    blot(m, v(-0.19, 0.001, 0.08), 0.53, 0.38, 18, CLOT);
    m.push(Y * 0.003, Quat::IDENTITY, 1.);
    match id {
        0 => rail(m),
        1 => docks(m),
        2 => shrine(m),
        3 => ward(m),
        4 => works(m),
        _ => midway(m),
    }
    m.pop();
    m.pop();
}

pub fn build(m: &mut Mesh, map: &District) {
    let mut r = Pcg32::new(map.seed, 0x1905 + map.id as u64);
    // Across the approach to the crossing, towards the abandoned luggage.
    m.push(v(-3.79, 0.014, 6.49), yaw(-1.98), 1.);
    smear(m, &mut r);
    m.pop();
    cordon(m, map.id);
    let dye = M::wet(crate::district::COLORS[map.id as usize]);
    badge(m, v(1.29, 0.018, 7.69), -0.58, dye);
    mask(m, v(1.76, 0.019, 7.28), 0.41);
    // A second set of prints heads back into the quarantine zone.
    for i in 0..10 {
        let t = i as f32;
        let s = if i % 2 == 0 { 1. } else { -1. };
        let p = v(0.83 + 0.107 * t + s * 0.139, 0.016, 7.56 - 0.584 * t);
        m.push(p, yaw(-0.178 - s * 0.16), 1.);
        blot(m, -Z * 0.047, 0.077, 0.109, 10, BLOOD);
        blot(m, Z * 0.109, 0.061, 0.055, 8, CLOT);
        for j in 0..4 {
            patch(
                m,
                v(0., 0.001, j as f32 * 0.033 - 0.102),
                0.117,
                0.011,
                CLOT,
            );
        }
        m.pop();
    }
    for (x, z, a) in [
        (3.76, 3.44, -0.43),
        (-4.14, -4.98, 1.76),
        (10.1, -8.67, 0.26),
        (-10.2, 7.91, -2.7),
    ] {
        remains(m, map.id, v(x, 0.016, z), a);
    }
    for p in FLARES {
        blot(m, p, 0.36, 0.24, 14, INK);
        let tip = p + Y * 0.037;
        let axis = v(-0.8, 0., 0.6);
        m.tube(tip, tip + axis * 0.371, 0.033, 0.032, 7, M::metal(0xb3311a));
        for i in [0.074, 0.294] {
            m.tube(
                tip + axis * i,
                tip + axis * (i + 0.031),
                0.034,
                0.034,
                7,
                BONE,
            );
        }
    }
    // Pads already span the whole district. Search their perimeters for
    // empty pavement, keeping the jump surface and all interactables clear.
    for (i, &pad) in map.pads.iter().skip(2).enumerate() {
        let angle = r.unit_f32() * TAU;
        for j in 0..8 {
            let a = angle + j as f32 * TAU / 8.;
            let p = pad + radial(a) * 3.1 + Y * 0.019;
            if p.x.abs().max(p.z.abs()) < 21.
                || !map.free(p, 1.12)
                || map
                    .traps
                    .iter()
                    .chain(&map.drums)
                    .chain(&map.loot)
                    .chain(&map.sites)
                    .any(|q| p.distance_squared(*q) < 4.)
            {
                continue;
            }
            if i % 2 == 0 {
                remains(m, map.id, p, a);
            } else {
                blot(m, p, 0.63, 0.32, 19, CLOT);
                badge(m, p + Y * 0.002, a, dye);
                mask(m, p + v(0.39, 0.003, 0.17), -a);
                print(m, p + v(-0.51, 0.004, 0.26), a, 1.);
            }
            break;
        }
    }
}

pub fn draw(m: &mut Mesh, g: &Game, t: f32) {
    let id = g.map.id as usize;
    let color = [0xff3416, 0xff681b, 0xff4817, 0xff2035, 0xff8a24, 0xff2652][id];
    for (i, base) in FLARES.into_iter().enumerate() {
        let p = base + Y * 0.037;
        let dist = m.eye.distance(p);
        if dist >= 30. {
            continue;
        }
        let time = t + i as f32 * 5.43;
        let f = (0.79 + 0.11 * (time * 13.).sin() + 0.08 * (time * 37.).sin())
            * ((30. - dist) * 0.2).min(1.);
        m.light(p + Y * 0.26, color, 3.9 * f, 3.21);
        m.glow(p, 0.69, color, 1.4 * f);
        m.glow(p + Y * 0.02, 0.143, 0xffbb73, 4.7 * f);
        // Hot flecks lift off the flare and cool as the wind carries them.
        for j in 0..16 {
            let k = j as f32;
            let u = (time * (0.44 + 0.023 * k) + k * 0.618).rem_euclid(1.);
            let q = p + v(
                0.52 * u * u + 0.113 * u * (k + time * 3.).sin(),
                u * (0.43 + 0.3 * (k * 7.).sin()),
                0.21 * u * k.cos(),
            );
            m.glow(q, 0.023 + 0.009 * k.sin(), color, 2.6 * f * (1. - u));
        }
        // Damp scraps catch on the ground between gusts.
        for j in 0..6 {
            let k = j as f32;
            let u = (time * 0.137 + k * 0.618).rem_euclid(1.);
            let lift = (PI * u).sin();
            if lift < 0.01 {
                continue;
            }
            let q = base
                + v(
                    u * 2.51 - 1.29,
                    0.039 + lift * (0.12 + 0.19 * (u * 11. + k).sin().abs()),
                    1.6 * k.cos(),
                );
            let rot = yaw(time * 1.3 + k) * Quat::from_rotation_x(lift * (u * 17. + k));
            let x = rot * X * (0.056 * lift);
            let z = rot * Z * (0.03 * lift);
            let paper = if j % 3 == 0 {
                crate::district::COLORS[id]
            } else {
                0xafa798
            };
            m.quad(
                q - x - z,
                q - x + z,
                q + x + z,
                q + x - z,
                M::new(paper).alpha(0.68 * f),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flare_effects_are_local_and_outside_the_camera_lane() {
        let mut mesh = Mesh::default();
        for id in 0..6 {
            let game = Game::at(212, id, false);
            for t in [0., 1., 2.51, 5.83, 10.27] {
                mesh.clear(v(0., 1.6, 12.), X, Y);
                draw(&mut mesh, &game, t);
                assert_eq!(mesh.lights.len(), 2);
                assert!(mesh.vertices.is_empty());
                assert!(mesh.trans.len() <= 300);
                for vertex in &mesh.trans {
                    let p = Vec3::from_array(vertex.pos);
                    assert!(p.is_finite() && p.x.abs() > 2.5);
                }
            }
            mesh.clear(v(100., 1.6, 100.), X, Y);
            draw(&mut mesh, &game, 0.);
            assert!(mesh.lights.is_empty() && mesh.trans.is_empty());
        }
    }

    #[test]
    fn pavement_is_opaque_and_keeps_camera_lane_clear() {
        let mut mesh = Mesh::default();
        for id in 0..6 {
            let map = District::new(212, id);
            mesh.clear(v(0., 1.6, 12.), X, Y);
            build(&mut mesh, &map);
            assert!(mesh.trans.is_empty());
            eprintln!("district {id} adds {} triangles", mesh.vertices.len() / 3);
            assert!(mesh.vertices.len() / 3 < 15000);
            for vertex in &mesh.vertices {
                let p = Vec3::from_array(vertex.pos);
                assert!(p.is_finite() && p.y < 0.16 && p.y >= 0., "{id}: {p:?}");
                if p.x.abs() <= 2.5 && (-14.0..=15.0).contains(&p.z) {
                    assert!(p.y < 0.04, "{id}: {p:?}");
                }
            }
        }
    }
}
