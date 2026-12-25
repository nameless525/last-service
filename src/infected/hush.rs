//! Hush. A second, smaller right arm holds one nail to the sealed face.
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const SK: Mat = Mat::flesh(0xad8980);
const FOLD: Mat = Mat::flesh(0x795456);
const LIP: Mat = Mat::flesh(0x9c474b);
const NAIL: Mat = Mat::skin(0x29202b);
const VOID: Mat = Mat::skin(0x170914);
struct Motion {
    t: f32,
    life: f32,
    open: f32,
    fold: f32,
    listen: f32,
    recoil: f32,
    near: bool,
    far: bool,
}
// Uncapped rings transported along a limb. The subtle longitudinal
// ridges carry through each turn of the wrist, knee and knuckles.
fn limb(m: &mut Mesh, path: &[(Vec3, f32)], n: usize, mat: Mat) {
    let mut x = (path[1].0 - path[0].0)
        .normalize_or(Y)
        .any_orthogonal_vector();
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 12];
    for (j, &(at, r)) in path.iter().enumerate() {
        let (b, rb) = path[(j + 1).min(path.len() - 1)];
        let (a, ra) = path[j.saturating_sub(1)];
        let axis = (b - a).normalize_or(Y);
        let y = axis.cross(x).normalize_or(axis.any_orthogonal_vector());
        x = y.cross(axis);
        let mut row = prev;
        for (i, pt) in row[..n].iter_mut().enumerate() {
            let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
            let rad = x * s + y * c;
            *pt = (
                at + rad * r * (if i % 2 == 0 { 1.04 } else { 0.97 }),
                m.normal(rad + axis * ((ra - rb) / a.distance(b).max(0.001))),
            );
        }
        if j > 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let (a, na) = prev[i];
                let (b, nb) = prev[k];
                let (c, nc) = row[k];
                let (d, nd) = row[i];
                let start = m.vertices.len();
                if r == 0. {
                    m.tri(a, c, b, mat);
                } else {
                    m.quad(a, d, c, b, mat);
                }
                let normals = if r == 0. {
                    [na, nc, nb, na, nc, nb]
                } else {
                    [na, nd, nc, na, nc, nb]
                };
                for (p, n) in m.vertices[start..].iter_mut().zip(normals) {
                    p.normal = n.to_array();
                }
            }
        }
        prev = row;
    }
}

fn pinna(m: &mut Mesh, side: f32, level: usize) {
    // Blender vertex normals and skin shading from tools/hush.py.
    type Point = (Vec3, Vec3, [u8; 4]);
    static LEVELS: std::sync::OnceLock<[Vec<[Point; 3]>; 4]> = std::sync::OnceLock::new();
    let levels = LEVELS.get_or_init(|| {
        let bytes = include_bytes!("../../assets/hush.bin");
        let mut data = bytes.iter().copied();
        let mut byte = || data.next().unwrap();
        let mut word = || u16::from_le_bytes([byte(), byte()]);
        std::array::from_fn(|_| {
            let n = word();
            let count = word();
            let points: Vec<_> = (0..n)
                .map(|_| {
                    let pos =
                        Vec3::from_array(std::array::from_fn(|_| word() as i16 as f32 / 30000.));
                    let [a, b] = word().to_le_bytes();
                    let [c, r] = word().to_le_bytes();
                    let [g, h] = word().to_le_bytes();
                    (
                        pos,
                        v(a as i8 as f32, b as i8 as f32, c as i8 as f32),
                        [r, g, h, 255],
                    )
                })
                .collect();
            (0..count)
                .map(|_| std::array::from_fn(|_| points[word() as usize]))
                .collect()
        })
    });
    for tri in &levels[level] {
        let i = m.vertices.len();
        let mirror = v(side, 1., 1.);
        let [a, b, c] = tri.map(|x| x.0 * mirror);
        let normals = tri.map(|x| m.normal(x.1 * mirror).to_array());
        m.tri(a, b, c, SK);
        for ((pt, n), (a, _, rgba)) in m.vertices[i..].iter_mut().zip(normals).zip(tri) {
            pt.normal = n;
            pt.rgba = *rgba;
            pt.data[2] = a.x * 2.7 + a.z * 1.7 - 1.65;
            pt.data[3] = a.y * 2.7;
        }
    }
}

fn ears(m: &mut Mesh, d: &Motion, s: f32) {
    let twitch = (d.t * 3.8 + s).sin() * d.life + 0.74 * s * d.listen;
    let fold =
        d.fold * 0.54 - 0.24 * d.open + 0.045 * twitch + 0.18 * d.recoil + 0.61 * (1. - d.life);
    m.push(
        v(s * 0.334, 0.012, 0.009),
        ry(-s * fold) * rz(s * (0.025 * twitch - 0.22 * d.fold + 0.124 * d.open)),
        1.,
    );
    pinna(
        m,
        s,
        if d.far {
            1
        } else if d.near {
            0
        } else {
            1
        },
    );
    let at = |x, y, z| v(x * s, y, z);
    m.ball(Z * 0.131, v(0.042, 0.044, 0.049), 8, 4, VOID);
    m.ball(at(-0.128, 0., 0.07), v(0.124, 0.184, 0.133), 8, 4, FOLD);
    // The nested whorls are rooted at different depths in the concha.
    let lobes = [
        (0.076, 0.251, -0.065, 0.159, 0.24),
        (0.209, 0.442, -0.009, 0.251, 0.55),
        (0.458, 0.102, 0.014, 0.235, -0.26),
        (0.294, -0.057, -0.017, 0.182, -0.44),
        (0.201, -0.154, -0.031, 0.108, -0.84),
        (0.092, -0.237, -0.081, 0.159, -0.56),
        (0.112, -0.087, -0.037, 0.093, 0.17),
        (0.012, -0.115, -0.049, 0.077, 1.42),
        (0.338, 0.221, 0.05, 0.122, 0.68),
    ];
    for (i, (x, y, z, size, roll)) in lobes.into_iter().enumerate() {
        if d.far && i > 3 {
            break;
        }
        m.push(
            at(x, y, z - 0.051),
            rz(s * (roll + twitch * 0.059)) * ry(-s * 0.23),
            size,
        );
        pinna(
            m,
            s,
            if d.near && size > 0.13 {
                1
            } else if d.near {
                2
            } else {
                3
            },
        );
        m.pop();
    }
    if !d.far {
        let helix: [_; 16] = std::array::from_fn(|i| {
            let u = i as f32 / 15.;
            let (x, y) = (u * 4.84 - 0.39).sin_cos();
            (
                at(
                    0.026 + x * 0.133,
                    0.038 + y * 0.143 - 0.094 * u,
                    -0.054 + 0.139 * (u * 2. - 1.).powi(2),
                ),
                0.012 + 0.022 * (u * TAU * 0.5).sin(),
            )
        });
        limb(m, &helix, 7, SK);
        let top = [
            (at(0.125, 0.252, 0.092), 0.026),
            (at(0.311, 0.302, 0.02), 0.039),
            (at(0.52, 0.297, 0.01), 0.027),
            (at(0.611, 0.233, 0.085), 0.),
        ];
        limb(m, &top, 6, SK);
        for i in 0..54 {
            let f = i as f32;
            let (x, y) = (f * 2.4).sin_cos();
            let root = at(0.35 + x * 0.363, 0.183 + y * 0.364, 0.037);
            let dir = at(x * 0.203, y * 0.245, -0.036);
            let drift = at(x * 0.034, -0.103 * (1. + (f * 9.41).sin()), 0.024 * twitch);
            let mut pos = root;
            let mut w = X * 0.0014;
            for j in 1..=6 {
                let u = j as f32 / 6.;
                let next = root + dir * (2. * u - u * u) + drift * u * u;
                let width = w * 0.81;
                m.quad(pos - w, pos + w, next + width, next - width, FOLD);
                pos = next;
                w = width;
            }
        }
    }
    m.pop();
}

fn face(m: &mut Mesh, d: &Motion) {
    let n = if d.far { 7 } else { 22 };
    // One uninterrupted surface from the brow to the chin. The tiny nose
    // rises out of it, leaving no orbital socket for an eye.
    let axes = [m.normal(X), m.normal(Y), m.normal(Z)];
    let start = m.vertices.len();
    m.ball(
        v(0., 0.017, 0.002),
        v(0.211, 0.269, 0.206),
        n * 2,
        n,
        Mat::skin(0xd4ada1),
    );
    for pt in &mut m.vertices[start..] {
        let world = Vec3::from_array(pt.normal);
        let normal = Vec3::from_array(axes.map(|axis| axis.dot(world)));
        let ray = normal * v(0.211, 0.269, 0.206);
        let unit = ray.normalize_or_zero();
        let low = (-unit.y).max(0.);
        let nose =
            (-(unit.x * 5.).powi(2) - ((unit.y + 0.329) * 9.).powi(2)).exp() * (-unit.z).max(0.);
        let depth = 0.033 * nose + 0.029 * low;
        let point = Vec3::from_array(pt.pos) - axes[0] * (0.047 * unit.x * low) - axes[2] * depth;
        pt.pos = point.to_array();
        pt.normal =
            (world + axes[0] * (unit.x * 6. * nose) + axes[1] * ((unit.y + 0.329) * 12. * nose))
                .normalize_or(world)
                .to_array();
    }
    for s in [-1., 1.] {
        m.ball(
            v(0.022 * s, -0.084, -0.212),
            v(0.012, 0.006, 0.009),
            6,
            3,
            FOLD,
        );
    }
    let gap = 0.019 + 0.042 * d.open;
    m.ball(
        v(0., -0.146, -0.173),
        v(0.09, gap + 0.012, 0.027),
        n,
        5,
        VOID,
    );
    for s in [-1., 1.] {
        let lip: [_; 15] = std::array::from_fn(|i| {
            let x = i as f32 / 7. - 1.;
            let u = 1. - x * x;
            let cupid = if s > 0. {
                0.012 * (x.abs() * 4.).sin()
            } else {
                0.
            };
            (
                v(
                    0.094 * x,
                    -0.145 + s * u * (gap + 0.008) + cupid,
                    -0.162 - 0.044 * u,
                ),
                0.005 + 0.014 * u,
            )
        });
        limb(m, &lip, if d.far { 3 } else { 8 }, LIP);
        for i in 1..4 {
            let x = i as f32 * 0.014 * s;
            let base = v(x, -0.146 + gap * 0.78, -0.194 + x * x * 2.);
            taper(m, base, base - Y * 0.017, 0.009, 0., c(0xe8d2b6));
        }
        ears(m, d, s);
    }
}

fn growth(m: &mut Mesh, d: &Motion, at: Vec3, s: f32, size: f32, tilt: f32) {
    if d.far {
        return;
    }
    m.push(at, ry(-s * tilt) * rz(0.29 * s), size);
    pinna(m, s, if d.near && size > 0.105 { 2 } else { 3 });
    m.pop();
}

fn shush(m: &mut Mesh, d: &Motion, head: Vec3, facing: Quat) {
    let root = v(0.171, 0.279 + d.life * 0.526, -0.082);
    let elbow = v(
        0.596 + 0.053 * d.listen,
        0.062 + d.life * 0.189 + 0.069 * d.open,
        -0.434,
    );
    // Keep the nail on the seal during the listening tilt. As the
    // shoulders fail the hand slides down, still joined to the wrist.
    let rest = v(0.152, -0.546, -0.224);
    let slip = ease((1. - d.life - 0.15) / 0.66);
    let wrist = head + facing * rest + v(0.28, 0.324, 0.096) * slip;
    let n = if d.far { 4 } else { 8 };
    limb(
        m,
        &[
            (root, 0.088),
            (elbow, 0.057),
            (elbow.lerp(wrist, 0.27), 0.069),
            (wrist, 0.035),
        ],
        n,
        SK,
    );
    m.ball(elbow, Vec3::splat(0.073), n, 4, SK);
    for i in 0..3 {
        growth(
            m,
            d,
            elbow + v(0.036, 0.082 * i as f32, -0.046),
            1.,
            0.084,
            0.61,
        );
    }
    let palm = wrist + facing * v(-0.091, 0.088, -0.025);
    m.oval(
        wrist.lerp(palm, 0.72),
        v(0.057, 0.107, 0.039),
        rz(0.69),
        n,
        5,
        SK,
    );
    let tip = (head + facing * v(0., -0.157, -0.229)).lerp(palm + v(-0.2, 0.007, -0.119), slip);
    let knuckle = palm + v(0.006, 0.052, -0.014);
    let mid = knuckle.lerp(tip, 0.51) + X * 0.013;
    limb(
        m,
        &[(palm, 0.031), (knuckle, 0.021), (mid, 0.019), (tip, 0.014)],
        n,
        SK,
    );
    m.tube(
        tip - Z * 0.006,
        tip + facing * v(-0.009, 0.046, 0.007),
        0.015,
        0.,
        n,
        NAIL,
    );
    for j in 0..3 {
        let a = palm + v(0.027, 0.03 - j as f32 * 0.043, -0.026);
        let b = a + v(-0.127 + j as f32 * 0.008, 0.032, -0.013);
        let c = b + v(-0.045, -0.041, 0.019);
        limb(m, &[(a, 0.023), (b, 0.018), (c, 0.015)], n, SK);
        taper(m, c, c + v(-0.006, -0.043, 0.017), 0.014, 0., NAIL);
    }
}

fn crawl(m: &mut Mesh, d: &Motion, p: &Pose, s: f32, bob: f32) {
    let speed = p.speed.clamp(0., 1.) * d.life;
    let n = if d.far { 3 } else { 8 };
    for rear in [false, true] {
        let u = (p.stride / TAU + s * 0.25 + if rear { 0.43 } else { 0. }).rem_euclid(1.);
        let span = p.span.clamp(1.24, 4.1);
        let stance = 0.55f32.min(1.305 / span);
        let swing = ((u - stance) / (1. - stance)).max(0.);
        let lift = (swing * TAU * 0.5).sin().powi(2) * speed;
        let travel = p.travel.with_y(0.).normalize_or(-Z)
            * ((0.5 * stance - u + ease(swing)) * span * speed);
        let wrist = if rear {
            v(s * 0.268, 0.091, 0.75)
        } else {
            v(s * 0.824, 0.142, -0.644 + s * 0.098)
        } + travel
            + Y * lift * 0.212;
        let root = if rear {
            v(s * 0.138, 0.274 - 0.55 * bob, 0.654)
        } else {
            v(s * 0.21, 0.986 - 0.68 * (1. - d.life), -0.156)
        } + Y * bob;
        let elbow = if rear {
            v(s * 0.422, 0.406 + lift * 0.154, 0.177) + travel * 0.57
        } else {
            v(
                s * (1.139 + 0.088 * lift + 0.091 * d.fold),
                0.921 + lift * 0.12 + bob - 0.55 * (1. - d.life) - 0.127 * d.fold,
                0.012 + s * 0.061,
            ) + travel * 0.48
        };
        let path = [
            (root, 0.137),
            (root.lerp(elbow, 0.243), if rear { 0.178 } else { 0.106 }),
            (root.lerp(elbow, 0.646), if rear { 0.152 } else { 0.063 }),
            (elbow, if rear { 0.106 } else { 0.074 }),
            (elbow.lerp(wrist, 0.236), if rear { 0.12 } else { 0.079 }),
            (elbow.lerp(wrist, 0.609), 0.057),
            (wrist, 0.068),
        ];
        limb(m, &path, n, SK);
        m.ball(
            elbow,
            Vec3::splat(if rear { 0.113 } else { 0.079 }),
            n,
            4,
            SK,
        );
        if !rear && !d.far {
            for (j, u) in [0.13, 0.37, 0.55, 0.9].into_iter().enumerate() {
                let a = if j % 2 == 0 {
                    root.lerp(elbow, u)
                } else {
                    elbow.lerp(wrist, u)
                };
                growth(
                    m,
                    d,
                    a + v(0.01 * s, 0.023, -0.055),
                    s,
                    0.123 - j as f32 * 0.013,
                    0.57,
                );
            }
            growth(m, d, elbow + X * s * 0.032, s, 0.11, 0.32);
            for a in [-1., 1.] {
                taper(
                    m,
                    elbow + v(0.044 * a, 0., -0.069),
                    wrist + v(0.031 * a, 0., -0.038),
                    0.026,
                    0.013,
                    FOLD,
                );
            }
        }
        let palm = wrist
            + if rear {
                v(s * 0.047, -0.046, -0.138)
            } else {
                v(s * 0.041, -0.071, -0.086)
            };
        m.oval(
            wrist.lerp(palm, 0.677),
            v(0.102, 0.061, 0.143),
            rx(-0.44),
            n,
            4,
            SK,
        );
        for j in 0..5 {
            let k = j as f32 - 2.;
            let a = palm + X * k * s * 0.038;
            let b = palm
                + v(k * s * 0.092, -0.023, -0.191 + 0.029 * k * k) * if rear { 0.66 } else { 1. };
            let c = b + rx(0.67 * lift - 0.22 * d.fold) * v(k * s * 0.041, -0.016, -0.071);
            limb(
                m,
                &[(a, 0.032), (b, 0.029), (c, 0.018)],
                if d.far { 3 } else { 6 },
                SK,
            );
            taper(m, c, c + v(k * s * 0.012, -0.022, -0.056), 0.017, 0., NAIL);
            if !d.far {
                m.ball(b, Vec3::splat(0.032), 6, 4, SK);
            }
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let t = afterlife::time(p) + (p.id % 37) as f32 * 2.39996;
    let listen = (ease(0.5 + 1.86 * (1.8 * t + 0.59 * (t * 2.76).sin()).sin()) - 0.5)
        * 2.
        * life
        * (1. - ease(p.attack / 0.51) + ease((p.attack - 0.81) / 0.19));
    let d = Motion {
        listen,
        recoil: ease((p.attack - 0.686) / 0.101) * (1. - ease((p.attack - 0.787) / 0.213)) * life,
        life,
        t,
        fold: ease(p.attack / 0.48) * (1. - ease((p.attack - 0.52) / 0.18)) * life + fall,
        open: ease((p.attack - 0.52) / 0.18) * (1. - ease((p.attack - 0.77) / 0.23)) * life,
        near: p.distance < 10. && fall < 0.96,
        far: p.distance > 25. || fall > 0.97,
    };
    let bob = (0.019 * (3.6 * t).sin() + 0.041 * (p.stride * 2.).cos() * p.speed.min(1.)) * life;
    m.push(p.pos, ry(-p.yaw), 1.);
    let head = v(
        0.038 * listen - 0.218 * fall,
        1.22 + bob + 0.052 * d.open - 0.087 * d.fold - 0.83 * fall,
        -0.61 + 0.065 * p.hurt * life - 0.104 * d.open + 0.058 * d.recoil,
    );
    let pelvis = v(0., 0.282 + 0.45 * bob, 0.631);
    let shoulder = v(0., 0.904 + bob - 0.616 * fall, -0.122);
    let n = if d.far { 5 } else { 12 };
    limb(
        m,
        &[
            (pelvis + Z * 0.22, 0.054),
            (pelvis, 0.251),
            (pelvis.lerp(shoulder, 0.291), 0.223),
            (pelvis.lerp(shoulder, 0.66), 0.291),
            (shoulder, 0.288),
            (shoulder.lerp(head, 0.497), 0.158),
            (head, 0.135),
        ],
        n,
        SK,
    );
    m.ball(pelvis, v(0.291, 0.255, 0.296), n, 6, SK);
    for s in [-1., 1.] {
        crawl(m, &d, p, s, bob);
        if !d.far {
            for i in 0..7 {
                let at = pelvis.lerp(shoulder, 0.25 + 0.09 * i as f32);
                let ribs: [_; 10] = std::array::from_fn(|j| {
                    let (x, y) = (j as f32 * 0.33).sin_cos();
                    let r = 0.224 + 0.011 * i as f32;
                    (
                        at + v(s * r * x, 0.748 * r * y - 0.044 * x, 0.66 * r * y),
                        0.025,
                    )
                });
                limb(m, &ribs, 5, c(0xb39284));
                if i % 3 == 0 {
                    growth(m, &d, ribs[2].0, s, 0.096, 2.53);
                }
            }
        }
    }
    for i in 0..12 {
        let a = pelvis.lerp(shoulder, i as f32 / 11.) + v(0., 0.181, 0.152);
        growth(m, &d, a, if i % 2 == 0 { 1. } else { -1. }, 0.119, 2.16);
    }
    let tail: [_; 24] = std::array::from_fn(|j| {
        let u = j as f32 / 23.;
        let (x, z) = (u * 4.93).sin_cos();
        (
            v(
                0.59 * (1. - z) + 0.181 * u * (t * 2.1 + u * 6.).sin() * life,
                0.028 + 0.16 * (1. - u).powi(14),
                0.744 + x * 0.853,
            ),
            0.055 * (1. - u) + 0.046 * (1. - u).powi(11),
        )
    });
    limb(m, &tail, if d.far { 3 } else { 8 }, SK);
    let facing = ry(-0.134 * listen)
        * rx(-0.051 * d.fold + 0.053 * d.open)
        * rz(0.218 * listen + 0.39 * fall);
    shush(m, &d, head, facing);
    m.push(head, facing, 1.);
    face(m, &d);
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        pt.pos[1] = pt.pos[1].max(p.pos.y + 0.003);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hush_crawls_and_opens_ears_on_release() {
        let mut mesh = Mesh::default();
        for (distance, budget) in [(5., 88000), (15., 55000), (30., 14000)] {
            let mut heights = [0f32; 11];
            for (i, height) in heights.iter_mut().enumerate() {
                let t = i as f32 * 0.1;
                mesh.clear(v(0., 1.6, -distance), X, Y);
                draw(
                    &mut mesh,
                    &Pose {
                        time: t,
                        attack: t,
                        dead: if i == 10 { 1. } else { 0. },
                        stride: t * TAU,
                        speed: 1.,
                        distance,
                        ..Default::default()
                    },
                );
                let n = mesh.vertices.len();
                if i == 0 {
                    println!("{distance}m {n} vertices");
                }
                assert!((1..budget).contains(&n), "{distance}m {n} vertices");
                for pt in &mesh.vertices {
                    assert!(
                        Vec3::from_array(pt.pos).is_finite()
                            && pt.pos[1] >= 0.
                            && Vec3::from_array(pt.normal).is_finite()
                    );
                    *height = height.max(pt.pos[1]);
                }
            }
            assert!(heights[7] > heights[5] + 0.1);
        }
    }
}
