//! Tenant. An articulated isopod carries a second, smiling passenger.
//! The same radial face topology drives both the permanent gape and the grin.
use super::ossuary::{cord, surface};
use super::*;

const SKIN: Mat = Mat::flesh(0xd49882);
const LID: Mat = Mat::flesh(0xb66e62);
const CREASE: Mat = Mat::flesh(0x824b4c);
const PIT: Mat = Mat::skin(0x1a0b17);
const LIP: Mat = Mat::flesh(0xc77977);
const HIDE: Mat = Mat::flesh(0x845955);
const PEARL: Mat = Mat::skin(0xf0dabb);
const LEG: Mat = Mat::flesh(0xb68274);

struct Motion {
    lod: usize,
    time: f32,
    wind: f32,
    fire: f32,
    bite: f32,
    live: f32,
}

fn carapace(m: &mut Mesh, d: &Motion, p: &Pose) {
    let l = d.lod;
    let fall = 1. - d.live;
    let speed = p.speed.clamp(0., 1.) * d.live;
    let base = |t: f32| {
        let z = -0.876 + t * 2.07;
        let pulse = (d.time * 3.4 - t * 5.).sin() * d.live;
        // Three leg cycles per stride. Work in integer harmonics so the
        // plate train continues through a wrap of the distance clock.
        let gait = (p.stride * 3. - t * 8.).cos() * speed;
        let tighten = ease((d.wind - t * 0.34) / 0.66);
        let recoil = ease((d.fire - t * 0.39) / 0.61) * (1. - d.bite);
        let height = 0.871 - 0.46 * t - 0.096 * t * t + 0.014 * pulse + 0.016 * gait
            - 0.068 * tighten
            + 0.045 * recoil * (1. - t);
        let c = v(
            0.043 * gait + 0.16 * fall * (1. - t),
            height * (1. - 0.35 * fall),
            z + 0.063 * tighten - 0.041 * recoil,
        );
        let r = v(
            0.53 + 0.124 * (t * 3.94).sin() - 0.139 * t,
            0.544 - 0.374 * t + 0.074 * (t * 4.2).sin(),
            0.34 - 0.156 * t,
        );
        (c, r)
    };
    let last = base(1.).0;
    let tail = |u: f32, w: f32| {
        let ang = (u - 0.5) * 1.36;
        let edge = (1. - (u * 10.).fract() * 2.).abs();
        last + v(
            ang.sin() * (0.314 + 0.41 * w),
            0.086 - 0.293 * w + 0.024 * edge + 0.043 * ang.abs(),
            w * (0.609 * ang.cos() - 0.021 * edge),
        ) + v(
            0.078 * (p.stride * 3. - 8. - w * 1.7).cos() * speed,
            0.054 * d.wind - 0.039 * d.fire,
            0.,
        ) * w
            * w
    };
    surface(
        m,
        [40, 20, 10, 6][l],
        3,
        false,
        |u, j| tail(u, j as f32 / 3.),
        |i, j| {
            if j == 2 || i % 4 == 1 {
                PEARL
            } else {
                c(0xb19079)
            }
        },
    );
    if l < 2 {
        for i in 0..=10 {
            let u = i as f32 * 0.1;
            taper(m, tail(u, 0.), tail(u, 1.), 0.016, 0.008, PEARL);
        }
    }
    for i in (0..=9).rev() {
        let t = i as f32 / 9.;
        let (at, r) = base(t);
        m.ball(at, r, [12, 7, 6, 5][l], [8, 5, 4, 3][l], HIDE);
        // An everted, double-edged posterior lip overhangs the next plate.
        let plate = |u: f32, j: usize| {
            let (w, h, f) = [
                (0.85, 0.87, -0.178),
                (0.984, 0.998, -0.072),
                (1.061, 1.04, 0.056),
                (1.117, 1.04, 0.158),
                (1.125, 1.029, 0.181),
                (1.074, 0.951, 0.155),
            ][j];
            let a = (u - 0.5) * (2.58 + 3.29 * f);
            let (sn, cs) = a.sin_cos();
            let scallop = (a * 15. + t * 8.).cos() * 0.007;
            at + v(
                sn * r.x * w,
                cs * r.y * h + 0.067 + 0.092 * cs - 0.225 * f + scallop
                    - sn.powi(8) * (f + 0.156) * 0.305,
                f + 0.085 * sn.abs() - 0.047 * cs + 0.049 * sn.abs().powi(8),
            )
        };
        let n = [24, 12, 8, 6][l];
        let indices: &[usize] = if l < 2 {
            &[0, 1, 2, 3, 4, 5]
        } else {
            &[0, 2, 4, 5]
        };
        surface(
            m,
            n,
            indices.len() - 1,
            false,
            |u, j| plate(u, indices[j]),
            |k, j| {
                if j + 2 == indices.len() {
                    c(0x85614f)
                } else if j + 3 == indices.len() && l < 2 {
                    PEARL
                } else if k.abs_diff(n / 2) < 1 {
                    c(0xb39278)
                } else {
                    c([0xdcc4a9, 0xe6ceb1, 0xd8bda0][i % 3])
                }
            },
        );
        if l < 2 {
            for k in 0..[26, 8][l] {
                let phase = k as f32 * 2.4 + t * 8.;
                let u = 0.5 + if k % 3 == 0 { 0.47 } else { 0.053 } * phase.sin();
                let j = 1 + k % 3;
                let a = plate(u, j);
                let norm =
                    v((u - 0.5).sin() * 2., (3.11 * (u - 0.5)).cos(), 0.).normalize_or(Vec3::Y);
                let w = 0.011 + 0.006 * (phase * 3.1).sin();
                let b = norm.cross(Vec3::Z) * w;
                let a = a + norm * 0.002;
                m.tri(
                    a - b,
                    a + b,
                    a + Vec3::Z * w * 2.,
                    if k % 3 == 0 { PEARL } else { c(0x815749) },
                );
            }
        }
    }
    for side in [-1., 1.] {
        for i in 0..7 {
            let t = i as f32 / 6.;
            let (body, r) = base(0.061 + 0.915 * t);
            let step = super::brood::scuttle(p, 3, t * 2.83 + side * 0.25, 0.59, 0.119) * speed;
            let lift = step.y / 0.119;
            let root = body + v(side * 0.77 * r.x, -0.32 * r.y, -0.129);
            let mut foot = v(
                side * (0.809 + 0.056 * lift - 0.214 * t * t),
                0.,
                -0.876 + (0.061 + 0.915 * t) * 2.07 - 0.268 - 0.081 * (1. - t),
            ) + step;
            foot = foot.lerp(root + v(0.206 * side, -root.y, 0.22), fall);
            let knee =
                root.lerp(foot, 0.36) + v(0.123 * side, 0.092 * (1. - t) + lift * 0.056, 0.104);
            let ankle = knee.lerp(foot, 0.46) + v(0.03 * side, 0.025, -0.064);
            let toe = ankle.lerp(foot, 0.52) + v(0.018 * side, 0.012, -0.012);
            let size = 1. - 0.4 * t;
            if l < 2 {
                let path = [
                    (root, 0.091 * size),
                    (root.lerp(knee, 0.33), 0.073 * size),
                    (root.lerp(knee, 0.81), 0.05 * size),
                    (knee, 0.067 * size),
                    (knee.lerp(ankle, 0.21), 0.048 * size),
                    (ankle, 0.046 * size),
                    (ankle.lerp(toe, 0.18), 0.033 * size),
                    (toe, 0.032 * size),
                ];
                let segments = [8, 5][l];
                cord(m, &path, segments, LEG);
                // The claw ends in a triangle fan. A zero-radius cord ring
                // would collapse every other triangle at the contact point.
                m.tube(toe, foot, 0.032 * size, 0., segments, LEG);
                for (p, dest, r) in [
                    (root, knee, 0.094),
                    (knee, ankle, 0.064),
                    (ankle, toe, 0.044),
                    (toe, foot, 0.029),
                ] {
                    let axis = (dest - p).normalize_or(Vec3::Y);
                    m.tube(
                        p,
                        p + axis * 0.012,
                        r * size,
                        r * size * 0.95,
                        [8, 5][l],
                        CREASE,
                    );
                    if l == 0 {
                        taper(
                            m,
                            p + v(0.001, 0.006, -r * size),
                            p.lerp(dest, 0.64) - Vec3::Z * (r * size * 0.69),
                            0.008,
                            0.002,
                            PEARL,
                        );
                    }
                }
            } else {
                taper(m, root, knee, 0.094 * size, 0.068 * size, LEG);
                taper(m, knee, ankle, 0.071 * size, 0.046 * size, LID);
                taper(m, ankle, foot, 0.042 * size, 0., LEG);
            }
        }
    }
}

fn eyes(m: &mut Mesh, d: &Motion, l: usize, s: f32, smile: bool) {
    let eye = v(0.191 * s, 0.579, -0.369);
    if l == 3 {
        m.ball(
            eye - Vec3::Z * 0.046,
            v(0.108, 0.074, 0.059),
            5,
            3,
            Mat::eye(0xfddcbb, 0.32 * d.live),
        );
        m.ball(eye - Vec3::Z * 0.102, v(0.049, 0.049, 0.023), 5, 3, PIT);
        return;
    }
    let n = [16, 10, 6, 5][l];
    m.oval(eye, v(0.134, 0.097, 0.064), rz(-0.1 * s), n, 5, CREASE);
    m.ball(
        eye - Vec3::Z * 0.025,
        v(0.092, 0.073, 0.071),
        n,
        [9, 6, 4, 3][l],
        Mat::eye(0xffebd3, 0.18 * d.live),
    );
    let iris = eye + v(-s * 0.008, 0.012, -0.092);
    let light = d.live * (0.52 + 1.14 * d.wind);
    if d.lod == 0 {
        // The limbal ring gives the iris a dark outline even in the glare
        // of a lamp. Vary the pigment along the radial muscle fibres.
        let pigments = if smile {
            [0xf6bc69, 0xae592c, 0xffda84, 0xd58e49]
        } else {
            [0x639898, 0xa0ccc4, 0x518385, 0x7ac7c2]
        };
        surface(
            m,
            if smile { 16 } else { 28 },
            3,
            true,
            |u, j| {
                let (x, y) = (TAU * u).sin_cos();
                let (radius, depth) = [
                    (0.046, -0.003),
                    (0.04, -0.009),
                    (0.027, -0.014),
                    (0.017, -0.015),
                ][j];
                iris + v(x * radius, y * radius * 1.035, depth)
            },
            |i, j| match j {
                0 => Mat::eye(0x342938, light * 0.12),
                1 => Mat::eye(pigments[(i * 3 + i / 5) % 4], light),
                _ => Mat::eye(pigments[(i + i / 3) % 4], light * 0.75),
            },
        );
        // Capillaries follow the curvature of the exposed sclera.
        for side in [-1., 1.] {
            for i in 0..if smile { 0 } else { 4 } {
                let dy = (i as f32 - 1.5) * 0.012;
                let at = |x: f32, y: f32| {
                    let z = (1. - (x / 0.092).powi(2) - (y / 0.073).powi(2))
                        .max(0.)
                        .sqrt();
                    eye + v(x * side, y, -0.026 - 0.071 * z)
                };
                let a = at(0.082, dy);
                let b = at(0.072, dy + 0.004 * s);
                let tip = at(0.053 + 0.003 * i as f32, dy - 0.007 * s);
                taper(m, a, b, 0.0024, 0.0016, LID);
                taper(m, b, tip, 0.0016, 0., LID);
            }
        }
        m.ball(
            iris + v(-0.019, -0.009, -0.022),
            Vec3::splat(0.004),
            4,
            3,
            glow(0xefffff, 1.4 * d.live),
        );
    } else {
        m.ball(
            iris,
            v(0.041, 0.043, 0.014),
            n,
            4,
            Mat::eye(if smile { 0xf8ae66 } else { 0x7ac7c2 }, light),
        );
    }
    let pupil = 0.024 - 0.004 * d.wind;
    m.ball(
        iris - Vec3::Z * 0.013,
        v(pupil, 1.08 * pupil, 0.012),
        n,
        4,
        PIT,
    );
    if l < 3 {
        m.ball(
            iris + v(0.015, 0.017, -0.024),
            Vec3::splat(0.009),
            5,
            3,
            glow(0xfffcde, 2.4 * d.live),
        );
        for sign in [-1., 1.] {
            let mut path = [(Vec3::ZERO, 0.); 9];
            for (j, pt) in path.iter_mut().enumerate() {
                let (h, x) = (TAU * 0.5 * j as f32 / 8.).sin_cos();
                *pt = (
                    eye + v(
                        0.11 * s * x,
                        sign * h * if smile { 0.042 } else { 0.061 } - 0.013 * x,
                        -0.044 - 0.026 * h + 0.024 * x,
                    ),
                    0.014 + 0.007 * h,
                );
            }
            cord(m, &path, [7, 5, 3][l], LID);
            if l == 0 {
                for (at, r) in &mut path {
                    *at += v(0., sign * 0.027, 0.007);
                    *r *= 0.35;
                }
                cord(m, &path, 4, CREASE);
            }
        }
    }
    if l == 0 {
        // Bags under the eye and fine creases reaching the temple.
        for k in 0..3 {
            let f = k as f32 * 0.019;
            let pts = [
                (v(s * 0.087, 0.552, -0.431), 0.006),
                (v(s * 0.128, 0.496 - f, -0.423), 0.013),
                (v(s * 0.21, 0.474 - f, -0.4 + f * 0.15), 0.017),
                (v(s * 0.301, 0.49 - f, -0.342), 0.011),
                (v(s * 0.392, 0.576 - 2. * f, -0.229), 0.001),
            ];
            cord(m, &pts, 6, if k == 1 { CREASE } else { SKIN });
        }
    }
    let brow = [
        (v(s * 0.042, 0.698, -0.42), 0.024),
        (v(s * 0.101, 0.723, -0.417), 0.054),
        (v(s * 0.198, 0.714, -0.394), 0.052),
        (v(s * 0.295, 0.668, -0.342), 0.044),
        (v(s * 0.377, 0.583, -0.267), 0.019),
    ];
    cord(m, &brow, [9, 7, 5, 4][l], SKIN);
    if l < 2 {
        for i in 0..19 {
            let t = i as f32 * 0.038;
            let p = v(
                s * (0.069 + t * 0.38),
                0.716 - 0.157 * t * t + 0.009 * (i as f32 * 2.5).sin(),
                -0.48 + 0.21 * t * t,
            );
            taper(
                m,
                p,
                p + v(s * 0.057, 0.016 - 0.048 * t, 0.024 * t),
                0.005,
                0.,
                if i % 3 == 0 { PEARL } else { c(0x966f63) },
            );
        }
    }
}

fn face(m: &mut Mesh, d: &Motion, smile: bool) {
    let l = (d.lod + usize::from(smile)).min(3);
    if smile && d.lod >= 2 {
        m.ball(v(0., 0.284, -0.037), v(0.465, 0.645, 0.471), 8, 5, SKIN);
        for s in [-1., 1.] {
            eyes(m, d, 3, s, true);
        }
        m.ball(v(0., 0.042, -0.468), v(0.282, 0.107, 0.039), 6, 3, PIT);
        m.ball(v(0., 0.081, -0.495), v(0.227, 0.042, 0.032), 6, 3, PEARL);
        return;
    }
    let n = [48, 28, 18, 12][l];
    let gape = if smile {
        0.078
    } else {
        0.31 + 0.049 * d.wind + 0.062 * d.fire - 0.249 * d.bite
    };
    let arc = |a: f32, j: usize| {
        let (s, x) = a.sin_cos();
        let jaw = (1. - s) * 0.5;
        let high = s.max(0.);
        let low = (-s).max(0.);
        let width = if smile { 0.286 } else { 0.262 };
        let corner = if smile {
            0.159 * x * x - 0.056
        } else {
            -0.047 * x * x
        };
        let y = gape * s + corner;
        let depth = -0.498 + 0.104 * x * x + 0.028 * jaw;
        let bend = if smile { 0.14 } else { 0. };
        // From the throat to the lips, cheek folds, forehead and occiput.
        let (w, h, z) = match j {
            0 => (width * 0.55, y * 0.63, -0.127),
            1 => (width * 0.92, y * 0.966, depth + 0.076),
            2 => (width, y, depth),
            3 => (width + 0.019, y + 0.025 * s, depth - 0.021),
            4 => (width + 0.045, y + 0.059 * s, depth + 0.013),
            5 => (
                0.342,
                0.444 * high - (0.438 - bend) * low - 0.033 * x * x,
                depth + 0.021,
            ),
            6 => (0.371, 0.58 * high - (0.48 - bend) * low, depth + 0.067),
            7 => (
                0.421,
                0.717 * high - (0.512 - bend) * low,
                -0.416 + 0.127 * x * x + 0.049 * jaw,
            ),
            8 => (
                0.47,
                0.848 * high - (0.522 - bend) * low,
                -0.292 + 0.152 * x * x,
            ),
            9 => (
                0.489,
                0.946 * high - (0.489 - bend) * low,
                -0.091 + 0.077 * x * x,
            ),
            10 => (0.46, 0.962 * high - (0.472 - bend) * low, 0.081),
            11 => (0.341, 0.818 * high - 0.321 * low, 0.291),
            _ => (0.014, 0.291 + 0.012 * s, 0.44),
        };
        let temple = if j >= 6 { 0.264 * high.powi(2) } else { 0. };
        v(x * w * (1. + temple), h, z)
    };
    surface(
        m,
        n,
        12,
        true,
        |u, j| arc(TAU * u, j),
        |_, j| match j {
            0 => PIT,
            1 => c(0x58242e),
            2 | 3 => LIP,
            4 => LID,
            5 => Mat::flesh(0xc88a75),
            _ => SKIN,
        },
    );
    for i in 0..n {
        m.tri(
            arc(i as f32 * TAU / n as f32, 0),
            arc((i + 1) as f32 * TAU / n as f32, 0),
            v(0., 0., -0.12),
            PIT,
        );
    }

    for sign in [-1., 1.] {
        let count = [10, 10, 8, 6][l];
        for i in 0..count {
            let x = ((i as f32 + 0.5) / count as f32 - 0.5) * 1.84;
            let at = arc(x.acos() * sign, 2);
            let h = if smile { 0.042 } else { 0.052 };
            let r = 0.26 / count as f32;
            if d.lod == 0 {
                // The enamel widens beyond the gum, ending in a worn,
                // flattened edge on the incisors and a point on the canines.
                let canine = (0.38..0.61).contains(&x.abs());
                let h = h * (if canine { 1.18 } else { 0.94 } + 0.068 * (i as f32 * 4.3).sin());
                let edge = if canine { 0.29 } else { 0.795 };
                let n = if smile { 6 } else { 8 };
                m.push(
                    at + v(0., -0.019 * sign, 0.017),
                    rz(0.34 * x * sign + 0.048 * (i as f32 * 2.4).cos()),
                    1.,
                );
                let ring = |u: f32, j: usize| {
                    let (x, z) = (u * TAU).sin_cos();
                    let (w, y, d) = [
                        (0.67, -0.84, 0.79),
                        (0.985, -0.36, 0.945),
                        (1., 0.18, 1.),
                        (edge, 0.854, 0.73),
                        (edge * 0.66, 1., 0.41),
                    ][j];
                    v(
                        x * r * w * (1. + 0.29 * z * z),
                        -y * h * sign,
                        z * 0.026 * d * (1. + 0.31 * x * x) - y * 0.004,
                    )
                };
                surface(m, n, 4, true, ring, |_, j| match j {
                    0 => c(0xb78167),
                    1 => c(0xd7af89),
                    _ if i % 4 == 0 => c(0xe3c297),
                    _ => PEARL,
                });
                for j in 0..n {
                    m.tri(
                        ring(j as f32 / n as f32, 4),
                        ring((j + 1) as f32 / n as f32, 4),
                        v(0., -1.022 * h * sign, -0.004),
                        PEARL,
                    );
                }
                m.pop();
                continue;
            }
            m.oval(
                at + v(0., -0.019 * sign, 0.017),
                v(r, h, 0.028),
                rz(0.34 * x * sign),
                [8, 6, 5, 4][l],
                4,
                if i % 4 == 0 { c(0xdab68f) } else { PEARL },
            );
        }
    }
    // Crooked bridge, alae and dark nostrils.
    let base = if smile { 0.251 } else { 0.398 + 0.035 * d.wind };
    cord(
        m,
        &[
            (v(0., 0.732, -0.348), 0.043),
            (v(0., 0.6, -0.406), 0.061),
            (v(0., base + 0.084, -0.498), 0.079),
            (v(0., base + 0.03, -0.574), 0.095),
            (v(0., base, -0.606), 0.065),
            (v(0., base - 0.004, -0.634), 0.019),
        ],
        [15, 10, 8, 5][l],
        SKIN,
    );
    m.ball(
        v(0., base, -0.609),
        v(0.051, 0.044, 0.032),
        [9, 7, 5, 4][l],
        5,
        SKIN,
    );
    for s in [-1., 1.] {
        eyes(m, d, l, s, smile);
        let wing = v(0.081 * s, base, -0.51);
        m.ball(wing, v(0.062, 0.056, 0.071), [10, 8, 6, 4][l], 5, LID);
        m.oval(
            wing + v(0.004 * s, -0.017, -0.065),
            v(0.037, 0.023, 0.014),
            rz(0.31 * s),
            8,
            3,
            PIT,
        );
        m.oval(
            v(0.464 * s, 0.316, -0.028),
            v(0.069, 0.155, 0.082),
            rx(0.21),
            [10, 8, 5, 4][l],
            6,
            SKIN,
        );
        if l == 3 {
            continue;
        }
        m.oval(
            v(0.489 * s, 0.32, -0.069),
            v(0.044, 0.101, 0.056),
            rx(0.23),
            7,
            4,
            CREASE,
        );
        if l < 2 {
            cord(
                m,
                &[
                    (v(0.495 * s, 0.259, -0.123), 0.018),
                    (v(0.52 * s, 0.331, -0.124), 0.014),
                    (v(0.495 * s, 0.39, -0.111), 0.009),
                ],
                5,
                SKIN,
            );
            // Follow the cheeks as the jaw closes instead of letting the
            // nasolabial folds disappear into the face during the bite.
            for k in 0..3 {
                let mut line = [(Vec3::ZERO, 0.); 10];
                let n = if d.lod == 0 { 9 } else { 4 };
                for (i, pt) in line[..=n].iter_mut().enumerate() {
                    let t = i as f32 / n as f32;
                    let a = 1.24 - 1.88 * t;
                    let angle = if s > 0. { a } else { TAU * 0.5 - a };
                    let w = (t * TAU * 0.5).sin();
                    let f = 0.13 + 0.29 * k as f32 + 0.176 * w;
                    let at = arc(angle, 5).lerp(arc(angle, 6), f);
                    *pt = (
                        at + v(0.002 * s, 0., -0.003),
                        0.002 + w * if k == 0 { 0.005 } else { 0.009 },
                    );
                }
                cord(
                    m,
                    &line[..=n],
                    5,
                    if k == 0 {
                        CREASE
                    } else if k == 1 {
                        SKIN
                    } else {
                        Mat::flesh(0xbb8173)
                    },
                );
            }
            for k in 0..[63, 21][l] {
                let a = (k as f32 * 2.4).sin() * 0.516;
                let j = 6 + (k * 67 % 4);
                let angle = if s > 0. { a } else { TAU * 0.5 - a };
                let pt =
                    arc(angle, j).lerp(arc(angle, j + 1), 0.48 + 0.46 * (k as f32 * 4.71).cos());
                let r = 0.004 + 0.01 * (k as f32 * 3.73).cos().abs();
                m.ball(
                    pt,
                    Vec3::splat(r),
                    4,
                    2,
                    if k % 3 == 1 { CREASE } else { PIT },
                );
            }
            for j in 0..4 {
                let f = j as f32 * 0.029;
                let start = v(0.394 * s, 0.48 + f, -0.147);
                let mid = start + v(s * (0.193 + f), -0.104 + f * 0.37, -0.119);
                let end = mid
                    + v(
                        0.166 * s,
                        -0.247 + f,
                        -0.044 + 0.037 * d.time.sin() * d.live,
                    );
                taper(m, start, mid, 0.005, 0.003, PEARL);
                taper(m, mid, end, 0.003, 0., PEARL);
            }
        }
    }
    if l < 2 {
        for k in 0..3 {
            let f = k as f32 * 0.031;
            let mut line = [(Vec3::ZERO, 0.); 13];
            for (i, p) in line.iter_mut().enumerate() {
                let x = i as f32 / 6. - 1.;
                *p = (
                    v(
                        x * (0.273 - f),
                        0.773 + f - 0.062 * x * x + 0.007 * (x * 9.).cos(),
                        -0.382 + f + 0.065 * x * x,
                    ),
                    0.007 - 0.005 * x.abs(),
                );
            }
            cord(m, &line, 4, CREASE);
        }
    }
    if !smile && l < 2 {
        for i in 0..7 {
            let a = arc(3.78 + i as f32 * 0.28 + 0.082 * (i as f32 * 5.51).sin(), 3);
            let b = a + v(
                0.012 * d.time.sin() * d.live,
                -0.13 - 0.219 * (i as f32 * 2.21).sin().abs(),
                0.018,
            );
            let slime = Mat::eye(0xffdcbc, 0.38).alpha(0.6);
            let r = 0.0039 + 0.0017 * (i as f32 * 2.46).cos();
            taper(m, a, b, r, r * 0.28, slime);
            m.ball(b, v(1.55, 4., 1.55) * r, 5, 3, slime);
        }
    }
}

// The passenger recoils independently before the tongue fires. Its hooks
// rotate with the head until launch, then align to the actual target.
fn passenger(m: &mut Mesh, d: &Motion, target: Vec3) {
    let l = d.lod;
    let anchor = v(
        0.017 * (d.time * 3.).sin() * d.live,
        -0.096 + 0.025 * d.wind - 0.019 * d.bite,
        -0.411 - 0.148 * d.wind,
    );
    let axis = (target - anchor).normalize_or(Vec3::NEG_Z);
    let barb = 0.317 * d.fire;
    let point = anchor.lerp(target, d.fire) - axis * barb;
    let rotation = Quat::IDENTITY.slerp(Quat::from_rotation_arc(Vec3::NEG_Z, axis), d.fire);
    let throat = v(0., -0.03, -0.154);
    let mut path = [(Vec3::ZERO, 0.); 15];
    let count = [14, 10, 7, 4][l];
    for (i, pt) in path[..=count].iter_mut().enumerate() {
        let u = i as f32 / count as f32;
        let wave = (u * TAU * 0.5).sin();
        // The slack straightens as the passenger hooks on. The pulse
        // travels back towards the host as the jaw starts to close.
        let slack = 1. - 0.75 * d.fire + 0.54 * d.bite;
        let swallow = ease((d.bite - 0.46 * (1. - u)) / 0.54);
        *pt = (
            throat.lerp(point, u)
                + v(0.079 * (u * 12. + d.time * 8.).sin(), -0.125, 0.018) * wave * d.fire * slack,
            (0.116 - 0.069 * d.fire * wave + 0.024 * swallow)
                * (1. + 0.084 * (u * 33. + d.time * 5.).sin() * d.live),
        );
    }
    cord(m, &path[..=count], [10, 8, 6, 4][l], Mat::flesh(0xad3444));
    m.push(
        point,
        rotation * rz(0.094 * d.live * (d.time * 3.).sin()),
        1.,
    );
    if l < 2 {
        // A second, smaller carapace passes through the lips on the tongue.
        for j in 0..3 {
            let z = j as f32 * 0.076;
            let n = [14, 8][l];
            surface(
                m,
                n,
                3,
                false,
                |u, k| {
                    let a = (2. * u - 1.) * 1.59;
                    let r = [0.147, 0.169, 0.178, 0.161][k];
                    v(
                        a.sin() * r,
                        0.048 + a.cos() * r,
                        z - 0.066 + 0.038 * k as f32 + 0.042 * a.abs(),
                    )
                },
                |_, k| if k == 1 { PEARL } else { c(0xb49880) },
            );
        }
    }
    for s in [-1., 1.] {
        for j in 0..3 {
            let off = j as f32 * 0.054;
            let root = v(0.104 * s, 0.001, 0.092 - off);
            let mid = root + v(s * (0.12 - off * 0.37), -0.062 + off, -0.073);
            let end = mid + v(s * (-0.054 + 0.123 * d.fire), -0.117 + off, -0.046);
            cord(
                m,
                &[(root, 0.036), (mid, 0.024), (end, 0.012)],
                5 - l.min(2),
                LID,
            );
            taper(m, end, end + v(-s * 0.014, 0.047, -0.063), 0.015, 0., PEARL);
        }
    }
    m.push(
        Vec3::ZERO,
        ry(0.17 * d.live * (d.time * 2.3).sin() * (1. - d.fire)),
        0.298,
    );
    face(m, d, true);
    m.pop();
    if d.fire > 0. {
        taper(
            m,
            v(0., -0.017, -0.129),
            Vec3::NEG_Z * barb,
            0.032,
            0.,
            Mat::flesh(0xb4252c),
        );
        if d.fire > 0.7 {
            for s in [-1., 1.] {
                taper(
                    m,
                    v(0., 0., -barb * 0.92),
                    v(0.045 * s, -0.005, -barb * 0.71),
                    0.016,
                    0.,
                    PEARL,
                );
            }
        }
    }
    m.pop();
    if d.wind > 0.01 {
        m.light(anchor - Vec3::Z * 0.19, 0xff7447, 1.76 * d.wind, 0.87);
        m.glow(anchor - Vec3::Z * 0.165, 0.31, 0xff6029, 0.34 * d.wind);
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let d = Motion {
        lod: if p.distance > 26. {
            3
        } else if p.distance > 14. || p.dead > 0.89 {
            2
        } else if p.distance > 7. {
            1
        } else {
            0
        },
        time: p.time + (p.id % 187) as f32 * 2.4,
        live: 1. - fall,
        wind: ease(attack / 0.58) * (1. - ease((attack - 0.62) / 0.08)) * tension,
        fire: ease((attack - 0.625) / 0.075) * (1. - ease((attack - 0.94) / 0.06)) * tension,
        bite: ease((attack - 0.904) / 0.036) * (1. - ease((attack - 0.94) / 0.042)) * tension,
    };
    let yaw = ry(-p.yaw);
    m.push(p.pos, yaw, 1.);
    carapace(m, &d, p);
    let sway = (d.time * 2.5).sin() * d.live;
    let head = v(
        0.031 * sway + 0.24 * fall,
        0.846 + 0.018 * sway + 0.06 * d.wind - 0.517 * fall,
        -1.104 + 0.081 * d.wind - 0.056 * d.fire + 0.082 * p.hurt * d.live - 0.145 * d.bite,
    );
    let tilt = rx(0.049 + 0.141 * d.wind - 0.036 * d.fire + 0.19 * p.hurt * d.live - 0.49 * fall)
        * rz(0.041 * sway + 1.12 * fall);
    let target = if p.reach.length_squared() > 0.001 {
        yaw.conjugate() * p.reach
    } else {
        v(0., 1., -3.7)
    };
    m.push(head, tilt, 1.);
    face(m, &d, false);
    passenger(m, &d, tilt.conjugate() * (target - head));
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        let y = pt.pos[1] - p.pos.y;
        if y < 0.012 {
            pt.pos[1] = p.pos.y + 0.012 / (2. - y / 0.012);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tenant_reaches_locked_target_and_keeps_feet_planted() {
        let mut m = Mesh::default();
        for (distance, budget) in [(3., 68000), (9., 34000), (19., 18000), (32., 12000)] {
            for (attack, dead) in [
                (0., 0.),
                (0.62, 0.),
                (0.7, 0.),
                (0.82, 0.),
                (0.94, 0.),
                (0.95, 0.),
                (0., 0.41),
                (0., 1.),
            ] {
                m.clear(Vec3::ZERO, Vec3::X, Vec3::Y);
                let pose = Pose {
                    distance,
                    attack,
                    dead,
                    kind: 41,
                    time: 1.4,
                    pos: v(2., 1., 5.),
                    yaw: 0.41,
                    reach: v(2., 1.03, -5.),
                    speed: 1.,
                    stride: attack * 5.,
                    ..Pose::default()
                };
                draw(&mut m, &pose);
                assert!(
                    m.vertices.len() < budget,
                    "{} verts at {distance}",
                    m.vertices.len()
                );
                assert!(
                    m.vertices
                        .iter()
                        .chain(&m.trans)
                        .all(|p| Vec3::from_array(p.pos).is_finite()
                            && Vec3::from_array(p.normal).is_finite())
                );
                if dead == 0. {
                    for [a, b, c] in m.vertices.as_chunks::<3>().0 {
                        let x = Vec3::from_array(a.pos);
                        let u = Vec3::from_array(b.pos) - x;
                        let v = Vec3::from_array(c.pos) - x;
                        assert!(
                            u.cross(v).length_squared() > 1e-20,
                            "collapsed face at {x:?}"
                        );
                        for pt in [a, b, c] {
                            assert!(Vec3::from_array(pt.normal).length_squared() > 0.5);
                        }
                    }
                }
                let floor = m
                    .vertices
                    .iter()
                    .map(|p| p.pos[1])
                    .fold(f32::INFINITY, f32::min);
                assert!((floor - pose.pos.y).abs() < 0.018, "{distance} {floor}");
                if (0.7..=0.94).contains(&attack) {
                    assert!(
                        m.vertices.iter().any(|p| Vec3::from_array(p.pos)
                            .distance(pose.pos + pose.reach)
                            < 0.001)
                    );
                }
            }
        }
    }
}
