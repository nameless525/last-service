//! The Crooked walks with its sternum up and its head below the shoulders.
use super::lure::cord;
use super::*;
const RAG: Mat = Mat::cloth(0xb4a593);
const CREASE: Mat = Mat::cloth(0x7c7169);
const PALE: Mat = Mat::cloth(0xd8cab5);
const HIDE: Mat = Mat::flesh(0xb68178);
const DARK: Mat = Mat::flesh(0x795459);
struct Motion {
    t: f32,
    near: bool,
    far: bool,
    rush: f32,
    wind: f32,
    arch: f32,
    tilt: f32,
    lag: f32,
    fall: f32,
    spasm: f32,
}

fn face(m: &mut Mesh, d: &Motion, head: Vec3) {
    m.push(
        head,
        rz(0.041 * (d.t * 3.1).sin() + 0.17 * d.wind + 0.29 * d.spasm + 0.98 * d.fall)
            * ry(0.074 * (d.t * 2.).sin())
            * rx(0.085 + 0.114 * d.rush - 0.16 * d.lag),
        1.,
    );
    m.ball(v(0., -0.01, 0.034), v(0.178, 0.245, 0.167), 12, 9, HIDE);
    if !d.far {
        let bytes = include_bytes!("../../assets/crooked.bin");
        for tri in bytes.as_chunks::<36>().0 {
            let points = [&tri[..12], &tri[12..24], &tri[24..]];
            let [a, b, c] = points.map(|p| {
                let read = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]) as f32 * 0.001;
                v(read(0), read(2), read(4))
            });
            let start = m.vertices.len();
            m.tri(a, c, b, Mat::eye(0xffffff, 0.16));
            for (i, p) in [points[0], points[2], points[1]].iter().enumerate() {
                let n = m.normal(v(p[6] as i8 as f32, p[7] as i8 as f32, p[8] as i8 as f32));
                let pt = &mut m.vertices[start + i];
                pt.normal = n.to_array();
                pt.rgba = [p[9], p[10], p[11], 255];
            }
        }
    } else {
        m.ball(
            v(0., 0.086, -0.106),
            v(0.144, 0.071, 0.03),
            10,
            6,
            c(0x290d17),
        );
        for k in -5..=5 {
            let x = k as f32 * 0.023;
            m.ball(
                v(x, 0.105 - 4. * x * x, -0.14 + 1.3 * x * x),
                v(0.011, 0.04, 0.016),
                4,
                3,
                c(0xf2d9a9),
            );
        }
    }
    m.ball(v(0., 0.004, -0.16), v(0.029, 0.037, 0.041), 8, 5, HIDE);
    for side in [-1., 1.] {
        let eye = v(0.082 * side, -0.06, -0.136);
        m.ball(eye, v(0.039, 0.041, 0.038), 12, 8, c(0x090813));
        m.ball(
            eye + v(0.01, 0.012, -0.038),
            Vec3::splat(0.006),
            5,
            3,
            glow(0xd6edff, 1.3),
        );
        m.ball(
            v(0.019 * side, 0.013, -0.185),
            v(0.008, 0.005, 0.009),
            6,
            4,
            c(0x481b25),
        );
    }
    m.pop();
    // The tips drag across the floor behind the skull instead of rotating with it.
    let count = if d.near {
        188
    } else if d.far {
        19
    } else {
        62
    };
    for k in 0..count {
        let a = k as f32 * 2.39996;
        let (s, b) = a.sin_cos();
        let f = (k as f32 * 1.713).sin();
        let w = if k < 31 {
            0.031
        } else {
            0.002 + 0.005 * f.abs()
        };
        let tint = Mat::cloth([0x887a77, 0xbaad9d, 0x6a6467, 0xede5d8, 0xb9b5b8, 0x63575c][k % 6]);
        let root = head + v(0.118 * s, 0.117 + 0.08 * f, 0.086 + b * 0.102);
        let temple = head + v(0.195 * s + 0.015 * f, -0.02, 0.067 + b * 0.155);
        let lower = head + v(0.215 * s - 0.023 * f, -0.18, 0.052 + b * 0.169);
        let tail = v(
            0.265 * s + 0.043 * f,
            0.008,
            head.z + 0.102 + 0.192 * b + 0.081 * f + 0.079 * d.rush + 0.174 * d.lag,
        );
        let mid = lower.lerp(tail, 0.65) + v(0.019 * f, -0.028, 0.029 * s);
        cord(
            m,
            &[
                (root, w),
                (temple, w),
                (
                    temple.lerp(lower, 0.45) + v(0.014 * f, 0., 0.021 * s),
                    w * 0.94,
                ),
                (lower, w * 0.87),
                (
                    lower.lerp(mid, 0.4) + v(-0.028 * f, 0., 0.021 * b),
                    w * 0.82,
                ),
                (mid, w * 0.74),
                (
                    mid.lerp(tail, 0.62) + v(-0.023 * s, 0., -0.012 * f),
                    w * 0.58,
                ),
                (tail, w * 0.38),
                (tail + v(0.11 * s, 0.002, 0.078 * f), 0.),
            ],
            3,
            |_, _| tint,
        );
    }
}
fn rags(m: &mut Mesh, d: &Motion, root: Vec3, length: f32, side: f32, index: usize) {
    let seed = index as f32 * 2.4;
    let w = 0.034 + 0.046 * seed.sin().abs();
    let point = |t: f32, x: f32| {
        let bend = (d.t * 3.7 + seed - t * 2.).sin();
        root + v(
            side * (0.039 * t + 0.019 * bend * t + 0.016 * x * x + 0.82 * x * w * seed.cos()),
            -length * t + 0.096 * d.lag * t * t,
            x * w
                + t * (0.044 * bend + 0.079 * d.rush + 0.174 * d.lag)
                + 0.012 * (t * 11. + seed).sin(),
        )
    };
    let count = if d.far { 2 } else { 5 };
    for i in 0..count {
        let left = i as f32 * 2. / count as f32 - 1.;
        let right = left + 2. / count as f32;
        let tip = 0.72 + 0.22 * (seed + 13. * left).sin();
        let tint = if i % 3 == 1 { CREASE } else { RAG };
        m.quad(
            point(0., left),
            point(0., right),
            point(0.43, right),
            point(0.43, left),
            tint,
        );
        m.quad(
            point(0.43, left),
            point(0.43, right),
            point(tip, right),
            point(tip + 0.09, left),
            tint,
        );
        m.tri(
            point(tip, right),
            point(tip + 0.09, left),
            point(tip + 0.21, left),
            PALE,
        );
        if !d.far {
            taper(
                m,
                point(tip + 0.14, left),
                point(tip + 0.29, left + 0.09),
                0.002,
                0.,
                CREASE,
            );
        }
    }
}
fn spine(d: &Motion, z: f32) -> Vec3 {
    // The inverted back gives way at the sternum, then the pelvis.
    let sink = ease((d.fall - 0.18 * (z + 0.6)) / 0.76);
    v(
        d.tilt * (1. - z) + d.spasm * (z * 3.).cos() * 0.038,
        d.arch - (0.63 - 0.34 * sink) * (z - 0.152).powi(2) - 0.98 * sink + 0.091 * d.lag * z,
        z,
    )
}
fn shirt(m: &mut Mesh, d: &Motion) {
    let path: [(Vec3, f32); 17] = std::array::from_fn(|i| {
        let z = i as f32 * 0.078 - 0.595;
        (
            spine(d, z),
            [
                0.117, 0.209, 0.229, 0.222, 0.211, 0.191, 0.205, 0.171, 0.185, 0.175, 0.19, 0.18,
                0.206, 0.224, 0.233, 0.223, 0.164,
            ][i],
        )
    });
    cord(m, &path, if d.far { 8 } else { 14 }, |j, i| match (j, i) {
        (5 | 10, _) => CREASE,
        (_, 1 | 5) => PALE,
        _ => RAG,
    });
    if d.far {
        return;
    }
    for pair in path.windows(2) {
        let [(a, ra), (b, rb)] = [pair[0], pair[1]];
        let top = |p: Vec3, r: f32| p + v(0., 1., 1.26 * (p.z - 0.152)).normalize() * r;
        let seam = top(a, ra);
        taper(m, seam, top(b, rb), 0.013, 0.012, CREASE);
        m.ball(
            seam + v(0., 0.006, -0.008),
            Vec3::splat(0.018),
            6,
            4,
            c(0x402b28),
        );
    }
    for side in [-1., 1.] {
        for k in 0..9 {
            let z = -0.447 + 0.127 * k as f32;
            let a = spine(d, z);
            rags(
                m,
                d,
                a + v(0.163 * side, 0.053, 0.),
                0.46 + 0.31 * (k as f32 * 2.4).sin().abs(),
                side,
                k,
            );
        }
        // Two pairs of emaciated hands clasp the spine.
        for k in 0..2 {
            let z = -0.2 + 0.46 * k as f32;
            let palm = spine(d, z) + v(0.185 * side, 0.12, 0.);
            let root = spine(d, z);
            cord(
                m,
                &[
                    (root + v(0.115 * side, -0.142, 0.), 0.082),
                    (root + v(0.205 * side, -0.062, 0.), 0.062),
                    (root + v(0.217 * side, 0.029, 0.), 0.048),
                    (palm, 0.056),
                ],
                7,
                |j, _| if j == 1 { RAG } else { HIDE },
            );
            m.ball(palm, v(0.075, 0.068, 0.158), 9, 5, HIDE);
            for j in -2..=2 {
                let dz = j as f32 * 0.078;
                let a = palm + v(-0.014 * side, 0., dz * 0.71);
                let b = spine(d, z + dz)
                    + v(
                        0.123 * side,
                        0.214 + 0.019 * (j as f32 + 3. * d.t).sin(),
                        dz * 0.013,
                    );
                let tip = spine(d, z + dz) + v(0.032 * side, 0.20, 0.);
                cord(
                    m,
                    &[
                        (a, 0.029),
                        (b, 0.026),
                        (b.lerp(tip, 0.57) + Vec3::Y * 0.013, 0.019),
                        (tip, 0.015),
                        (tip - v(0.03 * side, 0.022, 0.), 0.),
                    ],
                    6,
                    |j, _| if j == 4 { c(0xdec090) } else { HIDE },
                );
            }
        }
    }
}
fn hand(m: &mut Mesh, d: &Motion, palm: Vec3, side: f32, lift: f32) {
    m.ball(palm, v(0.113, 0.048, 0.096), 9, 5, HIDE);
    for i in -2..=2 {
        let x = i as f32 * 0.5;
        let a = palm + v(0.093 * x * side, 0., -0.047 + 0.04 * x * x);
        let b = palm + v(side * (0.24 * x + 0.063), -0.076, -0.326 + 0.147 * x * x);
        let tip = b + v(0.04 * side * x, -0.046, -0.052);
        let joint = a.lerp(b, 0.58) + Vec3::Y * (0.042 + 0.083 * lift * (1. - 0.21 * x));
        if d.far {
            taper(m, a, tip, 0.033, 0., HIDE);
            continue;
        }
        cord(
            m,
            &[
                (a, 0.032),
                (a.lerp(joint, 0.57), 0.023),
                (joint, 0.029),
                (joint.lerp(b, 0.64), 0.018),
                (b, 0.022),
                (tip, 0.),
            ],
            7,
            |j, _| match j {
                5 => c(0x1b1320),
                2 => DARK,
                _ => HIDE,
            },
        );
        taper(m, a, palm + v(0., 0.071, 0.06), 0.022, 0.012, HIDE);
    }
}
fn limbs(m: &mut Mesh, d: &Motion, p: &Pose, side: f32, front: bool) {
    let phase = (p.stride * 2. / TAU + side * 0.25 + if front { 0. } else { 0.446 }).rem_euclid(1.);
    let swing = ((phase - 0.58) / 0.42).max(0.);
    let moving = p.speed.clamp(0., 1.) * (1. - ease(p.dead));
    let lift = (swing * TAU * 0.5).sin().powi(2) * moving;
    let step = p.travel.with_y(0.).normalize_or(Vec3::NEG_Z)
        * ((0.29 - phase + ease(swing)) * moving * p.span.clamp(1.24, 4.1) * 0.5)
        + Vec3::Y * 0.16 * lift;
    let collapse = ease((d.fall - if front { 0. } else { 0.183 }) / 0.71);
    let (origin, joint, end, w) = if front {
        (
            spine(d, -0.448),
            v(
                side * (0.767 + 0.12 * d.rush + 0.29 * collapse),
                d.arch - 0.489 + 0.13 * lift - 0.682 * collapse,
                -0.57,
            ) + step * 0.48,
            v(0.786 * side, 0.123, -0.939 - 0.225 * d.rush) + step,
            0.087,
        )
    } else {
        (
            spine(d, 0.49),
            v(
                side * (0.62 + 0.27 * collapse),
                d.arch - 0.502 + 0.084 * lift - 0.645 * collapse,
                0.952,
            ) + step * 0.51,
            v(0.679 * side, 0.086, 0.931) + step,
            0.125,
        )
    };
    let n = if d.far { 5 } else { 12 };
    let cuff = joint.lerp(end, if front { 0.62 } else { 0.59 });
    let outer = v(side * 0.032, -0.034, -0.011);
    let cloth = [
        (origin, w * 1.72),
        (origin.lerp(joint, 0.18), w * 1.64),
        (origin.lerp(joint, 0.315), w * 1.29),
        (origin.lerp(joint, 0.37), w * 1.45),
        (origin.lerp(joint, 0.445), w * 1.23),
        (origin.lerp(joint, 0.728), w * 1.1),
        (joint - outer, w * 1.21),
        (joint + outer, w * 1.13),
        (joint.lerp(cuff, 0.17), w),
        (joint.lerp(cuff, 0.27), w * 1.16),
        (joint.lerp(cuff, 0.84), w * 0.89),
        (joint.lerp(cuff, 0.88), w * 1.07),
        (cuff, w * 1.02),
    ];
    cord(m, &cloth, n, |j, i| match j {
        3 | 8 | 11 => CREASE,
        _ if i == 3 => PALE,
        _ => RAG,
    });
    if !d.far {
        m.ball(joint, Vec3::splat(w * 1.16), 8, 5, RAG);
        for q in [3, 4, 5] {
            rags(
                m,
                d,
                cloth[q].0 + v(0., 0., -w),
                0.44 + 0.09 * (q as f32).sin(),
                side,
                q,
            );
        }
        m.ball(
            cuff + v(side * w * 0.55, 0.052, -w * 0.82),
            Vec3::splat(0.014),
            6,
            4,
            c(0x442b25),
        );
    }
    let start = cuff.lerp(joint, 0.19);
    cord(
        m,
        &[
            (start, w * 0.71),
            (cuff, w * 0.53),
            (cuff.lerp(end, 0.69), w * 0.43),
            (end, w * 0.68),
        ],
        n,
        |_, i| if i % 4 == 0 { DARK } else { HIDE },
    );
    if front {
        hand(m, d, end, side, lift)
    } else {
        m.ball(
            end + v(0.046 * side, -0.018, 0.09),
            v(0.129, 0.072, 0.179),
            n,
            5,
            HIDE,
        );
        for i in -2..=2 {
            let a = end
                + v(
                    (0.09 + i as f32 * 0.037) * side,
                    -0.028,
                    0.18 - i as f32 * 0.012,
                );
            let b = a + v(side * 0.069, -0.035, 0.102 - 0.009 * i as f32);
            taper(m, a, b, 0.031, 0.017, HIDE);
            taper(
                m,
                b,
                b + v(side * 0.023, -0.016, 0.032),
                0.02,
                0.,
                c(0x58404a),
            );
        }
    }
}
pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let begin = m.vertices.len();
    let t = afterlife::time(p) + (p.id % 179) as f32 * 2.4;
    let fall = ease(p.dead);
    let life = 1. - fall;
    let attack = p.motion.attack.unwrap_or(p.attack);
    let wind = ease(attack / 0.48) * (1. - ease((attack - 0.48) / 0.16)) * life;
    let rush = ease((attack - 0.52) / 0.18) * (1. - ease((attack - 0.79) / 0.21)) * life;
    let lag = ease((attack - 0.63) / 0.14) * (1. - ease((attack - 0.83) / 0.17)) * life;
    let spasm = (ease(0.5 + 2.05 * (t * 1.98 + 0.76 * t.cos()).sin()) - 0.5) * life * (1. - rush);
    let d = Motion {
        t,
        lag,
        spasm,
        fall,
        near: p.distance < 9.,
        far: p.distance >= 16.,
        rush,
        wind,
        arch: 1.29 + 0.024 * (t * 3.).sin() * life + 0.092 * wind
            - 0.354 * rush
            - 0.057 * p.hurt * life
            + 0.043 * p.speed * (p.stride * 4.).sin() * life,
        tilt: (0.036 * (t * 2.).sin() + 0.054 * p.speed * (2. * p.stride).sin()) * life
            + 0.21 * fall,
    };
    let neck = spine(&d, -0.492);
    let head = v(
        d.tilt,
        0.48 + 0.033 * (t * 2.).sin() * life + 0.083 * wind
            - 0.11 * rush
            - 0.282 * ease(fall / 0.54),
        -0.734 + 0.049 * wind - 0.291 * rush - 0.153 * fall,
    );
    m.push(p.pos, ry(-p.yaw), 1.);
    shirt(m, &d);
    for side in [-1., 1.] {
        limbs(m, &d, p, side, true);
        limbs(m, &d, p, side, false);
    }
    cord(
        m,
        &[
            (neck, 0.11),
            (neck.lerp(head, 0.31), 0.085),
            (neck.lerp(head, 0.61), 0.09),
            (head, 0.143),
        ],
        12,
        |_, i| if i % 4 == 0 { DARK } else { HIDE },
    );
    face(m, &d, head);
    m.pop();
    for pt in &mut m.vertices[begin..] {
        pt.pos[1] = pt.pos[1].max(p.pos.y);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crooked_rush_and_lod() {
        let mut m = Mesh::default();
        for (distance, budget) in [(2., 90000), (11., 48000), (19., 14000)] {
            for attack in [0., 0.45, 0.7, 1.] {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        speed: 0.75,
                        stride: 0.5,
                        span: 2.,
                        ..Pose::default()
                    },
                );
                assert!(m.vertices.len() < budget, "{} vertices", m.vertices.len());
                assert!(m.vertices.iter().all(|p| p.pos[1] >= 0.
                    && Vec3::from_array(p.pos).is_finite()
                    && Vec3::from_array(p.normal).is_finite()));
                if attack == 0.7 {
                    assert!(
                        m.vertices
                            .iter()
                            .any(|p| p.pos[2] < -1.14 && p.pos[0].abs() < 0.16 && p.pos[1] < 0.52)
                    );
                }
            }
        }
    }
}
