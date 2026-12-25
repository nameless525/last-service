//! A single distended face stretched over a tick. The individual wells in
//! the shell are also attachment points for eyes, eggs and reaching claws.
use super::*;
use std::sync::OnceLock;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const HUSK: Mat = Mat::metal(0x231923);
const DARK: Mat = Mat::skin(0x0d0911);
const EDGE_LIGHT: Mat = Mat::metal(0x605565);

type Socket = (Vec3, Vec3, f32);
struct Cast {
    points: Vec<(Vec3, Vec3, [u8; 4])>,
    triangles: Vec<[usize; 3]>,
    sockets: Vec<Socket>,
}

// Both creatures share an adult facial sculpt. See tools/brood_knell.py.
pub(super) fn sculpt(m: &mut Mesh, index: usize) -> &'static [Socket] {
    static MODELS: OnceLock<[Cast; 6]> = OnceLock::new();
    let models = MODELS.get_or_init(|| {
        let mut data = include_bytes!("../../assets/brood_knell.bin").as_slice();
        let mut take = |n| {
            let (first, rest) = data.split_at(n);
            data = rest;
            first
        };
        let word = |p: &[u8]| u16::from_le_bytes([p[0], p[1]]) as usize;
        let point = |p: &[u8]| {
            let pos = |k| word(&p[k..]) as i16 as f32 / 16000.;
            let normal = |k: usize| p[k] as i8 as f32;
            (
                v(pos(0), pos(2), pos(4)),
                v(normal(6), normal(7), normal(8)).normalize_or(Vec3::NEG_Z),
            )
        };
        std::array::from_fn(|_| {
            let n = word(take(2));
            let faces = word(take(2));
            let pits = word(take(2));
            Cast {
                points: (0..n)
                    .map(|_| {
                        let p = take(12);
                        let (at, normal) = point(p);
                        (at, normal, [p[9], p[10], p[11], 255])
                    })
                    .collect(),
                triangles: (0..faces)
                    .map(|_| std::array::from_fn(|_| word(take(2))))
                    .collect(),
                sockets: (0..pits)
                    .map(|_| {
                        let p = take(10);
                        let (at, normal) = point(p);
                        (at, normal, p[9] as f32 * 0.001)
                    })
                    .collect(),
            }
        })
    });
    let cast = &models[index];
    let mat = if index < 3 {
        Mat::flesh(0xffffff)
    } else {
        Mat::skin(0xffffff)
    };
    m.vertices.reserve(3 * cast.triangles.len());
    for tri in &cast.triangles {
        let corners = tri.map(|i| cast.points[i]);
        let start = m.vertices.len();
        m.tri(corners[0].0, corners[1].0, corners[2].0, mat);
        for (i, (pt, n, rgb)) in corners.into_iter().enumerate() {
            let normal = m.normal(n);
            let target = &mut m.vertices[start + i];
            target.normal = normal.to_array();
            target.rgba = rgb;
            target.data[2] = pt.x * 0.53 + pt.z * 0.19;
            target.data[3] = pt.y * 0.67 + pt.z * 0.28;
        }
    }
    &cast.sockets
}

// Transport the cross section around each joint, preserving the smooth
// surface between folds even when a finger is flexed beyond ninety degrees.
pub(super) fn spline(m: &mut Mesh, path: &[(Vec3, f32)], sides: usize, mat: Mat) {
    let mut row = [(Vec3::ZERO, Vec3::ZERO); 14];
    let mut x = X;
    for (i, &(pos, r)) in path.iter().enumerate() {
        let (a, ra) = path[i.saturating_sub(1)];
        let (b, rb) = path[(i + 1).min(path.len() - 1)];
        let axis = (b - a).normalize_or(Y);
        let y = axis.cross(x).normalize_or(axis.any_orthogonal_vector());
        x = y.cross(axis);
        let slope = axis * ((ra - rb) / a.distance(b).max(0.002));
        let last = row;
        for (j, pt) in row[..sides].iter_mut().enumerate() {
            let (sn, cs) = (j as f32 * TAU / sides as f32).sin_cos();
            let d = x * cs + y * sn;
            *pt = (pos + d * r, m.normal(d + slope));
        }
        if i == 0 {
            continue;
        }
        for j in 0..sides {
            let k = (j + 1) % sides;
            let (a, na) = last[j];
            let (b, nb) = last[k];
            let (c, nc) = row[k];
            let (d, nd) = row[j];
            let start = m.vertices.len();
            if r > 0. {
                m.quad(a, b, c, d, mat);
            } else {
                m.tri(a, b, c, mat);
            }
            // Keep one continuous vein field over the entire segment.
            for (corner, (pt, n)) in m.vertices[start..]
                .iter_mut()
                .zip([na, nb, nc, na, nc, nd])
                .enumerate()
            {
                let (du, dv) = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)][corner];
                pt.data[2] = (j + du) as f32 / sides as f32;
                pt.data[3] = (i - 1 + dv) as f32 / (path.len() - 1) as f32;
                pt.normal = n.to_array();
            }
        }
    }
}

// The simulation clears the attack immediately on a lethal hit. Keep
// the last gesture while the joints lose tension. Use a separate weight
// so a cancelled windup never plays a strike on its way back to rest.
pub(super) fn action(p: &Pose) -> (f32, f32) {
    let progress = if p.dead > 0. || matches!(p.kind, 37 | 39 | 44) {
        p.motion.attack.unwrap_or(p.attack)
    } else {
        p.attack
    };
    (progress, 1. - ease(p.dead / 0.24))
}

// Short-legged hunters take multiple steps per stride. During stance the
// claw moves backwards exactly as far as its root travels forwards. Both
// the lift and the correction to horizontal speed vanish at either contact.
// Phase is measured in turns. An integer number of cycles keeps the pose
// continuous when the distance clock wraps.
pub(super) fn scuttle(p: &Pose, cycles: u8, offset: f32, stance: f32, height: f32) -> Vec3 {
    let n = f32::from(cycles);
    let t = (p.stride * n / TAU + offset).rem_euclid(1.);
    let flight = ((t - stance) / (1. - stance)).max(0.);
    let along = (0.5 * stance - t + ease(flight)) * p.span.max(1.24) / n;
    let lift = 16. * flight.powi(2) * (1. - flight).powi(2);
    // Don't normalize a near-zero travel vector during a reversal.
    let direction = p.travel.with_y(0.);
    direction / direction.length().max(0.35) * along + Y * height * lift
}

fn hatch(m: &mut Mesh, sockets: &[Socket], lod: usize, t: f32, rise: f32, burst: f32, life: f32) {
    if lod == 2 {
        return;
    }
    for (i, &(at, n, r)) in sockets.iter().enumerate() {
        let mode = i % 11;
        if mode > 5 || (lod == 1 && mode > 2) {
            continue;
        }
        // A contraction climbs from the jaw to the crown. On release the
        // claws open before the eggs recede into their wells.
        let squeeze = ease((rise - 0.19 * at.y - 0.14) / 0.65);
        let twitch = (t * 6.7 + i as f32 * 33.8).sin() * life * (1. - 0.62 * squeeze);
        let kick = burst * (0.73 + 0.27 * (i as f32 * 4.13).sin());
        m.push(
            at,
            Quat::from_rotation_arc(Vec3::NEG_Z, n) * rz(twitch * 0.23 + i as f32 * 1.29),
            r,
        );
        let egg = Mat::eye(0xf6d596, life * (0.06 + rise * 0.94));
        let up = 0.07 * twitch + squeeze * 0.38 + kick * 0.55;
        if mode == 0 || mode == 4 {
            // Hooked forelegs lever the hatchling out of its own opening.
            let base = v(0., 0., 0.13 - up);
            m.ball(base, v(0.46, 0.44, 0.46), 7, 4, HUSK);
            for s in [-1., 1.] {
                let pivot = base + v(s * 0.44, 0.24, -0.47);
                let knee = base + v(s * (0.76 + 0.19 * twitch), -0.07, -0.80 - up);
                let claw = knee + v(s * (0.18 + 0.24 * kick), -0.63, -0.29 + 0.16 * squeeze);
                spline(
                    m,
                    &[
                        (base, 0.18),
                        (pivot, 0.14),
                        (knee, 0.09),
                        (claw, 0.06),
                        (claw + v(-s * 0.19, -0.24, 0.13), 0.),
                    ],
                    5,
                    HUSK,
                );
                m.ball(knee, Vec3::splat(0.11), 4, 2, EDGE_LIGHT);
            }
        } else if mode == 2 {
            m.ball(Z * 0.13, Vec3::splat(0.445), 8, 4, Mat::skin(0xceae89));
            m.ball(
                v(twitch * 0.08, 0., -0.265),
                v(0.23, 0.23, 0.11),
                6,
                4,
                DARK,
            );
            m.ball(
                v(0.063, 0.11, -0.367),
                Vec3::splat(0.065),
                4,
                2,
                Mat::eye(BONE, life),
            );
        } else {
            for s in [-1., 1.] {
                let p = v(s * 0.214, s * 0.151, 0.103 + 0.08 * s - up * 0.59);
                m.ball(p, v(0.24, 0.28, 0.28), 6, 4, egg);
            }
        }
        m.pop();
    }
}

fn eyes(m: &mut Mesh, lod: usize, t: f32, rise: f32, life: f32) {
    let ns = [18, 12, 7][lod];
    let focus = (t * 2.5).sin().powi(13) * 0.012 * life;
    for s in [-1., 1.] {
        m.push(v(s * 0.225, 0.111, -0.933), ry(-0.183 * s), 1.);
        m.ball(
            Vec3::ZERO,
            v(0.112, 0.064, 0.065),
            ns,
            ns / 2,
            Mat::eye(0xecdcd5, life * 0.18),
        );
        let at = v(focus - 0.009 * s, 0.004, -0.062);
        m.ball(at, v(0.049, 0.049, 0.013), ns, 6, DARK);
        m.ball(
            at - Z * 0.006,
            v(0.043, 0.042, 0.012),
            ns,
            5,
            Mat::eye(0x729999, life * (0.25 + rise)),
        );
        m.ball(at - Z * 0.015, v(0.022, 0.023, 0.008), ns, 4, DARK);
        m.ball(
            at + v(0.014, 0.016, -0.022),
            Vec3::splat(0.008),
            6,
            3,
            Mat::eye(0xf3fffb, life * 1.6),
        );
        if lod == 0 {
            m.ball(
                at + v(-0.012, 0.023, -0.02),
                Vec3::splat(0.004),
                4,
                2,
                Mat::eye(BONE, life),
            );
            for j in 0..13 {
                let x = j as f32 * 0.014 - 0.081;
                let y = 0.062 * (1. - (x / 0.111).powi(2)).sqrt();
                let root = v(x, y, -0.027);
                m.tri(
                    root,
                    root + X * 0.003,
                    root + v(s * 0.009, 0.018, -0.017),
                    DARK,
                );
            }
        }
        m.pop();
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = action(p);
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let t = p.time + (p.id % 137) as f32 * 0.731;
    let wind = ease(attack / 0.68) * (1. - ease((attack - 0.69) / 0.14)) * tension;
    let burst = ease((attack - 0.66) / 0.07) * (1. - ease((attack - 0.74) / 0.26)) * tension;
    let lod = if p.distance > 21. || p.dead > 0.94 {
        2
    } else if p.distance > 8. {
        1
    } else {
        0
    };
    let move_amt = p.speed.min(1.) * life * (1. - 0.8 * wind);
    let recoil = ease((attack - 0.71) / 0.09) * (1. - ease((attack - 0.8) / 0.2)) * tension;
    let bob = 0.012 * (p.stride * 2.).cos() * move_amt + 0.009 * (t * 2.86).sin() * life;
    let pivot = v(
        0.,
        0.897 + bob + 0.08 * wind - 0.07 * burst + 0.04 * recoil - 0.18 * fall,
        0.04 * p.hurt * life - 0.055 * burst + 0.09 * recoil,
    );
    m.push(p.pos, ry(-p.yaw), 1.);
    m.push(
        pivot,
        rx(0.10 * wind - 0.11 * burst + 0.08 * p.hurt * life)
            * rz(0.025 * p.stride.sin() * move_amt + 0.37 * fall),
        1. + wind * 0.026,
    );
    let sockets = sculpt(m, lod);
    eyes(m, lod, t, wind, life);
    hatch(m, sockets, lod, t, wind, burst, life);
    m.pop();

    for s in [-1., 1.] {
        // Only one of each opposed pair clears the ground at a time.
        for j in 0..4 {
            let f = j as f32;
            let phase = f * 0.41 + s * 0.25;
            let step = scuttle(p, 3, phase, 0.62, 0.105) * move_amt;
            let curl = ease((p.dead - 0.06 * f) / 0.77);
            let z = [-0.78, -0.45, 0.05, 0.58][j];
            let x = [0.41, 0.641, 0.726, 0.62][j];
            let root = v(s * (x - 0.13), 0.43 + bob, z * 0.77);
            let knee = v(
                s * (x + 0.034 + 0.09 * wind),
                0.316 + step.y * 0.62 + wind * 0.074 - 0.093 * burst,
                z,
            ) + step.with_y(0.) * 0.36;
            let joint = v(s * (x + 0.163 + 0.08 * curl), 0.184, z * 1.127) + 0.82 * step;
            let hook = v(
                s * (x + 0.181 - 0.091 * curl),
                0.056 + 0.105 * curl,
                z * 1.18,
            ) + step;
            let foot = hook + v(-s * (0.039 + curl * 0.23), -0.056 - 0.105 * curl, 0.013);
            if lod == 2 {
                taper(m, root, knee, 0.084, 0.093, HUSK);
                taper(m, knee, joint, 0.093, 0.056, HUSK);
                taper(m, joint, foot, 0.056, 0., HUSK);
            } else {
                spline(
                    m,
                    &[
                        (root, 0.116),
                        (root.lerp(knee, 0.62), 0.104),
                        (knee, 0.076),
                        (knee.lerp(joint, 0.26), 0.089),
                        (joint, 0.05),
                        (joint.lerp(hook, 0.29), 0.052),
                        (hook, 0.024),
                        (foot, 0.),
                    ],
                    if lod == 0 { 9 } else { 6 },
                    HUSK,
                );
                m.ball(knee, Vec3::splat(0.081), 8, 4, Mat::metal(0x392938));
                if lod == 0 {
                    for k in 0..4 {
                        let at = knee.lerp(joint, 0.21 + k as f32 * 0.17);
                        let barb = at + v(s * 0.112, -0.066, -0.045);
                        taper(m, at, barb, 0.027, 0., HUSK);
                    }
                    taper(
                        m,
                        knee - Y * 0.017 - X * s * 0.01 - Z * 0.085,
                        joint - Z * 0.049,
                        0.009,
                        0.004,
                        EDGE_LIGHT,
                    );
                }
            }
        }
        for f in [0., 1.] {
            let at = v(s * (0.044 + 0.09 * f), 0.245 + bob, -0.74 + 0.043 * f);
            let mid = at + v(s * (0.049 + wind * 0.081), -0.124, -0.141);
            let tip = v(
                s * (0.019 + 0.082 * f),
                0.043 + 0.04 * wind,
                -0.892 - 0.06 * burst,
            );
            spline(
                m,
                &[(at, 0.044), (mid, 0.032), (tip, 0.)],
                if lod == 2 { 4 } else { 7 },
                HUSK,
            );
        }
    }
    m.pop();
    for vertex in &mut m.vertices[start..] {
        vertex.pos[1] = p.pos.y + (vertex.pos[1] - p.pos.y).max(0.) * (1. - 0.78 * fall);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stance_cancels_sideways_travel_and_loops() {
        for cycles in [2, 3] {
            let mut p = Pose {
                span: 2.8,
                travel: X,
                ..Default::default()
            };
            let start = scuttle(&p, cycles, 0., 0.58, 0.1);
            p.stride = TAU * 0.13;
            let next = scuttle(&p, cycles, 0., 0.58, 0.1);
            assert!((next + X * (0.13 * p.span)).distance(start) < 1e-6);
            p.stride = TAU - 1e-5;
            assert!(scuttle(&p, cycles, 0., 0.58, 0.1).distance(start) < 1e-5);
        }
    }

    #[test]
    fn brood_legs_and_shell() {
        let mut m = Mesh::default();
        for (distance, budget) in [(2., 78000), (11., 36000), (30., 7500)] {
            for i in 0..=18 {
                let phase = i as f32 / 18.;
                m.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack: phase,
                        speed: 1.,
                        stride: phase * TAU,
                        time: phase * 4.,
                        dead: if i == 18 { 1. } else { 0. },
                        ..Default::default()
                    },
                );
                assert!(
                    m.vertices.len() < budget,
                    "{distance}: {}",
                    m.vertices.len()
                );
                assert!(m.vertices.iter().any(|p| p.pos[1].abs() < 0.001));
                assert!(
                    m.vertices
                        .iter()
                        .all(|p| Vec3::from_array(p.pos).is_finite()
                            && Vec3::from_array(p.normal).is_finite()
                            && p.pos[1] >= 0.
                            && (i != 18 || p.data[0] == 0.))
                );
            }
        }
    }
}
