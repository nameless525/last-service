// Dimensions in mm. The same transforms drive the weapon, muzzle and hand IK.
use crate::geo::{Mat, Mesh, v};
use crate::motion::Follow;
use sapphire_math::{Quat, Vec3};
use std::f32::consts::{PI, TAU};
mod view;
pub use view::first_person;

pub struct Pose {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub time: f32,
    pub stride: f32,
    pub speed: f32,
    pub span: f32,
    pub travel: Vec3,
    pub draw: f32,
    pub vault: f32,
    pub dash: f32,
    pub recoil: f32,
    pub reload: f32,
    pub pistol: bool,
    pub weapon: u8,
    pub aim: f32,
    pub air: f32,
    pub vy: f32,
    pub climb: f32,
    pub land: f32,
}

fn ease(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Secondary motion depends only on gameplay state, keeping replays deterministic.
struct Action {
    flight: f32,
    rise: f32,
    fall: f32,
    wall: f32,
    crest: f32,
    impact: f32,
    cycle: f32,
    draft: f32,
    drive: Vec3,
    trail: Vec3,
    hem: Vec3,
    turn: f32,
}
impl Action {
    fn sample(p: &Pose, follow: &Follow) -> Self {
        let climb = ease(p.air);
        let wall = ease(p.climb) * climb;
        let crest = ease(p.vault) * climb * (1. - wall);
        let flight = (climb - wall - crest).max(0.);
        let rise = ease((p.vy + 1.5) / 12.);
        let fall = ease((-p.vy - 0.5) / 11.);
        let impact = ease(p.land) * (1. - climb);
        let cycle = p.stride;
        // Relative air speed, with drag on ascent and a trailing wake on impact.
        let draft =
            (flight * (-p.vy / 14.).clamp(-1., 1.) + 0.81 * impact - 0.74 * wall - 0.34 * crest)
                .clamp(-1., 1.);
        let local = y(p.yaw);
        Self {
            flight,
            rise,
            fall,
            wall,
            crest,
            impact,
            cycle,
            draft,
            drive: local * (follow.pace - follow.trail).clamp_length_max(0.85),
            trail: local * follow.trail,
            hem: local * follow.hem,
            turn: follow.turn,
        }
    }

    // Flight, wall and vault share a single airborne weight. Adding their
    // offsets keeps both feet off the floor while exchanging one for another.
    fn blend(&self, base: Vec3, jump: Vec3, wall: Vec3, vault: Vec3, brace: Vec3) -> Vec3 {
        base + (jump - base) * self.flight
            + (wall - base) * self.wall
            + (vault - base) * self.crest
            + (brace - base) * self.impact
    }
}
const INK: u32 = 0x10121c;
const RUBBER: u32 = 0x1f2030;
const COAT: u32 = 0x31364b;
const CLOTH: u32 = 0x424961;
const PLATE: u32 = 0x252937;
const EDGE: u32 = 0x555f79;
const STEEL: u32 = 0x969eb4;
const WHITE: u32 = 0xf6efdb;
const AMBER: u32 = 0xffa31e;
const RED: u32 = 0xe71c38;
const SHADE: u32 = 0x8b102b;
const SKIN: u32 = 0xffd8bf;

fn c(rgb: u32) -> Mat {
    match rgb {
        STEEL | EDGE | 0xc6d6dc | 0xb99566 | 0xf3e7d0 => Mat::metal(rgb),
        COAT | PLATE | CLOTH | RUBBER | RED | SHADE | INK | WHITE | 0xb61531 | 0xff2941 => {
            Mat::cloth(rgb)
        }
        _ => Mat::skin(rgb),
    }
}
fn x(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn y(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn z(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}
fn block(m: &mut Mesh, p: Vec3, size: Vec3, col: u32) {
    m.cuboid(p, size, c(col));
}
fn oval(m: &mut Mesh, p: Vec3, size: Vec3, col: u32) {
    m.ball(p, size, 10, 6, c(col));
}
fn rod(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, col: u32) {
    m.tube(a, b, r, r, 8, c(col));
}
fn bar(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, h: f32, col: u32) {
    m.beam(a, b, w, h, c(col));
}

// Each section contains height, half width, front and back extents.
type Ring = (f32, f32, f32, f32);
fn point((h, w, f, b): Ring, a: f32) -> Vec3 {
    let (s, t) = a.sin_cos();
    v(w * s, h, if t > 0. { -t * f } else { -t * b })
}
fn shell(m: &mut Mesh, profile: &[Ring], n: usize, col: u32) {
    for pair in profile.windows(2) {
        for j in 0..n {
            let a = TAU * j as f32 / n as f32;
            let b = TAU * (j + 1) as f32 / n as f32;
            m.quad(
                point(pair[0], a),
                point(pair[0], b),
                point(pair[1], b),
                point(pair[1], a),
                c(col),
            );
        }
    }
}
fn band(m: &mut Mesh, h: f32, th: f32, w: f32, d: f32, col: u32) {
    shell(
        m,
        &[(h - th * 0.5, w, d, d), (h + th * 0.5, w, d, d)],
        12,
        col,
    );
}

const FACE: &[Ring] = &[
    (-119., 3., 76., -70.),
    (-116., 11., 84., -59.),
    (-110., 20., 90., -47.),
    (-101., 33., 94., -23.),
    (-92., 44., 94., 6.),
    (-82., 56., 98., 38.),
    (-73., 65., 101., 54.),
    (-61., 74., 101., 68.),
    (-53., 80., 102., 78.),
    (-44., 85., 104., 83.),
    (-37., 88., 106., 88.),
    (-29., 90., 107., 93.),
    (-22., 92., 107., 97.),
    (-11., 95., 107., 100.),
    (0., 97., 109., 103.),
    (11., 98., 112., 105.),
    (23., 99., 111., 106.),
    (43., 99., 108., 106.),
    (61., 94., 105., 101.),
    (92., 80., 87., 84.),
    (122., 46., 50., 52.),
    (135., 1., 1., 1.),
];
fn chin_offset(h: f32) -> f32 {
    73. * ease((-h - 50.) / 69.)
}
fn face_at(u: f32, h: f32, w: f32, depth: f32) -> Vec3 {
    let t = (u / w).abs().min(1.);
    // Bring the side of each ring forward beneath the jaw, so that
    // the chin closes under the mouth instead of folding through the throat.
    let offset = chin_offset(h);
    let z = offset + (depth - offset) * (1. - t * t * (0.46 + 0.54 * t)).max(0.).sqrt();
    let dimple = |x: f32, y: f32, sx: f32, sy: f32| {
        let x = (u.abs() - x) / sx;
        let y = (h - y) / sy;
        (1. - x * x - y * y).max(0.).powi(2)
    };
    let d = z
        + 2.1 * dimple(48., -40., 38., 20.)
        + 3. * dimple(0., -43., 17., 28.)
        + 1.6 * dimple(0., -74., 30., 10.);
    v(u, h, -d)
}
fn feature(u: f32, h: f32, offset: f32) -> Vec3 {
    let i = FACE.partition_point(|r| r.0 < h).clamp(1, FACE.len() - 1);
    let (a, w, f, _) = FACE[i - 1];
    let (b, j, g, _) = FACE[i];
    let k = (h - a) / (b - a);
    face_at(u, h, w + (j - w) * k, f + (g - f) * k) - Vec3::Z * offset
}
fn portrait(m: &mut Mesh, p: &Pose, action: &Action, rotation: Quat) {
    let t = p.time;
    let start = m.vertices.len();
    // Shared shading normals through the cheeks and jawline. Painted gradients
    // around the eyes and under the fringe remain stable in rotating closeups.
    let mut prev = [(Vec3::ZERO, Vec3::ZERO, [0u8; 4]); 49];
    for (j, ring) in FACE.iter().enumerate() {
        let mut row = prev;
        for (i, item) in row.iter_mut().enumerate() {
            let a = i as f32 * TAU / 48.;
            let (sn, cs) = a.sin_cos();
            let (h, w, d, _) = *ring;
            let p = if cs > 0. {
                face_at(w * sn, h, w, d)
            } else {
                v(w * sn, h, -chin_offset(h) * (1. + cs) - ring.3 * cs)
            };
            let jaw = ease((-h - 38.) / 78.);
            let n = v(
                sn * (0.7 + 0.3 * sn.abs()),
                0.08 - 0.86 * jaw + 0.31 * ease(h / 124.),
                -cs,
            );
            let flush =
                (1. - ((p.x.abs() - 53.) / 32.).powi(2) - ((h + 36.) / 21.).powi(2)).max(0.);
            let shadow = 0.74 * ease((h + 8.) / 39.) + 0.56 * jaw + 0.43 * sn.powi(4);
            let tint = [
                (255. - 35. * shadow) as u8,
                (222. - 61. * shadow - 30. * flush) as u8,
                (200. - 37. * shadow - 23. * flush) as u8,
                255,
            ];
            *item = (p, rotation * n.normalize(), tint);
        }
        if j > 0 {
            for i in 0..48 {
                let points = [prev[i], prev[i + 1], row[i + 1], row[i]];
                let base = m.vertices.len();
                m.quad(points[0].0, points[1].0, points[2].0, points[3].0, c(SKIN));
                for (vertex, k) in m.vertices[base..].iter_mut().zip([0, 1, 2, 0, 2, 3]) {
                    vertex.normal = points[k].1.to_array();
                    vertex.rgba = points[k].2;
                }
            }
        }
        prev = row;
    }
    let blink = (((t + 0.41).rem_euclid(4.35) - 0.11).abs() * 11.).min(1.)
        * (1. - 0.11 * p.aim - 0.25 * p.recoil - 0.29 * action.impact);
    let breath =
        (0.7 + 0.3 * (t * 7.).cos()) * (p.speed * 0.6 + action.flight * 0.4 + action.wall * 0.54);
    let nose = v(0., -47., -115.);
    for s in [-1., 1.] {
        let f = |u: f32, h: f32, d: f32| feature(s * u, h, d);
        let bridge = m.vertices.len();
        m.tri(f(0., -25., 0.4), nose, f(6.6, -49., 0.8), c(0xffdfca));
        for (j, vtx) in m.vertices[bridge..].iter_mut().enumerate() {
            vtx.normal = (rotation * v(s * [0., 0.16, 0.36][j], 0.07, -1.).normalize()).to_array();
            vtx.rgba = if j == 0 {
                [255, 222, 200, 255]
            } else if s < 0. {
                [250, 194, 169, 255]
            } else {
                [255, 228, 218, 255]
            };
        }
        m.tri(f(0., -52.5, 0.8), nose, f(6.6, -49., 0.8), c(0xe9a88d));
        m.tri(
            f(2.3, -51., 1.6),
            f(4.1, -50.1, 1.8),
            f(5.7, -50.8, 1.5),
            c(0xac5651),
        );
        // Fine tinted lip contours and a small breathing aperture.
        let part = 0.65 + breath * 2.3;
        m.tri(
            f(0., -69., 1.),
            f(9., -68., 1.2),
            f(18., -72., 1.2),
            c(0xde867a),
        );
        m.quad(
            f(0., -70., 1.8),
            f(10., -69.3, 1.8),
            f(18., -72., 1.9),
            f(0., -71. - part, 1.9),
            c(0x702632),
        );
        m.tri(
            f(0., -71. - part, 1.9),
            f(15., -73., 1.6),
            f(0., -76. - part, 1.5),
            c(0xf59990),
        );
        m.tri(
            f(0., -74. - part, 2.),
            f(9., -73. - part, 2.),
            f(3., -75. - part, 2.),
            c(0xffe1cd),
        );
        m.tri(
            f(4., -50., 2.),
            f(10., -50., 1.7),
            f(7., -51., 2.),
            c(0xb36b61),
        );
        // Project each feature onto the face and clip the iris to both lids.
        let upper = |u: f32| -16. + (u - 17.) * 0.24 + 11.3 * ((u - 17.) * PI / 59.).sin();
        let lower = |u: f32| -18. + (u - 17.) * 0.21 - 13.1 * ((u - 17.) * PI / 59.).sin();
        let lid = |u: f32| lower(u) + (upper(u) - lower(u)) * blink;
        for j in 0..16 {
            let a = 17. + 59. * j as f32 / 16.;
            let b = a + 59. / 16.;
            let strip = |m: &mut Mesh,
                         base: &dyn Fn(f32) -> f32,
                         top: &dyn Fn(f32) -> f32,
                         d: f32,
                         col: u32| {
                m.quad(
                    f(a, base(a), d),
                    f(b, base(b), d),
                    f(b, top(b), d),
                    f(a, top(a), d),
                    c(col),
                );
            };
            strip(m, &lower, &lid, 1.3, 0xfff8f2);
            strip(m, &|u| lid(u) - 4. * blink, &lid, 1.7, 0xb99fa5);
            strip(m, &lid, &|u| lid(u) + 1.8 + (u - 17.) * 0.09, 4., 0x1a101d);
            if j > 2 && j < 14 {
                strip(m, &|u| lid(u) + 8., &|u| lid(u) + 9.3, 1.5, 0xbb7d7a);
            }
            if j >= 11 {
                strip(m, &|u| lower(u) - 1.7, &lower, 1.9, 0x723b40);
            }
        }
        m.tri(
            f(67., lid(67.) + 6., 4.),
            f(84., lid(76.) + 12., 3.),
            f(74., lid(74.) - 2., 3.),
            c(0x291826),
        );
        m.tri(
            f(67., lid(67.) + 5., 4.),
            f(76., lid(76.) + 15., 3.),
            f(72., lid(72.), 3.),
            c(0x291826),
        );
        let gaze = 44. + 1.8 * s * (t * 1.43).sin() * (1. - p.aim);
        for (rw, rh, cy, d, col) in [
            (14.6, 18., -10., 2.2, 0x271326),
            (12.8, 16.5, -11., 2.55, 0xb54e17),
            (11.8, 10., -17., 3.1, 0xff9418),
            (6.1, 10., -10., 3.8, 0x2e0b17),
            (3.8, 3.7, -7., 4.4, 0xffffff),
            (1.7, 2., -19., 4.7, 0xffffce),
        ] {
            for j in 0..12 {
                let edge = |i, sgn: f32| {
                    let a = (i as f32 / 12. - 0.5) * PI;
                    let u = gaze
                        + rw * a.sin()
                        + if d > 4. {
                            if cy < -10. { -7. } else { 6. }
                        } else {
                            0.
                        };
                    f(u, (cy + sgn * rh * a.cos()).clamp(lower(u), lid(u)), d)
                };
                if blink > 0.03 {
                    let first = m.vertices.len();
                    m.quad(
                        edge(j, 1.),
                        edge(j + 1, 1.),
                        edge(j + 1, -1.),
                        edge(j, -1.),
                        c(col),
                    );
                    if col == 0xff9418 {
                        for (v, top) in m.vertices[first..]
                            .iter_mut()
                            .zip([true, true, false, true, false, false])
                        {
                            v.rgba = if top {
                                [166, 49, 20, 255]
                            } else {
                                [255, 195, 36, 255]
                            };
                        }
                    }
                }
            }
        }
        // Engraved amber rays run under the lower eyelid.
        for j in 0..13 {
            let theta = (j as f32 - 6.) * 0.18;
            let (sn, cs) = theta.sin_cos();
            let ray = |r: f32, du: f32| {
                let u = gaze + sn * r + du;
                f(u, (-11.5 - r * cs * 1.32).clamp(lower(u), lid(u)), 3.5)
            };
            m.tri(
                ray(11., -0.55),
                ray(11., 0.5),
                ray(7.1, 0.),
                c(if j % 2 == 0 { 0xffde72 } else { 0xc15412 }),
            );
        }
        m.quad(
            f(17., 11., 2.1),
            f(54., 27., 4.),
            f(54., 32., 4.),
            f(18., 17., 2.2),
            c(0x493249),
        );
        m.tri(
            f(54., 27., 4.),
            f(54., 32., 4.),
            f(76., 27., 2.),
            c(0x493249),
        );
        if s < 0. {
            for (u, h, r) in [
                (65., -38., 2.7),
                (67., -31., 1.4),
                (59., -43., 3.1),
                (55., -41., 1.),
                (57., -40., 1.),
                (46., -48., 1.7),
                (58., -56., 2.9),
                (51., -67., 1.4),
                (50., -71., 0.8),
                (65., -43., 1.4),
                (66., -40., 1.3),
                (52., -57., 0.9),
            ] {
                m.quad(
                    f(u - r, h, 1.8),
                    f(u + 0.4 * r, h + r, 1.8),
                    f(u + r, h, 1.8),
                    f(u - r * 0.3, h - 1.4 * r, 1.8),
                    c(0x951428),
                );
            }
            m.tri(
                f(39., -57., 1.1),
                f(62., -39., 1.1),
                f(63., -42., 1.1),
                c(SHADE),
            );
            m.tri(
                f(56., -69., 1.3),
                f(57., -56., 1.5),
                f(59., -56., 1.5),
                c(SHADE),
            );
        }
        for i in 0..5 {
            let u = 53. + 4.3 * i as f32;
            m.tri(
                f(u, lower(u), 2.2),
                f(u + 1.4, lower(u), 2.2),
                f(u + 3., lower(u) - 4., 2.),
                c(0x4a212e),
            );
        }
        // All painted lines take the cheek's soft lighting. Opposite
        // winding on individual lash triangles must never flash in motion.
        for vertex in &mut m.vertices[bridge + 3..] {
            let [r, g, b, _] = vertex.rgba;
            let shine = r == 255 && g == 255;
            vertex.normal = (rotation * v(s * 0.25, 0.08, -1.).normalize()).to_array();
            if shine {
                vertex.data[0] = 1.45;
            }
            if r > 240 && g > 213 && b > 210 && !shine {
                vertex.data[0] = 0.59;
            }
        }
        oval(m, v(s * 93., -28., -3.), v(15., 29., 16.), 0xffbc9c);
        rod(m, v(s * 97., -28., -7.), v(s * 110., -28., -7.), 17., INK);
        rod(
            m,
            v(s * 110., -28., -7.),
            v(s * 113., -28., -7.),
            10.,
            STEEL,
        );
        block(m, v(s * 105., -65., -4.), v(6., 27., 6.), AMBER);
    }
    // Painted facial features retain their local colour on the unlit side.
    for vertex in &mut m.vertices[start..] {
        let [r, g, b, _] = vertex.rgba;
        vertex.data[0] = vertex.data[0].max(if r > 225 && g < 215 && b < 90 {
            0.95
        } else {
            0.45
        });
    }
}

// Cubic curves keep the silhouette rounded, but the narrow ink edge and
// staggered reflection bands retain the illustrated look of the key art.
fn lock(m: &mut Mesh, path: &[(Vec3, f32)], a: f32, col: u32, glint: usize) {
    let (sn, cs) = a.sin_cos();
    let side = v(cs, 0., sn);
    let outward = v(sn, 0., -cs);
    let fine = path.iter().all(|p| p.1 < 9.);
    let steps = if fine { 3 } else { 4 };
    let count = (path.len() - 1) * steps;
    let seed = (a * 14.17).sin();
    let section = |n: usize| {
        let k = (n / steps).min(path.len() - 2);
        let t = (n - k * steps) as f32 / steps as f32;
        let (u, w) = path[k];
        let (b, bw) = path[k + 1];
        let prev = path[k.saturating_sub(1)].0;
        let next = path[(k + 2).min(path.len() - 1)].0;
        let center = u.lerp(b, t * t * (3. - 2. * t))
            + 0.5 * t * (1. - t) * ((1. - t) * (b - prev) - t * (next - u));
        let f = n as f32 / count as f32;
        let width = w + (bw - w) * t;
        let bank = (0.16 + 0.22 * seed) * (f * 3.9 + a).sin();
        let across = (side + outward * bank) * width;
        [
            center - across,
            center + outward * width * 0.28,
            center + across * 0.90,
            center + across,
        ]
    };
    let normal = |m: &Mesh, n: usize| {
        let tangent = section((n + 1).min(count))[1] - section(n.saturating_sub(1))[1];
        let facing = side.cross(tangent).normalize_or_zero();
        m.normal(outward * 0.34 + facing * facing.dot(outward).signum())
    };
    let mut last = normal(m, 0);
    let mut row = section(0);
    for i in 1..=count {
        let cur = section(i);
        let next = normal(m, i);
        let f = i as f32 / count as f32;
        if fine {
            m.quad(row[0], row[3], cur[3], cur[0], c(col));
        } else {
            for j in 0..3 {
                let tone = if j == 2 { 0x777a9f } else { col };
                let across = m.normal(side);
                let base = m.vertices.len();
                m.quad(row[j], row[j + 1], cur[j + 1], cur[j], c(tone));
                if j < 2 {
                    for (ix, vertex) in m.vertices[base..].iter_mut().enumerate() {
                        let edge = if matches!(ix, 1 | 2 | 4) {
                            j == 1
                        } else {
                            j == 0
                        };
                        let t = if matches!(ix, 0 | 1 | 3) {
                            f - 1. / count as f32
                        } else {
                            f
                        };
                        let front = if matches!(ix, 0 | 1 | 3) { last } else { next };
                        let bend = if !edge {
                            0.
                        } else if j == 0 {
                            -0.26
                        } else {
                            0.26
                        };
                        vertex.normal = (front + across * bend).normalize_or_zero().to_array();
                        let value = 0.92 + 0.11 * (PI * t).sin()
                            - 0.18 * ease((t - 0.55) / 0.45)
                            - if edge { 0.084 } else { 0. };
                        vertex.rgba[0] = (vertex.rgba[0] as f32 * value) as u8;
                        vertex.rgba[1] = (vertex.rgba[1] as f32 * value) as u8;
                        vertex.rgba[2] = (vertex.rgba[2] as f32 * (value + 0.073)) as u8;
                    }
                }
            }
            // Fine, tapered reflected lines following each lock.
            if (0.09..0.93).contains(&f) {
                let u = 0.25 + seed * 0.13;
                let width = 0.020 * (f * PI).sin();
                let f0 = outward * 0.48;
                let at = |q: [Vec3; 4], d| q[0].lerp(q[1], d) + f0;
                m.quad(
                    at(row, u),
                    at(row, u + width),
                    at(cur, u + width),
                    at(cur, u),
                    c(0xe8edff),
                );
            }
            if i == glint * steps + 1 {
                let g = |k: usize, s: f32, t: f32| {
                    row[k]
                        .lerp(row[k + 1], s)
                        .lerp(cur[k].lerp(cur[k + 1], s), t)
                        + outward * 1.1
                };
                let t = 0.25 + seed * 0.18;
                m.quad(
                    g(0, 0.1, t),
                    g(0, 1., t + 0.14),
                    g(0, 0.96, t + 0.42),
                    g(0, 0.34, t + 0.61),
                    c(0xffffff),
                );
                m.tri(
                    g(1, 0., t + 0.12),
                    g(1, 0.88, t + 0.07),
                    g(1, 0.28, t + 0.45),
                    c(0xffffff),
                );
                m.tri(
                    g(0, 0.16, t + 0.16),
                    g(0, 0.08, 0.99),
                    g(0, 0.27, t + 0.42),
                    c(0xfcfcff),
                );
            }
        }
        row = cur;
        last = next;
    }
}
// Blender bevels and enamel inlays, baked by tools/hero_pin.py.
// Each corner packs 3 signed hundredth-mm coords, 3 normal bytes, RGB and fill.
fn rescue_pin(m: &mut Mesh) {
    const PIN: &[u8] = include_bytes!("../assets/hero_pin.bin");
    for tri in PIN.as_chunks::<39>().0 {
        let corner = |i| {
            let c = |k: usize| i16::from_le_bytes([tri[k], tri[k + 1]]) as f32 * 0.01;
            v(c(i), c(i + 2), c(i + 4))
        };
        let normal = m
            .normal(v(
                tri[6] as i8 as f32,
                tri[7] as i8 as f32,
                tri[8] as i8 as f32,
            ))
            .to_array();
        let rgb = u32::from_be_bytes([0, tri[9], tri[10], tri[11]]);
        let start = m.vertices.len();
        m.tri(corner(0), corner(13), corner(26), Mat::metal(rgb));
        for v in &mut m.vertices[start..] {
            v.normal = normal;
            v.data[0] = tri[12] as f32 / 255.;
        }
    }
}

fn hair(m: &mut Mesh, p: &Pose, action: &Action) {
    let start = m.vertices.len();
    let crosswind = 29. * action.trail.x + 23. * action.turn;
    let wind = 6. + 10. * (p.time * 3.).sin() + 11. * p.speed - 18. * action.trail.z
        + 24. * p.dash
        + 23. * action.flight;
    let vertical = action.draft * 34. + 18. * action.impact;
    let gust = |f: f32| {
        (p.time * 5. + f).sin() * 5.
            + vertical
            + 8. * (2. * p.stride - 1.7 + 0.11 * f).cos() * p.speed * (1. - p.air)
    };
    shell(
        m,
        &[
            (39., 108., 120., 119.),
            (72., 101., 110., 110.),
            (108., 85., 86., 85.),
            (136., 54., 52., 58.),
            (148., 0., 0., 0.),
        ],
        24,
        0xdfe4fa,
    );
    // The darker undercut closes the spaces between wind-lifted locks.
    for i in 0..18 {
        let a = 1.31 + 3.663 * i as f32 / 18.;
        let b = a + 3.663 / 18.;
        let profile = [
            (84., 97., 99., 102.),
            (11., 116., 112., 117.),
            (-61., 108., 105., 111.),
            (-115., 89., 79., 95.),
            (-130., 53., 49., 67.),
        ];
        for pair in profile.windows(2) {
            m.quad(
                point(pair[0], a),
                point(pair[0], b),
                point(pair[1], b),
                point(pair[1], a),
                c(0x8988aa),
            );
        }
    }
    for i in 0..27 {
        let a = 1.12 + 4.04 * i as f32 / 26.;
        let (sn, cs) = a.sin_cos();
        let w = (i as f32 * 7.87).sin();
        let r = |d, h| v(sn * d, h, -cs * d * 1.07);
        let sweep = v(cs, 0., sn);
        let wave = 18. * (a * 2.8).sin() - 9. + 7. * w;
        let flutter = v(
            -12. - wind * 0.48 + 4. * w - crosswind,
            7. * w + gust(a * 2.7),
            wind + 4. * w,
        );
        let col = [0xdaddf3, 0xf6f4ff, 0xc7cce8, 0xebefff, 0xe7eaff][i % 5];
        let tip = r(109. + 16. * w, -106. + 19. * w + 4. * cs) + flutter + sweep * (15. * w - 23.);
        lock(
            m,
            &[
                (v(18., 149., -1.), 5.),
                (r(60., 138.) + sweep * 17., 18.),
                (r(98., 105.) + sweep * (12. + wave * 0.45), 23.),
                (r(121. + w * 4., 54.) + sweep * wave * 0.6, 24.),
                (r(125. + w * 4., 2.) + sweep * (wave - 7.), 22.),
                (
                    r(115. + w * 8., -59.) + flutter * 0.46 + sweep * (wave * 0.55 - 12.),
                    17.,
                ),
                (tip, 0.),
            ],
            a,
            col,
            3,
        );
        if i % 2 == 0 {
            lock(
                m,
                &[
                    (r(86., 19.), 14.),
                    (r(106., -45.), 29.),
                    (r(103., -98.) + flutter * 0.36, 22.),
                    (tip + v(-3., -17., -5.), 0.),
                ],
                a,
                0x9fa5ca,
                7,
            );
        } else {
            lock(
                m,
                &[
                    (r(56., 141.) + sweep * 29., 8.),
                    (r(110., 99.) + sweep * 23., 13.),
                    (r(131., 46.) + sweep * 7., 14.),
                    (r(136. + w * 5., -20.) + sweep * (-17.), 15.),
                    (
                        r(125., -94. + 23. * w) + flutter * 0.94 - sweep * (38. + 12. * w),
                        0.,
                    ),
                ],
                a,
                0xf7f5ff,
                2,
            );
        }
    }
    // Wind-swept flyaways grouped around the crown and nape.
    for i in 0..17 {
        let a = 1.32 + i as f32 * 0.22;
        let (sn, cs) = a.sin_cos();
        let k = (i as f32 * 2.71).sin();
        let r = |d, h, w| v(sn * d + cs * w, h, -cs * d + sn * w);
        let fan = v(-13. - 0.48 * wind - crosswind, gust(i as f32), wind);
        lock(
            m,
            &[
                (r(63., 126., 30.), 2.),
                (r(116., 89., 26.), 5.),
                (r(139. + k * 6., 36., 3.), 3.9),
                (r(142. + k * 7., -35., -28.) + fan * 0.3, 2.7),
                (r(127. + k * 14., -98. + 29. * k, -53.) + fan, 0.),
            ],
            a,
            if i % 3 == 0 { 0xc3c7e5 } else { 0xffffff },
            8,
        );
    }
    for s in [-1., 1.] {
        let t = |u, h, d: f32| v(s * u, h, -d);
        for i in 0..3 {
            let f = i as f32;
            lock(
                m,
                &[
                    (t(14., 146., 4.), 9.),
                    (t(79., 118., 47.), 19.),
                    (t(109., 71., 59. - f * 19.), 20.),
                    (t(112. + f * 11., 8., 72. - f * 24.), 18.),
                    (
                        t(103. + f * 16., -73., 72. - f * 27.)
                            + v(0., gust(f + s) * 0.33, wind * 0.32),
                        14.,
                    ),
                    (
                        t(82. + f * 24., -162. + f * 14., 85. - f * 29.)
                            + v(-0.33 * wind - 0.48 * crosswind, gust(s + f), wind * 0.63),
                        0.,
                    ),
                ],
                s * (0.84 + f * 0.27),
                if i == 0 { 0xf9f4ff } else { 0xdadef4 },
                2,
            );
        }
    }
    for (i, (u, end, h, w)) in [
        (-81., -83., -57., 24.),
        (-64., -86., -12., 22.),
        (-45., -78., 13., 21.),
        (-24., -48., 16., 19.),
        (-5., -19., -6., 23.),
        (12., 5., -23., 20.),
        (29., 21., 3., 16.),
        (47., 74., 8., 23.),
        (67., 86., -29., 21.),
        (82., 84., -78., 16.),
    ]
    .into_iter()
    .enumerate()
    {
        let a = u * 0.009;
        let d = 134. - u * u * 0.005;
        lock(
            m,
            &[
                (v(14., 150., 2.), 8.),
                (v(9. + u * 0.53, 131., -68.), 21.),
                (v(u * 0.93, 88., -d + 16.), w + 5.),
                (v(u, 47., -d), w),
                (v((u + end) * 0.5, h * 0.5 + 20., -d - 2.), w * 0.68),
                (v(end, h, -d + 2.), 0.),
            ],
            a,
            [0xe7eaff, 0xf7f7ff, 0xd5d9f1][i % 3],
            2,
        );
    }
    // Fine curved flyaways break up the big angular masses at the temples.
    for side in [-1., 1.] {
        for i in 0..4 {
            let n = i as f32;
            let flutter = v(-wind * 0.4 - 0.77 * crosswind, gust(n + side), wind * 0.82);
            let end = v(side * (72. + n * 29.), -97. - 16. * n, -117. + n * 31.) + flutter;
            lock(
                m,
                &[
                    (v(side * 33., 134., -61.), 2.),
                    (v(side * (82. + n * 9.), 85. - 5. * n, -89. + n * 22.), 5.),
                    (
                        v(side * (83. + n * 23.), 19. - n * 10., -119. + n * 29.),
                        3.2,
                    ),
                    (
                        v(side * (99. + n * 19.), -48. - 8. * n, -96. + n * 25.) + flutter * 0.31,
                        2.6,
                    ),
                    (end, 0.),
                ],
                side * (0.67 + 0.18 * n),
                if i % 2 == 0 { 0xf7f9ff } else { 0xb2b5d7 },
                2,
            );
        }
    }
    for u in [-61., -12., 28., 73.] {
        lock(
            m,
            &[
                (v(4., 141., -37.), 3.),
                (v(u * 0.76, 94., -103.), 4.7),
                (v(u, 44., -135. + u * u * 0.003), 4.3),
                (v(u * 1.02 - 12., -6. + u * 0.16, -137. + u * u * 0.003), 0.),
            ],
            u * 0.008,
            0xf8f8ff,
            2,
        );
    }
    // Silver hair retains its lavender midtones in station shadows.
    for vert in &mut m.vertices[start..] {
        let [r, _, _, _] = vert.rgba;
        vert.data[0] = if r >= 252 { 0.42 } else { 0.074 };
    }
    // Twin matching slides above the left ear and at the right nape.
    m.push(v(-103., 47., -114.), y(0.67) * z(-0.30) * y(PI), 0.91);
    rescue_pin(m);
    m.pop();
    m.push(v(110., 22., 100.), y(0.86) * z(0.32), 1.04);
    rescue_pin(m);
    m.pop();
    lock(
        m,
        &[
            (v(0., 136., 6.), 5.),
            (v(-28., 163., 6.), 6.),
            (v(-57., 165., 3.), 4.),
            (v(-79., 153., -6.), 0.),
        ],
        0.,
        0xf3f3ff,
        7,
    );
}

fn scarf(m: &mut Mesh, p: &Pose, a: &Action) {
    // Ribbed base beneath the folded outer loops.
    shell(
        m,
        &[
            (-51., 100., 92., 104.),
            (-32., 145., 117., 128.),
            (-11., 130., 108., 111.),
            (24., 112., 108., 114.),
            (42., 100., 103., 96.),
            (41., 45., 45., 45.),
        ],
        18,
        SHADE,
    );
    for i in 0..3 {
        let t = i as f32;
        m.push(
            v(0., 16. * t - 25., 0.),
            z(0.17 - t * 0.14) * x(-0.16 + t * 0.1),
            1.,
        );
        let w = 146. - 11. * t;
        // Rounded knitted folds. The scarf slackens towards its knot.
        let section = |m: &Mesh, j: usize, k: usize| {
            let a = TAU * j as f32 / 36.;
            let (sn, cs) = a.sin_cos();
            let arc = (k as f32 - 2.) * 0.79;
            let (lift, bow) = arc.sin_cos();
            let fall = (2. * a + t).sin() * 7. + (3. * a - 0.7 * t).sin() * 3.;
            let r = w - 15. + bow * 16.;
            let pos = v(sn * r, 2. + lift * 19. + fall, -cs * (r - 14. + 3. * sn));
            let n = m.normal(v(sn * bow, lift, -cs * bow));
            (pos, n, j as f32 / 36., k as f32 * 0.075)
        };
        let mut left = std::array::from_fn::<_, 5, _>(|k| section(m, 0, k));
        for j in 1..=36 {
            let right = std::array::from_fn::<_, 5, _>(|k| section(m, j, k));
            for k in 0..4 {
                let points = [left[k], right[k], right[k + 1], left[k + 1]];
                let base = m.vertices.len();
                let col = [0xb61531, RED, 0xff2941][i];
                m.quad(
                    points[0].0,
                    points[1].0,
                    points[2].0,
                    points[3].0,
                    Mat::cloth(col),
                );
                for (vertex, index) in m.vertices[base..].iter_mut().zip([0, 1, 2, 0, 2, 3]) {
                    let (_, n, u, v) = points[index];
                    vertex.normal = n.to_array();
                    vertex.data[0] = 0.074;
                    vertex.data[2] = u;
                    vertex.data[3] = v;
                }
            }
            left = right;
        }
        m.pop();
    }
    oval(m, v(-99., -3., 72.), v(47., 48., 58.), RED);
    // Integrate tangents along two inextensible lengths of fabric. The longer
    // strip reacts later at the tip, especially on jump pads and hard landings.
    for s in [0., 1.] {
        let length = 948. - 141. * s;
        let mut pos = v(-99., -3., 79.);
        let mut prev = [Vec3::ZERO; 5];
        let mut previous_normals = prev;
        for i in 0..=32 {
            let t = i as f32 / 32.;
            let flow = a.trail.lerp(a.hem, t);
            let energy =
                (0.38 * p.speed + 0.62 * flow.length() + 0.42 * p.dash).min(1.25) * (1. - a.wall);
            let wave = p.time * (3.5 + s * 0.71) - t * 10.1 + s * 2.5 + 0.66;
            let eddy = (wave * 1.83 + s).sin();
            let wake = p.stride * 2. - t * 5.1 - 0.73 * s;
            let gust = 0.43 * wave.cos() + 0.08 * eddy + 0.17 * wake.sin() * energy * (1. - p.air);
            let lift = a.draft * (0.56 + 0.99 * t) + 0.69 * a.impact * (1. - t);
            let direction = v(
                -0.95 + 0.61 * energy + gust * 0.4 - flow.x * 0.82 - a.turn * t * 0.83,
                -0.09 - 0.65 * s - 0.25 * t + energy * 0.44 + lift + gust,
                0.54 + energy * 0.4 - 0.48 * flow.z + 0.22 * eddy - 0.05 * s + 0.5 * (1. - t),
            )
            .normalize();
            if i > 0 {
                pos += direction * (length / 32.);
            }
            let normal = direction.cross(Vec3::Y).normalize();
            let tangent = normal.cross(direction);
            let angle = 3.05 * t + 0.42 * wave.sin() + 0.56 * s;
            let wide =
                (tangent * angle.cos() + normal * angle.sin()) * (57. - 17. * s) * (1. - 0.21 * t);
            let depth = wide.cross(direction).normalize();
            let mut row = [Vec3::ZERO; 5];
            for (k, point) in row.iter_mut().enumerate() {
                let f = k as f32 * 0.5 - 1.;
                let fork = if i == 32 { 24. * f.abs() } else { 0. };
                *point = pos
                    + wide * f
                    + depth * ((1. - f.abs()) * 15. + 5. * (6. * f + wave).cos())
                    + direction * fork;
            }
            // The weave and normals travel with the fabric, including its
            // twisted tips. UVs use the same spacing on both scarf lengths.
            let normals = std::array::from_fn::<_, 5, _>(|k| {
                let across = row[(k + 1).min(4)] - row[k.saturating_sub(1)];
                m.normal(across.cross(direction))
            });
            if i > 0 {
                for k in 1..5 {
                    let col = match i {
                        26 | 28 => WHITE,
                        27 | 29 => INK,
                        _ => [0xbf112e, 0xe4122e, 0xff2038, 0xf41433][k - 1],
                    };
                    let base = m.vertices.len();
                    m.quad(prev[k - 1], prev[k], row[k], row[k - 1], Mat::cloth(col));
                    for (v, (j, next)) in m.vertices[base..].iter_mut().zip([
                        (k - 1, false),
                        (k, false),
                        (k, true),
                        (k - 1, false),
                        (k, true),
                        (k - 1, true),
                    ]) {
                        let n = if next {
                            normals[j]
                        } else {
                            previous_normals[j]
                        };
                        v.normal = n.to_array();
                        v.data[0] = 0.11;
                        v.data[2] = j as f32 * (0.13 - 0.04 * s);
                        v.data[3] = (if next { i } else { i - 1 }) as f32 * length / 6200.;
                    }
                }
                // Narrow woven selvage catches the light along the curved edge.
                m.quad(
                    prev[4],
                    prev[4].lerp(prev[3], 0.12) + depth,
                    row[4].lerp(row[3], 0.12) + depth,
                    row[4],
                    c(0xff5060),
                );
            }
            prev = row;
            previous_normals = normals;
        }
    }
}
fn cross(m: &mut Mesh, p: Vec3, r: f32, col: u32) {
    block(m, p, v(r, r * 0.34, 3.), col);
    block(m, p, v(r * 0.34, r, 3.), col);
}
fn pouch(m: &mut Mesh) {
    casing(m, Vec3::ZERO, v(82., 99., 48.), 11., PLATE);
    casing(m, v(0., 24., 17.), v(88., 53., 22.), 7., CLOTH);
    block(m, v(0., 8., 29.), v(79., 6., 3.), EDGE);
    block(m, v(0., 1., 32.), v(24., 79., 5.), INK);
    block(m, v(0., -6., 35.), v(32., 23., 7.), STEEL);
    block(m, v(0., -5., 39.), v(21., 13., 6.), INK);
    for s in [-1., 1.] {
        for i in 0..5 {
            block(
                m,
                v(34. * s, 12. + i as f32 * 7., 29.),
                v(2., 4., 2.),
                STEEL,
            );
        }
    }
}
// Split riding vents follow the hips, with the inner lining visible at speed.
fn tails(m: &mut Mesh, p: &Pose, a: &Action) {
    let airflow = 0.68 * p.speed + 0.92 * p.dash + 0.68 * a.flight + 0.93 * a.crest;
    for s in [-1., 1.] {
        let flap = (p.time * 4.7 + s * 2.1).sin() * 16. + 39. * (p.stride + s).sin() * p.speed;
        let point = |t: f32, k: f32| {
            let angle = 0.18 + 1.24 * k + 0.16 * t;
            let (sn, cs) = angle.sin_cos();
            let pleat = (k * 15. + t * 1.7 + s).sin();
            let roll = airflow * t * t;
            v(
                s * sn * (147. + 74. * t + pleat * t * 8. + roll * 33.)
                    - t * t * (47. * a.trail.x + 34. * a.turn),
                58. - t * (225. + 71. * (PI * k).sin() + s * 14.)
                    + roll * 51.
                    + t * flap * 0.3
                    + t * t * 39. * a.draft,
                cs * (124. + 64. * t + t * pleat * 8.) + roll * (89. + flap) + t * 14.,
            )
        };
        for (i, ts) in [0., 0.24, 0.54, 0.74, 0.78, 0.85, 0.92, 0.97, 1.]
            .windows(2)
            .enumerate()
        {
            for j in 0..12 {
                let u = j as f32 / 12.;
                let w = u + 1. / 12.;
                let tone = match (i, j) {
                    (_, 0 | 11) => INK,
                    (3, _) => AMBER,
                    (5, _) => WHITE,
                    (7, _) => RUBBER,
                    (_, 1 | 10) => PLATE,
                    (_, 3 | 8) => 0x353953,
                    _ => COAT,
                };
                let pts = [
                    point(ts[0], u),
                    point(ts[0], w),
                    point(ts[1], w),
                    point(ts[1], u),
                ];
                m.quad(pts[0], pts[1], pts[2], pts[3], Mat::cloth(tone));
                if j == 0 || j == 11 {
                    let d = if j == 0 { 1. } else { -1. };
                    let edge = if j == 0 { u } else { w };
                    let seam = |t, k: f32| point(t, edge + d * k) + v(s, 0., 1.) * 1.8;
                    m.quad(
                        seam(ts[0], 0.021),
                        seam(ts[0], 0.032),
                        seam(ts[1], 0.032),
                        seam(ts[1], 0.021),
                        c(EDGE),
                    );
                }
            }
        }
    }
}

fn jacket(m: &mut Mesh, p: &Pose, a: &Action) {
    shell(
        m,
        &[
            (-74., 178., 123., 119.),
            (9., 173., 111., 119.),
            (100., 127., 96., 97.),
            (144., 121., 90., 94.),
            (208., 139., 113., 97.),
            (298., 164., 144., 108.),
            (344., 171., 132., 111.),
            (410., 195., 93., 99.),
            (454., 173., 76., 77.),
            (480., 72., 51., 56.),
        ],
        20,
        COAT,
    );
    oval(m, v(0., -23., 0.), v(169., 92., 111.), PLATE);
    tails(m, p, a);
    // Storm flap, fluorescent edging and equipment belt.
    shell(
        m,
        &[
            (-92., 194., 130., 142.),
            (-42., 193., 132., 137.),
            (93., 141., 109., 111.),
        ],
        20,
        PLATE,
    );
    // Stop the front piping at the side seams above the running vents.
    for j in -5..5 {
        let u = j as f32 * PI / 10.;
        let w = u + PI / 10.;
        let at = |t, h| point((h, 198., 136., 148.), t);
        m.quad(at(u, -85.), at(w, -85.), at(w, -71.), at(u, -71.), c(AMBER));
    }
    band(m, 73., 66., 159., 122., INK);
    band(m, 73., 46., 162., 124., RUBBER);
    block(m, v(0., 73., -126.), v(86., 51., 18.), STEEL);
    block(m, v(0., 73., -137.), v(71., 36., 7.), INK);
    block(m, v(0., 73., -142.), v(42., 7., 5.), AMBER);
    for s in [-1., 1.] {
        m.push(v(s * 135., 48., 84.), y(s * 0.93), 1.);
        pouch(m);
        m.pop();
        m.push(v(s * 98., 60., -103.), y(s * 2.51), 0.83);
        pouch(m);
        m.pop();
        // Webbing follows the back and chest from a single shoulder strap.
        for side in [-1., 1.] {
            let a = v(112. * s, 101., 75. * side);
            let b = v(97. * s, 273., if side > 0. { 95. } else { -133. });
            let d = v(131. * s, 443., side * 65.);
            let strap = |m: &mut Mesh, p: Vec3, q: Vec3| {
                let right = Vec3::X * s;
                let out = Vec3::Z * side;
                for (width, off, col) in [(24., 0., INK), (17., 2., CLOTH), (9., 4., WHITE)] {
                    m.quad(
                        p - right * width + out * off,
                        q - right * width + out * off,
                        q + right * width + out * off,
                        p + right * width + out * off,
                        c(col),
                    );
                }
            };
            strap(m, a, b);
            strap(m, b, d);
            block(m, b + v(0., 0., 8. * side), v(49., 41., 12.), INK);
            block(m, b + v(0., 0., 16. * side), v(37., 19., 7.), STEEL);
        }
        m.obox(
            v(s * 112., 397., 0.),
            v(67., 113., 165.),
            z(-s * 0.17),
            c(PLATE),
        );
        m.obox(
            v(s * 128., 425., 0.),
            v(29., 71., 158.),
            z(-s * 0.17),
            c(WHITE),
        );
        block(m, v(61. * s, 339., -132.), v(92., 96., 25.), PLATE);
        block(m, v(61. * s, 365., -149.), v(94., 39., 12.), CLOTH);
        block(m, v(61. * s, 380., -157.), v(85., 8., 5.), AMBER);
    }
    cross(m, v(-61., 331., -157.), 43., WHITE);
    m.text(v(61., 350., -157.), -Vec3::X, Vec3::Y, "07", 30., c(WHITE));
    for (h, d, th) in [(175., 105., 142.), (303., 149., 115.), (413., 99., 90.)] {
        block(m, v(0., h, -d), v(15., th, 9.), INK);
    }
    // Shield-shaped rear plate with stitched borders.
    let shape = [
        (-89., 422.),
        (89., 422.),
        (118., 382.),
        (102., 255.),
        (58., 222.),
        (0., 212.),
        (-58., 222.),
        (-102., 255.),
        (-118., 382.),
    ];
    for (i, (scale, depth, thickness, col)) in [
        (1., 94., 31., INK),
        (0.957, 125., 5., EDGE),
        (0.931, 130., 5., PLATE),
    ]
    .into_iter()
    .enumerate()
    {
        let vertex = |k: usize| {
            let (u, h) = shape[k % shape.len()];
            v(u * scale, (h - 319.) * scale + 319., depth)
        };
        let lift = Vec3::Z * thickness;
        for k in 0..shape.len() {
            let a = vertex(k);
            let b = vertex(k + 1);
            m.quad(
                a,
                b,
                b + lift,
                a + lift,
                c(if i == 0 { RUBBER } else { col }),
            );
            m.tri(v(0., 319., depth + thickness), a + lift, b + lift, c(col));
            if i == 2 {
                for j in 0..8 {
                    let start = a.lerp(b, j as f32 / 8.) + lift + Vec3::Z;
                    let end = a.lerp(b, (j as f32 + 0.61) / 8.) + lift + Vec3::Z;
                    let inward = (v(0., 319., 136.) - start).normalize() * 2.1;
                    m.quad(start, end, end + inward, start + inward, c(STEEL));
                }
            }
        }
    }
    block(m, v(0., 397., 137.), v(155., 11., 4.), AMBER);
    for s in [-1., 1.] {
        for j in 0..3 {
            let t = j as f32;
            let a = v(45. * s, 316. + 16. * t, 139.);
            let b = a + v((23. + 13. * t) * s, 10. + 5. * t, 0.);
            m.quad(
                a,
                a + Vec3::Y * 11.,
                b + Vec3::Y * 13.,
                b - v(8. * s, 0., 0.),
                c(WHITE),
            );
        }
        for p in [v(78. * s, 398., 140.), v(90. * s, 271., 138.)] {
            rod(m, p, p + Vec3::Z * 3., 5.5, STEEL);
            block(m, p + Vec3::Z * 4., v(7., 2., 1.), INK);
        }

        for j in 0..3 {
            let h = 126. + j as f32 * 30.;
            block(m, v(54. * s, h, 99.), v(105., 20., 10.), INK);
            for u in [25., 77.] {
                block(m, v(s * u, h, 108.), v(36., 20., 7.), CLOTH);
                block(m, v(s * u, h + 9., 112.), v(35., 1.7, 2.), EDGE);
            }
        }
        m.obox(
            v(97. * s, 181., 96.),
            v(28., 147., 17.),
            z(-0.12 * s),
            c(INK),
        );
        m.obox(
            v(97. * s, 181., 106.),
            v(8., 142., 4.),
            z(-0.12 * s),
            c(AMBER),
        );
        block(m, v(95. * s, 165., 113.), v(39., 36., 9.), STEEL);
        block(m, v(95. * s, 165., 117.), v(29., 21., 6.), INK);
    }
    // Raised reflective badge and woven lettering keep their contrast in a
    // blackout. The world signage shader would dim the cloth with the lamps.
    m.tube(
        v(0., 341., 136.),
        v(0., 341., 139.),
        46.,
        46.,
        32,
        Mat::eye(0xffda87, 0.38),
    );
    m.tube(
        v(0., 341., 139.),
        v(0., 341., 142.),
        42.,
        41.,
        32,
        Mat::eye(RED, 0.28),
    );
    for size in [v(56., 19., 3.), v(19., 56., 3.)] {
        m.cuboid(v(0., 341., 145.), size, Mat::eye(WHITE, 0.53));
    }
    // Each set bit is a continuous embroidered stroke on the name tape.
    let strokes = [
        (0., 2., 2., 2.),
        (0., 2., 0., 0.),
        (2., 2., 2., 0.),
        (0., 0., 2., 0.),
        (0., 0., 0., -2.),
        (2., 0., 2., -2.),
        (0., -2., 2., -2.),
        (0.8, 0., 2., -2.),
    ];
    let rescue = [
        0b10011111, 0b01011011, 0b01101011, 0b01010011, 0b01110110, 0b01011011,
    ];
    for (i, mask) in rescue.into_iter().enumerate() {
        let at = |x: f32, y: f32| v(i as f32 * 27. - 75.5 + x * 8., 271. + y * 8., 138.);
        for (j, (a, b, c, d)) in strokes.into_iter().enumerate() {
            if (mask & (1 << j)) != 0 {
                let p = at(a, b);
                let q = at(c, d);
                let tangent = (q - p).normalize() * 2.5;
                m.beam(p - tangent, q + tangent, 5., 2., Mat::eye(WHITE, 0.45));
            }
        }
    }
    for j in 0..4 {
        m.obox(
            v(j as f32 * 15. - 23., 235., 138.),
            v(9., 13., 2.),
            z(-0.36),
            c(AMBER),
        );
    }
    // Medical roll on the left harness.
    m.push(v(-142., 264., 83.), y(-0.52) * z(0.22), 1.);
    rod(m, v(0., -69., 0.), v(0., 72., 0.), 31., COAT);
    rod(m, v(0., 63., 0.), v(0., 79., 0.), 27., RED);
    for j in [-44., 44.] {
        rod(m, v(0., j - 9., 0.), v(0., j + 9., 0.), 34., INK);
    }
    cross(m, v(0., 0., 31.), 37., WHITE);
    m.pop();
    // Reserve ammunition rides on the lower back, outside the moving vents.
    let w = Weapon::equipped(p);
    if matches!(w.id, 2..=5) {
        let count = if w.id == 4 { 3 } else { 2 };
        for i in 0..count {
            let offset = (i as f32 - 0.5 * (count - 1) as f32) * if count == 2 { 74. } else { 53. };
            m.push(v(offset, 43., 134.), y(offset * 0.003), 1.);
            if w.id == 5 {
                tube_z(m, 0., -8., 37., 34., INK);
                tube_z(m, 0., 37., 39., 31., STEEL);
                for j in 0..5 {
                    let (sn, cs) = (j as f32 * TAU / 5.).sin_cos();
                    let q = v(20. * sn, 20. * cs, 40.);
                    rod(m, q, q + Vec3::Z * 5., 8., AMBER);
                }
            } else {
                let size = if count == 2 { 66. } else { 47. };
                casing(m, v(0., 0., 5.), v(size, 114., 54.), 9., INK);
                block(m, v(0., 37., 35.), v(size - 4., 13., 7.), w.accent);
                block(m, v(0., 8., 32.), v(size - 6., 28., 12.), CLOTH);
                for j in [-1., 1.] {
                    block(m, v(j * size * 0.19, -26., 33.), v(4., 29., 4.), EDGE);
                }
            }
            m.pop();
        }
    } else {
        block(m, v(0., 49., 124.), v(151., 79., 24.), INK);
        for i in -2..=2 {
            let a = v(i as f32 * 28., 11., 145.);
            rod(m, a, a + Vec3::Y * 77., 12., RED);
            rod(m, a + Vec3::Y * 67., a + Vec3::Y * 84., 13., AMBER);
        }
        block(m, v(0., 42., 156.), v(144., 22., 9.), RUBBER);
        for i in -2..=2 {
            let u = 28. * i as f32;
            block(m, v(u, 43., 162.), v(22., 15., 4.), COAT);
            block(m, v(u, 43., 165.), v(11., 2., 1.), EDGE);
        }
    }
    // Collar radio, status lights and coiled cable to the right harness.
    m.push(v(131., 273., 80.), y(0.61) * z(-0.14), 1.);
    casing(m, Vec3::ZERO, v(54., 113., 42.), 8., INK);
    block(m, v(0., -2., 22.), v(47., 103., 9.), COAT);
    for i in 0..5 {
        block(m, v(0., -38. + 8. * i as f32, 28.), v(35., 4., 4.), INK);
    }
    block(m, v(0., 29., 27.), v(39., 26., 5.), INK);
    m.cuboid(v(0., 32., 30.), v(24., 7., 3.), Mat::lit(0xff8e1e, 1.4));
    rod(m, v(13., 56., 0.), v(13., 95., 0.), 7., INK);
    rod(m, v(13., 95., 0.), v(13., 179., 0.), 4., RUBBER);
    let cable = |k: f32| v(-14. - 36. * k, 47. + 107. * k, 5. + 21. * (k * PI).sin());
    for i in 0..11 {
        let k = i as f32 / 11.;
        let a = cable(k);
        let b = cable(k + 1. / 11.);
        rod(m, a, b, 5.5, INK);
        rod(m, a, a.lerp(b, 0.65), 7.5, COAT);
    }
    m.pop();
}

// Solve two-bone chains toward a target, with a stable elbow/knee bend plane.
fn hinge(a: Vec3, b: Vec3, pole: Vec3, l1: f32, l2: f32) -> Vec3 {
    let axis = (b - a).normalize_or_zero();
    let d = b.distance(a).max(1.);
    let u = 0.5 * (d + (l1 * l1 - l2 * l2) / d);
    let h = (l1 * l1 - u * u).max(0.).sqrt();
    a + u * axis + h * (pole - axis * axis.dot(pole)).normalize_or_zero()
}
fn limb(m: &mut Mesh, a: Vec3, b: Vec3) -> f32 {
    m.push(
        a,
        Quat::from_rotation_arc(-Vec3::Y, (b - a).normalize_or_zero()),
        1.,
    );
    a.distance(b)
}
#[derive(Clone, Copy)]
struct Boot {
    ankle: Vec3,
    rotation: Quat,
    contact: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Plant {
    anchor: Option<(Vec3, f32)>,
    pub(crate) adjust: Vec3,
    pub(crate) pivot: f32,
}

impl Boot {
    fn planted(mut self, plant: Plant) -> Self {
        self.ankle += plant.adjust;
        self.rotation = y(plant.pivot) * self.rotation;
        self
    }

    fn toe(self) -> Vec3 {
        self.ankle + self.rotation * v(0., -87.5, -177.)
    }
}

/// Remember the patch of road under the ball of each boot. On toe-off
/// release the correction over the first part of the recovering swing.
pub(crate) fn plant_feet(g: &mut crate::game::Game) {
    let pose = player_pose(g, g.time);
    let a = Action::sample(&pose, &g.movement.follow);
    let grounded =
        pose.air == 0. && pose.dash == 0. && pose.speed > 0.8 && pose.land < 0.1 && g.speed > 0.2;
    let local = y(pose.yaw);
    for (plant, s) in g.movement.follow.feet.iter_mut().zip([-1., 1.]) {
        let boot = boot_pose(s, &pose, &a);
        if grounded && boot.contact {
            let (point, yaw) = *plant.anchor.get_or_insert_with(|| {
                (pose.pos + local.conjugate() * boot.toe() * 0.001, pose.yaw)
            });
            plant.pivot = sapphire_math::det::wrap_angle(pose.yaw - yaw).clamp(-0.48, 0.48);
            let toe = boot.ankle + y(plant.pivot) * (boot.toe() - boot.ankle);
            let delta = local * (point - pose.pos) * 1000. - toe;
            plant.adjust = delta.with_y(0.).clamp_length_max(118.);
        } else {
            plant.anchor = None;
            plant.adjust *= 0.68;
            plant.pivot *= 0.68;
        }
    }
}

// Easing into the reach limit prevents a sudden snap to a locked
// knee or elbow. Keep a slight bend even at maximum extension.
fn soft_reach(delta: Vec3, limit: f32, band: f32) -> Vec3 {
    let len = delta.length();
    let excess = len - (limit - band);
    if excess <= 0. {
        return delta;
    }
    delta * ((limit - band * band / (excess + band)) / len)
}

fn boot_pose(s: f32, p: &Pose, a: &Action) -> Boot {
    let boot = crate::gait::step(p.stride, s, p.span.max(crate::gait::length(0.)));
    let right = s.max(0.);
    let run = p.travel * boot.along * 1000.;
    // Side steps have staggered tracks so the shins pass one another.
    let lateral = p.travel.x.abs();
    let tuck = lateral * 144. * s;
    let lift = boot.lift * 1000.;
    // Draw the recovering foot in during a lateral crossover. Keep the
    // planted part of the stride linear in metres travelled.
    let recover = ease((lift - 98.) / 220.);
    let advance = v(
        s * (99. + 28. * lateral) + run.x * (1. - 0.32 * recover),
        88. + lift,
        run.z + tuck,
    );
    let travel = v(s * 123. - 23., 88., s * 112.)
        .lerp(advance, p.speed)
        .lerp(
            v(
                158. * s - 152. * p.travel.x,
                96. + right * 173.,
                s * 365. + 96.,
            ),
            p.dash,
        );
    // The lead knee drives up, the trail leg folds behind it. Extend the
    // receiving leg as descent accelerates and spread the feet before contact.
    let jump = if s > 0. {
        v(159., 418. - 64. * a.rise, -116. - 89. * a.rise).lerp(v(177., 208., 271.), a.fall)
    } else {
        v(-139., 295. - 101. * a.rise, 403.).lerp(v(-189., 102., -182.), a.fall)
    };
    let brace = v(s * 217., 88. + right * 34., s * 303. + 58.);
    let step = s * a.cycle.sin();
    let flex = (s * a.cycle.cos()).max(0.);
    let plant = v(
        171. * s + 52. * s * flex,
        243. + 180. * step,
        -150. + 136. * flex,
    );
    let vault = if s > 0. {
        v(387., 485., -270. + 212. * a.rise)
    } else {
        v(41., 325. + 69. * a.rise, 196. + 129. * a.rise)
    };
    let ankle = a.blend(travel, jump, plant, vault, brace);
    let stride_angle = boot.pitch * p.speed * (1. - p.dash) - 0.62 * p.dash * right;
    let angle = stride_angle * (1. - a.flight - a.wall - a.crest) * (1. - a.impact)
        - a.flight * (0.37 + (1. - right) * 0.56) * (1. - a.fall)
        - a.flight * a.fall * (0.05 + right * 0.47)
        + a.wall * (0.28 - 0.54 * flex)
        - a.crest * (0.85 - 0.74 * right)
        - 0.15 * a.impact * right;
    let rotation = y(
        -0.095 * s - 0.41 * a.crest - 0.56 * p.travel.x * p.speed * (1. - a.wall)
            + 0.46 * a.turn * (1. - p.air) * (1. - 0.75 * recover),
    ) * x(angle)
        * z(0.24 * a.crest);
    // During transitions between planted and raised poses, interpolating
    // ankle height alone can bury the toe as the boot rolls forward.
    let sole = 87.5 + 1000. * crate::gait::sole(angle);
    Boot {
        ankle: ankle.with_y(ankle.y.max(sole)),
        rotation,
        contact: boot.contact,
    }
}

fn leg(m: &mut Mesh, hip: Vec3, boot: Boot, s: f32, p: &Pose, a: &Action) {
    let foot = hip + soft_reach(boot.ankle - hip, 869., 22.);
    let pole = v(
        0.58 * p.travel.x * p.speed + s * (0.18 + a.wall * 1.19 + 0.45 * a.impact) + 0.5 * a.crest,
        0.,
        -1.,
    );
    let knee = hinge(hip, foot, pole, 437., 434.);
    let d = limb(m, hip, knee);
    shell(
        m,
        &[
            (23., 88., 78., 98.),
            (-68., 94., 107., 95.),
            (-167., 89., 105., 87.),
            (-298., 72., 87., 66.),
            (-d + 32., 61., 68., 60.),
            (-d, 55., 51., 51.),
        ],
        14,
        PLATE,
    );
    // Contrast panel and twin thigh harness.
    for (h, w) in [(-139., 98.), (-249., 86.)] {
        band(m, h, 36., w, w + 12., INK);
        band(m, h, 23., w + 1., w + 13., COAT);
        block(m, v(w * s, h, 0.), v(13., 39., 60.), STEEL);
        block(m, v((w + 7.) * s, h, 0.), v(9., 23., 42.), INK);
    }
    if s > 0. {
        m.push(v(101., -192., 25.), y(1.4) * x(0.15), 1.);
        block(m, v(0., 0., 0.), v(96., 173., 45.), INK);
        block(m, v(0., -7., 25.), v(90., 127., 18.), CLOTH);
        block(m, v(0., -49., 35.), v(91., 16., 6.), AMBER);
        m.text(v(0., 7., 36.), Vec3::X, Vec3::Y, "07", 43., c(WHITE));
        m.pop();
    } else {
        m.push(v(-95., -198., 27.), y(-1.87), 0.9);
        pouch(m);
        m.pop();
    }
    m.pop();
    oval(m, knee, v(61., 66., 65.), INK);
    let d = limb(m, knee, foot);
    shell(
        m,
        &[
            (0., 60., 51., 57.),
            (-57., 59., 54., 64.),
            (-123., 64., 58., 79.),
            (-226., 54., 51., 72.),
            (-d + 41., 39., 42., 42.),
            (-d, 44., 47., 47.),
        ],
        12,
        COAT,
    );
    band(m, -52., 33., 66., 69., INK);
    m.oval(v(0., -15., -52.), v(63., 91., 37.), x(0.06), 8, 5, c(PLATE));
    m.oval(v(0., -13., -68.), v(50., 69., 30.), x(0.06), 8, 5, c(EDGE));
    block(m, v(0., -6., -99.), v(59., 11., 4.), AMBER);
    for side in [-1., 1.] {
        let a = v(58. * side, -24., -26.);
        let b = v(63. * side, -24., -26.);
        rod(m, a, b, 17., INK);
        rod(m, b, b + Vec3::X * 5. * side, 10., STEEL);
        m.obox(
            v(side * 59., -135., -21.),
            v(8., 128., 19.),
            x(-0.16),
            c(PLATE),
        );
    }
    band(m, -82., 12., 64., 70., RUBBER);
    shell(
        m,
        &[
            (-d + 205., 69., 70., 83.),
            (-d + 132., 64., 64., 73.),
            (-d + 72., 53., 56., 58.),
            (-d - 26., 56., 74., 61.),
        ],
        12,
        RUBBER,
    );
    band(m, -d + 199., 31., 72., 86., INK);
    band(m, -d + 186., 9., 73., 87., WHITE);
    band(m, -d + 67., 32., 60., 63., INK);
    block(m, v(s * 56., -d + 67., 0.), v(15., 31., 53.), STEEL);
    block(m, v(0., -d + 111., 67.), v(32., 109., 14.), INK);
    block(m, v(0., -d + 123., 76.), v(23., 34., 5.), AMBER);
    for i in 0..6 {
        m.obox(
            v(0., -d + 31. + 21. * i as f32, -60.),
            v(59., 10., 17.),
            z(if i % 2 == 0 { 0.21 } else { -0.21 }),
            c(EDGE),
        );
    }
    m.pop();
    m.push(foot, boot.rotation, 1.);
    shell(
        m,
        &[
            (19., 55., 77., 58.),
            (-19., 58., 141., 64.),
            (-36., 61., 182., 66.),
            (-65., 61., 192., 67.),
        ],
        12,
        PLATE,
    );
    shell(
        m,
        &[
            (-61., 65., 197., 71.),
            (-83., 64., 196., 70.),
            (-85., 1., 1., 1.),
        ],
        12,
        INK,
    );
    // Toe cap, pull tab and two-piece lug sole read from below on a leap.
    shell(
        m,
        &[(-43., 61., 184., 65.), (-56., 63., 194., 66.)],
        12,
        COAT,
    );
    block(m, v(0., -8., 64.), v(35., 63., 10.), INK);
    block(m, v(0., 10., 69.), v(29., 14., 7.), AMBER);
    block(m, v(0., -58., 55.), v(72., 31., 29.), EDGE);
    block(m, v(0., -58., 71.), v(49., 12., 5.), AMBER);
    for i in -2..=3 {
        let u = -42. - i as f32 * 34.;
        for side in [-1., 1.] {
            m.obox(
                v(27. * side, -81., u),
                v(52., 13., 21.),
                y(0.27 * side),
                c(RUBBER),
            );
        }
    }
    m.pop();
}

fn arm(m: &mut Mesh, shoulder: Vec3, wrist: Vec3, s: f32) {
    let elbow = hinge(shoulder, wrist, v(0.78 * s, -1.1, 0.86), 303., 265.);
    m.ball(shoulder, v(76., 76., 76.), 16, 10, c(PLATE));
    let d = limb(m, shoulder, elbow);
    shell(
        m,
        &[
            (24., 68., 67., 68.),
            (-35., 81., 79., 79.),
            (-105., 76., 73., 72.),
            (-177., 63., 65., 64.),
            (-213., 69., 69., 67.),
            (-d + 33., 50., 52., 54.),
            (-d, 55., 54., 55.),
        ],
        12,
        COAT,
    );
    // Padded shoulder yoke with a segmented hard guard.
    shell(
        m,
        &[
            (64., 48., 48., 48.),
            (49., 63., 63., 63.),
            (26., 80., 80., 80.),
            (-21., 86., 85., 85.),
            (-39., 84., 83., 83.),
        ],
        16,
        PLATE,
    );
    band(m, -27., 7., 88., 87., EDGE);
    band(m, -54., 33., 86., 84., WHITE);
    band(m, -77., 10., 84., 82., AMBER);
    band(m, -167., 40., 72., 72., PLATE);
    m.push(v(s * 74., -126., 0.), y(s * PI * 0.5), 1.);
    casing(m, Vec3::ZERO, v(98., 99., 17.), 8., INK);
    casing(
        m,
        v(0., 0., 10.),
        v(85., 85., 9.),
        4.,
        if s > 0. { RED } else { CLOTH },
    );
    if s > 0. {
        cross(m, v(0., 0., 18.), 61., WHITE);
    } else {
        m.text(
            v(0., 0., 18.),
            Vec3::X,
            Vec3::Y,
            "07",
            44.,
            Mat::lit(WHITE, 0.6),
        );
    }
    for u in [-33., 33.] {
        let p = v(u, 34., 17.);
        rod(m, p, p + Vec3::Z * 4., 4., STEEL);
    }
    m.pop();
    band(m, -239., 19., 64., 63., INK);
    m.pop();
    m.ball(elbow, v(59., 63., 61.), 14, 8, c(PLATE));
    gauntlet(m, elbow, wrist, s);
}

fn gauntlet(m: &mut Mesh, elbow: Vec3, wrist: Vec3, s: f32) {
    let d = limb(m, elbow, wrist);
    shell(
        m,
        &[
            (11., 53., 54., 53.),
            (-80., 62., 58., 62.),
            (-137., 57., 57., 55.),
            (-d + 6., 36., 38., 36.),
        ],
        12,
        CLOTH,
    );
    // Flexible inner elbow and segmented forearm gauntlet.
    for i in 0..3 {
        band(
            m,
            -18. - 18. * i as f32,
            9.,
            61. + i as f32,
            60. + i as f32,
            COAT,
        );
    }
    band(m, -92., 29., 65., 65., INK);
    band(m, -d + 36., 42., 48., 47., INK);
    band(m, -d + 45., 8., 49., 48., AMBER);
    m.obox(
        v(47. * s, -154., 0.),
        v(21., 153., 76.),
        z(-0.12 * s),
        c(PLATE),
    );
    m.obox(
        v(s * 60., -141., 0.),
        v(7., 87., 13.),
        z(-0.12 * s),
        c(WHITE),
    );
    m.pop();
}
// Keep the wrist and knuckles continuous while the fingers uncurl for a
// wall plant. The trigger hand always uses the closed end of this pose.
fn hand(m: &mut Mesh, s: f32, open: f32) {
    let bend = |closed: Vec3, extended: Vec3| closed.lerp(extended, open);
    oval(
        m,
        bend(v(s * 17., 0., 0.), v(0., -1., 0.)),
        bend(v(37., 47., 49.), v(46., 54., 24.)),
        INK,
    );
    m.obox(
        bend(v(s * 46., 0., -2.), v(0., 1., 20.)),
        v(12., 53., 52. + 16. * open),
        y(open * PI * 0.5),
        c(PLATE),
    );
    for i in 0..4 {
        let u = i as f32 - 1.5;
        let h = 31. - 19. * i as f32;
        let depth = if i == 0 && s > 0. { -52. } else { -35. };
        let length = [63., 78., 84., 76.][i];
        let root = bend(v(s * 33., h, -18.), v(u * 20., 31., 0.));
        let joint = bend(v(0., h, depth), v(u * 25., 31. + length * 0.55, -2.));
        let end = bend(v(-22. * s, h, depth + 14.), v(u * 28., 31. + length, -9.));
        rod(m, root, joint, 10., COAT);
        rod(m, joint, end, 9., PLATE);
        block(
            m,
            root + bend(v(s * 5., 0., -3.), Vec3::Z * 14.),
            v(14., 13., 15.),
            EDGE,
        );
    }
    let thumb = bend(v(0., 7., 17.), v(64., 18., -4.));
    rod(
        m,
        bend(v(26. * s, -14., 23.), v(27., -16., 0.)),
        thumb,
        14.,
        PLATE,
    );
    rod(
        m,
        thumb,
        bend(v(-25. * s, 28., 12.), v(75., 47., -12.)),
        12.,
        COAT,
    );
}

// Each weapon defines its own cheek weld, support grip and recoil geometry.
// Local +Z runs back toward the shoulder.
struct Weapon {
    id: u8,
    reach: f32,
    foregrip: Vec3,
    well: Vec3,
    cant: f32,
    raise: f32,
    kick: f32,
    accent: u32,
}
impl Weapon {
    fn equipped(p: &Pose) -> Self {
        let id = if p.weapon == 0 && p.pistol {
            1
        } else {
            p.weapon.min(5)
        };
        let (reach, foregrip, well, cant, raise, kick, accent) = match id {
            1 => (
                465.,
                v(-39., -18., -37.),
                v(-12., -116., 10.),
                -0.08,
                -13.,
                0.24,
                0xff6434,
            ),
            2 => (
                273.,
                v(-18., 22., -295.),
                v(-10., -79., -137.),
                -0.035,
                10.,
                0.12,
                0x35e3dd,
            ),
            3 => (
                299.,
                v(-15., 23., -259.),
                v(-16., -53., -119.),
                0.035,
                21.,
                0.28,
                0xf4b854,
            ),
            4 => (
                222.,
                v(-18., 2., -198.),
                v(-10., -91., -121.),
                -0.27,
                -28.,
                0.14,
                0xe04e8a,
            ),
            5 => (
                436.,
                v(-31., -27., -26.),
                v(-42., 67., -79.),
                -0.12,
                9.,
                0.48,
                0xff5732,
            ),
            _ => (
                294.,
                v(-17., 11., -280.),
                v(-11., 6., -149.),
                0.,
                0.,
                0.19,
                AMBER,
            ),
        };
        Self {
            id,
            reach,
            foregrip,
            well,
            cant,
            raise,
            kick,
            accent,
        }
    }
    fn short(&self) -> bool {
        self.id == 1 || self.id == 5
    }
}

// Eight-sided machined shell with a narrow rim and a recessed end cap.
fn casing(m: &mut Mesh, at: Vec3, size: Vec3, bevel: f32, col: u32) {
    let r = size * 0.5;
    let b = bevel.min(r.min_element() * 0.8);
    let profile = [
        (r.x - b, r.y),
        (r.x, r.y - b),
        (r.x, b - r.y),
        (r.x - b, -r.y),
        (b - r.x, -r.y),
        (-r.x, b - r.y),
        (-r.x, r.y - b),
        (b - r.x, r.y),
    ];
    let point = |i: usize, s: f32, k: f32| {
        let (a, h) = profile[i % 8];
        at + v(a * k, h * k, r.z * s)
    };
    for i in 0..8 {
        m.quad(
            point(i, -1., 1.),
            point(i + 1, -1., 1.),
            point(i + 1, 1., 1.),
            point(i, 1., 1.),
            c(col),
        );
        for s in [-1., 1.] {
            let tip = at + Vec3::Z * (r.z + 1.6) * s;
            let a = point(i, s, 0.88) + Vec3::Z * 1.6 * s;
            let b = point(i + 1, s, 0.88) + Vec3::Z * 1.6 * s;
            m.quad(point(i, s, 1.), point(i + 1, s, 1.), b, a, c(EDGE));
            m.tri(tip, a, b, c(col));
        }
    }
}

fn hardware(m: &mut Mesh, at: Vec3, size: Vec3, col: u32) {
    m.cuboid(
        at,
        size,
        if matches!(col, RUBBER | RED | AMBER) {
            c(col)
        } else {
            Mat::metal(col)
        },
    );
}
fn tube_z(m: &mut Mesh, h: f32, from: f32, to: f32, r: f32, col: u32) {
    m.tube(v(0., h, from), v(0., h, to), r, r, 12, Mat::metal(col));
}
fn magazine(m: &mut Mesh, id: u8, accent: u32) {
    let (w, h, d, rake) = match id {
        1 => (30., 132., 35., -0.22),
        2 => (46., 168., 70., 0.21),
        3 => (54., 109., 95., 0.06),
        _ => (36., 191., 48., 0.16),
    };
    m.push(Vec3::ZERO, x(rake), 1.);
    casing(m, Vec3::ZERO, v(w, h, d), 4., PLATE);
    for j in 0..3 {
        hardware(
            m,
            v(0., 0., (j as f32 - 1.) * d * 0.24),
            v(w + 3., h * 0.68, d * 0.12),
            INK,
        );
    }
    hardware(m, v(0., -h * 0.39, 0.), v(w + 4., 8., d + 3.), accent);
    hardware(m, v(0., -h * 0.5, 0.), v(w + 8., 16., d + 6.), RUBBER);
    m.pop();
}

fn optic(m: &mut Mesh, scope: bool, accent: u32, first: bool) {
    if first && scope {
        view::scope(m, accent);
    } else if scope {
        for d in [-197., -48.] {
            hardware(m, v(0., 132., d), v(51., 39., 21.), INK);
            tube_z(m, 158., d - 12., d + 12., 34., EDGE);
            for side in [-1., 1.] {
                hardware(m, v(29. * side, 139., d), v(14., 12., 19.), STEEL);
            }
        }
        tube_z(m, 158., -280., 28., 25., INK);
        m.tube(
            v(0., 158., -223.),
            v(0., 158., -273.),
            25.,
            44.,
            16,
            Mat::metal(COAT),
        );
        tube_z(m, 158., -324., -272., 44., RUBBER);
        tube_z(m, 158., -301., -292., 45., accent);
        tube_z(m, 158., -327., -324., 35., 0x236790);
        tube_z(m, 158., -27., 51., 36., COAT);
        for i in 0..6 {
            let d = -21. + 10. * i as f32;
            tube_z(m, 158., d, d + 4., 38., INK);
        }
        tube_z(m, 158., 41., 52., 39., INK);
        tube_z(m, 158., 52., 55., 31., 0x142e50);
        tube_z(m, 158., 56., 57., 23., 0x306376);
        m.ball(
            v(-11., 169., 57.),
            v(8., 6., 2.),
            8,
            4,
            Mat::lit(0xb1ffff, 1.2),
        );
        m.cuboid(v(0., 158., 58.), v(41., 2., 1.), Mat::lit(accent, 1.4));
        m.cuboid(v(0., 158., 58.), v(2., 41., 1.), Mat::lit(accent, 1.4));
        rod(m, v(0., 158., -113.), v(0., 204., -113.), 19., PLATE);
        rod(m, v(0., 198., -113.), v(0., 210., -113.), 22., EDGE);
        rod(m, v(0., 155., -113.), v(40., 155., -113.), 19., PLATE);
    } else {
        for s in [-1., 1.] {
            hardware(m, v(31. * s, 142., -68.), v(8., 51., 56.), RUBBER);
            bar(
                m,
                v(31. * s, 165., -68.),
                v(20. * s, 177., -68.),
                9.,
                53.,
                EDGE,
            );
            m.cuboid(
                v(31. * s, 143., -39.),
                v(4., 18., 3.),
                Mat::lit(accent, 0.8),
            );
        }
        hardware(m, v(0., 122., -68.), v(70., 12., 58.), RUBBER);
        hardware(m, v(0., 177., -68.), v(45., 8., 57.), COAT);
        if first {
            return;
        }
        m.cuboid(v(0., 150., -70.), v(8., 8., 4.), Mat::lit(accent, 2.));
        m.cuboid(
            v(0., 150., -70.),
            v(53., 44., 2.),
            Mat::new(0x7eddef).alpha(0.21),
        );
    }
}

fn longarm(m: &mut Mesh, p: &Pose, w: &Weapon, first: bool) -> Vec3 {
    let compact = w.id == 4;
    let marksman = w.id == 3;
    let paint = match w.id {
        2 => 0xc6d6dc,
        3 => 0xb99566,
        _ => 0x545977,
    };
    let (muzzle, shroud, stock) = match w.id {
        2 => (-626., -469., 240.),
        3 => (-838., -538., 270.),
        _ => (-390., -263., 181.),
    };
    if compact {
        for s in [-1., 1.] {
            bar(
                m,
                v(s * 16., 86., 10.),
                v(s * 16., 53., stock),
                11.,
                11.,
                STEEL,
            );
        }
    } else {
        bar(m, v(0., 87., 8.), v(0., 63., stock), 46., 41., PLATE);
        bar(m, v(0., 45., 6.), v(0., -17., stock), 24., 23., INK);
        bar(
            m,
            v(0., 84., stock * 0.46),
            v(0., 73., stock),
            63.,
            45.,
            paint,
        );
        hardware(m, v(0., 86., stock * 0.75), v(58., 33., 111.), COAT);
        bar(
            m,
            v(0., 57., stock * 0.68),
            v(0., -18., stock),
            26.,
            34.,
            PLATE,
        );
    }
    casing(m, v(0., 22., stock), v(53., 132., 31.), 10., RUBBER);
    hardware(m, v(0., 31., stock + 19.), v(39., 21., 5.), w.accent);
    // Receiver, reciprocating bolt, chamber, magazine well and rail.
    casing(m, v(0., 74., -79.), v(66., 70., 232.), 11., paint);
    casing(m, v(0., 46., -89.), v(60., 27., 219.), 6., PLATE);
    let mag = match w.id {
        2 => v(0., -34., -137.),
        3 => v(0., -21., -119.),
        _ => v(0., -54., -121.),
    };
    if !(0.19..0.76).contains(&p.reload) {
        m.push(mag, Quat::IDENTITY, 1.);
        magazine(m, w.id, w.accent);
        m.pop();
    }
    hardware(
        m,
        v(0., 25., mag.z),
        v(61., 31., if marksman { 115. } else { 72. }),
        RUBBER,
    );
    hardware(m, v(0., 82., -79.), v(69., 19., 115.), INK);
    hardware(
        m,
        v(35., 82., -79. + p.recoil * 36.),
        v(8., 15., 83.),
        STEEL,
    );
    rod(
        m,
        v(35., 82., -39. + p.recoil * 36.),
        v(58., 82., -39. + p.recoil * 36.),
        8.,
        INK,
    );
    for s in [-1., 1.] {
        hardware(m, v(35. * s, 58., -58.), v(5., 6., 126.), w.accent);
        for i in 0..4 {
            m.obox(
                v(s * 34., 80., 6. + i as f32 * 7.),
                v(4., 33., 4.),
                x(0.3),
                Mat::metal(PLATE),
            );
        }
        for d in [-177., -143., -15.] {
            rod(m, v(33. * s, 63., d), v(37. * s, 63., d), 5., INK);
        }
    }
    let rail = if compact { 184. } else { 305. };
    hardware(m, v(0., 111., 14. - rail * 0.5), v(39., 9., rail), INK);
    for i in 0..(rail / 14.) as usize {
        hardware(m, v(0., 118., 5. - 14. * i as f32), v(46., 6., 9.), EDGE);
    }
    if compact {
        hardware(m, v(0., 130., -7.), v(49., 15., 21.), INK);
        for s in [-1., 1.] {
            m.cuboid(
                v(s * 16., 138., -1.),
                Vec3::splat(9.),
                Mat::lit(w.accent, 1.2),
            );
        }
    } else {
        optic(m, marksman, w.accent, first);
    }

    let mid = 0.5 * (shroud - 189.);
    casing(m, v(0., 75., mid), v(60., 68., -shroud - 189.), 11., PLATE);
    hardware(m, v(0., 94., mid), v(64., 25., -shroud - 192.), paint);
    for j in 0..((-shroud - 198.) / 25.) as usize {
        hardware(m, v(0., 94., -211. - j as f32 * 25.), v(67., 11., 16.), INK);
    }
    hardware(m, v(0., 67., shroud + 14.), v(64., 69., 17.), w.accent);
    if compact {
        m.obox(v(0., -2., -205.), v(38., 98., 48.), x(0.16), c(INK));
        hardware(m, v(0., 113., shroud), v(21., 53., 18.), PLATE);
        hardware(m, v(0., 141., shroud), v(12., 8., 14.), w.accent);
    } else if marksman {
        for side in [-1., 1.] {
            rod(
                m,
                v(24. * side, 52., -492.),
                v(34. * side, 16., -352.),
                9.,
                EDGE,
            );
            rod(
                m,
                v(34. * side, 16., -352.),
                v(34. * side, 13., -329.),
                13.,
                INK,
            );
        }
    } else {
        rod(m, v(38., 63., -347.), v(38., 63., -488.), 17., COAT);
        rod(m, v(38., 63., -471.), v(38., 63., -494.), 19., INK);
        m.tube(
            v(38., 63., -493.),
            v(38., 63., -495.),
            12.,
            12.,
            10,
            Mat::lit(0xcaffff, 1.1),
        );
    }
    tube_z(m, 79., shroud + 18., muzzle, 16., STEEL);
    tube_z(m, 79., shroud + 17., shroud - 42., 23., RUBBER);
    tube_z(
        m,
        79.,
        muzzle + if marksman { 178. } else { 65. },
        muzzle,
        if marksman { 29. } else { 23. },
        INK,
    );
    for d in [8., 24., 40.] {
        tube_z(
            m,
            79.,
            muzzle + d,
            muzzle + d + 6.,
            if marksman { 30. } else { 24. },
            EDGE,
        );
    }
    tube_z(m, 79., muzzle, muzzle - 1., 12., 0x03050a);
    v(0., 79., muzzle - 1.)
}
fn revolver(m: &mut Mesh, p: &Pose) -> Vec3 {
    casing(m, v(0., 71., -30.), v(43., 76., 119.), 11., STEEL);
    casing(m, v(0., 88., -171.), v(45., 57., 243.), 10., 0xf3e7d0);
    tube_z(m, 89., -288., -309., 24., INK);
    tube_z(m, 89., -306., -310., 14., 0x000003);
    tube_z(m, 63., -120., -279., 17., PLATE);
    hardware(m, v(0., 118., -139.), v(28., 10., 301.), PLATE);
    hardware(m, v(0., 129., -282.), v(12., 15., 17.), RED);
    for side in [-1., 1.] {
        hardware(m, v(14. * side, 124., -12.), v(9., 14., 27.), INK);
        m.cuboid(
            v(14. * side, 126., 2.),
            v(6., 7., 3.),
            Mat::lit(0xff5732, 1.8),
        );
    }
    for j in 0..6 {
        hardware(m, v(0., 104., -267. + j as f32 * 19.), v(48., 9., 12.), INK);
    }
    m.push(
        v(-57. * (p.reload * PI).sin(), 67., -77.),
        z(TAU / 5. * p.recoil + TAU * p.reload),
        1.,
    );
    tube_z(m, 0., -39., 39., 36., RUBBER);
    for j in 0..5 {
        m.push(Vec3::ZERO, z(j as f32 * TAU / 5.), 1.);
        hardware(m, v(0., 35., 1.), v(16., 6., 61.), EDGE);
        rod(m, v(0., 23., 38.), v(0., 23., 42.), 10., AMBER);
        m.pop();
    }
    m.pop();
    v(0., 89., -310.)
}

// Origin lies at the grip. Muzzle and fore-end are expressed relative to it.
fn gun(m: &mut Mesh, p: &Pose, pump: f32, w: &Weapon, first: bool) -> Vec3 {
    m.obox(v(0., -7., 0.), v(36., 137., 49.), x(-0.25), c(INK));
    hardware(m, v(0., -73., 18.), v(43., 15., 60.), RUBBER);
    bar(m, v(0., 12., -22.), v(0., 12., -79.), 11., 12., INK);
    hardware(m, v(0., 32., -77.), v(12., 45., 11.), INK);
    hardware(m, v(0., 34., -46.), v(9., 23., 7.), STEEL);
    if (2..=4).contains(&w.id) {
        return longarm(m, p, w, first);
    }
    if w.id == 5 {
        return revolver(m, p);
    }
    if w.id == 1 {
        let slide = p.recoil * 42.;
        hardware(m, v(0., 52., -72.), v(37., 34., 200.), RUBBER);
        rod(m, v(0., 73., -20.), v(0., 73., -179.), 13., INK);
        rod(m, v(0., 73., -177.), v(0., 73., -180.), 8., 0x010105);
        m.push(Vec3::Z * slide, Quat::IDENTITY, 1.);
        hardware(m, v(0., 76., -65.), v(42., 32., 211.), STEEL);
        hardware(m, v(0., 92., -64.), v(32., 6., 213.), PLATE);
        for j in 0..5 {
            m.obox(
                v(0., 73., j as f32 * 9. - 5.),
                v(44., 30., 5.),
                x(0.3),
                Mat::metal(PLATE),
            );
        }
        for s in [-1., 1.] {
            hardware(m, v(13. * s, 99., 31.), v(9., 11., 15.), INK);
            m.cuboid(v(13. * s, 99., 39.), v(5., 6., 2.), Mat::lit(0xf96238, 1.5));
        }
        hardware(m, v(0., 100., -162.), v(7., 11., 11.), RED);
        m.pop();
        v(0., 73., -180.)
    } else {
        // Folding shoulder stock, receiver, heat shield, twin tubes and brake.
        bar(m, v(0., 78., 16.), v(0., 45., 254.), 38., 31., PLATE);
        bar(m, v(0., 22., 8.), v(0., -13., 248.), 26., 19., INK);
        hardware(m, v(0., 10., 257.), v(58., 136., 32.), RUBBER);
        hardware(m, v(0., 10., 272.), v(61., 121., 14.), INK);
        m.obox(v(0., 65., 182.), v(54., 41., 116.), x(0.14), c(CLOTH));
        hardware(m, v(0., 69., -86.), v(64., 71., 259.), PLATE);
        hardware(m, v(0., 91., -87.), v(65., 33., 255.), EDGE);
        hardware(m, v(0., 116., -72.), v(49., 13., 218.), INK);
        for i in 0..15 {
            hardware(m, v(0., 125., 26. - i as f32 * 14.), v(53., 8., 8.), CLOTH);
        }
        hardware(m, v(34., 82., -119.), v(5., 30., 103.), INK);
        hardware(m, v(37., 83., -114.), v(4., 21., 82.), STEEL);
        hardware(m, v(0., 61., -7.), v(68., 10., 78.), AMBER);
        for s in [-1., 1.] {
            hardware(m, v(s * 29., 140., -68.), v(8., 58., 52.), RUBBER);
            hardware(m, v(s * 28., 142., -41.), v(4., 24., 3.), AMBER);
        }
        hardware(m, v(0., 172., -68.), v(65., 9., 52.), COAT);
        if !first {
            m.cuboid(
                v(0., 147., -70.),
                v(49., 42., 2.),
                Mat::new(0x6dd6ed).alpha(0.18),
            );
            m.cuboid(v(0., 149., -71.), Vec3::splat(5.), Mat::lit(0xff2729, 2.));
        }
        rod(m, v(0., 82., -196.), v(0., 82., -646.), 20., RUBBER);
        rod(m, v(0., 35., -200.), v(0., 35., -565.), 18., COAT);
        rod(m, v(0., 35., -550.), v(0., 35., -581.), 22., INK);
        rod(m, v(0., 82., -596.), v(0., 82., -654.), 25., EDGE);
        rod(m, v(0., 82., -647.), v(0., 82., -670.), 26., INK);
        rod(m, v(0., 82., -665.), v(0., 82., -672.), 17., 0x020307);
        hardware(m, v(0., 67., -543.), v(43., 99., 19.), PLATE);
        m.cuboid(
            v(0., 122., -543.),
            v(10., 10., 16.),
            Mat::lit(0xff5031, 1.8),
        );
        hardware(m, v(0., 87., -313.), v(53., 47., 211.), PLATE);
        for i in 0..8 {
            hardware(m, v(0., 89., -244. - 20. * i as f32), v(56., 19., 12.), INK);
        }
        m.push(v(0., 28., -342. + pump), Quat::IDENTITY, 1.);
        hardware(m, Vec3::ZERO, v(62., 61., 221.), COAT);
        for j in 0..13 {
            hardware(m, v(0., -8., j as f32 * 16. - 96.), v(67., 54., 8.), INK);
        }
        hardware(m, v(0., 0., -100.), v(70., 62., 13.), AMBER);
        m.pop();
        v(0., 82., -672.)
    }
}

/// Simulation supplies the animation state so multiple views of a replay
/// produce exactly the same pose, regardless of render cadence.
fn player_pose(g: &crate::game::Game, t: f32) -> Pose {
    let motion = &g.movement;
    let f = &motion.follow;
    let yaw = crate::motion::body_yaw(g);
    // Lower the outgoing weapon first. Both grips meet at the same transfer
    // pose as the new weapon takes over. A buffered shot can still fire early.
    let swapping = motion.draw > 0.5 && g.recoil < 1.;
    let weapon = if swapping {
        f.previous_weapon
    } else {
        g.weapon_id()
    };
    let draw = if g.recoil == 1. {
        0.
    } else {
        (PI * motion.draw).sin().max(0.)
    };
    Pose {
        pos: g.pos,
        yaw,
        pitch: g.pitch,
        time: t,
        stride: g.stride,
        speed: ease(motion.sprint),
        travel: y(yaw) * motion.travel,
        span: crate::gait::length(motion.cadence),
        dash: ease(motion.stance),
        draw,
        vault: motion.vault_pose,
        recoil: g.recoil,
        reload: if swapping {
            f.previous_reload
        } else {
            g.reload
        },
        pistol: weapon == 1,
        weapon,
        aim: ease(g.aim),
        air: motion.flight,
        vy: motion.velocity_y,
        climb: motion.wall_pose,
        land: motion.landing,
    }
}

pub fn player(m: &mut Mesh, g: &crate::game::Game, t: f32) -> Vec3 {
    rig(m, &player_pose(g, t), &g.movement.follow)
}

pub fn draw(m: &mut Mesh, p: &Pose) -> Vec3 {
    let wind = y(-p.yaw) * p.travel * p.speed;
    rig(
        m,
        p,
        &Follow {
            trail: wind,
            pace: wind,
            hem: wind,
            ready: ease(p.recoil * 2.2),
            load: p.recoil,
            kick: p.recoil,
            ..Default::default()
        },
    )
}

fn rig(m: &mut Mesh, p: &Pose, f: &Follow) -> Vec3 {
    let a = Action::sample(p, f);
    let w = Weapon::equipped(p);
    let root = y(-p.yaw);
    m.push(p.pos, root, 0.001);
    let ground = (1. - a.wall - a.crest - a.flight) * (1. - a.impact);
    let draw = ease(p.draw);
    let aim_load = ground * p.aim * (1. - draw);
    let scope = if w.id == 3 { aim_load } else { 0. };
    let brace = match w.id {
        1 => 0.16,
        2 => 0.08,
        3 => 0.84,
        4 => 0.32,
        5 => 0.55,
        _ => 0.48,
    };
    let run = ease((p.span - 1.45) / 2.25);
    let weight = p.speed * ground * (1. - p.dash);
    let counter = (p.stride + 0.49).cos() * weight;
    let sway = (p.stride - 0.69).cos() * weight;
    let bob = -crate::gait::compression(p.stride, p.span) * weight * (1. - 0.38 * p.aim);
    let carry = (1. - p.aim) * (1. - f.ready) * weight;

    let breath = (p.time * 2.75).sin() * (1. - p.speed);
    let reload = (p.reload * PI).sin().max(0.) * (1. - draw);
    let carry = carry * (1. - ease(reload * 2.));
    let beat = a.cycle.sin();
    let drive = a.drive * ground;
    let turn = a.turn * ground;
    let pelvis = v(
        29. * sway + 36. * a.wall * beat + 73. * a.crest - 34. * drive.x,
        921. + (22. + 25. * run) * bob - 40. * weight + 4. * breath
            - 53. * drive.length_squared()
            - 97. * p.land.min(0.)
            - 194. * p.dash * (1. - a.wall - a.crest)
            - a.flight * (52. + 18. * a.rise)
            + a.wall * (-77. + 22. * beat)
            - 185. * a.crest
            - 255. * a.impact
            - 38. * brace * aim_load,
        134. * a.wall + 117. * a.crest + 76. * a.impact - 36. * drive.z,
    );
    let hips = y(
        -0.18 + 0.26 * counter * (-p.travel.z) - 0.45 * weight * p.travel.x.abs()
            + a.wall * (0.18 + 0.23 * beat)
            + 0.46 * a.crest
            + 0.35 * a.flight
            + 0.35 * turn,
    ) * z(0.16 * a.wall * beat + 0.29 * a.crest + 0.06 * sway);
    let legs = [(-1., f.feet[0]), (1., f.feet[1])].map(|(side, plant)| {
        (
            side,
            hips * v(side * 91., 0., 0.),
            boot_pose(side, p, &a).planted(plant),
        )
    });
    // Lower the pelvis before lifting a planted heel. Gradually release
    // the support constraint as the toes leave the ground.
    let mut settle = 0_f32;
    for (_, offset, boot) in legs {
        let delta = pelvis + offset - boot.ankle;
        let extension = (delta.length() - 848.).max(0.);
        let support = 1. - ease((boot.ankle.y - 120.) / 125.);
        settle = settle.max(support * extension * extension / (extension + 9.));
    }
    let pelvis = pelvis - Vec3::Y * settle.min(48.) * ground;
    for (s, offset, boot) in legs {
        leg(m, pelvis + offset, boot, s, p, &a);
    }
    let twist = -0.39
        + ground
            * (1. - draw)
            * match w.id {
                1 => 0.12,
                3 => -0.10,
                4 => 0.09,
                5 => 0.04,
                _ => 0.,
            }
        - (0.12 + 0.14 * carry) * counter
        + 0.18 * carry
        + 0.07 * p.aim
        + 0.28 * reload
        + 0.12 * turn
        + 0.06 * f.load
        + a.wall * (0.32 - 0.16 * beat)
        + 0.26 * a.crest
        - 0.14 * a.flight;
    let lean = (-0.053 + (0.10 + 0.17 * run) * weight * p.travel.z + 0.042 * bob - 0.53 * p.dash
        + 0.085 * f.load
        + 0.19 * drive.z
        + 0.18 * p.pitch)
        * (1. - a.wall - a.crest)
        + a.flight * (-0.21 * a.rise + 0.11 * a.fall)
        - 0.24 * a.wall
        - 0.65 * a.crest
        - 0.46 * a.impact
        - 0.10 * brace * aim_load;
    let roll = 0.051 * sway
        - 0.17 * weight * p.travel.x
        - 0.09 * p.dash
        - 0.072 * scope
        - 0.17 * drive.x
        - 0.076 * turn * weight
        + 0.09 * a.wall * beat
        + 0.49 * a.crest
        + a.flight * (0.13 - 0.23 * a.fall)
        + 0.13 * a.impact;
    let body = x(lean) * z(roll) * y(twist);
    let torso = |u, h, d| pelvis + body * v(u, h, d);
    m.push(pelvis, body, 1.);
    jacket(m, p, &a);
    m.pop();
    let neck = torso(0., 503., -7.);
    let head = neck
        + v(
            13. * p.aim + 18. * scope,
            168. - 16. * bob - 21. * p.aim - 42. * p.dash - 31. * a.impact - 45. * a.crest,
            -35. - 31. * p.speed - 64. * p.dash - 34. * a.crest,
        );
    rod(m, neck - Vec3::Y * 55., head, 54., SKIN);
    m.push(neck, z(0.06 * sway) * x(lean * 0.55), 1.);
    scarf(m, p, &a);
    m.pop();
    let look = x(
        0.72 * p.pitch - 0.23 * reload + 0.04 * f.load - 0.05 * drive.z
            + 0.019 * breath
            + (1. - p.aim)
                * (0.43 * a.wall + 0.12 * a.flight * a.rise
                    - 0.27 * a.flight * a.fall
                    - 0.32 * a.impact
                    - 0.16 * a.crest),
    ) * y(-0.035 - 0.055 * (p.time * 1.9).sin() * (1. - p.aim))
        * z(-0.09 * p.aim + 0.03 * sway + 0.42 * roll);
    m.push(head, look, 1.);
    portrait(m, p, &a, root * look);
    hair(m, p, &a);
    m.pop();
    if p.draw < 0. {
        m.pop();
        return p.pos;
    }

    let shoulders = [torso(-169., 403., -40.), torso(181., 405., 0.)];
    // The bolt reacts immediately, followed by barrel rise, shoulder load
    // and a small settling motion. The muzzle is still on line at ignition.
    let age = 1. - p.recoil;
    let kick = f.kick * w.kick * (1. - 0.28 * p.aim);
    let free = (1. - p.aim) * (1. - f.ready) * (1. - ease(reload * 3.));
    // Blend the authored angles before composing the rotation. This avoids
    // switching quaternion hemispheres on a steeply pitched side vault.
    let normal = v(
        p.pitch + kick + 0.014 * ground * (1. - p.aim) * ((p.time * 2.75).sin() + sway)
            - 0.044 * free
            - carry * (0.24 + 0.089 * sway)
            + 0.69 * reload
            - 0.37 * p.dash,
        -0.068 + 0.082 * p.aim + carry * (0.38 + 0.106 * counter) + 0.22 * reload - 0.12 * p.dash
            + 0.075 * turn * free,
        -0.72 * reload - 0.13 * p.dash - 0.29 * carry + w.cant * (1. - p.aim) - kick * 0.11,
    );
    let angles = normal
        .lerp(
            a.blend(
                normal,
                v(0.15 - 0.25 * a.rise, -0.29, -0.38),
                v(1.26 + 0.05 * beat, -0.54, -0.45),
                v(1.11, -1.31, -0.52),
                v(0.34, -0.31, -0.34),
            ),
            free,
        )
        .lerp(v(-0.86, 0.17, -0.52), draw);
    let orient = |r: Vec3| y(r.y) * x(r.x) * z(r.z);
    let aim = orient(angles);
    let grip = aim
        * v(
            78. - 73. * p.aim - 36. * carry,
            -43. + 35. * p.aim - 9. * bob + w.raise - carry * (78. + 50. * counter),
            -w.reach + carry * (36. + 74. * counter) + 293. * kick + 83. * reload + 50. * p.dash,
        );
    let grip = grip.lerp(
        a.blend(
            grip,
            v(204., -101., -328.),
            v(189., -99. + 59. * beat, -150.),
            v(361., 77., 166.),
            v(184., -194., -235.),
        ),
        free,
    );
    // Stabilize the sight while the pelvis continues absorbing each step.
    let steady = v(-21. * sway, -(12. + 13. * run) * bob, 0.) * p.aim;
    let grip = shoulders[1] + (grip + steady).lerp(v(94., -234., -193.), draw);
    let pump = if w.id == 0 {
        90. * (PI * ease((age - 0.21) / 0.79)).sin()
    } else {
        0.
    };
    let cradle = if w.short() || w.id == 4 { 0.25 } else { 1.14 };
    let support_orient = aim * x(0.08 + reload * 0.42) * z(cradle * (1. - reload));
    let support_offset = aim * (w.foregrip + Vec3::Z * pump);
    let wrist = v(-35., -9., 43.);
    // Bring the rifle in before the support elbow can hyperextend. Allow
    // the clavicle 36 mm of forward travel at the end of the reach.
    let left = grip + support_offset + support_orient * wrist - shoulders[0];
    let release = (a.flight + a.wall + a.crest + a.impact) * free;
    let swing = if w.short() { carry * run } else { 0. };
    let bound = (1. - release) * (1. - swing) * (1. - ease(reload * 2.)) * (1. - draw);
    let grip = grip + (soft_reach(left, 599., 40.) - left) * bound;
    m.push(grip, aim, 1.);
    let muzzle = grip + aim * gun(m, p, pump, &w, false);
    hand(m, 1., 0.);
    m.pop();
    let support = grip + support_offset;
    let pocket = torso(-109., 71., -177.);
    let insert = grip + aim * w.well;
    let hand_l = if p.reload < 0.32 {
        support.lerp(pocket, ease(p.reload / 0.32))
    } else if p.reload < 0.76 {
        let k = (p.reload - 0.32) / 0.44;
        pocket.lerp(insert, ease(k)) - v(44., 100., 80.) * (PI * k).sin()
    } else {
        insert.lerp(support, ease((p.reload - 0.76) / 0.24))
    };
    // Toes and fingertips move in counterphase on a wall. The same hand
    // presses down at the crest, then extends for balance in free fall.
    let cycle_cos = a.cycle.cos();
    let wall_hand = v(
        -211. - 57. * cycle_cos.max(0.),
        1590. + 221. * beat,
        -330. + 91. * cycle_cos.max(0.),
    );
    let free_hand = shoulders[0] + v(-429., -209. + 396. * a.fall, 116. + 94. * a.rise);
    // Motion's vault parabola peaks 160 mm above the lip under 32 m/s².
    // Estimate the contact height from vertical speed, then push away.
    let lip = (p.vy.max(0.).powi(2) * 1000. / 64. - 160.).clamp(408., 1280.);
    let hand_l = hand_l.lerp(
        shoulders[0] + v(-101., -225. + 168. * counter, -144. - 311. * counter),
        swing,
    );
    let hand_l = hand_l
        .lerp(
            a.blend(
                hand_l,
                free_hand,
                wall_hand,
                v(-335., lip + 28., -326. + 103. * (1. - a.rise)),
                v(-498., 537., -363.),
            ),
            free,
        )
        .lerp(shoulders[0] + v(114., -227., -201.), draw);
    let open = ease(release) * (1. - draw);
    let palm_angles = a.blend(
        angles,
        v(-0.83, 0., 1.89 - 0.75 * a.fall),
        v(0., 0., 0.08 - 0.16 * beat),
        v(-1.48, 0., 0.33),
        v(-1.11, 0., 0.62),
    );
    let q = orient(
        angles
            .lerp(palm_angles, free)
            .lerp(v(-0.23, -0.46, 0.46), draw),
    ) * x((0.08 + reload * 0.42) * (1. - release) * (1. - draw))
        * z(cradle * (1. - reload) * (1. - release) * (1. - draw));
    let socket = q * wrist.lerp(v(0., -49., 12.), open);
    let left = hand_l + socket - shoulders[0];
    // A partially released grip can still be out of reach when a rapid
    // change of state interrupts a reload. Bound clavicle travel too.
    let left = soft_reach(left.lerp(soft_reach(left, 599., 38.), 1. - bound), 603., 4.);
    let hand_l = shoulders[0] + left - socket;
    m.push(hand_l, q, 1.);
    hand(m, -1., open);
    if p.reload > 0.31 && p.reload < 0.76 {
        if (1..=4).contains(&w.id) {
            magazine(m, w.id, w.accent);
        } else if w.id == 5 {
            tube_z(m, 0., -32., 12., 32., AMBER);
            tube_z(m, 0., 11., 28., 29., INK);
        } else {
            rod(m, v(0., 0., -47.), v(0., 0., 38.), 13., RED);
            rod(m, v(0., 0., 23.), v(0., 0., 39.), 14., AMBER);
        }
    }
    m.pop();
    let shoulder = shoulders[0] + left - soft_reach(left, 566., 16.);
    arm(m, shoulder, hand_l + socket, -1.);
    let trigger = grip + aim * v(31., -14., 42.);
    arm(m, shoulders[1], trigger, 1.);
    #[cfg(test)]
    {
        assert!(shoulder.distance(shoulders[0]) < 44.);
        assert!(trigger.distance(shoulders[1]) < 568.);
    }
    m.pop();
    p.pos + root * muzzle * 0.001
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Input};
    use sapphire_math::Vec2;

    fn climbing() -> Pose {
        Pose {
            pos: Vec3::ZERO,
            yaw: 0.,
            pitch: 0.,
            time: 0.,
            stride: 0.,
            speed: 0.,
            span: 2.,
            travel: Vec3::NEG_Z,
            draw: 0.,
            vault: 0.,
            dash: 0.,
            recoil: 0.,
            reload: 0.,
            pistol: false,
            weapon: 0,
            aim: 0.,
            air: 1.,
            vy: 7.6,
            climb: 1.,
            land: 0.,
        }
    }

    #[test]
    fn stationary_pose_has_finite_geometry() {
        let mut m = Mesh::default();
        let p = Pose {
            span: 0.,
            travel: Vec3::ZERO,
            air: 0.,
            climb: 0.,
            vy: 0.,
            ..climbing()
        };
        draw(&mut m, &p);
        assert!(
            m.vertices
                .iter()
                .all(|v| Vec3::from(v.pos).is_finite() && Vec3::from(v.normal).is_finite())
        );
    }

    #[test]
    fn contact_follows_the_road_through_a_turn_and_releases_on_jump() {
        let mut g = Game::new(7);
        g.map.pads.clear();
        let mut checked = [0; 2];
        let mut movement = Input {
            movement: Vec2::Y,
            ..Default::default()
        };
        for _ in 0..64 {
            g.yaw += 0.015;
            crate::motion::tick(&mut g, &movement);
            let p = player_pose(&g, 0.);
            let a = Action::sample(&p, &g.movement.follow);
            for (i, side) in [-1., 1.].into_iter().enumerate() {
                let plant = g.movement.follow.feet[i];
                if let Some((point, yaw)) = plant.anchor {
                    if yaw == p.yaw {
                        continue;
                    }
                    let boot = boot_pose(side, &p, &a).planted(plant);
                    let toe = p.pos + y(-p.yaw) * boot.toe() * 0.001;
                    assert!((point - toe).with_y(0.).length() < 0.001);
                    checked[i] += 1;
                }
            }
        }
        assert!(checked.iter().all(|n| *n > 4), "{checked:?}");
        movement.jump = true;
        crate::motion::tick(&mut g, &movement);
        assert!(g.movement.follow.feet.iter().all(|f| f.anchor.is_none()));
    }

    #[test]
    fn two_bone_reach_stays_continuous_under_extension() {
        for (limit, band, l1, l2) in [(566., 16., 303., 265.), (869., 22., 437., 434.)] {
            let mut last = None::<Vec3>;
            for i in 0..=800 {
                let end = soft_reach(Vec3::NEG_Y * (limit - 100. + i as f32 * 0.5), limit, band);
                let joint = hinge(Vec3::ZERO, end, Vec3::NEG_Z, l1, l2);
                assert!((joint.length() - l1).abs() < 0.001);
                assert!((end.distance(joint) - l2).abs() < 0.001);
                assert!(last.is_none_or(|p| p.distance(joint) < 2.));
                last = Some(joint);
            }
        }
    }

    #[test]
    fn swap_lowers_the_old_weapon_and_keeps_the_muzzle_repeatable() {
        let mut g = Game::new(7);
        let mut mesh = Mesh::default();
        crate::motion::tick(&mut g, &Input::default());
        let old = g.weapon_id();
        let target = u8::from(old == 0);
        g.armory.owned[target as usize] = true;
        g.equip(target);
        assert_eq!(player_pose(&g, 0.).weapon, old);
        let mut lowest = f32::MAX;
        for _ in 0..10 {
            crate::motion::tick(&mut g, &Input::default());
            mesh.vertices.clear();
            let muzzle = player(&mut mesh, &g, 0.);
            lowest = lowest.min(muzzle.y);
            assert!(
                mesh.vertices
                    .iter()
                    .all(|v| Vec3::from_array(v.pos).is_finite())
            );
            mesh.vertices.clear();
            assert_eq!(muzzle, player(&mut mesh, &g, 0.));
        }
        assert_eq!(player_pose(&g, 0.).weapon, target);
        assert!(player(&mut mesh, &g, 0.).y - lowest > 0.24);
    }

    #[test]
    fn aim_and_traversal_blend_with_continuous_geometry() {
        let mut m = Mesh::default();
        for weapon in 0..6 {
            for pitch in [-1.05, 0.82] {
                let mut p = Pose {
                    weapon,
                    pitch,
                    speed: 1.,
                    span: 4.,
                    travel: Vec3::X,
                    stride: 1.7,
                    ..climbing()
                };
                let mut last = None::<Vec3>;
                for frame in 0..=24 {
                    let u = frame as f32 / 24.;
                    p.vault = u;
                    p.climb = 1. - u;
                    p.aim = ease(u);
                    m.vertices.clear();
                    let muzzle = draw(&mut m, &p);
                    assert!(
                        m.vertices
                            .iter()
                            .all(|vertex| Vec3::from_array(vertex.pos).is_finite()
                                && Vec3::from_array(vertex.normal).is_finite())
                    );
                    assert!(
                        last.is_none_or(|old| old.distance(muzzle) < 0.24),
                        "weapon {weapon} pitch {pitch} frame {frame}"
                    );
                    last = Some(muzzle);
                }
            }
        }
    }

    #[test]
    fn climbing_keeps_a_boot_on_the_wall() {
        // The controller holds the root 36 cm off a wall during ascent.
        let mut m = Mesh::default();
        let mut p = climbing();
        for i in 0..32 {
            p.stride = i as f32 * TAU / 32.;
            m.vertices.clear();
            draw(&mut m, &p);
            let reach = m
                .vertices
                .iter()
                .filter(|v| v.pos[1] < 0.7)
                .map(|v| -v.pos[2])
                .fold(0.0, f32::max);
            assert!((0.34..=0.37).contains(&reach), "wall reach {reach}");
        }
    }

    #[test]
    fn traversal_preserves_local_weapon_socket() {
        let mut m = Mesh::default();
        for (climb, vy, air, land) in [
            (0., 26.6, 0.1, 0.),
            (0., -32., 1., 0.),
            (1., 7.6, 0.5, 0.),
            (0.5, 6., 0.3, 0.),
            (0., 0., 0., 1.),
        ] {
            for weapon in 0..6 {
                let pistol = weapon == 1;
                let mut p = Pose {
                    climb,
                    vy,
                    air,
                    land,
                    pistol,
                    weapon,
                    ..climbing()
                };
                m.vertices.clear();
                let local = draw(&mut m, &p);
                p.pos = v(-98., 16., 111.);
                p.yaw = 2.1;
                let world = draw(&mut m, &p);
                assert!(world.distance(p.pos + y(-p.yaw) * local) < 0.0001);
                assert!(
                    m.vertices
                        .iter()
                        .all(|vertex| Vec3::from(vertex.pos).is_finite()
                            && Vec3::from(vertex.normal).is_finite())
                );
            }
        }
    }
}
