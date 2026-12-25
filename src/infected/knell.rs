//! Paired five-finger fans. The centre digit stretches from the teeth
//! of the biting palm to join the others in the rolling slam.
use super::brood::{sculpt, spline};
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const PALM: Mat = Mat::flesh(0xb0877d);
const RIDGE: Mat = Mat::flesh(0xc39886);
const CUTICLE: Mat = Mat::skin(0xd7b399);

const CAVITY: Mat = Mat::skin(0x210e19);
const ENAMEL: Mat = Mat::skin(0xf3deb4);
const PI: f32 = TAU * 0.5;

struct Motion {
    t: f32,
    lod: usize,
    life: f32,
    wind: f32,
    snap: f32,
}

// The plate is a relief, with cloudy moving pupils just behind the rim.
fn nail(m: &mut Mesh, d: &Motion, warning: f32) {
    // The relief wraps over the distal pad. Fill the lateral nail walls
    // so the plate reads as part of the finger even from directly beside it.
    for side in [-1., 1.] {
        let edge = |t: f32| {
            let x = (0.90 + 0.10 * (t * PI).sin()) * 0.175;
            v(
                side * x,
                0.005 + 0.499 * t - 0.080 * t.powi(5),
                -0.139 + 0.032 * (2. * t - 1.).powi(2),
            )
        };
        let mut start = edge(0.);
        for i in 1..=5 {
            let end = edge(i as f32 * 0.2);
            let back = v(-side * 0.016, 0., 0.133);
            m.quad(start, end, end + back, start + back, Mat::skin(0x957161));
            start = end;
        }
    }
    sculpt(m, 3 + d.lod);
    if d.lod == 2 {
        for s in [-1., 1.] {
            let at = v(0.082 * s, 0.306, -0.181);
            let across = X * 0.033;
            let up = Y * 0.022;
            m.quad(
                at - across,
                at + up,
                at + across,
                at - up,
                Mat::eye(0xe8dfc8, d.life * 0.3 + warning),
            );
        }
        return;
    }
    let n = [8, 6][d.lod];
    for s in [-1., 1.] {
        let eye = v(0.082 * s, 0.306, -0.174);
        m.ball(
            eye,
            v(0.038, 0.022, 0.017),
            n,
            4,
            Mat::eye(0xe8dfc8, d.life * 0.26),
        );
        let pupil = eye + v(0.004 * (d.t * 7.).sin() * d.life, 0.004, -0.016);
        m.ball(
            pupil,
            v(0.013, 0.015, 0.006),
            n,
            3,
            Mat::eye(0x625445, warning * 1.6),
        );
        if d.lod == 0 {
            m.ball(
                pupil + v(0.003, 0.005, -0.006),
                Vec3::splat(0.004),
                4,
                2,
                Mat::eye(BONE, d.life),
            );
        }
    }
    // Waxy cuticle hugging the sides, recessed over the brow.
    for s in [-1., 1.] {
        spline(
            m,
            &[
                (v(0., 0.509, -0.166), 0.027),
                (v(0.087 * s, 0.492, -0.157), 0.024),
                (v(0.154 * s, 0.433, -0.127), 0.029),
                (v(0.178 * s, 0.263, -0.124), 0.023),
                (v(0.162 * s, 0.071, -0.111), 0.019),
                (v(0.15 * s, 0.012, -0.104), 0.006),
            ],
            5,
            CUTICLE,
        );
    }
    let glaze = Mat::eye(0xf6d4ac, d.life * 0.23 + warning);
    taper(
        m,
        v(0.129, 0.376, -0.171),
        v(0.11, 0.436, -0.175),
        0.006,
        0.,
        glaze,
    );
    taper(
        m,
        v(-0.138, 0.213, -0.172),
        v(-0.129, 0.096, -0.156),
        0.004,
        0.,
        glaze,
    );
    if d.lod == 1 {
        return;
    }
    // Black pits break up the scar tissue above each plate. Ivory tips in
    // some of them are the same enamel as the teeth inside the palm.
    for i in 0..24 {
        let f = i as f32;
        let a = (f * 2.39996).sin() * 1.13;
        let r = 0.012 + 0.008 * (f * 17.72).cos();
        let y = 0.546 + 0.055 * (i % 3) as f32 + 0.016 * (f * 3.86).cos() - 0.043 * a.abs();
        let root = v(a.sin() * 0.223, y, -a.cos() * 0.212);
        m.oval(root, v(r, 1.19 * r, r * 0.7), ry(-a), 5, 2, CAVITY);
        if i % 5 == 0 {
            let end = root + v(a.sin() * 0.036, 0.057, -0.038);
            taper(m, root, end, 0.021, 0., ENAMEL);
        }
    }
}

fn digit(m: &mut Mesh, d: &Motion, p: &Pose, lane: i32, front: bool, palm: Vec3) {
    let (attack, tension) = super::brood::action(p);
    let f = lane as f32;
    let side = if front { -1. } else { 1. };
    let central = lane == 0;
    let outside = lane.abs() == 2;
    let angle = if front { -0.091 * f } else { PI + 0.12 * f };
    let stride = p.speed.min(1.) * d.life * (1. - d.wind) * (1. - d.snap);
    let step = super::brood::scuttle(p, 2, f * 0.417 + side * 0.25, 0.58, 0.169) * stride;
    // The five damage pulses in horde::hunters::slam are spaced by 0.05.
    let delay = (f + 2.) * 0.05;
    let swing = if front {
        ease((attack - delay * 0.6) / 0.59)
            * (1. - ease((attack - 0.647 - delay) / 0.053))
            * tension
    } else {
        0.
    };
    let slam = if front {
        ease((attack - 0.638 - delay) * 18.) * (1. - ease((attack - 0.71 - delay) * 11.2)) * tension
    } else {
        0.
    };
    // Compression travels up the wrist just after each of the five
    // contacts, while the opposite fan stays down as a counterweight.
    let age = attack - 0.7 - delay;
    let impact = if front {
        ease(age / 0.018) * (1. - ease((age - 0.018) / 0.06)) * tension
    } else {
        0.
    };
    let buckle = ease((p.dead - 0.046 * (f + 2.)) / 0.68);
    let size = if central {
        0.87
    } else if outside {
        0.965
    } else {
        1.1
    };
    let foot = v(
        f * (0.742 + 0.091 * buckle),
        swing * if central { 0.24 } else { 0.61 },
        side * (if outside { 0.617 } else { 0.929 }) - 0.078 * swing - 0.73 * slam,
    ) + step * (1. - slam) * (1. - swing);
    let base = palm + v(f * 0.305, 0.102 - f.abs() * 0.049, side * 0.172);
    let knuckle = palm
        + v(
            f * 0.529,
            0.121 - f.abs() * 0.102 - 0.066 * impact,
            side * 0.398,
        );
    let wrist = foot + Y * 0.596 * size - Z * side * 0.023;
    let hinge = knuckle.lerp(wrist, 0.46)
        + v(
            f * (0.049 + 0.037 * buckle),
            0.136 + 0.075 * swing - 0.133 * impact - 0.22 * buckle,
            0.136 * side,
        );
    let n = [11, 8, 5][d.lod];

    if !central || !front {
        let r = if central { 0.228 } else { 0.266 * size };
        let toward = (wrist - hinge).normalize_or(-Y);
        if d.lod < 2 {
            let skin_start = m.vertices.len();
            spline(
                m,
                &[
                    (base, r * 1.17),
                    (knuckle, r * 1.125),
                    (knuckle.lerp(hinge, 0.56), r * 0.925),
                    (hinge - toward * 0.06, r * 0.96),
                    (hinge, r),
                    (hinge + toward * 0.038, r * 0.931),
                    (hinge + toward * 0.068, r * 0.985),
                    (hinge + toward * 0.089, r * 0.916),
                    (hinge + toward * 0.122, r * 0.95),
                    (hinge.lerp(wrist, 0.73), r * 0.812),
                    (wrist, r * 0.816),
                ],
                n,
                PALM,
            );
            // Paint the creases into the skin so they deform with the bones.
            for point in &mut m.vertices[skin_start..] {
                let band = (point.data[3] * 10.).round() as u8;
                point.rgba = match band {
                    5 | 7 => [129, 82, 76, 255],
                    4 | 6 | 8 => [189, 147, 128, 255],
                    0 => [111, 76, 72, 255],
                    _ => point.rgba,
                };
            }
            m.ball(knuckle, Vec3::splat(r * 1.123), n, 7, PALM);
        } else {
            spline(
                m,
                &[
                    (base, r * 1.26),
                    (knuckle, r * 1.12),
                    (hinge, r),
                    (wrist, r * 0.83),
                ],
                n,
                PALM,
            );
        }
        if d.lod == 0 {
            // Short, inflamed buds in the webbing. Each one carries a nail.
            for k in 0..5 {
                let g = k as f32;
                let s = if k % 2 == 0 { -1. } else { 1. };
                let root = knuckle.lerp(hinge, 0.26 + 0.145 * g)
                    + v(s * r * 0.73, -r * 0.32, r * side * 0.31);
                let bend = root + v(s * 0.131, -0.104, side * 0.089);
                let end = bend
                    + v(
                        s * 0.031,
                        0.071 + 0.028 * (d.t * 3.4 + f + g).sin() * d.life,
                        0.078 * side,
                    );
                spline(m, &[(root, 0.071), (bend, 0.052), (end, 0.029)], 5, RIDGE);
                m.ball(end, v(0.029, 0.043, 0.028), 5, 3, ENAMEL);
            }
            // Fine hairs curve out of the skin along the dorsal ridge.
            for k in 0..21 {
                let h = k as f32 * 2.39996;
                let dir = v(0.61 * h.sin(), 1., 0.68 * h.cos()).normalize();
                let start = knuckle + dir * r * 1.02;
                let tip = start + dir * (0.076 + 0.038 * (h * 3.47).cos());
                let end = tip + v(0.049 * h.cos(), 0.031 * h.sin(), 0.047);
                m.quad(start, start + X * 0.005, tip + X * 0.002, tip, c(0x46343a));
                m.tri(tip, tip + X * 0.002, end, c(0x675156));
            }
        }
        let tendon = palm + v(0., 0.353, side * 0.174);
        spline(
            m,
            &[
                (tendon, 0.137),
                (knuckle + Y * r * 0.70, 0.14),
                (hinge + Z * side * r * 0.52, 0.054),
            ],
            n,
            RIDGE,
        );
    } else {
        // This hooked central finger stays between the incisors.
        let at = palm + v(0., -0.329, -0.826);
        let pinch = palm + v(0., -0.314 - 0.098 * d.wind, -0.992);
        spline(
            m,
            &[
                (wrist, 0.182),
                (wrist.lerp(pinch, 0.54), 0.126),
                (pinch, 0.132),
                (at, 0.122),
                (at + Z * 0.175, 0.119),
            ],
            n,
            RIDGE,
        );
    }
    m.push(foot, ry(angle), size);
    spline(
        m,
        &[
            (v(0., 0., 0.012), 0.139),
            (v(0., 0.062, 0.023), 0.171),
            (v(0., 0.299, 0.028), 0.186),
            (v(0., 0.444, 0.024), 0.201),
            (v(0., 0.525, 0.), 0.217),
            (v(0., 0.596, 0.005), 0.22),
            (v(0., 0.68, 0.019), 0.198),
            (v(0., 0.743, 0.048), 0.119),
            (v(0., 0.769, 0.063), 0.),
        ],
        n,
        PALM,
    );
    nail(m, d, swing + slam);
    m.pop();
}

fn bite(m: &mut Mesh, d: &Motion, center: Vec3) {
    m.push(center, Quat::IDENTITY, 1.);
    let gape = 0.036 + 0.013 * (d.t * 6.2).sin() * d.life + 0.107 * d.wind - 0.034 * d.snap;
    let n = [14, 9, 5][d.lod];
    m.ball(
        v(0., -gape * 0.5, 0.087),
        v(0.498, 0.255 + gape * 0.67, 0.152),
        n,
        8,
        CAVITY,
    );
    for s in [-1., 1.] {
        let y = if s > 0. { 0.18 } else { -0.185 - gape };
        let gum = |t: f32| v(0.454 * t, y * (1. - 0.56 * t * t), -0.036 + 0.111 * t * t);
        let row: [(Vec3, f32); 13] = std::array::from_fn(|j| {
            let u = (j as f32 - 6.) / 6.;
            (gum(u) + v(0., s * 0.105, 0.073), 0.143 - 0.023 * u.abs())
        });
        spline(m, &row, n, PALM);
        if d.lod == 0 {
            let lip = row.map(|(a, r)| (a + v(0., 0.012 * s, -r * 0.84), 0.039));
            spline(m, &lip, 7, RIDGE);
        }
        let count = if s > 0. { 9 } else { 10 };
        for i in 0..count {
            let u = 2. * (i as f32 + 0.5) / count as f32 - 1.;
            let a = gum(u) + v(0., -s * (0.033 + 0.013 * (u * 12.).sin()), 0.016);
            let col = if i % 3 == 0 { c(0xdbc095) } else { ENAMEL };
            let width = 0.056 - u.abs() * 0.006;
            if d.lod == 2 {
                m.oval(a, v(width, 0.095, 0.054), rz(u * 0.36), 5, 3, col);
            } else {
                m.push(
                    a,
                    ry(-0.46 * u) * rz(u * 0.29 + (i as f32 * 5.).cos() * 0.11),
                    1.,
                );
                let h = if s > 0. { 0.096 } else { 0.076 };
                // The biting edge of an incisor is wider than its root.
                spline(
                    m,
                    &[
                        (v(0., s * h * 1.11, 0.021), width * 0.58),
                        (v(0., s * h * 0.45, 0.), width * 0.87),
                        (v(0., -s * h * 0.18, 0.), width),
                        (v(0., -s * h * 0.82, -0.003), width * 0.92),
                        (v(0., -s * h * 0.973, -0.003), width * 0.77),
                        (v(0., -s * h, -0.003), 0.),
                    ],
                    8,
                    col,
                );
                if d.lod == 0 {
                    taper(
                        m,
                        v(-0.018, -s * 0.042, -0.046),
                        v(-0.018, s * 0.048, -0.055),
                        0.006,
                        0.,
                        c(0xfff4dd),
                    );
                }
                m.pop();
            }
        }
    }
    // A second thumb is wedged under the jaw and runs back into the palm.
    spline(
        m,
        &[
            (v(-0.424, -0.094, 0.197), 0.119),
            (v(-0.386, -0.198, 0.016), 0.118),
            (v(-0.254, -0.241 - gape, -0.085), 0.113),
            (v(-0.155, -0.172 - gape, -0.148), 0.11),
            (v(-0.107, -0.054 - gape, -0.133), 0.098),
            (v(-0.071, -0.04, 0.11), 0.084),
        ],
        n,
        RIDGE,
    );
    if d.lod < 2 {
        for i in 0..4 {
            let x = [-0.304, 0.234, 0.153, 0.36][i];
            let y = if i > 1 { -0.25 - gape } else { 0.084 };
            let root = v(x, y, -0.048);
            let end = root
                + v(
                    0.009 * (d.t * 4. + x * 9.).cos() * d.life,
                    -0.219 - gape - 0.037 * i as f32,
                    0.,
                );
            let wet = Mat::eye(0xdccfba, 0.14 * d.life);
            taper(m, root, end, 0.004, 0.002, wet);
            m.ball(end, v(0.006, 0.013, 0.006), 5, 2, wet);
        }
    }
    m.pop();
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let d = Motion {
        t: p.time + (p.id % 193) as f32 * 0.73,
        lod: if p.distance > 22. || p.dead > 0.93 {
            2
        } else if p.distance > 7. {
            1
        } else {
            0
        },
        life,
        wind: ease(attack / 0.58) * (1. - ease((attack - 0.67) / 0.23)) * tension,
        snap: ease((attack - 0.65) / 0.067) * (1. - ease((attack - 0.8) / 0.20)) * tension,
    };
    let bob = 0.021 * (d.t * 3.).cos() * life + 0.027 * (p.stride * 2.).sin() * p.speed * life;
    let sweep = ease((attack - 0.64) / 0.26);
    let recoil = (TAU * (attack - 0.7) * 20.).sin() * d.snap;
    let palm = v(
        0.093 * (2. * sweep - 1.) * (d.wind + d.snap) * 0.65,
        1.244 + bob + 0.132 * d.wind - 0.129 * d.snap - 0.026 * recoil - 0.22 * fall,
        0.071 + 0.067 * p.hurt * life - 0.076 * d.snap,
    );
    let n = [20, 13, 8][d.lod];
    m.push(p.pos, ry(-p.yaw), 1.);
    m.ball(palm, v(1.062, 0.582, 0.617), n, n / 2, PALM);
    m.ball(
        palm + v(0., 0.167, 0.179),
        v(0.663, 0.504, 0.52),
        n,
        n / 2,
        PALM,
    );
    if d.lod < 2 {
        // Flexor tendons converge into the folded wrist above the palm.
        for j in -3..=3 {
            let u = j as f32 / 3.;
            let path = [
                (palm + v(0.043 * u, 0.22, 0.636), 0.051),
                (palm + v(0.119 * u, 0.366, 0.63 - 0.026 * u * u), 0.065),
                (palm + v(0.294 * u, 0.548 - 0.064 * u * u, 0.456), 0.077),
                (palm + v(0.479 * u, 0.605 - 0.111 * u * u, 0.134), 0.073),
                (palm + v(0.518 * u, 0.544 - 0.082 * u * u, -0.133), 0.064),
                (palm + v(0.389 * u, 0.368 - 0.043 * u * u, -0.432), 0.083),
                (palm + v(0.274 * u, 0.159, -0.567 + 0.064 * u * u), 0.094),
                (palm + v(0.223 * u, 0.004, -0.634 + 0.058 * u * u), 0.047),
            ];
            spline(
                m,
                &path,
                if d.lod == 0 { 9 } else { 5 },
                if j % 2 == 0 { RIDGE } else { PALM },
            );
        }
    }
    for front in [false, true] {
        for lane in -2..=2 {
            digit(m, &d, p, lane, front, palm);
        }
    }
    bite(m, &d, palm + v(0., -0.301, -0.778));
    m.pop();
    for pt in &mut m.vertices[start..] {
        pt.pos[1] = p.pos.y + (pt.pos[1] - p.pos.y).max(0.) * (1. - fall * 0.74);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn knell_fan_keeps_contact() {
        let mut m = Mesh::default();
        for (distance, budget) in [(2., 96000), (11., 44000), (30., 11000)] {
            for i in 0..=25 {
                let phase = i as f32 / 25.;
                m.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut m,
                    &Pose {
                        distance,
                        attack: phase,
                        speed: 1.,
                        stride: phase * TAU,
                        time: phase * 4.,
                        dead: if i == 25 { 1. } else { 0. },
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
                            && (i != 25 || p.data[0] == 0.))
                );
            }
        }
    }
}
