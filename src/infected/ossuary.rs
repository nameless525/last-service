//! Ossuary. Both scrolls grow from the same vertebral ridge. Skull size,
//! sockets and the gaps between the ribs all follow the pitch of the coil.
use super::*;

const HIDE: Mat = Mat::flesh(0x534451);
const FOLD: Mat = Mat::flesh(0x302838);
const LIP: Mat = Mat::flesh(0xb17477);
const CHALK: Mat = Mat::skin(0xe2cfaf);
const SHADE: Mat = Mat::skin(0x997763);
const PIT: Mat = Mat::skin(0x120c19);
const LIME: u32 = 0xc7ff56;

// Smooth a rectangular surface, including its wrapped seam. Rows can be
// unevenly spaced so a narrow lip gets as much definition as the whole cheek.
pub(super) fn surface(
    m: &mut Mesh,
    n: usize,
    rows: usize,
    wrap: bool,
    sample: impl Fn(f32, usize) -> Vec3,
    paint: impl Fn(usize, usize) -> Mat,
) {
    let mut cur = [Vec3::ZERO; 49];
    let mut next = cur;
    let mut normals = cur;
    for (i, p) in cur[..=n].iter_mut().enumerate() {
        *p = sample(i as f32 / n as f32, 0);
    }
    let mut prev = cur;
    for j in 0..=rows {
        if j < rows {
            for (i, p) in next[..=n].iter_mut().enumerate() {
                *p = sample(i as f32 / n as f32, j + 1);
            }
        } else {
            next = cur;
        }
        let mut nn = normals;
        for i in 0..=n {
            let a = if wrap && i == 0 {
                n - 1
            } else {
                i.saturating_sub(1)
            };
            let b = if wrap && i == n { 1 } else { (i + 1).min(n) };
            nn[i] = m.normal((cur[b] - cur[a]).cross(next[i] - prev[i]));
        }
        if j > 0 {
            for i in 0..n {
                let first = m.vertices.len();
                m.quad(prev[i], prev[i + 1], cur[i + 1], cur[i], paint(i, j - 1));
                for (p, norm) in m.vertices[first..].iter_mut().zip([
                    normals[i],
                    normals[i + 1],
                    nn[i + 1],
                    normals[i],
                    nn[i + 1],
                    nn[i],
                ]) {
                    p.normal = norm.to_array();
                    p.data[2] = (i as f32 + p.data[2]) / n as f32;
                    p.data[3] = ((j - 1) as f32 + p.data[3]) / rows as f32;
                }
            }
        }
        prev = cur;
        cur = next;
        normals = nn;
    }
}

// Parallel transport keeps a continuous highlight through each bend.
pub(super) fn cord(m: &mut Mesh, path: &[(Vec3, f32)], sides: usize, mat: Mat) {
    let mut axes = [(Vec3::ZERO, Vec3::ZERO); 24];
    let mut x = (path[1].0 - path[0].0)
        .normalize_or(Vec3::Y)
        .any_orthogonal_vector();
    for (i, slot) in axes[..path.len()].iter_mut().enumerate() {
        let d = (path[(i + 1).min(path.len() - 1)].0 - path[i.saturating_sub(1)].0)
            .normalize_or(Vec3::Y);
        let y = d.cross(x).normalize_or(d.any_orthogonal_vector());
        x = y.cross(d);
        *slot = (x, y);
    }
    surface(
        m,
        sides,
        path.len() - 1,
        true,
        |u, i| {
            let (s, c) = (TAU * u).sin_cos();
            path[i].0 + (axes[i].0 * c + axes[i].1 * s) * path[i].1
        },
        |_, _| mat,
    );
}

struct State {
    t: f32,
    lod: usize,
    live: f32,
    wind: f32,
    blast: f32,
}

fn skull(m: &mut Mesh, detail: usize, j: usize) {
    let bone = match j % 4 {
        0 => c(0xd1ae91),
        1 => c(0xfadfbc),
        _ => CHALK,
    };
    let open = if j % 5 == 1 { 0.38 } else { 0.94 };
    m.ball(
        v(0., 0.34, 0.05),
        v(0.62, 0.64, 0.53),
        [8, 5, 4][detail],
        [5, 4, 3][detail],
        bone,
    );
    // Hollow lower jaw, with a row of teeth on the maxilla and mandible.
    let y = -0.14 - 0.77 * open;
    let cheek = |s: f32| v(0.45 * s, -0.05, -0.32);
    let mandible = |s: f32| v(0.265 * s, y, -0.49);
    m.quad(cheek(-1.), cheek(1.), mandible(1.), mandible(-1.), PIT);
    for s in [-1., 1.] {
        let socket = v(s * 0.254, 0.29, -0.427);
        if detail < 2 {
            m.oval(socket, v(0.219, 0.177, 0.087), rz(0.26 * s), 6, 3, PIT);
            taper(m, cheek(s), mandible(s), 0.124, 0.065, SHADE);
            taper(m, mandible(s), v(0., y - 0.059, -0.54), 0.082, 0.074, bone);
            taper(
                m,
                v(s * 0.54, 0.17, -0.26),
                v(s * 0.39, -0.11, -0.51),
                0.105,
                0.068,
                bone,
            );
        } else {
            m.tri(
                socket + v(-0.2, 0.09, 0.),
                socket + v(0.2, 0.09, 0.),
                socket + v(0.07 * s, -0.21, -0.07),
                PIT,
            );
            taper(m, cheek(s), mandible(s), 0.12, 0.044, bone);
        }
    }
    m.tri(
        v(0., 0.25, -0.51),
        v(0.116, -0.005, -0.492),
        v(-0.116, -0.005, -0.492),
        PIT,
    );
    if detail == 0 {
        for k in -3..=3 {
            let x = k as f32 * 0.093;
            taper(
                m,
                v(x, 0.01, -0.46 + x * x),
                v(x, -0.202 + x.abs() * 0.23, -0.56 + x * x),
                0.069,
                0.035,
                bone,
            );
            taper(
                m,
                v(x * 0.72, y, -0.51),
                v(x * 0.7, y + 0.11, -0.56),
                0.047,
                0.023,
                bone,
            );
        }
    }
}

fn shell(m: &mut Mesh, d: &State) {
    let l = d.lod;
    let r = v(0.813, 1.149, 1.154);
    m.ball(
        Vec3::ZERO,
        r,
        [25, 16, 12, 9][l],
        [15, 10, 7, 5][l],
        Mat::cloth(0x282329),
    );
    // Dorsal vertebrae send out a rib on either side of the mantle.
    let count = [21, 15, 11, 8][l];
    for i in 0..count {
        let a = TAU * i as f32 / count as f32 - 1.54;
        let p = rx(a) * Vec3::Y;
        let root = p * r;
        if l < 2 {
            m.oval(root, v(0.127, 0.087, 0.154), rx(a), 6, 4, SHADE);
            taper(
                m,
                root + p * 0.044,
                root + p * 0.143 + rx(a) * Vec3::Z * 0.098,
                0.098,
                0.022,
                CHALK,
            );
        }
        for s in [-1., 1.] {
            let curve = |u: f32| {
                (rx(a - u * 0.21) * Vec3::Y * u.cos() + Vec3::X * (u.sin() * s)) * r * 1.044
            };
            if l < 2 {
                cord(
                    m,
                    &[
                        (root, 0.078),
                        (curve(0.31), 0.052),
                        (curve(0.59), 0.041),
                        (curve(0.84), 0.034),
                        (curve(1.12), 0.017),
                    ],
                    5 - l,
                    if i % 3 == 0 { SHADE } else { CHALK },
                );
                if l == 0 {
                    let anchor = curve(0.62);
                    let web = Mat::skin(0xdacabd).alpha(0.42);
                    for k in 0..3 {
                        let h = curve(0.4 + 0.21 * k as f32);
                        taper(m, anchor, rx(0.253) * h, 0.004, 0.002, web);
                    }
                }
            } else {
                taper(m, root, curve(0.55), 0.087, 0.053, CHALK);
                taper(m, curve(0.55), curve(1.08), 0.055, 0.015, SHADE);
            }
        }
    }
    for s in [-1., 1.] {
        // Two exposed pairs interrupt the basal ribs at the opening.
        // They stay legible when the player sees the monster head-on.
        if l < 2 {
            for (i, (x, y, z)) in [(0.342, 0.475, -0.973), (0.403, 0.382, 0.943)]
                .into_iter()
                .enumerate()
            {
                let face = if i == 0 {
                    ry(-s * 0.38)
                } else {
                    ry(TAU * 0.5 + s * 0.53)
                };
                m.push(v(s * x, y, z), face * rz(-s * 0.288), 0.206);
                skull(m, l, 2);
                m.pop();
            }
        }
        let whorl = |a: f32| {
            let radius = 0.967 * (-0.137 * (a - 2.3).max(0.)).exp();
            let radial = rx(a - 1.84) * Vec3::Y;
            let x = 0.813 * (1. - (radius / 1.154).powi(2)).max(0.01).sqrt();
            (radial * radius + Vec3::X * s * x, radial, radius)
        };
        let num = [34, 18, 12, 0][l];
        for j in 0..num {
            let a = j as f32 * 0.453;
            let (at, radial, r) = whorl(a);
            let scale = (0.332 + 0.044 * (1. - r)) * r * (1. + 0.095 * (j as f32 * 12.1).sin());
            let turn = rx(a - 1.84) * ry(-s * (1.53 - 0.27 * r)) * rz(0.12 * (a * 4.).cos());
            m.push(at + Vec3::X * s * scale * 0.29, turn, scale);
            skull(
                m,
                (l + usize::from(j >= 10) + usize::from(j >= 18)).min(2),
                j,
            );
            m.pop();
            if l == 0 && j < 20 {
                let moss = at - radial * scale * 0.88 + Vec3::X * s * 0.057;
                for k in 0..5 {
                    let (u, vv) = (k as f32 * 2.4).sin_cos();
                    let p = moss + v(0.031, u * 0.078, vv * 0.085);
                    taper(
                        m,
                        p,
                        p + v(0.034 * s, -0.055 - 0.135 * u.abs(), 0.013 * vv),
                        0.039,
                        0.,
                        Mat::cloth(if k % 2 == 0 { 0x65633d } else { 0x484934 }),
                    );
                }
            }
        }
        let n = [105, 49, 29, 12][l];
        let rail = |a: f32| {
            let (p, radial, r) = whorl(a);
            p + v((0.065 + 0.13 * r) * s, 0., 0.) - radial * (0.27 * r)
        };
        for j in 0..n {
            let a = j as f32 * [0.165, 0.263, 0.38, 0.65][l];
            let step = [0.165, 0.263, 0.38, 0.65][l];
            let width = 0.052 * whorl(a).2;
            let b = rail(a);
            let next = rail(a + step);
            taper(
                m,
                b,
                next,
                width,
                width * 0.97,
                if j % 3 == 0 { SHADE } else { CHALK },
            );
            if l < 2 && j % [3, 2][l] == 1 {
                let (p, y, r) = whorl(a);
                let h = p + v(0.182 * s, 0., 0.) * r;
                cord(
                    m,
                    &[
                        (b, width),
                        (h, width * 0.74),
                        (h + y * r * 0.18, width * 0.57),
                        (p + y * r * 0.26, width * 0.19),
                    ],
                    4,
                    SHADE,
                );
            }
        }
    }
}

fn foot(m: &mut Mesh, d: &State, speed: f32, phase: f32) {
    let l = d.lod;
    let n = [32, 19, 13, 8][l];
    let rows = [25, 16, 10, 7][l];
    surface(
        m,
        n,
        rows,
        true,
        |u, i| {
            let t = i as f32 / rows as f32;
            let (s, c) = (-TAU * u).sin_cos();
            // Contractions roll along the edge of the sole. At rest the
            // skirt still breathes, but no locomotor wave survives death.
            let wave = (t * 32. + phase + s * 1.4).sin() * (0.36 + 0.64 * speed) * d.live;
            let w = (t * TAU * 0.5).sin().max(0.).powf(0.41) * (1.18 - 0.59 * t);
            let val = (0.82 + 0.31 * (1. - c) - 0.14 * c * c) * (0.95 + 0.067 * wave);
            let h = (0.5 + c * 0.5).powf(1.5);
            v(
                w * s * val,
                (0.055 + 0.043 * wave) * (1. - h) * s.abs()
                    + h * (0.91 - 0.54 * t) * (1. - 0.49 * (1. - d.live)) * w,
                -1.48 + 3.2 * t + 0.049 * speed * wave * s * s,
            )
        },
        |_, i| {
            if i % 6 == 1 && l == 0 {
                Mat::flesh(0x493945)
            } else {
                HIDE
            }
        },
    );
    for s in [-1., 1.] {
        for i in 0..[8, 5, 3, 1][l] {
            let t = i as f32 / [8., 5., 3., 1.][l];
            let z = -0.99 + 2.14 * t;
            let w = 0.72 + 0.19 * (t * 4.).sin();
            let h = (0.62 - 0.23 * t) * (0.53 + 0.47 * d.live);
            let wave = (phase + z * 8. + s * 1.4).sin() * 0.05 * d.live;
            cord(
                m,
                &[
                    (v(0.34 * s, h, z), 0.119),
                    (v(0.57 * s, h * 0.62, z + 0.12), 0.097),
                    (v(w * s, 0.19 + wave, z + 0.16), 0.071),
                    (v((w + 0.03) * s, 0.105, z + 0.28), 0.024),
                ],
                5 - l.min(2),
                if i % 2 == 0 { FOLD } else { HIDE },
            );
        }
    }
}

fn eyes(m: &mut Mesh, d: &State, s: f32, high: bool) {
    let l = d.lod;
    // The low feelers sweep while the tall pair stare, then all four
    // contract towards the mouth just after the acid leaves.
    let scan = d.t * if high { 2.3 } else { 3.1 } + s;
    let wiggle = d.live * scan.sin() * (1. - d.wind);
    let flinch = d.blast * (0.78 + 0.22 * s) + 1. - d.live;
    let (base, elbow, tip, r) = if high {
        (
            v(0.265 * s, 0.35, -0.055),
            v(0.44 * s, 0.72, -0.093),
            v(
                s * (0.654 + 0.057 * wiggle + 0.15 * d.wind),
                1.13 + 0.065 * wiggle - 0.14 * d.blast,
                -0.165 - 0.092 * wiggle,
            ),
            0.195,
        )
    } else {
        (
            v(0.421 * s, 0.096, -0.108),
            v(0.731 * s, 0.244, -0.16),
            v((0.94 + 0.04 * wiggle) * s, -0.062 + 0.079 * wiggle, -0.244),
            0.117,
        )
    };
    let bend = v(0.013 * s, 0.009, 0.039) * (scan + 0.7).sin() * d.live;
    let elbow = elbow + bend + v(0.065 * s, -0.14, 0.06) * flinch;
    let tip = tip
        + if high {
            v(s * 0.124, -0.31, 0.16) * flinch
        } else {
            v(-0.15 * s, -0.11, 0.105) * flinch
        };
    let pivot = base.lerp(elbow, 0.76) + Vec3::Y * 0.032;
    cord(
        m,
        &[
            (base, r * 1.14),
            (pivot, r * 0.52),
            (elbow, r * 0.46),
            (elbow.lerp(tip, 0.71) + Vec3::Y * 0.04, r * 0.54),
            (tip, r * 0.8),
        ],
        [12, 8, 6, 4][l],
        Mat::flesh(0x9c7874),
    );
    let n = [12, 9, 7, 5][l];
    m.push(
        tip,
        ry(-0.083 * s + wiggle * 0.126) * rx(if high { -0.095 } else { -0.57 + 0.51 * d.wind }),
        r,
    );
    m.ball(Vec3::ZERO, v(1., 1., 1.), n, n / 2, LIP);
    m.ball(
        v(0., 0., -0.289),
        v(0.905, 0.89, 0.787),
        n,
        n / 2,
        Mat::eye(0xf2d9c9, d.live * 0.16),
    );
    let iris = Mat::eye(
        if d.wind > 0.4 { LIME } else { 0x92a89b },
        d.live * (0.35 + 1.2 * d.wind),
    );
    m.ball(v(0., 0., -0.995), v(0.53, 0.54, 0.119), n, 4, iris);
    m.ball(v(0., 0., -1.081), v(0.289, 0.297, 0.084), n, 4, PIT);
    if l < 2 {
        for i in 0..[13, 5][l] {
            let (u, h) = (i as f32 * 2.4).sin_cos();
            taper(
                m,
                v(0.81 * u, 0.82 * h, -0.63),
                v(0.52 * u + 0.088 * h, 0.53 * h, -0.98),
                0.019,
                0.009,
                Mat::flesh(0xb76262),
            );
        }
        m.ball(
            v(0.174, 0.174, -1.141),
            Vec3::splat(0.101),
            5,
            3,
            glow(0xfffffa, 1.65 * d.live),
        );
    }
    m.pop();
}

fn grin(m: &mut Mesh, d: &State) {
    let l = d.lod;
    let gape = 0.154 + 0.102 * d.wind + 0.154 * d.blast + 0.012 * (d.t * 4.).sin() * d.live;
    let point = |u: f32, vv: f32| {
        let x = 2. * u - 1.;
        let arc = (1. - x * x).max(0.).sqrt();
        v(
            x * 0.494,
            0.043 - 0.055 * arc + gape * arc * vv,
            -0.296 - 0.221 * arc - 0.032 * vv,
        )
    };
    surface(
        m,
        [28, 18, 12, 8][l],
        5,
        false,
        |u, j| point(u, 1. - j as f32 * 0.4) + Vec3::Z * 0.022,
        |_, _| PIT,
    );
    for sign in [-1., 1.] {
        let n = [18, 13, 9, 6][l];
        let mut path = [(Vec3::ZERO, 0.); 19];
        for (i, slot) in path[..=n].iter_mut().enumerate() {
            let u = i as f32 / n as f32;
            *slot = (point(u, sign), 0.029 + 0.033 * (u * TAU * 0.5).sin());
        }
        cord(
            m,
            &path[..=n],
            [9, 6, 5, 3][l],
            if sign > 0. { Mat::flesh(0x996c68) } else { LIP },
        );
        let teeth = [18, 15, 11, 7][l];
        for i in 0..teeth {
            let u = (i as f32 + 0.5) / teeth as f32;
            let root = point(u, 0.83 * sign);
            let r = (0.51 / teeth as f32) * (0.94 + 0.105 * (u * 64.).cos());
            let h = (0.05 + 0.044 * (u * TAU * 0.5).sin()) * (1. + 0.17 * (25. * u).cos());
            if l < 2 {
                m.oval(
                    root - v(0., h * sign * 0.42, 0.008),
                    v(r, h * 0.63, 0.028),
                    rz(0.27 * sign * (u - 0.5)),
                    7 - l,
                    4,
                    if i % 3 == 0 { c(0xddbb94) } else { CHALK },
                );
                if l == 0 {
                    taper(
                        m,
                        root + Vec3::Z * 0.025,
                        root - v(0., h * 1.12 * sign, -0.026),
                        r,
                        0.007,
                        SHADE,
                    );
                }
            } else {
                taper(m, root, root - Vec3::Y * sign * h, r * 1.3, 0.014, CHALK);
            }
            if sign < 0. && l < 2 && i % 3 == 1 {
                let a = root - Vec3::Y * 0.058;
                let b = a + v(
                    0.025 * (d.t + u * 21.).sin() * d.live,
                    -0.13 - 0.35 * (u * 18.).cos().abs(),
                    0.014,
                );
                let spit = Mat::eye(0xe4ffb6, 0.38 + d.wind).alpha(0.68);
                taper(m, a, b, 0.011, 0.003, spit);
                m.ball(b, v(0.011, 0.032, 0.011), 5, 3, spit);
            }
        }
    }
    let acid = v(0., -0.046, -0.52);
    let intensity = (d.wind + d.blast) * d.live;
    if intensity > 0.025 {
        let mat = glow(LIME, 0.76 + intensity * 1.43);
        m.ball(acid, v(0.246, 0.149, 0.143) * intensity, 12, 6, mat);
        m.light(acid, LIME, 1.94 * intensity, 1.36);
        m.glow(acid - Vec3::Z * 0.16, 0.52, LIME, 0.47 * intensity);
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let d = State {
        t: p.time + (p.id % 327) as f32 * 2.4,
        live: 1. - fall,
        lod: if p.distance > 25. {
            3
        } else if p.distance > 14. || p.dead > 0.87 {
            2
        } else if p.distance > 7.5 {
            1
        } else {
            0
        },
        wind: ease(attack / 0.62) * (1. - ease((attack - 0.65) / 0.071)) * tension,
        blast: ease((attack - 0.65) / 0.07) * (1. - ease((attack - 0.75) / 0.25)) * tension,
    };
    let wave = (d.t * 2.1).sin() * d.live;
    let phase = p.stride * 2. + d.t * 0.8;
    let brace = ease((attack - 0.728) / 0.104) * (1. - ease((attack - 0.832) / 0.168)) * tension;
    // The head goes slack first. The shell rolls over the skirt, rocks
    // back on its rim and settles a moment later.
    let roll = ease((p.dead - 0.09) / 0.75);
    let rock = ease((p.dead - 0.77) / 0.11) * (1. - ease((p.dead - 0.88) / 0.12));
    m.push(p.pos, ry(-p.yaw), 1.);
    foot(m, &d, p.speed, phase);
    m.push(
        v(
            0.21 * roll,
            1.43 - 0.59 * roll + 0.02 * wave + 0.043 * rock,
            0.378 + 0.045 * brace,
        ),
        rz(0.023 * wave - 1.43 * roll + 0.089 * rock)
            * rx(0.033 * phase.sin() * d.live + 0.157 * fall - 0.047 * d.wind + 0.078 * brace),
        1.,
    );
    shell(m, &d);
    m.pop();
    let head = v(
        0.047 * wave - 0.15 * fall,
        0.92 + 0.033 * wave + 0.123 * d.wind - 0.075 * d.blast - 0.637 * ease(p.dead / 0.68),
        -1.042 + 0.08 * d.wind - 0.127 * d.blast + 0.068 * p.hurt * d.live + 0.105 * brace,
    );
    m.oval(
        head * 0.54 + v(0., 0.058, 0.02),
        v(0.59, 0.503, 0.839),
        rx(0.465),
        [18, 14, 9, 6][d.lod],
        [12, 8, 6, 4][d.lod],
        HIDE,
    );
    // The corrugated throat stretches between a planted sole and the
    // mobile mouth. Its bands pull apart as the reservoir inflates.
    if d.lod < 3 {
        let rows = [20, 10, 5][d.lod];
        surface(
            m,
            [18, 11, 7][d.lod],
            rows,
            true,
            |u, i| {
                let t = i as f32 / rows as f32;
                let (s, c) = (TAU * u).sin_cos();
                let fold = if i % 2 == 0 { 0.013 } else { -0.009 };
                let w = 0.414 - 0.093 * t + fold + 0.048 * (d.t * 5. - t * 6.).sin() * d.wind;
                let y = 0.039 + t * (head.y - 0.127);
                v(
                    head.x * t + s * w,
                    y + 0.068 * t * s * s,
                    head.z - 0.05 * (1. - t) - (w - 0.023) * c,
                )
            },
            |_, i| {
                if i % 2 == 0 {
                    Mat::flesh(0x73505b)
                } else {
                    Mat::flesh(0x5c404c)
                }
            },
        );
    }
    m.push(
        head,
        rx(0.042 + 0.073 * d.wind + 0.12 * p.hurt * d.live - 0.47 * fall)
            * rz(0.048 * wave + 0.72 * fall),
        1. - 0.42 * fall,
    );
    let l = d.lod;
    m.ball(
        v(0., 0.058, 0.038),
        v(0.613, 0.561, 0.476),
        [28, 18, 12, 9][l],
        [17, 10, 7, 5][l],
        HIDE,
    );
    for s in [-1., 1.] {
        for high in [true, false] {
            eyes(m, &d, s, high);
        }
        if l < 2 {
            for i in 0..5 {
                let f = i as f32 * 0.037;
                let a = v(s * (0.503 + f * 0.46), 0.048, -0.211 + f);
                let b = a + v(s * 0.06, -0.37 - 0.135 * (f * 25.).sin(), 0.14);
                cord(
                    m,
                    &[(a, 0.088), (a.lerp(b, 0.55), 0.058), (b, 0.013)],
                    5,
                    if i % 2 == 0 {
                        Mat::flesh(0x795965)
                    } else {
                        FOLD
                    },
                );
            }
        }
    }
    if l == 0 {
        // Small wet beads clustered between the two primary stalks.
        for i in 0..71 {
            let (s, c) = (i as f32 * 2.39996).sin_cos();
            let r = (i as f32 / 71.).sqrt();
            let x = 0.81 * s * r;
            let y = 0.54 + 0.393 * c * r;
            let z = -(1. - x * x - y * y).max(0.).sqrt();
            let pt = v(x, y, z) * v(0.613, 0.561, 0.476) + v(0., 0.058, 0.038);
            let r = 0.007 + 0.01 * ((i as f32 * 3.8).sin() + 1.);
            m.ball(
                pt,
                Vec3::splat(r),
                4,
                2,
                if i % 4 == 1 {
                    Mat::flesh(0x886168)
                } else {
                    Mat::flesh(0x615261)
                },
            );
            m.tri(
                pt + v(-r * 0.61, r * 0.44, -r * 0.72),
                pt + v(r * 0.18, r * 0.61, -r * 0.83),
                pt + v(-r * 0.28, r * 0.72, -r * 0.82),
                Mat::eye(0xe8c4ae, 0.16),
            );
        }
    }
    grin(m, &d);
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
    fn ossuary_scroll_and_spit() {
        let mut m = Mesh::default();
        for (distance, budget) in [(3., 85000), (9., 38000), (19., 14500), (32., 5400)] {
            for (attack, dead) in [
                (0., 0.),
                (0.62, 0.),
                (0.72, 0.),
                (0.91, 0.),
                (0., 0.55),
                (0., 1.),
            ] {
                m.clear(Vec3::ZERO, Vec3::X, Vec3::Y);
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack,
                        dead,
                        kind: 36,
                        time: 1.4,
                        ..Pose::default()
                    },
                );
                assert!(
                    m.vertices.len() < budget,
                    "{} verts at {distance}",
                    m.vertices.len()
                );
                assert_eq!(!m.lights.is_empty(), attack > 0.);
                assert!(
                    m.vertices
                        .iter()
                        .chain(&m.trans)
                        .all(|p| Vec3::from_array(p.pos).is_finite()
                            && Vec3::from_array(p.normal).is_finite())
                );
                assert!(m.vertices.iter().any(|p| p.pos[1] < 0.02));
            }
        }
    }
}
