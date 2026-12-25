//! The Choir. Each larynx follows its own curved path from the same collar.
use super::*;
use std::f32::consts::PI;
use std::sync::OnceLock;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const LACE: Mat = Mat::cloth(0x514d61);
const VELVET: Mat = Mat::cloth(0x171522);
const PALE: Mat = Mat::flesh(0xc2b7b6);
const MANE: Mat = Mat::cloth(0x100e19);
const HEADS: [Vec3; 8] = [
    v(0., 3.06, -0.26),
    v(-0.72, 2.98, -0.41),
    v(-0.35, 2.72, -0.65),
    v(-1.02, 2.54, -0.36),
    v(-0.78, 2.05, -0.61),
    v(0.56, 2.94, -0.50),
    v(0.98, 2.59, -0.41),
    v(0.68, 2., -0.66),
];

struct Face {
    points: Vec<(Vec3, Vec3, [u8; 4])>,
    triangles: Vec<[usize; 3]>,
}

fn masks() -> [Face; 4] {
    let mut stream = include_bytes!("../../assets/choir.bin").as_slice();
    let mut read = |n| {
        let (bytes, tail) = stream.split_at(n);
        stream = tail;
        bytes
    };
    let index = |p: &[u8]| u16::from_le_bytes([p[0], p[1]]) as usize;
    std::array::from_fn(|_| {
        let count = index(read(2));
        let triangles = index(read(2));
        let points = (0..count)
            .map(|_| {
                let b = read(12);
                let pos = |i| index(&b[i..]) as i16 as f32 / 30000.;
                let n = |i: usize| b[i] as i8 as f32;
                (
                    v(pos(0), pos(2), pos(4)),
                    v(n(6), n(7), n(8)),
                    [b[9], b[10], b[11], 255],
                )
            })
            .collect();
        Face {
            points,
            triangles: (0..triangles)
                .map(|_| std::array::from_fn(|_| index(read(2))))
                .collect(),
        }
    })
}

#[derive(Clone, Copy)]
struct Motion {
    t: f32,
    lod: usize,
    wind: f32,
    pulse: f32,
    life: f32,
    glide: f32,
    trail: Vec3,
    attack: f32,
    gravity: Vec3,
}

// Two calls. The central voice hits first, then the outer throats
// answer it. Both pulses have settled before the next attack starts.
fn call(attack: f32, delay: f32) -> f32 {
    let note = |at: f32| ease(1. - (attack - at - delay).abs() / 0.094);
    note(0.70) + note(0.86)
}

fn mask(m: &mut Mesh, d: &Motion, solo: bool, phase: f32) {
    static FACES: OnceLock<[Face; 4]> = OnceLock::new();
    let mesh = &FACES.get_or_init(masks)[(!solo) as usize + 2 * usize::from(d.lod > 0)];
    let stretch = if solo {
        0.
    } else {
        0.08 * (phase * 2.).sin() * d.life - 0.38 * d.wind + 0.24 * d.pulse - 0.44 * (1. - d.life)
    };
    for tri in &mesh.triangles {
        let pts = tri.map(|i| mesh.points[i]);
        let [a, b, c] = pts.map(|(mut pt, _, _)| {
            pt.y += (pt.y + 0.041).min(0.) * stretch;
            pt
        });
        let start = m.vertices.len();
        m.tri(a, b, c, Mat::skin(0xffffff));
        for (i, (_, n, col)) in pts.into_iter().enumerate() {
            let normal = m.normal(n);
            let vert = &mut m.vertices[start + i];
            vert.normal = normal.to_array();
            vert.rgba = col;
        }
    }
    let shine = d.life * (if solo { 1.45 } else { 0.42 } + d.wind + d.pulse * 1.8);
    for s in [-1., 1.] {
        let pos = v(0.043 * s, 0.016, -0.092);
        let eye = Mat::eye(if solo { 0xffe5ab } else { 0xe2f6ff }, shine);
        m.push(pos, ry(-s * 0.43) * rz(s * 0.15), 1.);
        let lid = if solo { 0.007 } else { 0.015 };
        if d.lod == 2 {
            m.quad(
                v(-0.023, 0., -0.013),
                v(0., lid, -0.013),
                v(0.023, 0., -0.013),
                v(0., -lid, -0.013),
                eye,
            );
        } else {
            m.ball(
                Vec3::ZERO,
                v(0.032, if solo { 0.016 } else { 0.023 }, 0.012),
                8,
                4,
                Mat::skin(0x27192c),
            );
            m.ball(-Z * 0.008, v(0.021, lid, 0.012), 7, 4, eye);
            if d.lod == 0 {
                m.ball(
                    -Z * 0.019,
                    v(0.005, lid * 0.62, 0.003),
                    5,
                    3,
                    Mat::skin(0x170e19),
                );
                m.tri(
                    v(-0.031 * s, if solo { 0.037 } else { 0.024 }, -0.015),
                    v(-0.004 * s, 0.039, -0.014),
                    v(0.037 * s, 0.025, -0.009),
                    MANE,
                );
                m.tri(
                    v(-0.031 * s, if solo { 0.037 } else { 0.024 }, -0.015),
                    v(-0.006 * s, 0.034, -0.014),
                    v(-0.004 * s, 0.039, -0.014),
                    MANE,
                );
                m.tri(
                    v(0.006 * s, -0.012, -0.013),
                    v(0.012 * s, -0.013, -0.012),
                    v(0.029 * s, -0.091, 0.007),
                    Mat::skin(0x664052),
                );
            }
        }
        m.pop();
        if d.lod < 2 {
            m.tri(
                v(s * 0.006, -0.025, -0.129),
                v(s * 0.014, -0.020, -0.122),
                v(s * 0.019, -0.024, -0.114),
                MANE,
            );
        }
    }
}

// Locks share the skull's tilt at their roots. Gravity takes over below the ears,
// including on the inverted head.
fn hair(m: &mut Mesh, d: &Motion, phase: f32, rot: Quat, upside: bool) {
    let lod = d.lod;
    let count = [38, 18, 8][lod];
    let steps = [10, 7, 4][lod];
    for i in 0..count {
        let f = i as f32 / (count - 1) as f32;
        let a = 0.72 + f * (TAU - 1.44);

        let (s, c) = a.sin_cos();
        let noise = (i as f32 * 15.31).cos();
        let length = 0.51 + 0.21 * noise + 0.075 * (f * TAU).sin();
        let col = [0x11101e, 0x211c2e, 0x0a0a12, 0x151321, 0x393647][i % 5];
        let mut last = None;
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let angle = 1.59 * (3.7 * t).min(1.);
            let h = (t - 0.27).max(0.) / 0.73;
            let mut pt = v(
                0.131 * s * angle.sin(),
                0.154 * angle.cos(),
                0.009 - 0.171 * c * angle.sin(),
            );
            if upside {
                pt.y -= 0.12 * h;
            }
            let drag = v(
                h * 0.046 * (phase - 4. * h).sin()
                    + (0.002 + 0.014 * h) * (9. * t + noise * 7.).sin(),
                0.,
                0.13 * h * d.pulse + (0.004 + 0.019 * h) * (11. * t + phase + noise).sin(),
            );
            pt += rot.inverse() * (drag + d.gravity * (length * h) + d.trail * h * h * 0.13);
            let width =
                (0.51 / count as f32) * (0.88 + 0.23 * noise) * (1. - ease(h * 1.25)) + 0.0013;
            let side = v(c, 0., s) * width;
            if let Some((p, q)) = last {
                m.quad(p, q, pt + side, pt - side, Mat::cloth(col));
            }
            last = Some((pt - side, pt + side));
        }
    }
}

fn voice(m: &mut Mesh, d: &Motion, i: usize, mut end: Vec3) {
    let solo = i == 0;
    let phase = d.t * (1.31 + i as f32 * 0.113) + i as f32 * 2.4;
    let left = end.x;
    let delay = left.abs() * 0.032 + if i == 7 { 0.016 } else { 0. };
    let d = &Motion {
        pulse: call(d.attack, delay) * d.life,
        ..*d
    };
    let low = HEADS[i].y < 2.3;
    let strength = if solo { 0.3 } else { 1. };
    end += strength
        * (v(
            0.048 * phase.cos(),
            0.065 * (phase * 1.23).sin(),
            0.068 * phase.sin(),
        ) * d.life
            + v(-left * 0.095, 0.041, 0.071) * d.wind
            + v(0.063 * left, -0.03, -0.145) * d.pulse);
    let slack = ease((1. - d.life - delay * 3.) / 0.79);
    end += v(0.073 * left, -0.41, 0.22 + 0.18 * phase.sin()) * slack;
    let roll = [0., 0.34, 0.16, 0.24, 0.23, -0.19, -0.31, PI - 0.06][i];
    let rot = ry(-left * 0.22 + 0.12 * phase.sin() * strength)
        * rx(-0.14 + 0.14 * (phase * 0.81).cos() * strength + 0.17 * d.wind - 0.15 * d.pulse)
        * rz(roll
            + 0.13 * (phase * 0.89).cos() * strength
            + left * (0.36 * slack - 0.094 * d.pulse));
    let base = v(left * 0.039, 2.32, (i as f32 * 3.7).sin() * 0.044);
    let tip = end + rot * v(0., -0.019, 0.068);
    let control1 = base + v(left * 0.20, if low { 0.45 } else { 0.39 }, -0.044);
    let control2 = tip
        + v(
            -0.24 * left,
            if low {
                0.43
            } else if HEADS[i].y > 2.78 {
                -0.54
            } else {
                -0.14
            },
            0.29,
        );
    let n = [18, 12, 7][d.lod];
    let sides = [9, 7, 5][d.lod];
    let mut last = [Vec3::ZERO; 9];
    let mut last_n = [Vec3::ZERO; 9];
    let mut radial = Z;
    for j in 0..=n {
        let t = j as f32 / n as f32;
        let a = base.lerp(control1, t).lerp(control1.lerp(control2, t), t);
        let b = control1.lerp(control2, t).lerp(control2.lerp(tip, t), t);
        let mid = a.lerp(b, t)
            + v(
                0.019 * phase.sin(),
                0.051 * (t * 8. + phase).sin(),
                0.057 * (t * 7. - phase).sin(),
            ) * (t * PI).sin()
                * d.life;
        let axis = (b - a).normalize_or(Y);
        let up = axis.cross(radial).normalize_or(X);
        radial = up.cross(axis);
        let radius = 0.034
            + 0.013 * (2. * t - 1.).powi(4)
            + 0.003 * (t * 17. + phase).cos()
            + 0.011 * d.wind
            + 0.017 * call(d.attack, delay + (t - 1.) * 0.061) * d.life;
        let mut ring = [Vec3::ZERO; 9];
        let mut normals = [Vec3::ZERO; 9];
        for (k, pt) in ring[..sides].iter_mut().enumerate() {
            let (s, c) = (TAU * k as f32 / sides as f32).sin_cos();
            let surface = up * s + radial * c;
            *pt = mid + radius * surface;
            normals[k] = m.normal(surface);
        }
        if j > 0 {
            for k in 0..sides {
                let next = (k + 1) % sides;
                let mat = match k {
                    0 => Mat::flesh(0x927d88),
                    3 => Mat::flesh(0xa89fa1),
                    _ => PALE,
                };
                let start = m.vertices.len();
                m.quad(last[k], last[next], ring[next], ring[k], mat);
                let [a, b, c, d] = [last_n[k], last_n[next], normals[next], normals[k]];
                for (pt, normal) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, d]) {
                    pt.normal = normal.to_array();
                }
            }
        }
        last = ring;
        last_n = normals;
    }
    m.push(end, rot, if solo { 1.08 } else { 1. });
    mask(m, d, solo, phase);
    hair(m, d, phase, rot, i == 7);
    m.pop();
}

// Each flounce grows from the waist, with a scalloped train and raised front.
fn gown(m: &mut Mesh, d: &Motion) {
    let n = [100, 54, 26][d.lod];
    let rows = [8, 5, 4][d.lod];
    for layer in 0..[4, 3, 2][d.lod] {
        let l = layer as f32;
        let mut prev = [Vec3::ZERO; 101];
        for j in 0..=rows {
            let t = j as f32 / rows as f32;
            let mut row = [Vec3::ZERO; 101];
            for (i, pt) in row[..=n].iter_mut().enumerate() {
                let a = TAU * i as f32 / n as f32;
                let (s, c) = a.sin_cos();
                let pleat = (a * 17. + l + 0.7 * (a * 3. + d.t).sin()).sin();
                let lace = (a * 7. + l).cos().abs();
                let front = c.max(0.).powi(8);
                let drop =
                    1.94 - 0.36 * l - front * (0.62 - 0.13 * l) - 0.113 * lace - 0.064 * pleat;
                let h = t * drop;
                let r = 0.099
                    + 0.135 * h
                    + 0.111 * (h * 4.).min(1.)
                    + 0.18 * (h / 2.).powi(7)
                    + t * (0.043 * pleat + 0.040 * l);
                let train = h * h * 0.17;
                let lag = d.trail * h * h * 0.052;
                *pt = v(
                    s * r + 0.042 * h * (d.t - h * 2.).sin() + lag.x,
                    1.99 - h,
                    -c * r * 0.84 + train * (1. - c) * 0.81 + lag.z,
                );
            }
            if j > 0 {
                for i in 0..n {
                    let col = [0x12101e, 0x161525, 0x1e1d2e, 0x242132][layer];
                    let mat = if i % 5 == 1 { VELVET } else { Mat::cloth(col) };
                    m.quad(prev[i], prev[i + 1], row[i + 1], row[i], mat);
                    if j == rows && d.lod < 2 {
                        let (a, b) = (row[i], row[i + 1]);
                        let peak = (a + b) * 0.5 - Y * (0.038 + 0.015 * (i as f32).cos());
                        let side = |p: Vec3| {
                            p.lerp(peak, 0.12)
                                + Y * 0.018
                                + v(p.x, 0., p.z - 0.14 * (1.99 - p.y).powi(2)) * 0.036
                        };
                        m.quad(a, b, side(b), side(a), LACE);
                        m.tri(a, b, peak, VELVET);
                        if d.lod == 0 {
                            for p in [a, b] {
                                let u = (p - peak).cross(Z).normalize_or(X) * 0.004;
                                m.tri(p - u, p + u, peak, LACE);
                            }
                        }
                        if d.lod == 0 {
                            let end = peak - Y * (0.064 + 0.062 * (i as f32 * 45.).cos());
                            m.tri(peak - X * 0.004, peak + X * 0.004, end, LACE);
                        }
                    }
                }
            }
            prev = row;
        }
    }
    loft(
        m,
        &[
            (1.87, 0.16, 0.13, 0.),
            (1.98, 0.094, 0.075, 0.),
            (2.07, 0.107, 0.089, 0.),
            (2.19, 0.152, 0.128, -0.025),
            (2.29, 0.168, 0.109, 0.),
            (2.33, 0.107, 0.087, 0.),
            (2.39, 0.135, 0.11, 0.),
        ],
        VELVET,
    );
    if d.lod < 2 {
        // Frilled high collar gathers the throats into one opening.
        for i in 0..36 {
            let edge = |k: usize| {
                let (x, z) = (TAU * k as f32 / 36.).sin_cos();
                let r = if k.is_multiple_of(2) { 0.163 } else { 0.132 };
                (
                    v(x * 0.109, 2.32, -z * 0.091),
                    v(x * r, 2.264 + r, -z * r * 0.89),
                )
            };
            let (a, b) = edge(i);
            let (c, d) = edge(i + 1);
            m.quad(a, c, d, b, if i % 2 == 0 { LACE } else { VELVET });
            m.tri(b, d, (b + d) * 0.5 + Y * 0.017, VELVET);
        }
        for i in 0..14 {
            let h = i as f32 / 13.;
            let pt = v(
                0.,
                1.94 + h * 0.39,
                -0.093 - 0.069 * (PI * h.powf(1.55)).sin().powi(2),
            );
            m.ball(pt, Vec3::splat(0.008), 5, 3, Mat::metal(0xb29775));
            if i < 13 {
                for s in [-1., 1.] {
                    let tip = pt + v(s * (0.065 + 0.036 * h), 0.035, 0.016);
                    m.tri(pt - Y * 0.011, pt + Y * 0.011, tip, LACE);
                }
            }
        }
    }
}

fn limbs(m: &mut Mesh, d: &Motion, s: f32) {
    let steps = [10, 6, 4][d.lod];
    let ankle = v(0.046 * s, 0.164, 0.023 + 0.046 * s * d.glide * d.t.sin());
    m.tube(v(s * 0.066, 0.84, 0.), ankle, 0.053, 0.026, steps, PALE);
    taper(m, ankle, v(0.018 * s, 0.005, -0.023), 0.031, 0.004, PALE);
    let shoulder = v(s * 0.163, 2.25, 0.);
    let elbow = v(s * 0.22, 1.88, -0.014);
    let cuff = v(s * 0.313, 1.53, -0.126);
    let wrist = v(s * 0.371, 1.25, -0.214);
    let answer = call(d.attack, 0.027 + s * 0.011) * d.life;
    let lift = 0.22 * d.wind + 0.54 * d.pulse + 0.28 * answer;
    m.push(
        shoulder,
        rz(s * (lift * 0.45 + 0.041 * (d.t + s).sin())) * rx(lift + 0.14 * s * d.glide * d.t.sin()),
        1.,
    );
    m.push(-shoulder, Quat::IDENTITY, 1.);
    m.ball(shoulder, v(0.076, 0.095, 0.083), steps, 5, LACE);
    m.tube(shoulder, elbow, 0.057, 0.036, steps, VELVET);
    m.push(
        elbow,
        rx(0.42 * (answer - d.pulse) + 0.31 * d.wind) * ry(0.21 * s * answer),
        1.,
    );
    m.push(-elbow, Quat::IDENTITY, 1.);
    m.tube(elbow, cuff, 0.041, 0.088, steps, VELVET);
    if d.lod < 2 {
        for j in 1..=5 {
            let t = j as f32 * 0.2;
            m.tube(
                elbow.lerp(cuff, t - 0.16),
                elbow.lerp(cuff, t),
                0.034 + 0.045 * t,
                0.056 + 0.044 * t,
                steps,
                LACE,
            );
        }
    }
    m.tube(cuff + Y * 0.021, wrist, 0.036, 0.018, steps, PALE);
    let palm = wrist + v(0.012 * s, -0.104, -0.034);
    m.tube(wrist, palm, 0.021, 0.041, steps, PALE);
    for i in 0..5 {
        let thumb = i == 0;
        let u = i as f32 - 2.;
        let a = palm + v(u * 0.014 * s, if thumb { 0.055 } else { 0. }, -0.013 * u);
        let b = a + v(s * (u * 0.012 - 0.004), -0.106 + 0.011 * u.abs(), -0.021);
        let c = b + rx(0.78 * d.wind - 0.59 * answer) * v(-s * 0.036, -0.063, 0.017);
        let nail = c + v(-s * 0.038, -0.021, 0.034);
        taper(m, a, b, 0.013, 0.009, PALE);
        taper(m, b, c, 0.010, 0.007, PALE);
        taper(m, c, nail, 0.008, 0., Mat::skin(0xb49984));
    }
    m.pop();
    m.pop();
    m.pop();
    m.pop();
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let mut d = Motion {
        t: afterlife::time(p) + (p.id % 117) as f32 * 2.39,
        lod: if p.distance > 32. || fall > 0.96 {
            2
        } else if p.distance > 9. {
            1
        } else {
            0
        },
        wind: ease(p.attack / 0.56) * (1. - ease((p.attack - 0.56) / 0.14)) * life,
        pulse: call(p.attack, 0.) * life,
        attack: p.attack,
        trail: -p.travel.with_y(0.).normalize_or(-Z) * p.speed.min(1.) * life,
        gravity: -Y,
        life,
        glide: p.speed.min(1.) * life,
    };
    let sway = 0.034 * (d.t * 1.83).sin() * life;
    let root = v(
        0.016 * sway,
        1.89 * life + 0.17 * fall + sway + 0.06 * d.glide,
        0.42 * fall,
    );
    let rot = ry(-p.yaw) * rx(fall * PI * 0.5 + p.hurt * 0.16 * life) * rz(0.79 * sway);
    d.gravity = rot.conjugate() * -Y;
    m.push(p.pos + ry(-p.yaw) * root, rot, 1.);
    m.push(-Y * 1.89, Quat::IDENTITY, 1.);
    gown(m, &d);
    for s in [-1., 1.] {
        limbs(m, &d, s);
    }
    for (i, pt) in HEADS.into_iter().enumerate() {
        voice(m, &d, i, pt);
    }
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        let h = pt.pos[1] - p.pos.y;
        if h < 0.035 {
            pt.pos[1] = p.pos.y + 0.035 / (2. - h / 0.035);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chorus_lod_and_fall() {
        let mut m = Mesh::default();
        for (distance, budget) in [(3., 90000), (15., 45000), (45., 14000)] {
            for attack in [0., 0.53, 0.70, 0.86, 1.] {
                m.clear(v(0., 1.6, -distance), X, Y);
                draw(
                    &mut m,
                    &Pose {
                        kind: 30,
                        time: attack * 3.,
                        attack,
                        dead: if attack == 1. { 1. } else { 0. },
                        distance,
                        ..Default::default()
                    },
                );
                let n = m.vertices.len();
                assert!(
                    (1..budget).contains(&n),
                    "distance {distance} produced {n} vertices"
                );
                assert!(m.vertices.iter().all(|pt| pt.pos[1] >= 0.
                    && Vec3::from_array(pt.pos).is_finite()
                    && Vec3::from_array(pt.normal).is_finite()));
                if attack == 1. {
                    assert!(m.vertices.iter().all(|pt| pt.data[0] == 0.));
                }
            }
        }
    }
}
