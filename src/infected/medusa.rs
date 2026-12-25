//! MEDUSA. A dome of drowned figures above ten independently flexing arms.
use super::*;
use std::f32::consts::PI;
use std::sync::OnceLock;
const Y: Vec3 = Vec3::Y;

const Z: Vec3 = Vec3::Z;
const VEIN: Mat = Mat::flesh(0x785c64);
const INKED: Mat = Mat::skin(0x080d1b);
const PEARL: Mat = Mat::skin(0xaccdca);
const FLESH: Mat = Mat::flesh(0xc19988);
const EYE: Vec3 = v(0., 1.86, -0.84);
struct Drift {
    t: f32,
    attack: f32,
    trail: Vec3,
    pulse: f32,
    charge: f32,
    life: f32,
    lod: usize,
    width: f32,
    height: f32,
}
impl Drift {
    // The rim compresses before the tips feel the pulse.
    fn wave(&self, distance: f32) -> f32 {
        ease(1. - (self.attack - 0.70 - 0.097 * distance).abs() / 0.17) * self.life
    }
}

fn radial(a: f32) -> Vec3 {
    v(a.sin(), 0., -a.cos())
}

fn drowned(m: &mut Mesh) {
    for side in [-1., 1.] {
        let pos = v(0.045 * side, 0.025, -0.027);
        m.push(pos, ry(-side * 0.52) * rz(0.18 * side), 1.);
        m.ball(
            Vec3::ZERO,
            v(0.034, 0.022, 0.014),
            7,
            4,
            Mat::skin(0x372535),
        );
        m.ball(
            -Z * 0.01,
            v(0.021, 0.013, 0.01),
            7,
            4,
            Mat::eye(0xc0d1ce, 0.18),
        );
        m.pop();
    }
    type Sculpt = Vec<[(Vec3, Vec3, [u8; 4]); 3]>;
    static FACE: OnceLock<Sculpt> = OnceLock::new();
    let faces = FACE.get_or_init(|| {
        let bytes = include_bytes!("../../assets/medusa.bin");
        let word = |b: &[u8]| u16::from_le_bytes([b[0], b[1]]) as usize;
        bytes[2 + word(bytes) * 12..]
            .as_chunks::<6>()
            .0
            .iter()
            .map(|tri| {
                std::array::from_fn(|i| {
                    let b = &bytes[2 + word(&tri[i * 2..]) * 12..];
                    let val = |j| word(&b[j..]) as i16 as f32 / 30000.;
                    let n = |j: usize| b[j] as i8 as f32;
                    (
                        v(val(0), val(2), val(4)),
                        v(n(6), n(7), n(8)),
                        [b[9], b[10], b[11], 255],
                    )
                })
            })
            .collect()
    });
    for tri in faces {
        let start = m.vertices.len();
        m.tri(tri[0].0, tri[1].0, tri[2].0, FLESH);
        for (i, &(_, n, col)) in tri.iter().enumerate() {
            let normal = m.normal(n);
            let pt = &mut m.vertices[start + i];
            pt.normal = normal.to_array();
            pt.rgba = col;
        }
    }
}

fn hand(m: &mut Mesh, s: f32) {
    m.ball(Vec3::ZERO, v(0.055, 0.066, 0.044), 8, 5, FLESH);
    for i in 0..5 {
        let angle = [-0.96, -0.42, -0.08, 0.35, 0.8][i] * s;
        let axis = rz(angle) * Y;
        let knuckle = axis * 0.043;
        let mid = axis * (if i == 0 { 0.079 } else { 0.098 }) - Z * 0.019;
        let tip = axis * (0.157 - 0.013 * (i as f32 - 2.).abs()) - Z * 0.013;
        taper(m, knuckle, mid, 0.018, 0.014, FLESH);
        taper(m, mid, tip, 0.014, 0.011, FLESH);
        m.ball(tip, Vec3::splat(0.011), 5, 3, PEARL);
    }
}

fn bell(m: &mut Mesh, d: &Drift) {
    let n = [80, 48, 28][d.lod];
    let rows = [12, 8, 5][d.lod];
    let at = |a: f32, h: f32| {
        let r = (1. + 0.012 * (a * 11. + h * 3.).sin() + 0.011 * (a * 16. - d.t).cos()) * d.width;
        radial(a) * r * h.sin()
            + Y * (1.61 + d.height * h.cos() + 0.035 * (a * 12. + d.t).sin() * h.sin().powi(4))
    };
    for shell in 0..2 {
        let mut prev = [Vec3::ZERO; 81];
        for j in 0..=rows + shell {
            let h = 1.56 * (j.min(rows) as f32 / rows as f32);
            let mut row = [Vec3::ZERO; 81];
            for (i, p) in row[..=n].iter_mut().enumerate() {
                let a = TAU * i as f32 / n as f32;
                let normal = radial(a) * h.sin() + Y * h.cos();
                *p = at(a, h) + normal * if shell == 0 { -0.047 } else { 0.042 };
                if j > rows {
                    *p += radial(a) * 0.035 - Y * (0.046 + 0.145 * (a * 13. + d.t).cos().powi(6));
                }
            }
            if j > 0 {
                for i in 0..n {
                    let surface = if shell == 1 {
                        Mat::eye(0x91d8d6, 0.23 * d.life).alpha(if j >= rows { 0.46 } else { 0.21 })
                    } else {
                        Mat::flesh(if i % 8 == 0 { 0x496876 } else { 0x587986 })
                    };
                    m.quad(prev[i], prev[i + 1], row[i + 1], row[i], surface);
                    if j == rows && shell == 1 {
                        m.quad(
                            row[i],
                            row[i + 1],
                            row[i + 1] + Y * 0.014,
                            row[i] + Y * 0.014,
                            PEARL,
                        );
                        if i % 4 == 0 && d.lod < 2 {
                            let pt = row[i] - Y * (0.065 + 0.023 * (d.t + i as f32).cos());
                            taper(
                                m,
                                row[i],
                                pt,
                                0.032,
                                0.011,
                                Mat::eye(0x68e2df, 0.34 * d.life),
                            );
                            m.ball(
                                pt,
                                Vec3::splat(0.016),
                                6,
                                3,
                                Mat::eye(0x71ffff, d.life * (1. + d.charge)),
                            );
                            m.glow(pt, 0.106, 0x4bfffb, d.life * (0.45 + d.charge));
                        }
                    }
                    if shell == 1 && d.lod == 0 && i % 5 == 2 {
                        let q = row[i].lerp(row[i + 1], 0.10);
                        m.tri(prev[i], q, row[i], VEIN.alpha(0.58));
                        m.tri(
                            prev[i],
                            prev[i].lerp(prev[i + 1], 0.09),
                            q,
                            VEIN.alpha(0.58),
                        );
                        if j % 3 == 1 {
                            m.tri(q, row[i], prev[i + 1], VEIN.alpha(0.36));
                        }
                    }
                }
            }
            prev = row;
        }
        if shell == 0 && d.lod < 2 {
            for (i, (a, h)) in [
                (0., 0.53),
                (0.92, 0.99),
                (-0.91, 1.03),
                (1.34, 1.26),
                (-1.46, 1.25),
                (2.13, 0.89),
                (-2.17, 0.78),
                (2.86, 1.23),
                (-2.87, 1.16),
            ]
            .into_iter()
            .enumerate()
            {
                if d.lod == 1 && i > 2 {
                    break;
                }
                let phase = d.t * 1.72 + i as f32 * 3.7;
                m.push(
                    at(a, h) - (radial(a) * h.sin() + Y * h.cos()) * (0.029 + 0.012 * phase.sin()),
                    ry(-a) * rx((1.58 - h) * 0.76) * rz(0.21 * phase.cos()),
                    1.05 + 0.15 * phase.sin(),
                );
                drowned(m);
                m.pop();
            }
            for a in [-0.46f32, 0.46, 1.84, -1.84, PI] {
                let h = if a.abs() < 0.6 { 0.965 } else { 1.32 };
                m.push(
                    at(a, h),
                    ry(-a) * rx(1.65 - h) * rz(-0.26 * a.signum()),
                    1.04,
                );
                hand(m, a.signum());
                m.pop();
            }
        }
    }
    m.ball(
        Y * 1.646,
        v(0.89 * d.width, 0.156, 0.89 * d.width),
        n / 2,
        5,
        Mat::flesh(0x293443),
    );
}

fn iris(m: &mut Mesh, d: &Drift, gaze: Vec3) {
    let n = [68, 34, 16][d.lod];
    m.push(EYE, Quat::IDENTITY, 1.);
    m.ball(
        Vec3::ZERO,
        v(0.341, 0.202, 0.182),
        n / 2,
        [12, 8, 5][d.lod],
        Mat::flesh(0xb69d98),
    );
    let look = ry(-gaze.x.clamp(-0.32, 0.32)) * rx(gaze.y.clamp(-0.38, 0.28));
    m.push(-Z * 0.088, look, 1.);
    let pupil = 0.084 - 0.043 * d.charge + 0.039 * d.pulse;
    let mut prev = [Vec3::ZERO; 69];
    for (j, (radius, z)) in [
        (0., 0.16),
        (pupil, 0.156),
        (pupil + 0.011, 0.151),
        (0.143, 0.12),
        (0.175, 0.094),
        (0.191, 0.041),
    ]
    .into_iter()
    .enumerate()
    {
        let mut row = [Vec3::ZERO; 69];
        for (i, p) in row[..=n].iter_mut().enumerate() {
            let a = TAU * i as f32 / n as f32;
            let r = if j == 2 {
                radius + 0.009 * (a * 17.).sin()
            } else {
                radius
            };
            *p = v(r * a.cos(), r * a.sin(), -z);
        }
        if j > 0 {
            for i in 0..n {
                let color = match j {
                    1 => INKED,
                    2 => Mat::eye(0x48677d, 0.34 * d.life),
                    5 => Mat::skin(0x131b32),
                    _ => Mat::eye(
                        [0x477987, 0x648190, 0x819daa, 0x476a76, 0x62939e][(i * 7 + j) % 5],
                        d.life * (0.26 + 0.81 * d.charge + 2. * d.pulse),
                    ),
                };
                m.quad(prev[i], prev[i + 1], row[i + 1], row[i], color);
            }
        }
        prev = row;
    }
    for (x, y, z, r) in [
        (-0.071, 0.076, -0.15, 0.020),
        (-0.037, 0.089, -0.153, 0.008),
        (0.12, -0.053, -0.13, 0.007),
    ] {
        m.ball(
            v(x, y, z),
            Vec3::splat(r),
            6,
            3,
            Mat::eye(0xe8ffff, 2. * d.life),
        );
    }
    m.pop();
    for s in [-1., 1.] {
        let mut prev = [Vec3::ZERO; 5];
        for i in 0..=n / 2 {
            let u = i as f32 * 4. / n as f32 - 1.;
            let h = (1. - u.abs().powf(1.7)).max(0.);
            let mut row = [Vec3::ZERO; 5];
            let crease = 0.012 * (u * 42.).sin();
            for (k, p) in row.iter_mut().enumerate() {
                let (w, dy, z) = [
                    (0.415, 0., 0.164),
                    (0.42, 0.022, 0.18),
                    (0.45, 0.058, 0.145),
                    (0.49, 0.072, 0.032),
                    (0.55, 0.115, -0.141),
                ][k];
                *p = v(
                    u * w,
                    s * (h * (0.193 + dy) + crease * 0.24),
                    -0.014 - h * (z + crease),
                );
            }
            if i > 0 {
                for k in 0..4 {
                    let mat = [VEIN, FLESH, Mat::flesh(0xb49084), Mat::flesh(0x967980)][k];
                    m.quad(prev[k], prev[k + 1], row[k + 1], row[k], mat);
                }
            }
            prev = row;
        }
    }
    if d.charge + d.pulse > 0.01 {
        m.light(-Z * 0.32, 0x67dfff, 0.40 * d.charge + 1.5 * d.pulse, 2.);
        m.glow(-Z * 0.29, 0.62, 0x59eefa, 0.082 * d.charge + 0.32 * d.pulse);
    }
    m.pop();
}

fn arm(m: &mut Mesh, d: &Drift, i: usize) {
    let n = [26, 18, 10][d.lod];
    let sides = [8, 6, 4][d.lod];
    let a = TAU * (i as f32 + 0.5) / 10.;
    let out = radial(a);
    let side = out.cross(Y);
    let seed = i as f32 * 4.73;
    let phase = d.t * (1.7 + 0.3 * seed.sin()) + seed;
    let span = 1.35 + 0.19 * seed.cos();
    let path = |t: f32| {
        let wave = phase - t * 10.;
        let r =
            d.width * 0.67 + 0.27 * t + 0.13 * (t * PI).sin() * wave.sin() + 0.1 * wave.cos() * t;
        let curl = ease((t - 0.80) * 5.);
        let release = d.wave(t * (0.86 + 0.13 * seed.sin()));
        let settle = ease((1. - d.life - 0.24 * (1. - t)) / 0.73);
        out * (r
            + 0.12 * curl * (wave + 0.5).sin()
            + t * (0.3 * release - 0.19 * d.charge + 0.54 * settle))
            + side * (0.118 * wave.cos() * t.sqrt() + 0.12 * curl * (wave * 1.3).cos())
            + Y * (1.67 - span * t
                + 0.17 * curl
                + 0.08 * t * (wave * 0.62).sin()
                + 0.094 * release * curl)
            + Z * (d.charge * 0.18 - release * 0.36) * t
            + d.trail * t * t
    };
    let mut prev = [Vec3::ZERO; 8];
    let mut prev_norm = [Vec3::ZERO; 8];
    let mut axis = out;
    for j in 0..=n {
        let t = j as f32 / n as f32;
        let center = path(t);
        let direction = (path(t + 0.01) - path((t - 0.01).max(0.))).normalize_or(-Y);
        let tangent = direction.cross(axis).normalize_or(side);
        axis = tangent.cross(direction);
        let r = 0.102 * (1. - t).powf(0.77) + 0.003;
        let mut row = [Vec3::ZERO; 8];
        let mut normals = [Vec3::ZERO; 8];
        for k in 0..sides {
            let a = TAU * k as f32 / sides as f32;
            let normal = axis * a.cos() + tangent * a.sin();
            row[k] = center + normal * r;
            normals[k] = m.normal(normal);
        }
        if j > 0 {
            for k in 0..sides {
                let next = (k + 1) % sides;
                let start = m.vertices.len();
                let color = if k == 0 || k + 1 == sides {
                    Mat::flesh(0x94716b)
                } else {
                    Mat::flesh(0x745a5c)
                };
                m.quad(prev[k], prev[next], row[next], row[k], color);
                let [a, b, c, d] = [prev_norm[k], prev_norm[next], normals[next], normals[k]];
                for (p, n) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, d]) {
                    p.normal = n.to_array();
                }
            }
        }
        if j > 1
            && j < n
            && (d.lod == 0 && (j % 2 == 0 || j > 16)
                || d.lod == 1 && j % 2 == 0
                || d.lod == 2 && j % 3 == 0)
        {
            let normal = axis * 0.96 + tangent * (0.25 * (j as f32 * 2.4).sin());
            let pos = center + normal * r * 0.83;
            let w = r * 0.41;
            if d.lod == 0 {
                m.ball(pos, Vec3::splat(w), 6, 3, PEARL);
            } else {
                m.quad(
                    pos - tangent * w,
                    pos + direction * w,
                    pos + tangent * w,
                    pos - direction * w,
                    PEARL,
                );
            }
            if d.lod < 2 {
                let p = pos + normal * w * if d.lod == 0 { 1.01 } else { 0.12 };
                let w = w * 0.51;
                if d.lod == 0 {
                    let rim = |i: usize| {
                        let (s, c) = (TAU * i as f32 / 6.).sin_cos();
                        p + (tangent * c + direction * s - normal * 0.26) * w
                    };
                    for i in 0..6 {
                        m.tri(p, rim(i), rim(i + 1), INKED);
                    }
                } else {
                    m.quad(
                        p - tangent * w,
                        p + direction * w,
                        p + tangent * w,
                        p - direction * w,
                        INKED,
                    );
                }
            }
        }
        prev = row;
        prev_norm = normals;
    }
}

fn threads(m: &mut Mesh, d: &Drift) {
    let count = [107, 70, 25][d.lod];
    let n = [13, 9, 6][d.lod];
    for i in 0..count {
        let f = i as f32 * 2.39996;
        let start = radial(f) * (0.54 + 0.29 * (f * 6.34).sin()) * d.width + Y * 1.59;
        let mut last = start;
        let h = 1.11 + 0.37 * (f * 2.54).cos();
        for j in 1..=n {
            let u = j as f32 / n as f32;
            let p = d.t * 1.94 + f - u * 11.;
            let next = start
                + d.trail * (u * u * 1.28)
                + v(
                    u * 0.077 * p.sin(),
                    -h * u,
                    u * (0.08 * (p * 0.69).cos() + 0.16 * d.charge - 0.19 * d.wave(u)),
                );
            let width = v(0.005, 0., 0.004 * f.cos()) * (1. - u * 0.71);
            let color = if i % 12 == 0 {
                Mat::eye(0x79cdc5, d.life * (0.25 + d.charge))
            } else {
                Mat::skin(0x1b2932)
            };
            m.quad(
                last - width,
                last + width,
                next + width,
                next - width,
                color,
            );
            last = next;
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let trans = m.trans.len();
    let t = afterlife::time(p) + (p.id % 79) as f32 * 2.39996;
    let fall = ease(p.dead);
    let life = 1. - fall;
    let charge = ease(p.attack / 0.58) * (1. - ease((p.attack - 0.58) / 0.12)) * life;
    let pulse = ease(1. - (p.attack - 0.70).abs() / 0.17) * life;
    let stroke = t * 2.52 + 0.46 * (t * 2.52).sin();
    let beat = stroke.sin() * life;
    let drag = p.speed.clamp(0., 1.) * life;
    let d = Drift {
        t,
        attack: p.attack,
        trail: -p.travel.with_y(0.).normalize_or(-Z) * drag * 0.31
            - Y * (0.012 * p.vy).clamp(-0.09, 0.09) * life,
        pulse,
        charge,
        life,
        lod: if p.distance > 32. || fall > 0.96 {
            2
        } else if p.distance > 9. {
            1
        } else {
            0
        },
        width: 0.947 + (0.045 + 0.029 * drag) * beat - 0.06 * charge + 0.034 * pulse + 0.138 * fall,
        height: 0.792 - 0.033 * beat + 0.11 * charge - 0.074 * pulse,
    };
    let center = p.pos
        + Y * (0.061 * (stroke - 1.16).sin() * life + 0.085 * charge - 0.027 * pulse - 1.42 * fall);
    let rot = ry(-p.yaw)
        * rz(0.033 * beat + fall * 0.36)
        * rx(0.078 * p.hurt * life - 0.04 * pulse - 0.06 * d.trail.z);
    m.push(center, rot, 1.);
    let gaze = (rot.inverse() * (m.eye - center) - EYE).normalize_or(-Z);
    let target = if p.reach.length_squared() > 0.01 {
        let aim = (rot.inverse() * (p.reach + p.pos - center) - EYE).normalize_or(-Z);
        gaze.lerp(
            aim,
            ease(p.attack / 0.23) * (1. - ease((p.attack - 0.82) / 0.18)),
        )
    } else {
        gaze
    };
    threads(m, &d);
    for i in 0..10 {
        arm(m, &d, i);
    }
    bell(m, &d);
    iris(m, &d, (-Z).lerp(target, life));
    m.pop();
    for pt in m.vertices[start..].iter_mut().chain(&mut m.trans[trans..]) {
        let h = (pt.pos[1] - p.pos.y) * (1. - 0.45 * ease((fall - 0.34) / 0.66));
        pt.pos[1] = p.pos.y
            + if h < 0.024 {
                0.024 / (2. - h / 0.024)
            } else {
                h
            };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn medusa_bell_and_tendrils() {
        let mut m = Mesh::default();
        for (distance, budget) in [(3., 90000), (16., 45000), (40., 14000)] {
            for attack in [0., 0.56, 0.70, 1.] {
                m.clear(v(0., 1.62, -distance), Vec3::X, Y);
                draw(
                    &mut m,
                    &Pose {
                        kind: 32,
                        time: attack * 3.,
                        distance,
                        attack,
                        dead: if attack == 1. { 1. } else { 0. },
                        ..Default::default()
                    },
                );
                let n = m.vertices.len() + m.trans.len();
                assert!(n < budget, "distance {distance} has {n} vertices");
                assert!(!m.trans.is_empty());
                assert!(m.vertices.iter().chain(&m.trans).all(|p| p.pos[1] >= 0.
                    && Vec3::from_array(p.pos).is_finite()
                    && Vec3::from_array(p.normal).is_finite()));
                assert_eq!(!m.lights.is_empty(), attack > 0. && attack < 1.);
            }
        }
    }
}
