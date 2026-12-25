//! MAW. The large mouth's paired tongues share one attack target but unwind independently.
use super::*;

const PELT: Mat = Mat::cloth(0x24212a);
const HIDE: Mat = Mat::flesh(0xa56b69);
const SINEW: Mat = Mat::flesh(0x874c53);
const LIP: Mat = Mat::flesh(0xbd7773);
const ROOT: Mat = Mat::flesh(0x722634);
const THROAT: Mat = Mat::skin(0x180813);
const SALIVA: Mat = Mat::eye(0xffe6dd, 0.38);
const RADII: Vec3 = v(0.373, 0.351, 0.362);

struct Motion {
    t: f32,
    wind: f32,
    snap: f32,
    attack: f32,
    fall: f32,
    lod: usize,
}

// Transport the radial axis along the curve so the dorsal stripe stays
// put when a tongue curls through vertical.
fn sweep(
    m: &mut Mesh,
    path: &[(Vec3, f32)],
    sides: usize,
    mut x: Vec3,
    material: impl Fn(usize, usize) -> Mat,
) {
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 10];
    for (j, &(at, r)) in path.iter().enumerate() {
        let (a, ra) = path[j.saturating_sub(1)];
        let (b, rb) = path[(j + 1).min(path.len() - 1)];
        let axis = (b - a).normalize_or(Vec3::NEG_Z);
        let y = axis.cross(x).normalize_or(axis.any_orthogonal_vector());
        x = y.cross(axis);
        let slope = axis * ((ra - rb) / b.distance(a).max(0.001));
        let mut next = prev;
        for (i, pt) in next[..sides].iter_mut().enumerate() {
            let (s, c) = (i as f32 * TAU / sides as f32).sin_cos();
            let radial = x * c + y * s;
            *pt = (at + radial * r, m.normal(radial + slope));
        }
        if j > 0 {
            for i in 0..sides {
                let k = (i + 1) % sides;
                let (a, na) = prev[i];
                let (b, nb) = prev[k];
                let (c, nc) = next[k];
                let (d, nd) = next[i];
                let mat = material(j, i);
                let start = m.vertices.len();
                if r == 0. {
                    m.tri(a, b, at, mat);
                } else {
                    m.quad(a, b, c, d, mat);
                }
                // Map the material over the entire muscle. The UVs supplied
                // by quad would repeat the vein field at every segment.
                for (idx, (pt, n)) in m.vertices[start..]
                    .iter_mut()
                    .zip([na, nb, nc, na, nc, nd])
                    .enumerate()
                {
                    pt.normal = n.to_array();
                    let (du, dv) = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)][idx];
                    pt.data[2] = (i + du) as f32 / sides as f32;
                    pt.data[3] = (j - 1 + dv) as f32 / (path.len() - 1) as f32;
                }
            }
        }
        prev = next;
    }
}

fn bristle(m: &mut Mesh, p: Vec3, direction: Vec3, drift: Vec3, k: usize) {
    let w = direction.cross(drift).normalize_or(Vec3::X) * (0.004 + 0.002 * (k % 4) as f32);
    let col = [0x514449, 0x141018, 0x38303a, 0x736253, 0x211923][k % 5];
    m.tri(p - w, p + w, p + direction + drift, Mat::cloth(col));
}

fn abdomen(m: &mut Mesh, body: Vec3, d: &Motion) {
    let pulse = (3.2 * d.t).sin() * 0.008 * (1. - d.fall);
    let r = v(0.378 + pulse, 0.352 + pulse, 0.529);
    // Let the thorax dip into its windup without dragging the abdomen
    // through the floor. The abdomen pivots at the pedicel.
    let center = v(
        body.x,
        0.445 + (body.y - 0.62) * 0.16 - 0.084 * d.fall,
        body.z + 0.546,
    );
    m.push(center, rx(0.24 - 0.31 * d.fall), 1.);
    m.ball(
        Vec3::ZERO,
        r,
        [22, 14, 10, 7][d.lod],
        [13, 9, 6, 4][d.lod],
        PELT,
    );
    // Mirrored russet chevrons break up into tufts at their outer edges.
    if d.lod < 3 {
        for side in [-1., 1.] {
            for j in 0..5 {
                let z = j as f32 * 0.30 - 0.57;
                let point = |u: f32, off: f32| {
                    let (x, y) = (u * 1.62).sin_cos();
                    let h = z + 0.18 * u + off + 0.052 * (24. * u + z).cos();
                    let w = (1. - h * h).max(0.).sqrt();
                    v(x * w * side, y * w, h) * r * 1.014
                };
                let n = [10, 6, 3][d.lod];
                for i in 0..n {
                    let u = i as f32 / n as f32;
                    let t = (i + 1) as f32 / n as f32;
                    let color = [0x574539, 0x977755, 0x6e5342, 0x493839][(i + j) % 4];
                    m.quad(
                        point(u, 0.),
                        point(t, 0.),
                        point(t, 0.10 * (1. - t)),
                        point(u, 0.10 * (1. - u)),
                        Mat::cloth(color),
                    );
                }
            }
        }
        let count = [710, 160, 40][d.lod];
        for i in 0..count {
            let (x, y) = (i as f32 * 2.39996).sin_cos();
            let z = i as f32 * 2. / count as f32 - 1.;
            let w = (1. - z * z).sqrt();
            let n = v(x * w, y * w, z);
            bristle(
                m,
                n * r * 0.97,
                n * (0.022 + 0.029 * x.abs()),
                v(0.022 * y, -0.023, 0.067 + y * 0.029),
                i,
            );
        }
    }
    for x in [-0.092, 0., 0.092] {
        let base = v(x, -0.076, 0.464);
        taper(
            m,
            base,
            base + v(0.33 * x, -0.108, 0.143),
            0.051,
            0.,
            c(0x725349),
        );
    }
    m.pop();
}

// During the planted half of every cycle the foot counter-translates
// by the distance travelled. Adjacent pairs overlap at touchdown.
fn legs(m: &mut Mesh, body: Vec3, p: &Pose, d: &Motion) {
    let moving = p.speed.clamp(0., 1.) * (1. - d.fall);
    let span = p.span.clamp(1.25, 4.1) / 3.;
    let travel = p.travel.with_y(0.).normalize_or(Vec3::NEG_Z);
    let joints = [
        (0.675, -0.944),
        (0.981, -0.369),
        (1.013, 0.408),
        (0.804, 1.027),
    ];
    for side in [-1., 1.] {
        for (i, &(x, z)) in joints.iter().enumerate() {
            let u = (p.stride * 3. / TAU + 0.54 * i as f32 + side * 0.25).rem_euclid(1.);
            let swing = ((u - 0.55) / 0.45).max(0.);
            let raised = (swing * TAU * 0.5).sin().powi(2) * moving;
            // Load the two forward pairs before firing. Fold from back to front on death.
            let brace = (0.5 - 0.5 * z) * d.wind;
            let tuck = ease((d.fall - 0.055 * (3 - i) as f32) / 0.78);
            let root = body
                + v(
                    side * 0.098,
                    -0.041 - 0.046 * brace,
                    i as f32 * 0.113 - 0.18,
                );
            let mut foot = v(side * (x + raised * 0.065), 0.19 * raised, z)
                + travel * ((0.275 - u + ease(swing)) * span * moving);
            foot = foot.lerp(root + v(0.23 * side, 0.08 + 0.083 * z, z * 0.315), tuck);
            // Intersect the femur/tibia spheres in a plane tipped radially
            // away from the sternum. The knee follows the planted foot.
            let ray = foot - root;
            let len = ray.length().max(0.01);
            let axis = ray / len;
            let up = (Vec3::Y - axis * axis.y).normalize_or(Vec3::Y);
            let upper = [0.645, 0.666, 0.707, 0.753][i];
            let lower = [0.977, 1.037, 1.006, 0.968][i];
            let mid = ((len * len + upper * upper - lower * lower) / (2. * len))
                .clamp(-0.31, upper * 0.98);
            let knee = (root + axis * mid + up * (upper * upper - mid * mid).sqrt())
                .lerp(root + v(side * 0.48, 0.31, z * 0.52), tuck);
            let ankle = knee.lerp(foot, 0.44) + v(0.066 * side, 0.037, 0.047 * z) * (1. - d.fall);
            let path = [
                (root, 0.065),
                (root.lerp(knee, 0.17), 0.076),
                (root.lerp(knee, 0.29), 0.052),
                (root.lerp(knee, 0.66), 0.059),
                (root.lerp(knee, 0.91), 0.040),
                (knee, 0.056),
                (knee.lerp(ankle, 0.15), 0.048),
                (knee.lerp(ankle, 0.37), 0.039),
                (knee.lerp(ankle, 0.89), 0.031),
                (ankle, 0.042),
                (ankle.lerp(foot, 0.074), 0.033),
                (ankle.lerp(foot, 0.48), 0.024),
                (ankle.lerp(foot, 0.66), 0.017),
                (foot, 0.),
            ];
            if d.lod >= 2 {
                let chain = [path[0], path[5], path[9], path[11], path[13]];
                sweep(m, &chain, 6 - d.lod, Vec3::Z, |_, _| PELT);
                continue;
            }
            sweep(m, &path, [7, 5][d.lod], Vec3::Z, |j, k| match j {
                5 | 6 | 9 | 10 => c([0x4b322b, 0xab8568, 0x7e5d48, 0x403337][(k + j / 2) % 4]),
                2 | 7 | 13 => c(0x392c2a),
                _ if k == 0 => Mat::cloth(0x4d3c38),
                _ => PELT,
            });
            for (a, b, r, hairs) in [
                (root, knee, 0.043, 62),
                (knee, ankle, 0.032, 51),
                (ankle, foot, 0.026, 31),
            ] {
                let line = (b - a).normalize_or(Vec3::Y);
                let o = line.any_orthogonal_vector();
                let count = hairs >> (2 * d.lod);
                for j in 0..count {
                    let s = (j as f32 + 0.35) / count as f32;
                    let (sn, cs) = (j as f32 * 2.4 + i as f32).sin_cos();
                    let n = o * sn + line.cross(o) * cs;
                    let size = if b == foot { 1. - s } else { 1. };
                    bristle(
                        m,
                        a.lerp(b, s) + n * (r * size),
                        n * ((0.037 + cs * 0.022) * size),
                        line * ((0.064 + sn * 0.035) * size),
                        j,
                    );
                }
            }
        }
    }
}

// Each socket comes up through the skin, rolls forward into a double
// lip and falls back into the throat. Units here are mouth half-widths.
fn socket(m: &mut Mesh, lod: usize, hero: bool, open: f32) {
    let n = if hero {
        [24, 16, 12, 8][lod]
    } else {
        [12, 9, 7, 5][lod]
    };
    let outline = |a: f32, r: f32, h: f32| {
        let (s, c) = a.sin_cos();
        let y = s
            * (if s >= 0. {
                0.55 + 0.16 * open
            } else {
                0.38 + 0.54 * open
            });
        let dip = 0.22 * c * c + 0.074 * (1. - 6. * c.abs()).max(0.) * s;
        v(
            c * r,
            (y - dip) * r + 0.033 * (a * 6.).cos(),
            0.11 * c * c - h + 0.032 * (a * 5.).sin(),
        )
    };
    let rings = [
        (1.62, -0.39),
        (1.22, 0.214),
        (1.04, 0.365),
        (0.85, 0.27),
        (0.78, 0.17),
    ];
    let layers = [SINEW, HIDE, LIP, ROOT];
    let profile: &[usize] = match lod {
        0 => &[0, 1, 2, 3, 4],
        1 => &[0, 2, 3, 4],
        2 => &[0, 2, 4],
        _ => &[0, 4],
    };
    for i in 0..n {
        let da = TAU / n as f32;
        let a = i as f32 * da;
        let b = a + da;
        let mut pa = outline(a, rings[0].0, rings[0].1);
        let mut pb = outline(b, rings[0].0, rings[0].1);
        let normal = |q: f32, j: usize| {
            let r = [0.43, 0.72, 0.03, -0.68, -0.93][j];
            v(q.cos() * r, q.sin() * r, -(1.0f32 - r * r).sqrt())
        };
        let mut prev = 0;
        for &j in &profile[1..] {
            let (r, h) = rings[j];
            let qa = outline(a, r, h);
            let qb = outline(b, r, h);
            let start = m.vertices.len();
            m.quad(pa, pb, qb, qa, layers[j - 1]);
            if lod < 2 {
                let na = m.normal(normal(a, prev));
                let nb = m.normal(normal(b, prev));
                let nc = m.normal(normal(b, j));
                let nd = m.normal(normal(a, j));
                for ((pt, n), p) in m.vertices[start..]
                    .iter_mut()
                    .zip([na, nb, nc, na, nc, nd])
                    .zip([pa, pb, qb, pa, qb, qa])
                {
                    pt.normal = n.to_array();
                    pt.data[2] = p.x * 0.29 + 0.5;
                    pt.data[3] = p.y * 0.29 + 0.5;
                }
            }
            prev = j;
            pa = qa;
            pb = qb;
        }
        m.tri(pa, pb, v(0., 0., -0.042), THROAT);
        if lod == 0 && i % 3 == 0 {
            m.tri(
                outline(a, 1.17, 0.247),
                outline(a + 0.085, 1.18, 0.239),
                outline(a - 0.07, 1.35, -0.04),
                SINEW,
            );
        }
        if lod == 0 && a < 0.5 * TAU {
            m.quad(
                outline(a, 1.16, 0.281),
                outline(b, 1.16, 0.281),
                outline(b, 1.23, 0.248),
                outline(a, 1.23, 0.248),
                SINEW,
            );
            m.quad(
                outline(a, 1.23, 0.248),
                outline(b, 1.23, 0.248),
                outline(b, 1.34, 0.065),
                outline(a, 1.34, 0.065),
                Mat::flesh(0xbd8982),
            );
            if i % 3 == 1 {
                let at = outline(a, 1.29, 0.12);
                m.tri(
                    at,
                    at + Vec3::X * 0.047,
                    at + v(0.11 * a.cos(), 0.34, -0.29),
                    c(0x64363b),
                );
            }
        }
    }
    if lod >= 3 && !hero {
        return;
    }
    for sign in [1., -1.] {
        let count = if hero { 10 } else { [8, 6, 4, 3][lod] };
        for i in 0..count {
            let x = (i as f32 + 0.5) * 1.86 / count as f32 - 0.93;
            if sign < 0. && (x.abs() < 0.43 || lod >= 2) {
                continue;
            }
            let p = outline(x.acos() * sign, 0.82, 0.25);
            let w = Vec3::X * (0.728 / count as f32);
            let canine = x.abs() > 0.5 && x.abs() < 0.72;
            let h = if canine {
                0.31
            } else {
                0.212 + 0.038 * (i as f32 * 4.).cos()
            };
            if hero && lod == 0 {
                let crown = if canine {
                    anatomy::Part::Canine
                } else {
                    anatomy::Part::Incisor
                };
                // The gum descends between the crowns and folds up over the root.
                let cuff = p + v(0., sign * 0.042, -0.055);
                let rim = p - v(0., sign * 0.023, 0.076);
                for side in [-1., 1.] {
                    let split = rim + v(0.084 * side, -0.035 * sign, 0.017);
                    let base = cuff + v(0.086 * side, 0.032 * sign, -0.022);
                    let start = m.vertices.len();
                    m.quad(cuff, base, split, rim, Mat::skin(0x9d4b46));
                    let ridge = m.normal(v(-x * 0.24, -sign * 0.14, -1.));
                    let edge = m.normal(v(-x * 0.24, -sign * 0.72, -1.));
                    for (point, n) in m.vertices[start..]
                        .iter_mut()
                        .zip([ridge, ridge, edge, ridge, edge, edge])
                    {
                        point.normal = n.to_array();
                    }
                    m.tri(rim, split, p, ROOT);
                }
                m.push(p, rz(-sign * x * 0.16), 1.);
                crown.draw(m, Vec3::ZERO, v(0.081, sign * h, h));
                m.pop();
                continue;
            }
            let tip = p + v(-x * 0.039, -sign * h, 0.019);
            let q = if canine { w * 0.14 } else { w * 0.74 };
            let ivory = Mat::eye(if i % 3 == 1 { 0xe2c398 } else { 0xf8e1b4 }, 0.12);
            let dentin = c(0xb89572);
            if lod >= 2 {
                m.tri(p - w, p + w, tip, ivory);
            } else {
                let ridge = p.lerp(tip, 0.40) - v(0., 0., 0.043);
                m.tri(p - w, p + w, ridge, dentin);
                m.tri(p - w, ridge, tip - q, ivory);
                m.tri(p + w, ridge, tip + q, ivory);
                m.tri(tip - q, tip + q, ridge, ivory);
                if hero {
                    let back = tip + Vec3::Z * 0.071;
                    m.tri(p - w, tip - q, back, dentin);
                    m.tri(p + w, tip + q, back, dentin);
                    m.tri(tip - q, tip + q, back, ivory);
                }
            }
        }
    }
}

fn tongue(m: &mut Mesh, d: &Motion, index: usize, side: f32, target: Vec3, down: Vec3) {
    let hero = index == 0;
    let n = if hero {
        [20, 14, 9, 6][d.lod]
    } else {
        [9, 7, 4, 3][d.lod]
    };
    let sides = if hero {
        [9, 7, 5, 4][d.lod]
    } else {
        [6, 5, 4, 3][d.lod]
    };
    let seed = index as f32 * 2.39996 + side;
    let t = d.t * (4.7 + seed.sin()) + seed;
    let root = v(if hero { side * 0.266 } else { 0. }, -0.157, -0.064);
    let mut chain = [(Vec3::ZERO, 0.); 21];
    for (j, pt) in chain[..=n].iter_mut().enumerate() {
        let u = j as f32 / n as f32;
        let wave = (t - u * 6.4).sin() * (1. - d.fall);
        let arc = (u * TAU * 0.5).sin();
        let at = if hero {
            let hanging =
                root + v(
                    u * (0.21 * wave + side * 0.014),
                    -u * u * (3.85 + side * 0.36 - d.wind * 2.1),
                    -1.08 * (1. - (1. - u).powi(5)) - u * (0.34 * wave + 0.55 * d.wind),
                ) + v(side * arc, arc * 0.9, 0.) * d.wind;
            let lashing = root.lerp(target, u)
                + arc * v(side * (0.38 + wave * 0.26), 0.11 + wave * 0.44, -0.72);
            // The roots fire first. Both tips must meet the locked target
            // precisely at impact and remain there through the hold.
            let delay = (0.041 + 0.012 * side) * u;
            let extend = ease((d.attack - 0.53 - delay) / (0.17 - delay));
            let release = ease((d.attack - 0.88 - delay) / (0.12 - delay));
            let tension = extend * (1. - release) * (1. - d.fall);
            hanging.lerp(lashing, tension) + Vec3::X * side * arc * tension * (1. - tension) * 1.8
        } else {
            let length = 2.19 + 0.64 * seed.sin() + 0.64 * d.wind;
            let curl = v(
                0.74 * wave + seed.cos() * 0.71,
                0.78 * (t - u * 5.8).cos() * (1. - d.fall) + 0.44 * d.snap * arc,
                -length * (1. - u * 0.21),
            );
            root + curl * u + down * (u * u * (1.50 - d.wind + 0.7 * seed.cos() + 0.92 * d.fall))
        };
        let base = if hero { 0.337 } else { 0.398 };
        let radius = base * (1. - u.powf(1.45)) * (1. - u * 0.34 + 0.05 * wave);
        *pt = (at, radius);
    }
    let pink = Mat::flesh(if index % 3 == 2 { 0xb04560 } else { 0xda617b });
    sweep(m, &chain[..=n], sides, Vec3::X, |j, k| {
        if j == 1 {
            ROOT
        } else if k == sides / 4 {
            Mat::flesh(0x962d4b)
        } else if k == sides * 3 / 4 {
            Mat::flesh(0xf6909e)
        } else {
            pink
        }
    });

    if d.lod < 2 && (hero || index % 4 == 1) && d.snap < 0.96 && d.fall < 0.5 {
        let drip = (d.t * 1.56 + seed).rem_euclid(1.);
        let end = chain[n].0;
        let strand =
            end + down * ((0.34 + drip * 0.87 * (1. - ease((drip - 0.7) / 0.3))) * (1. - d.snap));
        taper(m, end, strand, 0.014, 0.006, SALIVA);
        let bead = strand + down * (drip.powi(5) * 2.25);
        let bead_size = ease(drip * 7.) * (1. - ease((drip - 0.82) / 0.18));
        m.ball(
            bead,
            Vec3::splat(0.027 * bead_size.max(0.001)),
            4,
            3,
            SALIVA,
        );
    }
}

// Longitude, latitude, size. Stagger the rows so the rims can meet in
// the valleys of the row above. The largest aperture sits below center.
const MOUTHS: &[(f32, f32, f32)] = &[
    (0., -0.212, 0.160),
    (-0.78, 0.01, 0.111),
    (0.79, 0.0, 0.107),
    (-1.47, -0.18, 0.102),
    (1.48, -0.21, 0.113),
    (-2.22, -0.20, 0.115),
    (2.23, -0.11, 0.107),
    (-2.91, -0.11, 0.102),
    (2.86, -0.26, 0.092),
    (0.177, 0.468, 0.109),
    (-0.535, 0.584, 0.098),
    (0.91, 0.612, 0.097),
    (-1.263, 0.476, 0.101),
    (1.63, 0.389, 0.112),
    (-1.986, 0.455, 0.107),
    (2.36, 0.49, 0.098),
    (-2.69, 0.48, 0.097),
    (2.99, 0.35, 0.085),
    (-0.18, 1.078, 0.095),
    (1.011, 1.13, 0.079),
    (-1.541, 1.054, 0.103),
    (2.10, 1.07, 0.09),
    (-2.95, 1.073, 0.096),
    (0.79, -0.633, 0.098),
    (-0.815, -0.643, 0.092),
    (1.748, -0.80, 0.096),
    (-1.785, -0.77, 0.094),
    (2.69, -0.792, 0.089),
    (-2.648, -0.747, 0.098),
];

fn neck(m: &mut Mesh, body: Vec3, head: Vec3, d: &Motion) {
    let path = [
        (body, 0.169),
        (body.lerp(head, 0.15) + Vec3::Z * 0.046, 0.183),
        (body.lerp(head, 0.29) + Vec3::Z * 0.052, 0.109),
        (body.lerp(head, 0.44) + Vec3::Z * 0.036, 0.113),
        (body.lerp(head, 0.63), 0.194),
        (head, 0.18),
    ];
    let sides = [10, 8, 6, 4][d.lod];
    sweep(m, &path, sides, Vec3::X, |j, i| {
        if j == 1 {
            PELT
        } else if i % 2 == 0 {
            HIDE
        } else {
            SINEW
        }
    });
    if d.lod < 2 {
        let normal = (head - body).normalize_or(Vec3::Y).cross(Vec3::X);
        for i in 0..sides {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            let fascia =
                path.map(|(at, r)| (at + (Vec3::X * c + normal * s) * (r * 0.97), r * 0.15));
            sweep(m, &fascia[..5], 4, Vec3::X, |_, _| HIDE);
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let live = 1. - fall;
    let distance = p.distance + fall * 16.;
    let t = afterlife::time(p) + 2.39996 * (p.id % 239) as f32;
    let d = Motion {
        t,
        attack: p.attack,
        wind: ease(p.attack / 0.51) * (1. - ease((p.attack - 0.56) / 0.14)) * live,
        snap: ease((p.attack - 0.565) / 0.135) * (1. - ease((p.attack - 0.88) / 0.12)) * live,
        fall,
        lod: if distance < 7.5 {
            0
        } else if distance < 15. {
            1
        } else if distance < 28. {
            2
        } else {
            3
        },
    };
    let yaw = ry(-p.yaw);
    let target = if p.reach.length_squared() < 0.0001 {
        v(0., 0.98, -4.)
    } else {
        yaw.conjugate() * p.reach
    };
    let step = p.stride * 3.;
    let gait = p.speed.clamp(0., 1.) * live;
    let body = v(
        0.027 * gait * step.sin(),
        0.62 + 0.014 * live * (3.2 * t).sin() + gait * 0.022 * (2. * step).cos()
            - 0.067 * d.wind
            - 0.348 * fall,
        0.016 - 0.043 * d.snap,
    );
    let recoil = ease((p.attack - 0.71) / 0.09) * (1. - ease((p.attack - 0.80) / 0.18)) * live;
    let head = v(
        0.042 * (3.6 * t).cos() * live + body.x + 0.28 * fall,
        1.34 + 0.024 * live * (t * 3.2).sin()
            + gait * 0.017 * (2. * step - 0.5).cos()
            + 0.065 * d.wind
            - 0.077 * d.snap
            - 0.984 * fall,
        -0.44 + 0.107 * d.wind - 0.104 * d.snap + 0.074 * p.hurt * live + 0.087 * recoil
            - 0.32 * fall,
    );
    let tilt = ry(0.091 * (t * 2.6).sin() * live)
        * rx(0.12 + 0.18 * d.wind - 0.064 * d.snap + 0.32 * p.hurt * live + 0.105 * recoil)
        * rz(0.112 * live * (t * 2.1).cos() + 1.42 * fall);

    m.push(p.pos, yaw, 1.);
    abdomen(m, body, &d);
    m.ball(
        body,
        v(0.226, 0.179, 0.317),
        [14, 10, 7, 5][d.lod],
        [8, 6, 4, 3][d.lod],
        PELT,
    );
    legs(m, body, p, &d);
    neck(m, body, head, &d);
    m.push(head, tilt, 1.);
    m.ball(
        Vec3::ZERO,
        RADII,
        [21, 15, 11, 8][d.lod],
        [13, 9, 7, 5][d.lod],
        HIDE,
    );
    for (i, &(lon, lat, w)) in MOUTHS.iter().enumerate() {
        if (d.lod == 3 && i > 11) || (d.lod == 2 && i > 22) {
            continue;
        }
        let phase = i as f32 * 2.4;
        let open =
            (0.65 + 0.25 * (t * 4.2 + phase).sin() * live + 0.36 * d.wind + 0.4 * d.snap).min(1.);
        let turn = ry(-lon) * rx(lat) * rz(phase.sin() * 0.19);
        let anchor = RADII * (turn * Vec3::NEG_Z);
        let down = (tilt * turn).conjugate() * Vec3::NEG_Y;
        m.push(anchor, turn, w);
        socket(m, d.lod, i == 0, open);
        if i == 0 {
            let aim = turn.conjugate() * (tilt.conjugate() * (target - head) - anchor) / w;
            for side in [-1., 1.] {
                tongue(m, &d, i, side, aim, down);
            }
        } else {
            tongue(m, &d, i, 0., Vec3::ZERO, down);
        }
        m.pop();
    }
    m.pop();
    m.pop();
    if p.dead > 0. {
        for vertex in &mut m.vertices[start..] {
            vertex.pos[1] = vertex.pos[1].max(p.pos.y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maw_stays_in_budget_and_latches_at_world_target() {
        let mut mesh = Mesh::default();
        for (distance, budget) in [(4., 45_000), (10., 25_000), (20., 8_000), (38., 3_000)] {
            for attack in [0., 0.52, 0.7, 0.86, 0.96, 1.] {
                mesh.vertices.clear();
                let pose = Pose {
                    pos: v(8., 0.3, 3.),
                    yaw: 0.85,
                    reach: v(3., 1.12, -2.),
                    speed: 1.,
                    span: 3.2,
                    stride: TAU * attack,
                    time: 4. * attack,
                    distance,
                    attack,
                    kind: 26,
                    ..Pose::default()
                };
                draw(&mut mesh, &pose);
                assert!(
                    mesh.vertices.len() < budget,
                    "{} vertices",
                    mesh.vertices.len()
                );
                let floor = mesh
                    .vertices
                    .iter()
                    .map(|v| v.pos[1])
                    .fold(f32::INFINITY, f32::min);
                assert!((floor - pose.pos.y).abs() < 0.001);
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|v| Vec3::from_array(v.pos).is_finite()
                            && Vec3::from_array(v.normal).is_finite())
                );
                if (0.7..=0.88).contains(&attack) {
                    assert!(
                        mesh.vertices.iter().any(|v| Vec3::from_array(v.pos)
                            .distance(pose.pos + pose.reach)
                            < 0.001)
                    );
                }
            }
        }
    }
}
