//! A single continuous sack of muscle, turned inward three times around its bait.
use super::*;

const HIDE: Mat = Mat::flesh(0xac7776);
const FOLD: Mat = Mat::flesh(0x754953);
const PALE: Mat = Mat::flesh(0xc98f81);
const SALIVA: Mat = Mat::eye(0xcde6ec, 0.29);

struct Motion {
    near: bool,
    far: bool,
    breath: f32,
    gulp: f32,
    life: f32,
    wind: f32,
    snap: f32,
    t: f32,
}

// Tapered muscle with normals transported through the bend and continuous UVs.
pub(super) fn cord(
    m: &mut Mesh,
    path: &[(Vec3, f32)],
    n: usize,
    tint: impl Fn(usize, usize) -> Mat,
) {
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 14];
    let mut x = (path[1].0 - path[0].0)
        .normalize_or(Vec3::Y)
        .any_orthogonal_vector();
    for (j, &(at, r)) in path.iter().enumerate() {
        let (a, ra) = path[j.saturating_sub(1)];
        let (b, rb) = path[(j + 1).min(path.len() - 1)];
        let axis = (b - a).normalize_or(Vec3::Y);
        let y = axis.cross(x).normalize_or(axis.any_orthogonal_vector());
        x = y.cross(axis);
        let slope = axis * ((ra - rb) / b.distance(a).max(0.001));
        let mut next = prev;
        for (i, pt) in next[..n].iter_mut().enumerate() {
            let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
            let ray = x * c + y * s;
            *pt = (at + ray * r, m.normal(ray + slope));
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let (a, na) = prev[i];
                let (b, nb) = prev[k];
                let (c, nc) = next[k];
                let (d, nd) = next[i];
                let start = m.vertices.len();
                if r > 0. {
                    m.quad(a, b, c, d, tint(j, i))
                } else {
                    m.tri(a, b, c, tint(j, i))
                }
                for (pt, (normal, u, v)) in m.vertices[start..].iter_mut().zip([
                    (na, i, j - 1),
                    (nb, i + 1, j - 1),
                    (nc, i + 1, j),
                    (na, i, j - 1),
                    (nc, i + 1, j),
                    (nd, i, j),
                ]) {
                    pt.normal = normal.to_array();
                    pt.data[2] = u as f32 / n as f32;
                    pt.data[3] = v as f32 / path.len() as f32;
                }
            }
        }
        prev = next;
    }
}

fn bait(m: &mut Mesh, d: &Motion) {
    m.push(
        v(
            0.014 * (d.t * 1.8).sin() * d.life,
            -0.01,
            -0.275 - 0.12 * d.wind + 0.12 * d.snap + 0.064 * d.gulp,
        ),
        rz(0.087 * (d.t * 1.6).cos() * d.life + 0.34 * (1. - d.life))
            * rx(0.066 - 0.084 * d.wind + 0.33 * d.gulp),
        1.,
    );
    m.ball(v(0., 0.01, 0.03), v(0.21, 0.316, 0.159), 12, 8, c(HAIR));
    if !d.far {
        let bytes = include_bytes!("../../assets/lure.bin");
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
        m.ball(v(0., 0., -0.055), v(0.173, 0.23, 0.109), 10, 7, c(0xe9b19a));
        m.ball(
            v(0., -0.11, -0.151),
            v(0.069, 0.014, 0.014),
            6,
            3,
            c(0x842439),
        );
    }
    for side in [-1., 1.] {
        let eye = v(side * 0.079, 0.036, -0.166);
        m.ball(eye, v(0.024, 0.025, 0.014), 9, 5, c(0x130a18));
        m.ball(
            eye + v(0., -0.005, -0.008),
            v(0.018, 0.016, 0.009),
            8,
            4,
            Mat::eye(0x57b6bf, 0.54),
        );
        m.ball(
            eye - Vec3::Z * 0.016,
            v(0.011, 0.017, 0.005),
            7,
            4,
            c(BLACK),
        );
        m.ball(
            eye + v(0.007, 0.009, -0.021),
            Vec3::splat(0.006),
            5,
            3,
            glow(0xffffee, 1.7),
        );
        if d.far {
            continue;
        }
        for i in 0..17 {
            let u = i as f32 / 16.;
            let s = (i as f32 * 2.4).sin();
            let lock = Mat::cloth([0x140b17, 0x2c1a27, 0x170e1d, 0x422a36][i % 4]);
            let x = side * (0.158 + 0.06 * u);
            let z = -0.096 - 0.021 * s;
            cord(
                m,
                &[
                    (v(0.01 * side, 0.262, z), 0.028),
                    (v(x * 0.74, 0.202 + 0.05 * u, z - 0.03), 0.039),
                    (v(x, 0.092, z), 0.019),
                    (v(x + 0.018 * s, -0.104, z), 0.017),
                    (v(x * 0.73, -0.27, z + 0.05 * u), 0.011),
                    (
                        v(
                            x * 0.52 + 0.028 * (d.t + u).sin() + 0.062 * d.gulp * side,
                            -0.46 + 0.108 * s,
                            z + 0.045,
                        ),
                        0.,
                    ),
                ],
                4,
                |_, _| lock,
            );
        }
    }
    m.pop();
}

// Cross sections run from the tail along the back, around the lip and down the gullet.
const BODY: &[(f32, f32, f32, u32)] = &[
    (0.01, 0.01, 1.49, 0x67454a),
    (0.49, 0.55, 1.38, 0x916069),
    (0.71, 0.82, 1.07, 0xa76d72),
    (0.83, 0.94, 0.72, 0x87545f),
    (0.85, 1., 0.42, 0xaa7375),
    (0.86, 1.028, 0.22, 0xb37b7c),
    (0.81, 1.041, -0.1, 0x9c656b),
    (0.77, 1.03, -0.29, 0x86525d),
    (0.749, 1.024, -0.41, 0xbd837f),
    (0.694, 1.005, -0.535, 0x74434b),
    (0.685, 1.009, -0.607, 0xc69082),
    (0.643, 0.984, -0.702, 0x8c5556),
    (0.61, 0.977, -0.756, 0x67303c),
    (0.598, 0.962, -0.824, 0xce8176),
    (0.557, 0.925, -0.867, 0xac534f),
    (0.508, 0.861, -0.834, 0x782635),
    (0.476, 0.812, -0.726, 0x41101f),
    (0.44, 0.775, -0.633, 0x812737),
    (0.412, 0.743, -0.634, 0x9e3e44),
    (0.392, 0.715, -0.539, 0x49101e),
    (0.363, 0.67, -0.431, 0x370e1b),
    (0.339, 0.64, -0.459, 0x802733),
    (0.326, 0.607, -0.393, 0x450b1a),
    (0.303, 0.59, -0.278, 0x200915),
    (0.285, 0.55, -0.112, 0x110815),
    (0.008, 0.01, 0.08, 0x080611),
];
fn section(j: usize, a: f32, d: &Motion) -> Vec3 {
    let (x, y, z, _) = BODY[j];
    let (s, c) = a.sin_cos();
    let mouth = ease((j as f32 - 6.) / 8.);
    let fold = 0.013 * (a * 14. + z * 2.).cos() + 0.009 * (a * 27. - z * 3.).sin();
    // A contraction travels from the outer lip into the gullet.
    // Teeth and the painted shell share the same deformed cross sections.
    let throat = ease((j as f32 - 12.) / 11.);
    let draw = d.gulp * throat;
    let amp = 1. + fold + d.breath * 0.017 - 0.073 * draw;
    let scale = 1. + (0.109 * d.wind - 0.22 * d.snap) * mouth;
    v(
        x * s * amp * scale,
        y * c * (amp + 0.038 * d.wind * mouth - 0.864 * d.snap * mouth) - 0.18 * z.max(0.),
        z - 0.21 * d.snap * mouth + 0.103 * draw + 0.024 * (a * 6.).sin() - 0.012 * (a * 23.).sin(),
    )
}

fn shell(m: &mut Mesh, d: &Motion) {
    let n = if d.near {
        72
    } else if d.far {
        26
    } else {
        46
    };
    let step = TAU / n as f32;
    let rings: &[usize] = if d.far {
        &[0, 2, 5, 8, 11, 14, 16, 18, 21, 23, 25]
    } else {
        &[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
            24, 25,
        ]
    };
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 72];
    let mut previous_color = crate::geo::rgba(BODY[0].3, 1.);
    for &j in rings {
        let mut next = prev;
        for (i, p) in next[..n].iter_mut().enumerate() {
            let a = i as f32 * step;
            let tangent = section(j, a + 0.015, d) - section(j, a - 0.015, d);
            let depth = section((j + 1).min(25), a, d) - section(j.saturating_sub(1), a, d);
            *p = (section(j, a, d), m.normal(tangent.cross(depth)));
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let (a, na) = prev[i];
                let (b, nb) = prev[k];
                let (c, nc) = next[k];
                let (e, ne) = next[i];
                let start = m.vertices.len();
                m.quad(a, b, c, e, Mat::flesh(BODY[j].3));
                for (id, (pt, (normal, pos))) in m.vertices[start..]
                    .iter_mut()
                    .zip([(na, a), (nb, b), (nc, c), (na, a), (nc, c), (ne, e)])
                    .enumerate()
                {
                    if matches!(id, 0 | 1 | 3) {
                        pt.rgba = previous_color;
                    }
                    pt.normal = normal.to_array();
                    pt.data[2] = 0.5 + pos.x * 0.45 + pos.z * 0.18;
                    pt.data[3] = 0.5 + pos.y * 0.4;
                }
            }
        }
        prev = next;
        previous_color = crate::geo::rgba(BODY[j].3, 1.);
    }
    if d.far {
        return;
    }
    for j in 2..10 {
        let at = section(j, 0., d);
        m.ball(at, v(0.089, 0.055, 0.091), 8, 5, Mat::skin(0xc89a84));
        for side in [-1., 1.] {
            let b = at + v(0.16 * side, -0.019, 0.08);
            taper(m, at, b, 0.06, 0.022, c(0xb59184));
        }
    }
    if d.near {
        for i in 0..96 {
            let a = (i as f32 * 2.3999).sin() * 1.92;
            let j = 2 + (i * 7) % 10;
            let at = section(j, a, d);
            let r = 0.019 + 0.035 * (i as f32 * 3.7).cos().abs();
            m.ball(
                at,
                Vec3::splat(r),
                6,
                4,
                if i % 3 == 0 { PALE } else { HIDE },
            );
            m.ball(
                at + v(a.sin(), a.cos(), 0.) * r * 0.92,
                Vec3::splat(0.009),
                4,
                3,
                FOLD,
            );
        }
    }
}

fn teeth(m: &mut Mesh, d: &Motion) {
    for (row, (j, count, r)) in [(14, 22, 0.062), (18, 28, 0.038), (21, 30, 0.031)]
        .into_iter()
        .enumerate()
    {
        for i in 0..count {
            let a = TAU * (i as f32 + [0.5, 0.14, 0.63][row]) / count as f32;
            let root = section(j, a, d);
            let (s, c) = a.sin_cos();
            let inward = v(-s * 0.77, -c, 0.);
            let scale = 1. + 0.23 * (a * 6.).cos() + 0.16 * (a * 9.).sin();
            let h = r * scale * (1. - 0.31 * d.snap);
            let extent = inward * h * [3.65, 3.45, 3.2][row] + v(-0.28 * c, 0.28 * s, 0.) * h;
            let tip = root + extent - Vec3::Z * h * 2.05;
            let ivory = Mat::eye([0xfce4bf, 0xd5a486, 0xaa7462][row], 0.095);
            if d.far {
                taper(m, root, tip, r, 0., ivory);
                continue;
            }
            let path = [
                (root + Vec3::Z * r, r * 1.36),
                (root - Vec3::Z * r * 0.31, r * 1.19),
                (root + extent * 0.07 - Vec3::Z * h * 1.07, r * 0.94),
                (root + extent * 0.23 - Vec3::Z * h * 1.89, r * 0.77),
                (root + extent * 0.56 - Vec3::Z * h * 2.22, r * 0.44),
                (tip, 0.),
            ];
            cord(
                m,
                &path,
                if d.near { [9, 6, 5][row] } else { 4 },
                |k, _| match k {
                    1 => Mat::flesh([0xce7769, 0x8b3942, 0x6d2731][row]),
                    2 => Mat::skin([0xc5967d, 0xa36d55, 0x754332][row]),
                    _ => ivory,
                },
            );
            if row == 0 && i % 3 != 1 {
                let phase = (d.t * 1.17 + i as f32 * 0.618).rem_euclid(1.);
                let len = (0.11 + 0.35 * phase) * (0.89 + 0.31 * c);
                let end = tip + v(0.014 * (d.t * 4. + a).cos(), -len, 0.07 * d.wind);
                let mid = tip.lerp(end, 0.47);
                taper(m, tip, mid, 0.005, 0.0018, SALIVA);
                taper(m, mid, end, 0.0018, 0.003, SALIVA);
                m.ball(
                    end - Vec3::Y * 0.31 * phase.powi(6),
                    v(0.009, 0.017, 0.009),
                    5,
                    3,
                    SALIVA,
                );
            }
        }
    }
}

fn limbs(m: &mut Mesh, p: &Pose, d: &Motion, side: f32, center: Vec3) {
    let speed = p.speed.clamp(0., 1.) * d.life;
    let u = (p.stride * 2. / TAU + side * 0.25).rem_euclid(1.);
    let swing = ((u - 0.58) / 0.42).max(0.);
    let lift = (TAU * 0.5 * swing).sin().powi(2) * speed;
    let stride =
        p.travel.with_y(0.).normalize_or(Vec3::NEG_Z) * speed * p.span.clamp(1.24, 4.1) * 0.5;
    let travel = stride * (0.29 - u + ease(swing));
    // The hind foot plants just before the same-side palm lifts.
    let back = (u + 0.46).fract();
    let push = ((back - 0.58) / 0.42).max(0.);
    let rear = stride * (0.29 - back + ease(push));
    let toe_lift = (TAU * 0.5 * push).sin().powi(2) * speed;
    let collapse = ease((1. - d.life - 0.05 * (side + 1.)) / 0.62);
    let shoulder = center + v(0.65 * side, 0.292, -0.185);
    let elbow = v(
        side * (1.315 + 0.09 * d.wind + 0.093 * d.snap + 0.195 * collapse),
        center.y - 0.056 + 0.12 * lift - 0.17 * d.gulp - 0.46 * collapse,
        -0.365,
    ) + travel * 0.4;
    let palm = v(side * 1.175, 0.17 + 0.225 * lift, -0.918) + travel;
    let wrist = palm + v(side * 0.015, 0.156, 0.092);
    let arm = [
        (shoulder - v(side * 0.3, 0., 0.), 0.264),
        (shoulder, 0.346),
        (shoulder.lerp(elbow, 0.22), 0.328),
        (shoulder.lerp(elbow, 0.55), 0.258),
        (shoulder.lerp(elbow, 0.75), 0.19),
        (elbow, 0.215),
        (elbow.lerp(wrist, 0.21), 0.222),
        (elbow.lerp(wrist, 0.46), 0.184),
        (elbow.lerp(wrist, 0.78), 0.146),
        (wrist, 0.157),
        (wrist.lerp(palm, 0.2), 0.141),
        (wrist.lerp(palm, 0.4), 0.153),
        (wrist.lerp(palm, 0.6), 0.142),
        (palm, 0.169),
    ];
    let n = if d.far {
        5
    } else if d.near {
        14
    } else {
        9
    };
    cord(m, &arm, n, |j, i| match j {
        9 | 11 => FOLD,
        6 | 12 => PALE,
        _ if i == 1 => FOLD,
        _ => HIDE,
    });
    m.ball(elbow, v(0.199, 0.205, 0.219), n, n / 2 + 1, HIDE);
    m.ball(palm, v(0.235, 0.141, 0.207), n, n / 2 + 1, HIDE);
    if !d.far {
        for k in -2..=2 {
            let dx = k as f32 * 0.052;
            let a = shoulder + v(0.11 * side, 0.026 + dx, -0.21);
            let b = elbow + v(-0.036 * side, 0.017 + dx, -0.16);
            cord(
                m,
                &[
                    (a, 0.048),
                    (a.lerp(b, 0.24) - Vec3::Z * 0.022, 0.048),
                    (a.lerp(b, 0.62), 0.028),
                    (b, 0.005),
                ],
                6,
                |_, _| if k % 2 == 0 { PALE } else { HIDE },
            );
            let a = elbow + v(dx, -0.065, -0.164);
            let b = wrist + v(dx * 0.7, 0.015, -0.123);
            cord(
                m,
                &[
                    (a, 0.041),
                    (a.lerp(b, 0.27) - Vec3::Z * 0.035, 0.046),
                    (b, 0.012),
                ],
                5,
                |_, _| if k % 2 == 0 { PALE } else { HIDE },
            );
        }
    }
    let hip = center + v(0.587 * side, -0.305, 0.694);
    let knee = v(
        0.952 * side,
        0.554 + 0.12 * toe_lift - 0.118 * collapse,
        0.164,
    ) + rear * 0.46;
    let heel = v(1.004 * side, 0.192 + 0.148 * toe_lift, 0.94) + rear;
    let foot = heel + rx(-0.193 * toe_lift) * v(0.062 * side, -0.085, -0.339);
    cord(
        m,
        &[
            (hip + Vec3::Z * 0.261, 0.179),
            (hip, 0.39),
            (hip.lerp(knee, 0.5), 0.369),
            (knee, 0.269),
            (knee.lerp(heel, 0.25), 0.228),
            (knee.lerp(heel, 0.55), 0.196),
            (heel, 0.142),
            (foot, 0.113),
        ],
        n,
        |j, _| if j == 6 { FOLD } else { HIDE },
    );
    m.ball(heel, v(0.162, 0.163, 0.174), n, n / 2 + 1, HIDE);
    m.ball(knee, v(0.265, 0.263, 0.247), n, n / 2 + 1, HIDE);
    m.ball(foot, v(0.249, 0.112, 0.235), n, n / 2 + 1, FOLD);
    for i in -2..=2 {
        let x = i as f32 / 2.;
        let a = palm + v(side * 0.168 * x, -0.024, -0.085 + 0.076 * x * x);
        let b = palm + v(side * (0.423 * x + 0.021), -0.114, -0.54 + 0.229 * x * x);
        let nail = b + v(side * 0.053 * x, -0.051, -0.075);
        let joint = a.lerp(b, 0.54) + Vec3::Y * (0.037 + 0.09 * lift);
        let toe = foot + v(side * 0.293 * x, -0.087, -0.447 + 0.11 * x * x);
        if d.far {
            taper(m, a, nail, 0.078, 0., HIDE);
            taper(m, foot, toe, 0.097, 0., FOLD);
            continue;
        }
        cord(
            m,
            &[
                (a, 0.082),
                (a.lerp(joint, 0.59), 0.061),
                (joint, 0.065),
                (joint.lerp(b, 0.41), 0.049),
                (joint.lerp(b, 0.66), 0.054),
                (b, 0.043),
                (nail, 0.),
            ],
            8,
            |j, _| match j {
                6 => c(0xddb698),
                3 => FOLD,
                5 => PALE,
                _ => HIDE,
            },
        );
        cord(
            m,
            &[
                (foot + Vec3::X * x * 0.17 * side, 0.069),
                (foot.lerp(toe, 0.72) + Vec3::Y * 0.018, 0.061),
                (toe, 0.032),
                (toe + v(0.022 * x * side, -0.02, -0.051), 0.),
            ],
            6,
            |j, _| if j == 3 { c(0xb68c77) } else { HIDE },
        );
        taper(
            m,
            wrist + v(0.066 * x * side, -0.027, -0.12),
            a - Vec3::Z * 0.053,
            0.024,
            0.045,
            PALE,
        );
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let live = 1. - fall;
    let t = afterlife::time(p) + 1.43 * (p.id % 123) as f32;
    let d = Motion {
        near: p.distance < 9.,
        far: p.distance >= 17.,
        breath: (t * 2.46).sin() * live,
        gulp: ease((p.attack - 0.65) / 0.14) * (1. - ease((p.attack - 0.79) / 0.21)) * live,
        life: live,
        wind: ease(p.attack / 0.51) * (1. - ease((p.attack - 0.53) / 0.143)) * live,
        snap: ease((p.attack - 0.56) / 0.14) * (1. - ease((p.attack - 0.74) / 0.26)) * live,
        t,
    };
    let center = v(
        0.054 * p.speed * (p.stride * 2.).sin() * live + 0.142 * fall,
        1.026 + 0.017 * d.breath - 0.139 * d.snap
            + 0.031 * d.wind
            + 0.023 * p.speed * (p.stride * 4.).cos() * live
            - 0.342 * fall,
        0.09 * p.hurt * live - 0.331 * d.snap + 0.059 * d.wind + 0.095 * d.gulp,
    );
    m.push(p.pos, ry(-p.yaw), 1.);
    for side in [-1., 1.] {
        limbs(m, p, &d, side, center)
    }
    m.push(
        center,
        rz(0.055 * p.hurt * live + 0.02 * d.breath + 0.65 * fall),
        1.,
    );
    shell(m, &d);
    teeth(m, &d);
    bait(m, &d);
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        pt.pos[1] =
            p.pos.y + ((pt.pos[1] - p.pos.y) * (1. - 0.52 * ease((fall - 0.29) / 0.71))).max(0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lure_snap_and_lod() {
        let mut m = Mesh::default();
        for (distance, budget) in [(3., 90000), (11., 48000), (19., 14000)] {
            for attack in [0., 0.46, 0.7, 0.94] {
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        speed: 0.75,
                        stride: 0.7,
                        span: 2.7,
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
                            .any(|p| p.pos[2] < -1.5 && p.pos[0].abs() < 0.4)
                    );
                }
            }
        }
    }
}
