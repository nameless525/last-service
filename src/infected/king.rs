//! Rat King. The colony follows the limbs with individual climbing cycles.
//! The crown and the three rats inside the mask share the skull frame.
use super::*;
use std::sync::OnceLock;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const FUR: Mat = Mat::cloth(0x201c29);
const PIT: Mat = Mat::skin(0x100e18);
const PAW: Mat = Mat::skin(0xcf897e);
const ROOT: Mat = Mat::skin(0x4c3037);
const GOLD: Mat = Mat::metal(0xbe8e56);

struct Motion {
    t: f32,
    wind: f32,
    strike: f32,
    lod: usize,
}
type Point = (Vec3, Vec3, [u8; 4]);
type Model = Vec<[Point; 3]>;

fn sculpt(m: &mut Mesh, index: usize) {
    static OBJECTS: OnceLock<[Model; 5]> = OnceLock::new();
    let objects = OBJECTS.get_or_init(|| {
        let mut bytes = include_bytes!("../../assets/king.bin").as_slice();
        let mut take = |n| {
            let (a, b) = bytes.split_at(n);
            bytes = b;
            a
        };
        let word = |p: &[u8]| u16::from_le_bytes([p[0], p[1]]) as usize;
        std::array::from_fn(|_| {
            let n = word(take(2));
            let count = word(take(2));
            let points: Vec<Point> = (0..n)
                .map(|_| {
                    let p = take(12);
                    let coord = |i: usize| word(&p[i..]) as i16 as f32 / 45000.;
                    let normal = |i: usize| p[i] as i8 as f32;
                    (
                        v(coord(0), coord(2), coord(4)),
                        v(normal(6), normal(7), normal(8)),
                        [p[9], p[10], p[11], 255],
                    )
                })
                .collect();
            (0..count)
                .map(|_| std::array::from_fn(|_| points[word(take(2))]))
                .collect()
        })
    });
    let mat = if index >= 3 { FUR } else { Mat::skin(0xffffff) };
    for tri in &objects[index] {
        let start = m.vertices.len();
        m.tri(tri[0].0, tri[1].0, tri[2].0, mat);
        let normals = tri.map(|(_, n, _)| m.normal(n).to_array());
        for ((vertex, (_, _, color)), normal) in
            m.vertices[start..].iter_mut().zip(tri).zip(normals)
        {
            vertex.normal = normal;
            vertex.rgba = *color;
            if index >= 3 && color[0] < 100 {
                // Silver guard hairs catch the light above the dark undercoat.
                let lift = if index == 4 { 30 } else { 20 };
                vertex.rgba = [color[0] + lift, color[1] + lift, color[2] + lift, 255];
            }
        }
    }
}

// Parallel-transport a continuous tapered strand along the braid.
fn strand(m: &mut Mesh, path: &[(Vec3, f32)], sides: usize, mat: Mat) {
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 8];
    let mut x = (path[1].0 - path[0].0)
        .normalize_or(Y)
        .any_orthogonal_vector();
    for (i, &(p, r)) in path.iter().enumerate() {
        let a = path[i.saturating_sub(1)];
        let b = path[(i + 1).min(path.len() - 1)];
        let axis = (b.0 - a.0).normalize_or(Y);
        let y = axis.cross(x).normalize_or(axis.any_orthogonal_vector());
        x = y.cross(axis);
        let mut row = prev;
        let slope = axis * ((a.1 - b.1) / a.0.distance(b.0).max(0.001));
        for (j, item) in row[..sides].iter_mut().enumerate() {
            let (sn, cs) = (TAU * j as f32 / sides as f32).sin_cos();
            let dir = x * cs + y * sn;
            *item = (p + r * dir, m.normal(dir + slope));
        }
        if i != 0 {
            for j in 0..sides {
                let k = (j + 1) % sides;
                let (a, na) = prev[j];
                let (b, nb) = prev[k];
                let (c, nc) = row[k];
                let (d, nd) = row[j];
                let start = m.vertices.len();
                if r == 0. {
                    m.tri(a, b, c, mat);
                } else {
                    m.quad(a, b, c, d, mat);
                }
                for (pt, n) in m.vertices[start..].iter_mut().zip([na, nb, nc, na, nc, nd]) {
                    pt.normal = n.to_array();
                }
            }
        }
        prev = row;
    }
}

fn rat(m: &mut Mesh, pos: Vec3, rot: Quat, size: f32, phase: f32, hero: bool) {
    m.push(pos, rot, size);
    sculpt(m, if hero { 4 } else { 3 });
    let nose = v(0., -0.008, -0.157);
    let tip = Mat::skin(0xe59587);
    if hero {
        m.ball(nose, v(0.015, 0.011, 0.012), 7, 4, tip);
    } else {
        m.tri(nose - X * 0.014, nose + X * 0.014, nose + Y * 0.017, tip);
    }
    for s in [-1., 1.] {
        let eye = v(s * 0.031, 0.021, -0.108);
        let glint = Mat::eye(0xffbdaa, 0.77);
        if hero {
            m.ball(eye, Vec3::splat(0.010), 7, 4, PIT);
            m.ball(
                eye + v(0.002, 0.004, -0.009),
                Vec3::splat(0.0026),
                4,
                2,
                glint,
            );
            for j in 0..6 {
                let f = j as f32;
                let root = nose + v(s * 0.012, 0.002 * f, 0.012);
                let end = root
                    + v(
                        s * (0.082 + 0.016 * f.sin()),
                        0.018 * f - 0.057,
                        0.034 * (f + phase).cos(),
                    );
                let mid = root.lerp(end, 0.48) + Y * 0.014;
                m.quad(root, root + Y * 0.0019, mid + Y * 0.0012, mid, c(0xd2c9b8));
                m.tri(mid, mid + Y * 0.0012, end, c(0xbeb5ae));
            }
            let paw = v(s * 0.055, -0.055 + 0.023 * (phase + s).sin(), -0.117);
            taper(m, v(s * 0.041, -0.011, -0.041), paw, 0.009, 0.006, PAW);
            for j in -1..=1 {
                let end = paw + v(j as f32 * 0.012, -0.024, -0.017);
                taper(m, paw, end, 0.0045, 0.001, PAW);
            }
        } else {
            m.tri(eye - X * 0.005, eye + X * 0.005, eye + Y * 0.008, glint);
            let snout = nose + v(s * 0.012, 0., 0.01);
            m.tri(
                snout - Y * 0.0025,
                snout + Y * 0.0025,
                snout + v(s * 0.067, -0.014, 0.015),
                c(0xac9a97),
            );
            let paw = v(s * 0.064, -0.044, -0.081);
            m.tri(
                paw,
                paw + X * 0.012,
                paw + v(s * 0.011, -0.012, -0.044),
                PAW,
            );
            for j in 0..2 {
                let root = v(s * 0.022, 0.068, 0.044 * j as f32);
                m.tri(
                    root,
                    root + X * s * 0.024,
                    root + v(s * 0.018, 0.044, 0.056),
                    FUR,
                );
            }
        }
    }
    if !hero {
        let base = Z * 0.105;
        let mid = v(0.058 * phase.cos(), -0.06, 0.209);
        let end = v(0.115 * phase.sin(), -0.175, 0.244);
        m.quad(
            base - X * 0.014,
            base + X * 0.014,
            mid + X * 0.009,
            mid - X * 0.009,
            ROOT,
        );
        m.tri(mid - X * 0.009, mid + X * 0.009, end, Mat::skin(0xac7370));
    }
    m.pop();
}

fn mask(m: &mut Mesh, d: &Motion) {
    let fine = d.lod == 0;
    sculpt(m, if fine { 0 } else { 2 });
    if fine {
        sculpt(m, 1);
    }
    m.ball(v(0., 0.01, 0.202), v(0.30, 0.408, 0.115), 12, 6, PIT);
    for s in [-1., 0., 1.] {
        let mouth = s == 0.;
        let phase = d.t * 4.35 + s * 2.21;
        let at = if mouth {
            v(0., -0.25, 0.045)
        } else {
            v(0.139 * s, 0.068, 0.057)
        };
        m.ball(at + Z * 0.069, v(0.094, 0.084, 0.041), 8, 4, PIT);
        if d.lod == 2 {
            continue;
        }
        let rot = ry(-0.24 * s + 0.17 * phase.sin())
            * rx(if mouth { -0.41 } else { -0.16 } + 0.15 * (phase * 0.81).cos());
        let lead = 0.036 * phase.sin() - 0.13 * d.strike + 0.038 * d.wind;
        rat(
            m,
            at + Z * lead,
            rot,
            if mouth { 1.24 } else { 1.14 },
            phase,
            fine,
        );
    }
    // Plait the crown across the brow. Each crossing anchors a thorn.
    let arc = |a: f32| {
        v(
            0.328 * a.sin(),
            0.385 * a.cos() - 0.004,
            0.009 + 0.167 * a.sin().powi(2),
        )
    };
    for side in [-1., 1.] {
        let mut last = arc(0.);
        for i in 1..=if fine { 26 } else { 12 } {
            let a = i as f32 * 2.88 / if fine { 26. } else { 12. };
            let pos = arc(a * side);
            taper(m, last, pos, 0.019, 0.018, ROOT);
            if fine && i % 3 == 1 {
                let wedge = v(-side * 0.056, -0.014, -0.05);
                let wrist = pos - Z * 0.021;
                taper(m, pos, wrist, 0.023, 0.016, GOLD);
                for k in -1..=1 {
                    let end = wrist + wedge + Y * k as f32 * 0.014;
                    taper(m, wrist, end, 0.006, 0.002, c(0xd2b38d));
                }
            }
            last = pos;
        }
    }
    for j in -1..=1 {
        if d.lod == 2 && j != 0 {
            continue;
        }
        let mut path = [(Vec3::ZERO, 0.); 23];
        for (i, pt) in path.iter_mut().enumerate() {
            let u = i as f32 / 22.;
            let phase = u * 19. + j as f32 * 2.094;
            *pt = (
                arc(u * 2.44 - 1.22)
                    + v(0., phase.sin() * 0.033 - 0.019, phase.cos() * 0.024 - 0.034),
                0.016,
            );
        }
        strand(
            m,
            &path,
            if fine { 5 } else { 3 },
            if j == 0 { c(0x784539) } else { c(0x553332) },
        );
    }
    for i in -4..=4 {
        let a = i as f32 * 0.248;
        let base = arc(a) - Z * 0.032;
        let up = v(a.sin(), a.cos(), 0.);
        let h = if i % 2 == 0 { 0.145 } else { 0.082 };
        if fine {
            m.ball(base, v(0.036, 0.035, 0.039), 7, 4, GOLD);
            m.ball(
                base - Z * 0.034,
                Vec3::splat(0.014),
                6,
                3,
                Mat::metal(0xe9c283),
            );
        }
        strand(
            m,
            &[
                (base, 0.029),
                (base + up * h * 0.34, 0.024),
                (base + up * h * 0.71 - X * 0.026 * a, 0.015),
                (base + up * h - X * 0.086 * a - Z * 0.016, 0.),
            ],
            if fine { 7 } else { 4 },
            c(0xe5c494),
        );
    }
    if fine {
        for s in [-1., 1.] {
            m.oval(
                v(s * 0.034, -0.096, -0.076),
                v(0.015, 0.006, 0.009),
                rz(-0.25 * s),
                7,
                3,
                ROOT,
            );
        }
    }
}

// Walk a spiral up each long bone. Every rat turns away from the common
// axis, with its feet sunk in the layer underneath.
fn colony(m: &mut Mesh, d: &Motion, a: Vec3, b: Vec3, r: f32, count: usize, seed: f32) {
    let axis = (b - a).normalize_or(Y);
    let x = axis.cross(Z).normalize_or(X);
    let z = x.cross(axis);
    let count = [count, count / 2, count / 14][d.lod];
    for i in 0..count {
        let id = seed + i as f32 * 2.39996;
        let phase = id + d.t * (2.8 + id.cos()) + 1.13 * d.wind + 2.36 * d.strike;
        let u = (i as f32 + 0.5) / count as f32;
        let angle = id + 0.17 * (phase - 3.7 * u).sin();
        let radial = x * angle.sin() + z * angle.cos();
        let at = a.lerp(b, u)
            + axis * (phase.sin() * 0.028)
            + radial * (r * (0.91 + 0.095 * phase.cos()));
        let dir = (radial * 0.44
            + axis
                * (if (id * 3.24).cos() < 0. {
                    -0.82 + 0.32 * phase.cos()
                } else {
                    0.82 + 0.32 * phase.cos()
                }))
        .normalize_or(-Z);
        // Keep the feet against the fur even when the limb turns through
        // the camera axis. A shortest-arc rotation can flip at that pole.
        let right = dir.cross(radial).normalize_or(axis.cross(radial));
        let turn = Quat::from_mat3(&sapphire_math::Mat3::from_cols(
            right,
            right.cross(dir),
            -dir,
        ));
        rat(m, at, turn, 1.02 + 0.22 * (id * 1.37).sin(), phase, false);
    }
}

fn tendon(i: usize) -> Mat {
    Mat::skin([0x805054, 0xa57068, 0x573641, 0x9d6c68, 0x6a4951][i % 5])
}

fn limb(m: &mut Mesh, d: &Motion, a: Vec3, b: Vec3, c: Vec3, s: f32, arm: bool) {
    let near = d.lod == 0;
    let n = [8, 6, 4][d.lod];
    let r = if arm { 0.145 } else { 0.173 };
    strand(
        m,
        &[
            (a, r * 1.22),
            (a.lerp(b, 0.35), r),
            (b, r * 0.71),
            (b.lerp(c, 0.4), r * 0.79),
            (c, 0.083),
        ],
        n,
        FUR,
    );
    colony(m, d, a, b, r, if arm { 17 } else { 13 }, s * 3.6);
    colony(m, d, b, c, r * 0.71, if arm { 14 } else { 10 }, s * 8.5);
    for k in 0..[7, 4, 1][d.lod] {
        let mut braid = [(Vec3::ZERO, 0.); 10];
        for (j, p) in braid.iter_mut().enumerate() {
            let u = j as f32 / 9.;
            let mid = if u < 0.3 {
                a.lerp(b, 0.55 + u * 1.5)
            } else {
                b.lerp(c, (u - 0.3) / 0.7)
            };
            let angle = k as f32 * 2.4 + u * if k % 2 == 0 { 6. } else { -4. } + s;
            let rad =
                v(angle.sin(), 0., angle.cos()) * (0.136 - 0.036 * u + 0.018 * (angle * 2.).sin());
            *p = (mid + rad, 0.018 + 0.006 * (angle + 0.44).cos());
        }
        strand(m, &braid, if near { 4 } else { 3 }, tendon(k));
    }
    for i in 0..5 {
        let q = i as f32 - 2.;
        let phase = d.t * 3.1 + q + s;
        let curl = 0.031 * phase.sin()
            + if arm {
                0.13 * d.wind - 0.082 * d.strike
            } else {
                0.
            };
        let root = c + X * q * 0.025;
        let knuckle = c + v(q * 0.067, -0.071, -0.067 + 0.026 * q * q);
        let end = if arm {
            c + v(q * 0.116, -0.337 + 0.011 * q * q, 0.017 + curl)
        } else {
            c + v(q * 0.104, -0.111, -0.254 + 0.025 * q * q)
        };
        let bend = knuckle.lerp(end, 0.49) + v(0.018 * q, -0.004, -0.064 - curl);
        let tip = end + v(-0.018 * q, -0.033, if arm { 0.062 } else { -0.048 });
        strand(
            m,
            &[
                (root, 0.041),
                (knuckle, 0.039),
                (bend, 0.026),
                (end, 0.014),
                (tip, 0.),
            ],
            if near { 5 } else { 3 },
            if arm { tendon(i) } else { ROOT },
        );
        if near {
            strand(
                m,
                &[
                    (root + Z * 0.018, 0.012),
                    (knuckle - X * 0.019 - Z * 0.018, 0.014),
                    (bend + X * 0.018, 0.012),
                    (end, 0.002),
                ],
                4,
                tendon(i + 2),
            );
            if !arm {
                taper(m, end, tip, 0.017, 0., GOLD);
            }
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let live = 1. - fall;
    let t = afterlife::time(p) + (p.id % 97) as f32 * 2.39996;
    let wind = ease(p.attack / 0.58) * (1. - ease((p.attack - 0.61) / 0.1)) * live;
    let strike = ease((p.attack - 0.606) / 0.098) * (1. - ease((p.attack - 0.73) / 0.25)) * live;
    let d = Motion {
        t,
        wind,
        strike,
        lod: if p.distance < 8. {
            0
        } else if p.distance < 21. {
            1
        } else {
            2
        },
    };
    let gait = p.speed.clamp(0., 1.) * live;
    let span = p.span.clamp(1.24, 4.1);
    let direction = p.travel.with_y(0.).normalize_or(-Z);
    let impact = crate::gait::compression(p.stride, span) * gait;
    let recoil = ease((p.attack - 0.684) / 0.097) * (1. - ease((p.attack - 0.781) / 0.219)) * live;
    let buckle = ease(fall / 0.62);
    let topple = ease((fall - 0.17) / 0.78);
    let bob = 0.023 * (t * 3.5).sin() * live
        - 0.057 * impact
        - 0.073 * p.motion.land * live
        - 0.62 * buckle;
    let hip = v(0.047 * p.stride.sin() * gait, 1.26 + bob, 0.125);
    let chest = v(
        0.051 * (t * 1.7).cos() * live - 0.029 * gait * p.stride.sin(),
        1.934 + bob + 0.13 * wind - 0.15 * strike,
        0.067 + 0.174 * wind - 0.23 * strike + 0.111 * recoil,
    );
    let skull = chest
        + v(
            0.012 * (t * 3.24).cos(),
            0.012 + 0.041 * wind,
            -0.767 + 0.092 * p.hurt * live - 0.068 * recoil,
        );
    m.push(p.pos, ry(-p.yaw), 1.);
    // Fold at the knees and pitch the crown forward on death.
    let translation = v(0., -0.081 * topple, -0.23 * topple);
    let pitch = rx(-0.89 * topple) * rz(0.34 * topple);
    m.push(translation, pitch, 1.);
    strand(
        m,
        &[
            (hip - Y * 0.124, 0.224),
            (hip, 0.326),
            (hip.lerp(chest, 0.45), 0.387),
            (chest, 0.56),
            (chest + Y * 0.34, 0.39),
            (chest + Y * 0.483, 0.143),
        ],
        8,
        FUR,
    );
    m.ball(chest, v(0.714, 0.529, 0.556), 12, 7, FUR);
    m.ball(chest - Z * 0.354, v(0.398, 0.392, 0.282), 10, 5, FUR);
    colony(m, &d, hip, chest - Y * 0.29, 0.363, 21, 1.6);
    // Rats climb over the shoulder ridge and spill down both sides.
    for j in 0..6 {
        let y = j as f32 * 0.172 - 0.394;
        let k = (1. - (y / 0.563).powi(2)).max(0.01).sqrt();
        let count = [16, 8, 1][d.lod];
        for i in 0..count {
            let angle = TAU * (i as f32 + 0.39 * j as f32) / count as f32;
            let (sn, cs) = angle.sin_cos();
            let phase = t * 3.4 + angle * 4.67 + j as f32;
            let at = chest + v(sn * 0.688 * k, y + 0.019 * phase.sin(), cs * 0.549 * k);
            let rot = ry(angle
                + (TAU * 0.5)
                + (j as f32 * 4.15 + angle * 6.1).cos() * 1.03
                + phase.sin() * 0.15)
                * rx(-0.31 + 0.25 * phase.cos() + y)
                * rz(phase.sin() * 1.21);
            rat(m, at, rot, 1.2 + 0.16 * (angle * 7.).cos(), phase, false);
        }
    }
    for s in [-1., 1.] {
        let step = p.stride + if s < 0. { TAU * 0.5 } else { 0. };
        // The colony walks flat-footed, with an overlap in support.
        let phase = (step / TAU).rem_euclid(1.);
        let swing = ((phase - 0.54) / 0.46).max(0.);
        let along = (0.27 - phase + ease(swing)) * span;
        let lift = (0.213 + 0.021 * span) * (TAU * 0.5 * swing).sin().powi(2);
        let travel = (step + 1.04).cos() * gait;
        let shoulder = chest + v(s * 0.56, 0.065, 0.013);
        let elbow = chest
            + v(
                s * (0.86 + 0.116 * wind),
                -0.542 + 0.193 * wind + 0.237 * strike,
                0.034 + 0.083 * travel - 0.48 * strike,
            );
        let wrist = v(
            s * (0.94 + 0.31 * wind - 0.56 * strike),
            0.458 + 0.072 * travel + 0.61 * wind + 0.74 * strike + 0.096 * recoil - 0.18 * buckle,
            -0.696 - 0.894 * strike - 0.069 * recoil,
        );
        limb(
            m,
            &d,
            shoulder,
            elbow,
            wrist - direction * (0.251 * travel),
            s,
            true,
        );
        let thigh = hip + X * 0.241 * s;
        let ankle =
            v(s * 0.427, 0.144, 0.086 + 0.237 * buckle) + (direction * along + Y * lift) * gait;
        let knee = thigh.lerp(ankle, 0.41)
            + v(
                s * (0.063 + 0.166 * buckle),
                0.077 - 0.207 * buckle,
                -0.33 - 0.153 * buckle,
            )
            - Z * lift * gait * 0.31;
        limb(m, &d, thigh, knee, ankle, s, false);
    }
    // The dorsal braid trails behind the heels in a knot of loose tails.
    for i in 0..[12, 7, 3][d.lod] {
        let id = i as f32;
        let mut path = [(Vec3::ZERO, 0.); 21];
        for (j, pt) in path.iter_mut().enumerate() {
            let u = j as f32 / 20.;
            let a = id * 2.4 + u * 12. * if i % 2 == 0 { 1. } else { -1. };
            let y = 2.42 * (1. - u / 0.71).max(0.);
            let spread = ((u - 0.69) / 0.31).max(0.);
            let at = v(
                0.134 * a.sin() + 0.039 * (a * 1.8).cos() + spread * 0.56 * (id * 4.).cos(),
                0.032 + y + 0.021 * spread.sin(),
                0.54 + 0.084 * a.cos()
                    + 0.44 * (1. - y / 2.42)
                    + spread * (0.79 + 0.28 * (id + t).sin()),
            );
            let anchor = (chest - v(0., 1.934, 0.067)) * (1. - ease(u / 0.71));
            let drag = -direction * (0.161 * gait * u * u);
            let whip = X * (0.067 * (t * 4.1 - u * 5. + id).sin() * u * live);
            // Drag across the floor as the upper back pitches down.
            let grounded =
                pitch.conjugate() * (at + drag + whip - translation - Z * (0.86 * topple));
            let point = (at + anchor + drag + whip).lerp(grounded, ease((u - 0.06) / 0.63));
            *pt = (point, 0.032 * (1. - spread));
        }
        if d.lod < 2 {
            strand(m, &path, if d.lod == 0 { 5 } else { 3 }, tendon(i));
        } else {
            strand(
                m,
                &[path[0], path[6], path[12], path[14], path[17], path[20]],
                3,
                tendon(i),
            );
        }
    }
    m.push(
        skull,
        ry(0.095 * (t * 2.).cos())
            * rx(0.21 * wind - 0.131 * strike + 0.164 * p.hurt * live + 0.135 * recoil)
            * rz(0.09 * (t * 1.77).sin()),
        1.,
    );
    mask(m, &d);
    m.pop();
    if p.attack > 0.655 && d.lod < 2 {
        for j in 0..12 {
            let id = j as f32;
            let u = (p.attack - 0.655 - id * 0.009) / 0.224;
            if !(0.0..1.).contains(&u) {
                continue;
            }
            let pos = skull
                + v(
                    0.158 * (id * 2.4).sin() * (1. + u * 3.),
                    0.27 * (u * (TAU * 0.5)).sin() - 0.24 - 1.48 * u * u,
                    -0.082 - 1.88 * u,
                );
            rat(
                m,
                pos,
                ry(0.43 * id.sin()) * rx(0.39 - 1.37 * u),
                0.99 * ease(u / 0.11) * (1. - ease((u - 0.8) * 5.)) * live,
                id + u * 9.,
                false,
            );
        }
    }
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        pt.pos[1] = pt.pos[1].max(p.pos.y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rat_king_budget_and_ground() {
        let mut m = Mesh::default();
        for (distance, budget) in [(3., 95000), (12., 52000), (31., 13000)] {
            for i in 0..=24 {
                let p = Pose {
                    kind: 34,
                    distance,
                    attack: i as f32 / 24.,
                    time: i as f32 * 0.31,
                    stride: i as f32 * 0.6,
                    speed: 1.,
                    ..Default::default()
                };
                m.clear(Vec3::ZERO, X, Y);
                draw(&mut m, &p);
                assert!(
                    m.vertices.len() < budget,
                    "{distance}: {}",
                    m.vertices.len()
                );
                assert!(
                    m.vertices
                        .iter()
                        .all(|pt| Vec3::from_array(pt.pos).is_finite()
                            && Vec3::from_array(pt.normal).is_finite())
                );
                assert!(m.vertices.iter().any(|pt| pt.pos[1] < 0.001));
            }
        }
    }
}
