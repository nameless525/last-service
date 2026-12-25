//! SERAPH. The pinions wrap around the ribs like fingers. Every dark spot on
//! the vanes is a living eye, including the ones visible from behind.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};

const HIDE: Mat = Mat::flesh(0xab928e);
const ROOT: Mat = Mat::flesh(0x724e61);
const RIDGE: Mat = Mat::skin(0xcbb8a7);
const TENDON: Mat = Mat::skin(0x947f84);
const HOLLOW: Mat = Mat::skin(0x220f22);
const TOOTH: Mat = Mat::skin(0xf2dfc5);
const CLAW: Mat = Mat::skin(0x593f4a);
const ASH: Mat = Mat::cloth(0x201c2b);
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

struct Motion {
    time: f32,
    phase: f32,
    wing_phase: f32,
    wake: f32,
    drift: Vec3,
    beat: f32,
    pull: f32,
    flare: f32,
    speed: f32,
    fold: f32,
    pain: f32,
    fall: f32,
    view: Vec3,
    gaze: Vec3,
    close: bool,
    far: bool,
    tiny: bool,
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let start = m.vertices.len();
    let fall = ease(p.dead);
    let life = 1. - fall;
    let speed = p.speed.clamp(0., 1.) * life;
    let time = afterlife::time(p) + (p.id % 173) as f32 * 2.39996;
    let wing_phase = time * 3.63 + (time * 1.4).cos() * 0.8;
    let beat = wing_phase.sin() * life;
    // A second, smaller deflection rolls down the vanes after the shoulder stops.
    let wake = ease((p.attack - 0.64) / 0.13) * (1. - ease((p.attack - 0.77) / 0.23)) * life;
    let pull = ease(p.attack / 0.46) * (1. - ease((p.attack - 0.52) / 0.18)) * life;
    let flare = ease((p.attack - 0.50) / 0.20) * (1. - ease((p.attack - 0.75) / 0.25)) * life;
    let pain = p.hurt.clamp(0., 1.) * life;
    let view = (m.eye - (p.pos + Y * 1.96)).normalize_or_zero();
    let gaze = if p.reach.length_squared() > 0.01 {
        view.lerp(
            (p.reach - Y * 2.59).normalize_or_zero(),
            (pull + flare).min(1.),
        )
    } else {
        view
    };
    let d = Motion {
        time,
        phase: p.stride,
        wing_phase,
        wake,
        drift: -p.travel.with_y(0.).normalize_or(-Z) * speed,
        beat,
        pull,
        flare,
        speed,
        pain,
        fall,
        view,
        gaze: gaze * life,
        fold: ease(p.climb).max((p.vy.abs() * 0.1).min(0.48)) * life,
        close: p.distance < 9. && p.dead < 0.89,
        far: p.distance > 19. || p.dead > 0.94,
        tiny: p.distance > 37.,
    };
    // The hips drift ahead, then the shoulders catch up in short jolts.
    // Roll onto the back after both knees have buckled.
    let lurch = (p.stride + 0.76 * p.stride.sin()).cos() * speed;
    let buckle = (fall * PI).sin();
    let landing = ease((fall - 0.66) / 0.15) * (1. - ease((fall - 0.81) / 0.19));
    let float = (wing_phase - 1.1).sin() * (0.023 + 0.048 * speed) * life;
    let roll = ease((fall - 0.15) / 0.85);
    let root = v(
        0.046 * lurch + 0.02 * beat,
        1.78 * life + 0.27 * fall - 0.45 * buckle + float - 0.048 * landing,
        0.61 * fall + 0.057 * pain - 0.043 * flare,
    );
    let pose = ry(-p.yaw + fall * 0.37) * rx(roll * FRAC_PI_2) * rz(0.038 * beat + 0.04 * lurch);
    m.push(p.pos + ry(-p.yaw) * root, pose, 1.);
    m.push(-Y * 1.78, Quat::IDENTITY, 1.);
    for s in [-1., 1.] {
        leg(m, &d, s, buckle);
    }
    let chest = v(0., 1.85, 0.);
    let pitch = -0.049 * lurch + 0.11 * pain - 0.056 * flare + 0.039 * pull + 0.043 * wake;
    m.push(chest, rx(pitch) * ry(0.075 * lurch + 0.09 * pull), 1.);
    m.push(-chest, Quat::IDENTITY, 1.);
    for s in [-1., 1.] {
        wing(m, &d, s);
        arm(m, &d, s);
    }
    halo(m, &d);
    trunk(m, &d);
    face(m, &d);
    m.pop();
    m.pop();
    m.pop();
    m.pop();
    // Preserve the spread of the feathers when the body lands.
    for pt in &mut m.vertices[start..] {
        let h = pt.pos[1] - p.pos.y;
        if h < 0.04 {
            pt.pos[1] = p.pos.y + 0.04 / (2. - h * 25.);
        }
    }
}

// The iris moves inside the lid and the glint stays on the cornea.
fn eye(m: &mut Mesh, d: &Motion, at: Vec3, q: Quat, r: f32, seed: f32) {
    let big = r >= 0.083;
    let full = d.close && big;
    if m.normal(q * Z).dot(d.view) > 0.17 && !big {
        return;
    }
    let blink = (d.time * 2.09 + seed * 6.05).rem_euclid(8.9);
    let shut = ease(1. - (blink - 0.17).abs() * 6.) * (1. - d.flare - d.pull).max(0.);
    let aperture = ((1. - shut) * (1. - ease(d.fall * 1.43))).max(0.045);
    let height = (0.52 + 0.14 * d.flare + 0.07 * d.pull) * aperture;
    let light = (1. - d.fall) * (0.36 + 0.7 * d.pull + 1.25 * d.flare);
    let pulse = d.flare + d.pull;
    let white = Mat::eye(if pulse > 0.35 { 0xffbca8 } else { 0xb3cacf }, light);
    let gleam = Mat::eye(0xe9f9ff, 2.8 * light);
    let dark = Mat::skin(0x03050f);
    let gum = Mat::flesh(0x893e4b);
    m.push(at, q, r);
    let u = m.normal(X).dot(d.gaze);
    let w = m.normal(Y).dot(d.gaze);
    let center = v(
        0.37 * u + 0.076 * (seed + d.time).cos(),
        0.21 * w * aperture,
        -0.24,
    );
    let n = if full {
        18
    } else if big && !d.far {
        10
    } else {
        6
    };
    let shape = |i: usize| {
        let (y, x) = (i as f32 * TAU / n as f32).sin_cos();
        (x, y * (1. - 0.27 * x.abs()))
    };
    let rim = |(x, y): (f32, f32)| v(x * 1.39, y * 0.94, 0.20);
    let lip = |(x, y): (f32, f32)| v(x * 1.15, y * (height + 0.16), -0.14);
    let inner = |(x, y): (f32, f32)| v(x, height * y, 0.);
    let mut a = shape(0);
    for i in 1..=n {
        let b = shape(i);
        let (pa, pb) = (inner(a), inner(b));
        if big && !d.far {
            m.quad(
                rim(a),
                rim(b),
                lip(b),
                lip(a),
                if i % 3 == 1 { HIDE } else { RIDGE },
            );
            m.quad(lip(a), lip(b), pb, pa, gum);
        } else {
            m.quad(
                rim(a),
                rim(b),
                pb,
                pa,
                if i <= n / 2 {
                    Mat::skin(0x957a72)
                } else {
                    ROOT
                },
            );
        }
        m.tri(pa, pb, center, if aperture > 0.16 { white } else { HOLLOW });
        if full && aperture > 0.16 {
            let vein = (pa + pb) * 0.5;
            m.tri(
                pa - Z * 0.013,
                pb - Z * 0.013,
                vein.lerp(center, 0.24 + 0.08 * (i as f32).sin()) - Z * 0.017,
                gum,
            );
        }
        if full && aperture > 0.16 {
            let fang = (pa + pb) * 0.5
                + v(0., if i <= n / 2 { -1. } else { 1. }, 0.)
                    * (if i % 3 == 0 { 0.265 } else { 0.181 })
                    * aperture
                - Z * 0.24;
            let edge = (pb - pa) * 0.25;
            m.quad(
                pa - Z * 0.09,
                pb - Z * 0.09,
                fang + edge,
                fang - edge,
                TOOTH,
            );
        }
        a = b;
    }
    if aperture > 0.16 {
        let ring = |i: usize| {
            let (y, x) = (i as f32 * TAU / n as f32).sin_cos();
            v(x, y * aperture, 0.)
        };
        let iris = if pulse > 0.35 { 0xe73127 } else { 0x477e85 };
        let pupil = center - Z * 0.084;
        let mut a = ring(0);
        for i in 1..=n {
            let b = ring(i);
            if big && !d.far {
                m.quad(
                    center + a * 0.387,
                    center + b * 0.387,
                    pupil + b * 0.253,
                    pupil + a * 0.253,
                    Mat::eye(iris, light * if i % 3 == 0 { 0.42 } else { 0.87 }),
                );
            }
            if full {
                m.quad(
                    center + a * 0.448 + Z * 0.035,
                    center + b * 0.448 + Z * 0.035,
                    center + b * 0.387,
                    center + a * 0.387,
                    Mat::skin(0x16242a),
                );
            }
            let rr = if big && !d.far { 0.255 } else { 0.386 };
            m.tri(pupil, pupil + a * rr, pupil + b * rr, dark);
            a = b;
        }
        let spark = pupil + v(-0.13, 0.14 * aperture, -0.031);
        if full {
            let second = pupil + v(0.12, -0.08 * aperture, -0.036);
            m.tri(
                second - X * 0.039,
                second + X * 0.039,
                second + Y * 0.053,
                gleam,
            );
        }
        m.tri(
            spark - X * 0.108,
            spark + X * 0.108,
            spark + Y * 0.168,
            gleam,
        );
    }
    m.pop();
}

// Right wing, in centimetres from the spine and soles. Inclination is
// measured from the hanging tip. The inner ranks are shorter coverts.
#[rustfmt::skip]
const EYES:&[(f32,f32,f32,f32)] = &[
    (49.,310.,1.38,1.04),(70.,296.,1.01,1.14),(92.,280.,1.00,0.89),
    (103.,259.,0.92,1.11),(121.,241.,0.73,1.04),(132.,224.,0.72,1.02),
    (138.,203.,0.49,1.05),(145.,183.,0.51,0.89),(145.,164.,0.22,1.02),
    (145.,143.,0.09,0.98),(141.,123.,-0.14,0.93),(135.,102.,-0.12,1.00),
    (127.,85.,-0.26,1.06),(120.,65.,-0.33,1.04),(109.,46.,-0.37,1.18),
    (103.,30.,-0.42,1.05),
    (71.,281.,0.63,0.91),(84.,263.,0.58,1.09),(94.,242.,0.63,1.12),
    (106.,225.,0.49,1.06),(116.,207.,0.49,1.15),(125.,187.,0.36,1.01),
    (127.,164.,0.18,1.00),(128.,144.,0.10,1.13),(125.,122.,0.04,1.04),
    (119.,101.,-0.18,1.11),(114.,82.,-0.21,0.90),(104.,66.,-0.19,0.94),
    (63.,259.,0.47,0.82),(80.,244.,0.48,0.87),(91.,225.,0.46,0.88),
    (98.,205.,0.39,1.03),(107.,187.,0.15,0.91),(109.,168.,0.23,1.03),
    (112.,148.,0.21,1.06),(109.,130.,0.07,0.95),(105.,109.,0.00,0.93),
    (99.,93.,-0.08,0.85),
    (59.,242.,1.15,0.90),(67.,224.,1.14,1.37),(80.,207.,0.29,0.88),
    (87.,188.,0.23,0.90),(92.,169.,0.18,0.79),(95.,151.,0.12,0.85),
    (98.,133.,0.05,0.79),(61.,203.,0.20,0.74),(68.,186.,0.18,0.75),
    (75.,168.,0.21,0.65),
];

fn wing(m: &mut Mesh, d: &Motion, s: f32) {
    let root = v(0.385 * s, 2.36, 0.126);
    let beat = (d.wing_phase + 0.17 * s).sin();
    let open = (1. - d.fold) * (1. - d.fall);
    let fan = (0.04 + beat * (0.045 + d.speed * 0.11) + d.flare * 1.19) * open + 0.61 * d.fall;
    let swing = 0.19 * beat * open - 1.36 * d.pull + d.fold * 0.91 + 0.22 * d.flare;
    m.push(root, ry(-s * swing) * rz(s * fan), 1.);
    let point = |x: f32, y: f32| {
        let drop = (2.39 - y).max(0.);
        let delay = (d.wing_phase - drop * 0.98 + s * 0.17).sin();
        let whip = drop * (0.12 * (d.wake - d.flare) + 0.056 * d.drift.z) * open;
        let flex = (1. - d.pull - d.fold).max(0.) * (1. - d.fall);
        let span = x - 0.385;
        let reach =
            span * (1. - 0.32 * d.fold) + (0.32 * drop + 0.63 * (y - 2.28).max(0.)) * d.flare;
        let depth = (span * 0.43 + drop * 0.32 + 0.097 * drop * delay * flex) * (1. - d.fall)
            - d.pull * (drop * 0.42 + 0.79 * span)
            - d.fold * 0.16 * drop
            + whip;
        v(s * reach, y - 2.36 + 0.05 * delay * span * flex, depth)
    };
    // A cambered web gives the overlapping feathers volume along the edge.
    let mut rim = [Vec3::ZERO; 3];
    for (i, (y, a, b)) in [
        (3.12, 0.36, 0.59),
        (2.96, 0.48, 0.84),
        (2.73, 0.52, 1.05),
        (2.44, 0.41, 1.27),
        (2.22, 0.40, 1.40),
        (1.96, 0.54, 1.50),
        (1.65, 0.74, 1.51),
        (1.30, 0.91, 1.47),
        (0.97, 1.04, 1.39),
        (0.61, 1.03, 1.24),
        (0.30, 1.00, 1.09),
        (0.09, 0.92, 0.93),
    ]
    .into_iter()
    .enumerate()
    {
        let row = [
            point(a, y),
            point((a + b) * 0.5, y) + Z * 0.041,
            point(b, y),
        ];
        if i > 0 {
            for j in 0..2 {
                m.quad(rim[j], rim[j + 1], row[j + 1], row[j], ASH);
            }
        }
        rim = row;
    }
    m.tube(Vec3::ZERO, point(0.64, 2.34), 0.113, 0.129, 6, ROOT);
    // Taut fibres curve out of the deltoid and run up the leading edge.
    if !d.far {
        for k in 0..5 {
            let t = k as f32 * 0.028;
            let path = [
                v(-0.08 * s, 0.07, -0.145),
                point(0.51 + t, 2.43) - Z * 0.125,
                point(0.561 + t, 2.66) - Z * 0.093,
                point(0.527 + t, 2.87) - Z * 0.084,
                point(0.389 + t, 3.116) - Z * 0.056,
            ];
            cord(
                m,
                &path,
                0.018,
                if k % 2 == 0 {
                    ASH
                } else {
                    Mat::cloth(0x615366)
                },
            );
            if d.close {
                cord(m, &path.map(|p| p + Z * 0.176), 0.019, ASH);
            }
        }
    }
    for (i, &(x, y, angle, size)) in EYES.iter().enumerate() {
        if d.tiny && i >= 16 && i % 2 == 0 {
            continue;
        }
        let id = i as f32;
        let (x, y) = (x * 0.01, y * 0.01);
        let flutter = (d.time * 4.2 + 0.31 * id + 0.16 * s).sin() * (1. - d.fall);
        let (sn, cs) = (angle + 0.044 * flutter + 0.08 * d.flare).sin_cos();
        let pos = point(x, y);
        let down = (point(x + 0.1 * sn, y - 0.1 * cs) - pos).normalize_or_zero();
        let cross = (point(x + 0.1 * cs, y + 0.1 * sn) - pos).normalize_or_zero();
        let normal = s * down.cross(cross).normalize_or_zero();
        let incidence = m.normal(normal).dot(d.view);
        let rear = incidence > 0.;
        let n = if rear { normal } else { -normal };
        let lateral = down.cross(n);
        let len = size * (0.3178 + 0.05 * (id * 3.7).cos() + 0.09 * d.flare);
        let w = size * if i < 16 { 0.089 } else { 0.097 };
        let drift = (id * 1.7).cos() * 0.01;
        // Taper the relief at grazing angles so the quills meet the
        // underlying membrane instead of jumping from front to back.
        let relief = n * ease(incidence.abs() * 4.);
        let base = pos + relief * (0.055 + drift + 0.009 * (y - 1.6));
        let tip = base + down * len + cross * (0.011 * flutter - 0.027) + relief * 0.026 * flutter;
        let dark = Mat::cloth([0x211b2b, 0x282333, 0x302837][i % 3]);
        let light = Mat::cloth([0x423c4e, 0x514759, 0x3b3548][i % 3]);
        let top = base - down * w * 1.71 - relief * 0.071;
        let mid = base + relief * 0.043;
        let stem = base + down * (len * 0.48) + relief * 0.016;
        for sign in [-1., 1.] {
            let edge = base + lateral * w * sign;
            let notch = edge + down * (len * 0.53) - lateral * w * sign * 0.49 - relief * 0.025;
            let color = if sign > 0. { light } else { dark };
            m.tri(top, edge, mid, color);
            m.quad(mid, edge, notch, stem, color);
            m.tri(stem, notch, tip, color);
            if !d.far {
                m.tri(
                    edge,
                    edge.lerp(mid, 0.38),
                    notch + down * 0.096 + lateral * 0.046 * sign,
                    ASH,
                );
                m.tri(
                    notch,
                    notch.lerp(stem, 0.56),
                    tip + 0.037 * sign * lateral - down * 0.061,
                    light,
                );
                m.tri(mid, mid + sign * lateral * 0.012, tip, Mat::skin(0x6d5c64));
            }
            if d.close {
                for j in 1..=3 {
                    let k = j as f32 * 0.23;
                    let shaft = mid.lerp(stem, k) + n * 0.004;
                    let barb = edge.lerp(notch, k) + down * 0.078;
                    m.tri(
                        shaft,
                        shaft + down * 0.013,
                        barb,
                        if j % 2 == 0 { ASH } else { light },
                    );
                }
            }
        }
        if !d.tiny && (!d.far || i % 2 == 1) && incidence.abs() > 0.03 {
            let q = Quat::from_rotation_arc(-Z, n);
            let axis = q.conjugate() * down;
            let width = if i == 39 { 0.104 } else { 0.066 * size };
            eye(
                m,
                d,
                mid + n * 0.008,
                q * rz(axis.y.atan2(axis.x)),
                width,
                id + 0.2 * s,
            );
        }
    }
    m.pop();
}

fn halo(m: &mut Mesh, d: &Motion) {
    let charge = (d.pull + 1.4 * d.flare) * (1. - d.fall);
    let segments = if d.far { 16 } else { 32 };
    let center = v(0., 2.76 - 0.16 * d.fall, 0.18);
    let rim = Mat::eye(0xff432c, 1.82 * charge);
    if charge > 0.05 {
        m.light(center, 0xff2518, charge * 3.3, 2.9);
        m.glow(center, 0.67 + 0.21 * d.flare, 0xff3718, charge * 0.41);
    }
    for k in 0..if d.tiny { 2 } else { 4 } {
        let phase = k as f32 * FRAC_PI_2;
        let tilt = phase * 0.55 + 0.143 * (d.time + phase).cos() * (1. - d.fall) + charge * 0.62;
        let rotation = rz(tilt)
            * ry(0.75 * (phase + 0.49 * d.time + charge).sin() * (1. - d.fall))
            * rx(0.21 * k as f32);
        m.push(
            center,
            rotation,
            (1. - 0.69 * d.fall) * (1. + charge * 0.26),
        );
        let point = |a: f32| {
            let (s, c) = a.sin_cos();
            v(c * 0.523, s * 0.312, 0.065 * (a * 2. + phase).sin())
        };
        let mut a = point(0.);
        for i in 1..=segments {
            let u = i as f32 * TAU / segments as f32;
            let b = point(u);
            let w = (b - a).cross(Z).normalize_or_zero();
            taper(
                m,
                a,
                b,
                0.022,
                0.023,
                if i % 4 == 0 { ROOT } else { TENDON },
            );
            if !d.far {
                let front = if m.normal(Z).dot(d.view) > 0. { Z } else { -Z };
                let edge = front * 0.019;
                m.quad(
                    a + edge,
                    b + edge,
                    b + edge + w * 0.013,
                    a + edge + w * 0.013,
                    if charge > 0.04 { rim } else { RIDGE },
                );
                if i % 4 == 1 {
                    let q = ry(if front.z > 0. { PI } else { 0. });
                    let axis = q * (a - b);
                    eye(
                        m,
                        d,
                        a + edge,
                        q * rz(axis.y.atan2(axis.x)),
                        0.034,
                        phase + u,
                    );
                }
            }
            a = b;
        }
        m.pop();
    }
}

fn cord(m: &mut Mesh, path: &[Vec3], r: f32, mat: Mat) {
    for ab in path.windows(2) {
        taper(m, ab[0], ab[1], r, r, mat)
    }
}

// Wind catches the roots of the mane first. The long ends lag behind the
// recoil of the skull and drift separately, even between attacks.
fn strand(m: &mut Mesh, d: &Motion, start: Vec3, len: f32, w: f32, id: f32) {
    let n = if d.close { 6 } else { 4 };
    let mut last = start;
    let mut width = X * w;
    for i in 1..=n {
        let u = i as f32 / n as f32;
        let phase = d.time * 3.7 + id - 4.2 * u;
        let twist = (u * 12.5 + id).sin();
        let at = start
            + v(
                0.038 * phase.sin() * (1. - d.fall) + 0.024 * twist,
                -len,
                0.027 * phase.cos() * (1. - d.fall)
                    + 0.23 * (d.flare - 0.62 * d.wake)
                    + 0.12 * d.drift.z
                    + 0.048 * twist,
            ) * u;
        let taper = v(0.83, 0., twist) * w * (1. - u) * (1. + 0.37 * twist);
        m.quad(
            last - width,
            last + width,
            at + taper,
            at - taper,
            if id.sin() > 0. {
                Mat::skin(0x957a72)
            } else {
                ROOT
            },
        );
        if d.close {
            m.quad(
                last - width,
                last - width * 0.63 - Z * 0.003,
                at - taper * 0.63 - Z * 0.003,
                at - taper,
                RIDGE,
            );
        }
        last = at;
        width = taper;
    }
}

fn trunk(m: &mut Mesh, d: &Motion) {
    // A hollow waist with a pronounced lumbar curve between the two
    // expanded segments of the rib cage.
    loft(
        m,
        &[
            (1.47, 0.064, 0.089, 0.),
            (1.63, 0.267, 0.172, -0.025),
            (1.81, 0.271, 0.193, 0.),
            (1.99, 0.17, 0.158, 0.062),
            (2.24, 0.267, 0.186, -0.013),
            (2.35, 0.387, 0.183, -0.061),
            (2.45, 0.292, 0.168, -0.102),
            (2.51, 0.107, 0.138, -0.175),
        ],
        ROOT,
    );
    for side in [-1., 1.] {
        // Mouths on the spine face away from the creature, just like
        // the ones in front. Skip the obscured inner details.
        let q = ry(if side > 0. { PI } else { 0. });
        let visible = m.normal(side * Z).dot(d.view) > -0.22;
        for (i, (y, w, z, depth)) in [
            (1.79, 0.154, 0., 0.195),
            (1.981, 0.084, 0.058, 0.154),
            (2.168, 0.115, 0., 0.19),
            (2.345, 0.118, -0.058, 0.181),
        ]
        .into_iter()
        .enumerate()
        {
            let at = v(0., y, z + side * depth);
            m.ball(
                at,
                v(w * 1.47, w * 0.99, w * 0.62),
                if d.far { 5 } else { 10 },
                4,
                HIDE,
            );
            if visible {
                eye(m, d, at + Z * side * w * 0.63, q, w, i as f32);
            }
            if d.far {
                continue;
            }
            for s in [-1., 1.] {
                let rib = [
                    at + v(0., -w * 1.22, 0.),
                    at + v(s * w * 1.04, -w * 0.71, side * w * 0.39),
                    at + v(s * w * 1.54, 0.029, side * w * 0.048),
                    at + v(s * w * 1.18, w * 0.64, -side * depth * 0.84),
                ];
                cord(m, &rib, w * 0.196, TENDON);
                if d.close {
                    cord(
                        m,
                        &rib.map(|p| p + v(0., 0.026, 0.012 * side)),
                        w * 0.067,
                        RIDGE,
                    );
                }
            }
        }
        let shoulder = v(0.365 * side, 2.356, -0.082);
        m.ball(shoulder, v(0.135, 0.158, 0.138), 9, 5, HIDE);
        if !d.far {
            for k in 0..3 {
                let y = 2.37 - k as f32 * 0.117;
                cord(
                    m,
                    &[
                        v(0.115 * side, y - 0.055, -0.199),
                        v(0.249 * side, y, -0.109),
                        v(0.276 * side, y + 0.029, 0.044),
                        v(0.109 * side, y + 0.06, 0.17),
                    ],
                    0.023,
                    TENDON,
                );
            }
            for k in 0..3 {
                let id = side * (k as f32 + 0.5);
                strand(
                    m,
                    d,
                    shoulder + v(-0.039 * id, 0.116, 0.059),
                    0.577 + 0.18 * id.sin(),
                    0.029,
                    id,
                );
            }
        }
        eye(
            m,
            d,
            shoulder - Z * 0.14,
            ry(-0.34 * side) * rz(-0.35 * side),
            0.079,
            side * 4.7,
        );
        if !d.far {
            eye(m, d, shoulder + Z * 0.134, ry(PI), 0.087, side * 3.7);
            cord(
                m,
                &[
                    shoulder - X * side * 0.11,
                    shoulder + v(0.06 * side, 0.15, 0.01),
                    shoulder + v(0.14 * side, 0.02, 0.11),
                ],
                0.028,
                RIDGE,
            );
        }
    }
    for i in 0..if d.far { 6 } else { 16 } {
        let id = i as f32;
        let x = (id * 4.711 + id * 0.41).sin();
        let root = v(0.317 * x, 1.79, 0.095 + 0.052 * id.sin());
        strand(
            m,
            d,
            root,
            0.846 + 0.33 * (id * 2.1).sin(),
            0.028 + 0.019 * id.cos(),
            id,
        );
    }
}

fn face(m: &mut Mesh, d: &Motion) {
    let jerk =
        (ease(0.5 + 2.8 * (d.time * 1.66 + 0.72 * d.time.sin()).sin()) - 0.5) * (1. - d.fall);
    let land = ease((d.fall - 0.45) / 0.54);
    let center = v(
        0.017 * jerk,
        2.59 + 0.123 * land + 0.022 * d.beat - 0.047 * d.pull,
        -0.46 - 0.038 * d.flare + 0.514 * land,
    );
    let base = v(0., 2.4, -0.103);
    m.tube(base, center, 0.18, 0.122, 9, ROOT);
    for s in [-1., 1.] {
        let start = base + X * 0.16 * s;
        cord(
            m,
            &[
                start,
                start + v(-0.012 * s, 0.12, -0.108),
                center + X * s * 0.092,
            ],
            0.043,
            TENDON,
        );
    }
    let focus = m.normal(Y).dot(d.gaze).clamp(-0.7, 0.5);
    let turn = m.normal(X).dot(d.gaze);
    let pitch =
        -0.166 + 0.38 * focus - 0.26 * d.pull + 0.22 * d.flare + 0.37 * d.pain + 0.23 * land;
    let roll = (0.35 + 0.27 * jerk) * (1. - d.flare) - 0.62 * d.pain;
    m.push(
        center,
        ry(-0.37 * turn + 0.116 * jerk + 0.61 * land) * rx(pitch) * rz(roll),
        1.,
    );
    let n = if d.far { 7 } else { 14 };
    m.ball(v(0., 0.05, 0.015), v(0.174, 0.196, 0.189), n, 7, HIDE);
    m.ball(v(0., 0.085, -0.129), v(0.142, 0.098, 0.068), n, 5, ROOT);
    eye(m, d, v(0., 0.088, -0.194), Quat::IDENTITY, 0.112, 2.11);

    if d.close {
        anatomy::Part::Orbit.draw(m, Vec3::ZERO, Vec3::ONE);
    }
    let gap = 0.075 + 0.017 * d.beat + 0.042 * d.pull + 0.132 * d.flare + 0.035 * d.fall;
    let upper = v(0., -0.058, -0.191);
    let lower = upper + v(-0.021, -gap, 0.018 + 0.062 * d.flare);
    let middle = upper.lerp(lower, 0.5);
    m.ball(
        middle + Z * 0.021,
        v(0.117, gap * 0.73, 0.052),
        n,
        4,
        HOLLOW,
    );
    m.ball(
        lower + v(0., -0.029, 0.036),
        v(0.109, 0.067, 0.081),
        n,
        5,
        HIDE,
    );
    for s in [-1., 1.] {
        let jaw = v(0.131 * s, -0.045, -0.076);
        m.tube(
            jaw,
            lower + v(0.071 * s, -0.024, 0.043),
            0.047,
            0.036,
            7,
            HIDE,
        );
        m.ball(jaw, v(0.055, 0.083, 0.089), 7, 4, ROOT);
        if !d.tiny {
            eye(
                m,
                d,
                jaw + v(0.033 * s, 0.027, -0.061),
                ry(-s * 0.85) * rz(s * 0.29),
                0.039,
                s,
            );
            let nasal = v(0.023 * s, -0.009, -0.198);
            m.oval(nasal, v(0.014, 0.028, 0.011), rz(s * 0.32), 6, 3, HOLLOW);
            cord(
                m,
                &[
                    nasal + X * s * 0.021,
                    v(s * 0.108, 0.026, -0.173),
                    v(s * 0.158, 0.08, -0.103),
                    v(s * 0.148, 0.152, -0.067),
                ],
                0.015,
                RIDGE,
            );
            cord(
                m,
                &[
                    v(0., 0.213, -0.076),
                    v(s * 0.102, 0.17, -0.141),
                    v(s * 0.16, 0.111, -0.151),
                    jaw,
                ],
                0.022,
                TENDON,
            );
            cord(
                m,
                &[
                    jaw + v(0., 0., -0.059),
                    jaw + v(s * 0.041, -0.042, -0.024),
                    lower + v(0.078 * s, -0.034, 0.),
                    lower + v(0., -0.056, -0.034),
                ],
                0.017,
                RIDGE,
            );
        }
        // Both lips purse and recede towards the corners as the jaw opens.
        let lip = if s > 0. { upper } else { lower };
        let teeth = if d.far { 6 } else { 12 };
        let point = |k: usize| {
            let t = k as f32 / teeth as f32 * 2. - 1.;
            lip + v(t * 0.111, -s * 0.026 * t * t, 0.036 * t * t - 0.036)
        };
        for i in 0..teeth {
            let (a, b) = (point(i), point(i + 1));
            let canine = i == 2 || i == teeth - 3;
            let length = if canine {
                0.054
            } else {
                0.026 + 0.009 * (i as f32).sin()
            };
            if d.close && canine {
                let base = a.lerp(b, 0.5) - Z * 0.006;
                m.push(base, rz(if i == 2 { s * 0.12 } else { -s * 0.12 }), 1.);
                anatomy::Part::Canine.draw(m, Vec3::ZERO, v(0.01, s * length, 0.033));
                m.pop();
            } else {
                let tip = a.lerp(b, 0.5)
                    + v(-0.002 + (i as f32 * 2.33).cos() * 0.006, -s * length, -0.01);
                let w = (b - a) * 0.28;
                let margin = (b - a) * 0.10;
                m.quad(
                    a + margin,
                    b - margin,
                    tip + w,
                    tip - w,
                    if i % 4 == 1 { RIDGE } else { TOOTH },
                );
                if d.close {
                    m.quad(
                        b - margin,
                        b + Z * 0.014,
                        tip + w + Z * 0.015,
                        tip + w,
                        TENDON,
                    );
                }
                if !d.far {
                    m.tri(a, tip - w, tip + Z * 0.018, TENDON);
                }
            }
            if !d.far {
                taper(
                    m,
                    a + Y * s * 0.012,
                    b + Y * s * 0.012,
                    0.014,
                    0.013,
                    Mat::flesh(0x7f2730),
                );
            }
        }
    }
    // Split, rope-like curtains part around the mouth.
    let count = if d.far {
        8
    } else if d.close {
        27
    } else {
        16
    };
    for i in 0..count {
        let id = i as f32;
        let a = id * 4.85 / count as f32 - 2.425;
        let (sn, cs) = a.sin_cos();
        let crown = v(0.067 * sn, 0.218 + 0.011 * id.sin(), 0.089 * cs);
        let temple = v(0.183 * sn, 0.119 + 0.052 * id.cos(), 0.183 * cs);
        let root = v(0.198 * sn, -0.064 + 0.027 * id.sin(), 0.195 * cs);
        let mat = if i % 3 == 0 { RIDGE } else { TENDON };
        cord(m, &[crown, temple, root], 0.016, mat);
        strand(m, d, root, 0.51 + 0.215 * (id * 2.7).cos(), 0.028, id + 0.4);
    }
    m.pop();
}

// A narrow bone in the centre, thicker roots, two spiralling sinews and
// a row of eyes in the opening between the sinews.
fn bone(m: &mut Mesh, d: &Motion, a: Vec3, b: Vec3, w: f32, s: f32) {
    let axis = (b - a).normalize_or_zero();
    let right = axis.cross(Z).try_normalize().unwrap_or(X);
    let facing = axis.cross(right);
    let mid = a.lerp(b, 0.62) + right * w * s * 0.19;
    let sides = if d.far { 4 } else { 7 };
    m.tube(a, mid, w * 1.06, w * 0.58, sides, HIDE);
    m.tube(mid, b, w * 0.58, w * 0.79, sides, ROOT);
    if d.far {
        return;
    }
    let q = Quat::from_rotation_arc(-Z, facing);
    let across = q.conjugate() * right;
    let q = q * rz(across.y.atan2(across.x));
    for i in 0..4 {
        let t = (i as f32 + 1.) / 5.;
        let r = w * (1. - 0.7 * t + 0.53 * ease((t - 0.55) / 0.45));
        let p = a.lerp(b, t) + right * ((i as f32).sin() * w * 0.23 * s);
        eye(
            m,
            d,
            p + facing * r,
            q * rz(-0.22 + 0.15 * i as f32),
            r * 0.79,
            t * 4.1,
        );
    }
    for side in [-1., 1.] {
        let mut last = a + right * w * side;
        for i in 1..=6 {
            let t = i as f32 / 6.;
            let twist = (t * 7.).sin();
            let p = a.lerp(b, t)
                + right * w * (side * (0.91 - 0.39 * (PI * t).sin()) + 0.13 * twist)
                + facing * w * (0.39 + 0.32 * side * twist);
            taper(
                m,
                last,
                p,
                w * 0.23,
                w * 0.2,
                if i % 2 == 0 { TENDON } else { RIDGE },
            );
            if d.close {
                taper(
                    m,
                    last - facing * w,
                    p - facing * w,
                    w * 0.19,
                    w * 0.18,
                    TENDON,
                );
            }
            last = p;
        }
    }
}

fn arm(m: &mut Mesh, d: &Motion, s: f32) {
    let swing = s * d.speed * (d.phase + 0.64).sin();
    let tremor = (d.time * 2.25 + s * 1.91).sin() * (1. - d.fall);
    let reach = d.flare;
    let follow = d.wake - d.flare;
    let start = v(s * 0.37, 2.36, -0.079);
    if !d.far {
        for k in 0..4 {
            let y = 0.029 * k as f32;
            let path = [
                start + v(-s * 0.094, 0.102 - y, -0.083),
                start + v(0.047 * s, 0.131 - y, -0.096),
                start + v(0.14 * s, 0.078 - y, -0.021),
                start + v(0.117 * s, -0.065 - y, 0.004),
            ];
            cord(m, &path, 0.012, if k % 2 == 0 { TENDON } else { RIDGE });
        }
    }
    let elbow = v(
        s * (0.51 + 0.125 * d.pull + 0.28 * reach),
        1.715 + 0.039 * tremor + 0.289 * reach,
        -0.036 + 0.199 * d.fall + 0.099 * swing - 0.37 * reach,
    );
    let wrist = v(
        s * (0.664 + 0.034 * tremor + 0.063 * d.pull + 0.38 * reach),
        1.111 + 0.083 * d.pull + 0.81 * reach + 0.06 * swing,
        -0.235 + 0.421 * d.fall + 0.19 * swing - 0.24 * d.pull - 0.68 * reach,
    );
    bone(m, d, start, elbow, 0.083, s);
    bone(m, d, elbow, wrist, 0.069, s);
    m.ball(elbow, v(0.095, 0.115, 0.099), 8, 4, HIDE);
    eye(m, d, elbow - Z * 0.093, rz(0.4 * s), 0.066, s * 1.9);
    let curl = 0.088 * d.pull - 0.16 * reach;
    m.push(
        wrist,
        rz(s * (0.16 * reach - 0.18 + 0.74 * d.fall))
            * rx(0.21 - 0.37 * d.fall + reach * 0.85 + 0.088 * tremor + 0.46 * follow),
        1.,
    );
    let palm = v(0., -0.112, -0.036);
    m.ball(palm, v(0.116, 0.174, 0.076), 9, 5, ROOT);
    eye(m, d, palm - Z * 0.074, rz(-s * 0.38), 0.073, s * 1.6);
    for i in 0..5 {
        let k = i as f32 - 2.21;
        let thumb = i == 0;
        let len = if thumb { 0.16 } else { 0.299 - 0.036 * k.abs() };
        let knuckle = palm
            + v(
                s * k * 0.051,
                if thumb {
                    -0.01
                } else {
                    -0.121 + 0.02 * k.abs()
                },
                -0.017,
            );
        let bend = knuckle
            + v(
                s * k * (0.043 + 0.019 * reach),
                -len * 0.49,
                0.037 + 0.063 * reach,
            );
        let crook = 0.2 * (d.time * 3.8 + k + s).sin() * (1. - d.fall) - 0.31 * follow;
        let end = bend + rx(crook) * v(s * (0.021 * k + curl * 0.23), -len * 0.52, -0.044 - curl);
        let tip = end + v(-s * 0.031 * k, -0.095, -0.056 - curl * 0.3);
        let root = palm + v(0., 0.129, -0.021);
        taper(m, root, knuckle, 0.021, 0.025, TENDON);
        taper(m, knuckle, bend, 0.025, 0.019, HIDE);
        taper(m, bend, end, 0.022, 0.014, TENDON);
        if d.close {
            let axis = tip - end;
            m.push(
                end,
                Quat::from_rotation_arc(-Y, axis.normalize()),
                axis.length(),
            );
            anatomy::Part::Nail.draw(m, Vec3::ZERO, Vec3::ONE);
            m.pop();
        } else {
            taper(m, end, tip, 0.021, 0., CLAW);
        }
        if !d.far {
            m.ball(knuckle, v(0.032, 0.036, 0.033), 5, 3, HIDE);
            m.ball(bend, v(0.024, 0.028, 0.022), 5, 3, ROOT);
            eye(m, d, knuckle - Z * 0.031, Quat::IDENTITY, 0.022, k);
        }
    }
    m.pop();
}

fn leg(m: &mut Mesh, d: &Motion, s: f32, buckle: f32) {
    let drag = (d.phase - 0.71).cos() * s * d.speed;
    let hip = v(0.153 * s, 1.721, -0.031);
    let knee = v(
        s * (0.191 + 0.028 * d.beat + 0.076 * d.flare + 0.21 * buckle),
        1.226 + drag * 0.13 + 0.14 * d.pull + 0.19 * buckle,
        -0.235 - 0.13 * drag - 0.37 * buckle,
    );
    let ankle = v(
        s * (0.173 + 0.051 * drag + 0.095 * d.flare + 0.19 * d.fall),
        0.241 + 0.23 * ease(drag) + 0.129 * d.pull + 0.56 * buckle,
        0.095 + 0.11 * d.beat - 0.212 * drag,
    ) + 0.259 * d.drift;
    bone(m, d, hip, knee, 0.115, s);
    bone(m, d, knee, ankle, 0.081, s);
    m.ball(knee, v(0.141, 0.161, 0.159), 9, 5, HIDE);
    eye(m, d, knee - Z * 0.154, ry(-s * 0.1), 0.102, s * 3.42);
    m.ball(ankle, v(0.082, 0.111, 0.074), 7, 4, ROOT);
    m.push(
        ankle,
        ry(-s * 0.164) * rx(-0.31 * d.speed - 0.11 * d.pull),
        1.,
    );
    let arch = v(0., -0.116, -0.069);
    m.tube(Vec3::ZERO, arch, 0.051, 0.077, 6, HIDE);
    eye(m, d, arch - Z * 0.07, Quat::IDENTITY, 0.043, s);
    for i in 0..4 {
        let k = i as f32 - 1.5;
        let pad = arch + v(k * 0.059, -0.035, -0.103 + 0.033 * k.abs());
        let toe = pad + v(0.026 * k, -0.017, -0.061);
        let talon = toe + v(0.004 * k, -0.077, -0.016);
        taper(m, arch + X * k * 0.018, pad, 0.036, 0.024, TENDON);
        taper(m, pad, toe, 0.032, 0.022, HIDE);
        taper(m, toe, talon, 0.022, 0., CLAW);
        if !d.far {
            m.ball(pad, Vec3::splat(0.032), 5, 3, HIDE);
        }
    }
    m.pop();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eclipse_closes_around_the_core_then_opens_at_impact() {
        let mut m = Mesh::default();
        let mut span = |attack, climb| {
            m.clear(v(0., 1.6, -6.), X, Y);
            draw(
                &mut m,
                &Pose {
                    kind: 25,
                    time: 1.2,
                    attack,
                    climb,
                    ..Default::default()
                },
            );
            let mut width = 0f32;
            for v in &m.vertices {
                width = width.max(v.pos[0].abs());
            }
            width
        };
        let rest = span(0., 0.);
        assert!(span(0.46, 0.) < rest * 0.8);
        assert!(span(0., 1.) < rest * 0.8);
        assert!(span(0.70, 0.) > rest * 1.5);
        assert_eq!(span(1., 0.), rest);
    }

    #[test]
    fn seraph_mesh_budget_and_ground_contact() {
        let mut mesh = Mesh::default();
        for (distance, budget) in [(4., 65000), (30., 20000), (60., 14000)] {
            for i in 0..36 {
                let time = i as f32 * 0.63;
                let dead = if i < 24 { 0. } else { (i - 24) as f32 / 11. };
                mesh.clear(v(0., 1.62, -distance), X, Y);
                let p = Pose {
                    kind: 25,
                    time,
                    dead,
                    distance,
                    attack: (time * 0.47).fract(),
                    yaw: time,
                    stride: time,
                    speed: 1.,
                    climb: time.sin().max(0.),
                    ..Default::default()
                };
                draw(&mut mesh, &p);
                let count = mesh.vertices.len();
                assert!(
                    (1..budget).contains(&count),
                    "distance {distance}: {count} vertices"
                );
                assert!(mesh.vertices.iter().all(|pt| pt.pos[1] >= 0.
                    && Vec3::from_array(pt.pos).is_finite()
                    && Vec3::from_array(pt.normal).is_finite()));
                if dead == 1. {
                    assert!(mesh.vertices.iter().all(|pt| pt.data[0] == 0.));
                    assert!(mesh.vertices.iter().any(|pt| pt.pos[1] < 0.025));
                }
            }
        }
    }
}
