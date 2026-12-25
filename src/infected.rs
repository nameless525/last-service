//! Infected residents of the six districts. Authoring space is in metres, facing -Z.
use crate::geo::{Mat, Mesh, v};
use sapphire_math::{Quat, Vec3};
use std::f32::consts::TAU;

mod afterlife;
mod anatomy;
mod auntie;
mod baggage;
mod bisque;
mod brood;
mod choir;
mod crooked;
mod drain;
mod faces;
mod hart;
mod heir;
mod hush;
mod king;
mod knell;
mod linen;
mod lullaby;
mod lure;
mod maw;
mod medusa;
mod muzzle;
mod nightmare;
mod operator;
mod ossuary;
mod pall;
mod pelt;
mod porter;
mod procession;
mod regalia;
mod runner_rug;
mod seraph;
mod skim;
mod slicker;
mod tenant;
mod threshold;
mod vesper;
mod voyeur;
mod wounds;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub motion: crate::gait::Response,
    pub pos: Vec3,
    pub reach: Vec3,
    pub train: [Vec3; 10],
    pub yaw: f32,
    pub time: f32,
    /// Radians, one full turn per pair of footfalls.
    pub stride: f32,
    pub span: f32,
    pub travel: Vec3,
    pub speed: f32,
    /// 0 at rest, winding up until 0.7 and recovering at 1.
    pub attack: f32,
    pub hurt: f32,
    pub dead: f32,
    pub kind: u8,
    pub bound: bool,
    pub district: u8,
    pub climb: f32,
    pub vy: f32,
    pub id: u32,
    pub distance: f32,
}

fn c(rgb: u32) -> Mat {
    match rgb {
        SKIN | BRUISE | GUM | RAW | BLOOD | 0xb27984 => Mat::flesh(rgb),
        INK | COAT | HAIR => Mat::cloth(rgb),
        STEEL | OXIDE | BRASS => Mat::metal(rgb),
        _ => Mat::skin(rgb),
    }
}
fn glow(rgb: u32, power: f32) -> Mat {
    Mat::lit(rgb, power)
}
fn rx(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}
fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
const INK: u32 = 0x0d101f;
const STEEL: u32 = 0x404455;
const OXIDE: u32 = 0x753831;
const MARROW: u32 = 0xb6a48e;
const GUM: u32 = 0x550d2d;
const HAIR: u32 = 0x0a0815;
const COAT: u32 = 0x303047;
const EDGE: u32 = 0x55596c;
const SKIN: u32 = 0x94afb6;
const BONE: u32 = 0xeee5cb;
const BLOOD: u32 = 0x870c2c;
const RAW: u32 = 0xce1834;
const BRASS: u32 = 0xe6ac60;
const BRUISE: u32 = 0x63546a;
const BLACK: u32 = 0x070711;

// Flat front for painting faces and tailoring the shirt. Offset rings give the
// jaw, temples, breast and waist a distinct silhouette in profile.
fn loft(m: &mut Mesh, sections: &[(f32, f32, f32, f32)], mat: Mat) {
    let ring = |&(y, w, depth, z): &(f32, f32, f32, f32)| {
        [
            v(-w * 0.58, y, z - depth),
            v(w * 0.58, y, z - depth),
            v(w, y, z - depth * 0.36),
            v(w, y, z + depth * 0.38),
            v(w * 0.58, y, z + depth),
            v(-w * 0.58, y, z + depth),
            v(-w, y, z + depth * 0.38),
            v(-w, y, z - depth * 0.36),
        ]
    };
    if m.close_to_origin() {
        // Round the corners without lifting the panel that anchors the features.
        let rounded = |row: &(f32, f32, f32, f32)| {
            let corners = ring(row);
            std::array::from_fn::<_, 24, _>(|i| {
                let n = i / 3;
                let q = corners[n];
                let a = q.lerp(corners[(n + 7) % 8], 0.21);
                let b = q.lerp(corners[(n + 1) % 8], 0.21);
                match i % 3 {
                    0 => a,
                    1 => (a + b) * 0.25 + q * 0.5,
                    _ => b,
                }
            })
        };
        let mut a = rounded(&sections[0]);
        for i in 2..24 {
            m.tri(a[0], a[i - 1], a[i], mat);
        }
        for section in &sections[1..] {
            let b = rounded(section);
            let normals = std::array::from_fn::<_, 24, _>(|i| {
                let j = (i + 1) % 24;
                let k = (i + 23) % 24;
                let along = (b[i] - a[i]).normalize_or(Vec3::Y);
                let tangent = (a[j] - a[i]).normalize_or_zero() + (a[i] - a[k]).normalize_or_zero();
                m.normal(along.cross(tangent).normalize_or(Vec3::Z))
            });
            for i in 0..24 {
                let j = (i + 1) % 24;
                let start = m.vertices.len();
                m.quad(a[i], b[i], b[j], a[j], mat);
                for (pt, index) in m.vertices[start..].iter_mut().zip([i, i, j, i, j, j]) {
                    pt.normal = normals[index].to_array();
                }
            }
            a = b;
        }
        for i in 2..24 {
            m.tri(a[0], a[i], a[i - 1], mat);
        }
        return;
    }
    let mut a = ring(&sections[0]);
    for i in 2..8 {
        m.tri(a[0], a[i - 1], a[i], mat)
    }
    for s in &sections[1..] {
        let b = ring(s);
        for i in 0..8 {
            let j = (i + 1) % 8;
            m.quad(a[i], b[i], b[j], a[j], mat)
        }
        a = b;
    }
    for i in 2..8 {
        m.tri(a[0], a[i], a[i - 1], mat)
    }
}

// Four-sided taper, used for fingers and small secondary details.
fn taper(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, r: f32, mat: Mat) {
    let axis = (b - a).normalize_or_zero();
    let u = axis.any_orthogonal_vector();
    let t = axis.cross(u);
    for (p, q) in [(u, t), (t, -u), (-u, -t), (-t, u)] {
        if r > 0. {
            m.quad(a + p * w, a + q * w, b + q * r, b + p * r, mat)
        } else {
            m.tri(a + p * w, a + q * w, b, mat)
        }
    }
}

// Uniforms, reflective tape and headgear change with the district.
// Biological markings and armor colors remain constant across maps.
struct Uniform {
    district: u8,
    coat: u32,
    trim: u32,
    stripe: u32,
}
fn uniform(district: u8, id: u32, kind: u8) -> Uniform {
    let (coat, trim, stripe) = match district {
        1 => (0x125e6c, 0xff6c18, 0xffed8a), // longshoremen
        2 => (0x932037, 0xeec581, 0xff4930), // shrine attendants
        3 => (0xb5cec9, 0x167d80, 0x58ffe9), // medical staff
        4 => (0x493f4b, 0xd95018, 0xff9527), // furnace crew
        5 => (0x562f81, 0xfb43bb, 0x72dbff), // carnival ushers
        _ => (
            [COAT, 0x34455f, 0x3e3148, 0x292943][id as usize % 4],
            BRASS,
            0x56ecff,
        ),
    };
    let (coat, trim, stripe) = match kind {
        2 => (0x252139, 0xbd8f44, 0xff3227),
        14 => (0x172d3a, 0xa46741, 0x00def9),
        15 => (0x340d25, 0xc79552, 0xff2349),
        16 => (0x7f9895, 0x35475c, 0x64ffcb),
        17 => (0x211e2a, 0x956048, 0xff620a),
        18 => (0x491430, 0xf4bd5d, 0xcd40ff),
        19 => (0x1d263c, 0x8190ad, 0x97eeff),
        20 => (0x1c3332, 0x899f4d, 0xf9ff39),
        21 => (0x160c1c, 0x893044, 0xff0044),
        22 => (0x2a242c, 0xad6942, 0xffaa13),
        23 => (0x2a1d34, 0x7a493d, 0xa7fd51),
        24 => (0x171b34, 0xc99450, 0x4874ff),
        _ => (coat, trim, stripe),
    };
    Uniform {
        district,
        coat,
        trim,
        stripe,
    }
}

struct Detail {
    kind: u8,
    hound: bool,
    gaze: Vec3,
    uniform: Uniform,
    tiny: bool,
    wind: f32,
    strike: f32,
    climb: f32,
    air: f32,
    fall: f32,

    far: bool,
    near: bool,
    runner: bool,
    boss: bool,
    phase: f32,
    side: f32,
    shine: f32,
}

/// A breath, a catch and a slow release. The second contraction travels down
/// the arm after the shoulder has already started to relax.
fn catch(t: f32) -> f32 {
    let cycle = (t + 0.23 * (t * 0.73).sin()).rem_euclid(4.1);
    ease((cycle - 0.16) / 0.16) * (1. - ease((cycle - 0.40) / 0.77))
        + 0.26 * ease((cycle - 0.62) / 0.12) * (1. - ease((cycle - 0.74) / 0.46))
}

/// Return rotations around the shoulder and elbow. Keep the long weapon
/// arms quiet, let the empty hands fidget, and propagate the twitch through
/// the two bones at different speeds.
fn gesture(d: &Detail, s: f32, t: f32, strength: f32) -> (Quat, Quat) {
    let dominant = s == d.side;
    let delay = if dominant { 0. } else { 0.23 };
    let a = catch(t - delay) * strength;
    let b = catch(t - delay - 0.138) * strength;
    let wave = (t * 2.64 - delay * 3.).sin() * strength;
    let drag = (t * 2.64 - delay * 3. - 0.9).sin() * strength;
    match d.kind {
        0 if dominant => (rx(0.31 * a), ry(s * 0.32 * b) * rx(0.53 * b)), // grasp
        0 => (rz(0.21 * s * a), rx(-0.43 * b)),
        1 => (ry(0.37 * s * a), rx(-0.48 * b + 0.13 * wave)),
        2 => (rz(s * 0.17 * a), rx(0.23 * b)),
        3 => (rz(s * 0.28 * a), ry(s * 0.44 * b) * rx(0.27 * drag)),
        4 => (rx(-0.30 * a), rz(s * 0.48 * b)),
        5 => (rx(-0.34 * a), ry(s * 0.26 * b) * rx(-0.22 * b)),
        6 => (rz(s * 0.28 * wave), rz(s * 0.36 * drag) * rx(0.32 * b)),
        7 => (Quat::IDENTITY, Quat::IDENTITY),
        8 => (rz(s * 0.23 * a), ry(s * 0.33 * b)),
        9 => (rz(s * 0.33 * a), rx(0.55 * b)),
        10 if dominant => (ry(0.05 * wave), rx(-0.09 * b)),
        10 => (rx(0.38 * a), ry(s * 0.41 * b)),
        11 => (rx(0.49 * a), ry(s * 0.49 * b) * rx(0.56 * b)),
        12 => (rz(s * 0.13 * wave), rx(0.27 * b)),
        13 => (ry(s * 0.29 * wave), rx(-0.41 * drag) * rz(s * 0.46 * b)),
        14 => (rx(0.17 * wave), rz(s * 0.28 * drag)),
        15 => (rz(s * 0.22 * wave), ry(s * 0.38 * b) * rx(0.41 * b)),
        16 => (rx(0.38 * a), ry(s * 0.41 * b) * rx(0.19 * drag)),
        17 => (rx(-0.18 * a), rz(s * 0.17 * b)),
        18 => (rz(0.24 * wave), rz(0.39 * drag) * rx(0.45 * b)),
        19 => (rx(0.16 * wave), ry(s * 0.28 * drag)),
        20 if d.hound => (rx(0.43 * a), ry(s * 0.37 * b) * rx(-0.38 * b)),
        20 => (rz(s * 0.36 * a), ry(s * 0.64 * b) * rx(-0.32 * b)),
        21 => (rx(0.45 * a), ry(s * 0.74 * b) * rx(0.83 * b)),
        22 => (ry(s * 0.17 * a), rx(-0.20 * b)),
        23 => (rz(s * 0.20 * wave), ry(-s * 0.47 * b)),
        _ => (rz(0.23 * wave), rz(0.42 * drag)),
    }
}

/// Rotate the rib cage under the neck. The upper neck compensates for the
/// largest excursions to keep the skull in its damage volume.
fn neck_target(root: Vec3, spine: Quat, d: &Detail, tremor: f32) -> Vec3 {
    let head = spine
        * v(
            d.side * (0.018 + 0.021 * tremor),
            0.72 - 0.023 * d.wind,
            -0.034 - 0.038 * tremor,
        );
    let aim = if d.boss {
        v(0., 2.59, -0.46) / 1.68
    } else if d.runner {
        v(0., 1.34, -0.44)
    } else {
        v(0., 1.58, -0.16)
    };
    let delta = root + head - aim;
    let compensated = head - (delta - delta.clamp_length_max(0.156)) * (1. - d.fall);
    if d.kind == 7 {
        compensated + Vec3::Y * (1. - d.fall) * (1.602 - root.y - compensated.y).max(0.)
    } else {
        compensated
    }
}

pub fn draw(m: &mut Mesh, p: &Pose) {
    match p.kind {
        25 => return seraph::draw(m, p),
        26 => return maw::draw(m, p),
        27 => return procession::draw(m, p),
        28 => return hart::draw(m, p),
        29 => return lure::draw(m, p),
        30 => return choir::draw(m, p),
        31 => return hush::draw(m, p),
        32 => return medusa::draw(m, p),
        33 => return crooked::draw(m, p),
        34 => return king::draw(m, p),
        35 => return vesper::draw(m, p),
        36 => return ossuary::draw(m, p),
        37 => return muzzle::draw(m, p),
        38 => return bisque::draw(m, p),
        39 => return auntie::draw(m, p),
        40 => return brood::draw(m, p),
        41 => return tenant::draw(m, p),
        42 => return pall::draw(m, p),
        43 => return pelt::draw(m, p),
        44 => return skim::draw(m, p),
        45 => return knell::draw(m, p),
        46 => return slicker::draw(m, p),
        47 => return porter::draw(m, p),
        48 => return baggage::draw(m, p),
        49 => return runner_rug::draw(m, p),
        50 => return voyeur::draw(m, p),
        51 => return linen::draw(m, p),
        52 => return drain::draw(m, p),
        53 => return lullaby::draw(m, p),
        54 => return operator::draw(m, p),
        55 => return threshold::draw(m, p),
        56 => return heir::draw(m, p),
        _ => {}
    }
    let start = m.vertices.len();
    let runner = matches!(p.kind, 1 | 3 | 4 | 9 | 19 | 20);
    let boss = matches!(p.kind,2|14..=18|22..=24);
    let scale = if boss { 1.68 } else { 1. };
    let phase = (p.id % 239) as f32 * 2.39996;
    let side = if p.id & 1 == 0 { 1. } else { -1. };
    let hound = p.bound && p.kind == 20;
    let motion = p.motion;
    let attack = motion.attack.unwrap_or(p.attack);
    let profile = crate::gait::stride_for(p.kind, hound);
    let fall = ease(p.dead / 0.86);
    let alive = 1. - fall;
    let gait = p.speed.clamp(0., 1.);
    let climb = ease(p.climb) * alive;
    let clock = afterlife::time(p) + phase;
    let cycle = p.stride;
    let span = p.span.max(1.24);
    let step = (cycle + 0.46).cos();
    let squash = crate::gait::compression(cycle, span);
    let travel = p.travel.with_y(0.).try_normalize().unwrap_or(Vec3::NEG_Z);
    let wing = (clock * 7.7).sin();
    // Retain the tuck through the apex. The stage and casebook have no
    // simulation history, so their leap is timed from the release.
    let leap = if matches!(p.kind, 4 | 15) {
        ease((attack - 0.685) / 0.069) * (1. - ease((attack - 0.855) / 0.085))
    } else {
        0.
    };
    let airborne = if p.kind == 19 {
        0.88 + 0.087 * wing
    } else if motion.attack.is_some() {
        ease(motion.air)
    } else {
        ease(p.vy.abs() / 3.).max(leap)
    };
    let air = airborne * (1. - climb) * alive;
    // Retain the extension until both feet are down. Velocity becomes zero
    // on contact, several frames before the knee springs have settled.
    let descending = if motion.attack.is_some() {
        motion.descent * air
    } else {
        ease((1. - p.vy) / 7.) * air
    };
    let landing = motion.land * alive;
    let speed = gait * alive * (1. - air) * (1. - climb);
    let turn = motion.turn * alive;
    let rhythm = clock
        * match p.kind {
            1 | 3 | 9 | 20 => 1.38,
            2 | 7 | 12 | 17 | 22 => 0.71,
            5 | 6 | 8 | 23 => 0.88,
            13 | 15 | 18 | 21 => 0.79,
            _ => 1.0,
        }
        * (0.94 + 0.017 * (p.id % 9) as f32);
    let breath = ((rhythm * 2.7).sin() + 0.21 * (rhythm * 5.4 - 0.4).sin()) * alive;
    let onset = match p.kind {
        1 | 3 | 9 | 20 => 0.52,
        2 | 7 | 14 | 17 | 22 => 0.435,
        6 | 11 | 16 | 18 | 21 | 24 => 0.46,
        _ => 0.49,
    };
    let release = ease((attack - onset) / (0.7 - onset));
    let gather = ease(attack / (onset * 0.92));
    let recover = 1. - ease((attack - 0.755) / 0.245);
    let strike = release * recover * alive;
    let wind = gather * (1. - release) * alive;
    let follow_through = ease((attack - 0.68) / 0.14) * (1. - ease((attack - 0.82) / 0.18)) * alive;
    let free = (1. - gather * recover) * (1. - climb) * (1. - 0.63 * speed) * alive;
    let tremor = catch(rhythm) * free;
    let recoil = p.hurt * alive;
    let mut uniform = uniform(p.district, p.id, p.kind);
    if hound {
        uniform.coat = 0x250e1c;
        uniform.trim = 0x7d5145;
        uniform.stripe = 0xff2d23;
    }
    let mut d = Detail {
        kind: p.kind,
        hound,
        gaze: Vec3::NEG_Z,
        uniform,
        tiny: p.distance / scale > 28.,
        wind,
        strike,
        climb,
        air,
        fall,
        far: p.distance / scale > 14. || p.dead > 0.8,
        near: p.distance / scale < 5.8 && p.dead < 0.8,
        runner,
        boss,
        phase: clock,
        side,
        shine: (1. - fall) * (1.6 + wind * 2.4 + strike + breath * 0.16),
    };
    // Buckle first, then roll past the folded knees. Let the shoulder
    // hit a fraction later and dissipate the final bounce on the ground.
    let fold = (fall * std::f32::consts::PI).sin();
    let bounce = ease((p.dead - 0.75) / 0.083) * (1. - ease((p.dead - 0.833) / 0.14));
    let sink = ease(p.dead / 0.77);
    let topple = ease((p.dead - 0.085) / 0.74);
    let support = (cycle - 0.91).cos() * speed;
    let lean = match p.kind {
        0 | 5 | 8 | 14 | 21 | 23 => 0.057,
        1 | 4 | 9 | 20 => 0.027,
        7 | 10 | 13 | 16 => 0.019,
        _ => 0.039,
    };
    let hitch = side * support * (profile.drag + 0.62 * motion.limp);
    let h = if runner { 0.803 } else { 0.89 };
    let compression = match p.kind {
        1 | 4 | 9 => 0.041,
        3 | 6 | 10 | 16 => 0.016,
        13 | 21 => 0.009,
        19 => 0.,
        20 if hound => 0.052,
        2 | 8 | 12 | 17 | 22 | 23 => 0.033,
        _ => 0.023,
    };
    let hip_y = h + 0.009 * breath
        - 0.024 * tremor
        - compression * speed * (0.57 + squash)
        - 0.039 * hitch
        - (if matches!(p.kind, 3 | 4 | 15 | 20 | 22) {
            0.087
        } else {
            0.044
        }) * wind
        - 0.034 * strike
        - 0.044 * recoil
        - 0.109 * landing
        - if p.kind == 19 { 0.043 * wing } else { 0. };
    let root = v(
        support * lean + side * (0.013 * breath + 0.026 * tremor + 0.077 * fold) + 0.02 * turn,
        hip_y * (1. - sink) + (if boss { 0.185 } else { 0.158 }) * sink + 0.028 * bounce,
        0.037 * wind - 0.069 * strike + 0.32 * topple + 0.042 * recoil,
    );
    m.push(p.pos, ry(-p.yaw), scale);
    let roll = rx(std::f32::consts::FRAC_PI_2 * topple - 0.066 * bounce);
    let pelvis = ry(-side * topple * 0.56) * roll;
    m.push(root, pelvis, 1.);
    let width = if matches!(p.kind, 15 | 16 | 18 | 21 | 24) {
        1.04
    } else if matches!(p.kind, 17 | 22 | 23) {
        1.49
    } else if boss || matches!(p.kind, 8 | 12) {
        1.34
    } else if runner {
        0.95
    } else {
        1.
    };
    let pitch = match p.kind {
        3 => -0.706,
        4 | 9 => -0.547,
        5 | 8 | 21 => -0.267,
        6 | 10 | 13 => -0.097,
        15 | 16 | 18 | 24 => -0.25,
        20 if hound => -0.69,
        _ if runner => -0.602,
        _ if boss => -0.34,
        _ => -0.18,
    };
    let limp = if boss || runner { 0.064 } else { 0.105 };
    let tilt = limp * (0.62 * side + support)
        + side * (wind * 0.081 + recoil * 0.105 - strike * 0.118 + 0.067 * tremor - 0.12 * hitch)
        - turn * (0.038 + 0.089 * speed);
    let anticipation = match p.kind {
        3 | 4 | 15 | 22 => -0.13,
        5 | 6 | 8 | 11 | 18 | 24 => 0.217,
        20 if hound => -0.141,
        _ => 0.127,
    };
    let bend = (pitch + 0.032 * speed * squash + 0.035 * breath + anticipation * wind
        - strike * if runner { 0.105 } else { 0.144 }
        + 0.18 * recoil
        - 0.082 * tremor
        - 0.137 * landing
        + 0.126 * descending
        - 0.43 * fold)
        * alive;
    let twist = -speed * step * if runner { 0.33 } else { 0.216 }
        + side * (wind * 0.72 - strike * 0.48 - 0.15 * follow_through + 0.12 * tremor);
    let twist = twist
        * (if matches!(p.kind, 2..=8 | 10..=12 | 14..=24) {
            0.39
        } else {
            1.
        })
        - turn * 0.115;
    let spine = rz(tilt * alive + side * 0.23 * fold) * rx(bend) * ry(twist);
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let hip = v(
            s * width * 0.096,
            0.019 * s * support,
            -s * step * speed * 0.028,
        );
        let shoe = crate::gait::biped_step(cycle, s, span);
        let drag = if s == side {
            (profile.drag + 0.39 * motion.limp).min(0.78)
        } else {
            0.
        };
        let pitch = shoe.pitch * gait * (1. - 0.63 * drag);
        let sole = pitch * (1. - air) * (1. - climb) * alive - 0.35 * climb - 0.52 * air
            + 0.25 * descending
            - 0.2 * fall;
        let clearance = (shoe.lift - crate::gait::sole(shoe.pitch)).max(0.);
        let height =
            0.092 + crate::gait::sole(pitch) + clearance * gait * profile.lift * (1. - drag);
        let ankle =
            profile.place(s, side, travel, shoe, gait) + motion.feet[i] + Vec3::Y * height - root;
        let outward = -s * (0.132 + 0.13 * drag);
        let swivel = (motion.pivot[i] - 0.42 * travel.x * speed) * alive;
        let foot_rot = ry(outward + swivel) * rx(sole);
        // Reach the wall with alternating feet. Unfold the leading leg
        // before landing instead of snapping both knees open on contact.
        let front = s == side;
        let ankle = ankle
            .lerp(v(s * 0.235, -0.51 + 0.23 * s * step, -0.218), climb)
            .lerp(
                v(
                    s * 0.19,
                    -0.54 + 0.17 * side * s - if front { 0.28 * descending } else { 0. },
                    if front {
                        -0.18
                    } else {
                        0.306 - 0.154 * descending
                    },
                ),
                air,
            );
        let mut foot = ankle.lerp(v(s * 0.22, 0.096 - root.y, -0.845 + s * 0.055), fall);
        foot.y += 0.025 * fold * (1. + s * side);
        let ankle = roll.conjugate() * foot;
        // Smooth the reach limit so a fully extended leg cannot lock then
        // pop to a bent knee on the next simulation tick.
        let dir = ankle - hip;
        let pole = v(0.22 * s + 0.34 * travel.x * speed, 0., -1.);
        let tangent = dir.cross(pole).cross(dir).normalize_or_zero();
        let gap = 0.45f32.powi(2) - dir.length_squared() * 0.25;
        let bow = (0.0016 + 0.5 * (gap + (gap * gap + 0.0001).sqrt())).sqrt();
        let knee = (hip + ankle) * 0.5 + tangent * bow;
        if p.kind == 20 {
            wounds::hunter(m, &d, s, hip, knee, ankle, sole);
            continue;
        }
        if !d.far {
            wounds::leg(m, &d, s, hip, knee, ankle);
        }
        let torn = match p.kind {
            0 | 9 => s == side,
            1 => true,
            4 | 8 => s != side,
            _ => false,
        };
        let joint = if torn {
            c(BLOOD)
        } else {
            match p.kind {
                2 | 7 | 10 | 12 | 14 | 17 | 22 => c(STEEL),
                3 => c(0x463366),
                5 => c(0x51712a),
                11 | 16 => c(0x93a399),
                _ => Mat::cloth(d.uniform.coat),
            }
        };
        let r = if matches!(p.kind, 8 | 12) {
            0.119
        } else if matches!(p.kind, 3 | 6 | 9 | 13) {
            0.073
        } else if boss {
            0.117
        } else if runner {
            0.083
        } else {
            0.098
        };
        if !d.far {
            let shin = ankle - knee;
            if matches!(p.kind, 2 | 14 | 17 | 22) {
                let center = knee + shin * 0.15 - Vec3::Z * 0.071;
                m.obox(
                    center,
                    v(0.167, 0.231, 0.084),
                    Quat::from_rotation_arc(Vec3::NEG_Y, shin.normalize()),
                    c(STEEL),
                );
                for j in 0..3 {
                    let p = center + shin * (j as f32 * 0.097 - 0.103) - Vec3::Z * 0.052;
                    taper(
                        m,
                        p - Vec3::X * 0.068,
                        p + Vec3::X * 0.068,
                        0.014,
                        0.011,
                        iron(&d),
                    );
                }
            } else if matches!(p.kind, 19 | 23) {
                let joint = knee + shin * 0.52 + v(0.103 * s, 0.033, 0.121);
                sweep(
                    m,
                    &[(knee, 0.073), (joint, 0.053), (ankle, 0.033)],
                    c(BRUISE),
                );
                taper(
                    m,
                    joint,
                    joint + v(0.036 * s, 0.149, 0.175),
                    0.052,
                    0.,
                    c(MARROW),
                );
                for j in -1..=1 {
                    let p = ankle + v(j as f32 * 0.043, -0.018, -0.091);
                    taper(
                        m,
                        p,
                        p + v(j as f32 * 0.031, -0.061, -0.153),
                        0.024,
                        0.,
                        c(BONE),
                    );
                }
            } else if s == side && matches!(p.kind, 0 | 1 | 7 | 10 | 12) {
                for j in 0..3 {
                    let p = knee + (hip - knee) * (0.382 + j as f32 * 0.083);
                    m.tube(
                        p,
                        p + (hip - knee) * 0.033,
                        0.095,
                        0.094,
                        7,
                        if j == 1 { c(GUM) } else { c(INK) },
                    );
                }
            }
        }
        if p.kind == 4 {
            let spur = knee + (ankle - knee) * 0.66 + v(0.06 * s, 0.073, 0.19);
            taper(m, knee, spur, 0.065, 0.056, c(BLOOD));
            taper(m, spur, ankle, 0.037, 0.022, c(BONE));
            taper(
                m,
                spur,
                spur + v(0., 0.083, 0.1),
                0.048,
                0.,
                glow(0xff8b0d, 1.),
            );
        }
        if d.far {
            taper(m, hip, knee, r * 1.27, r * 0.97, Mat::cloth(d.uniform.coat));
            taper(m, knee, ankle, r, r * 0.67, c(INK));
            m.push(ankle, foot_rot, 1.);
            m.cuboid(v(0., -0.032, -0.04), v(0.119, 0.106, 0.22), c(INK));
            m.pop();
            if !d.tiny {
                pod(m, &d, knee, Vec3::splat(r), joint);
            }
            continue;
        }
        let n = 7;
        m.tube(hip, knee, r, r * 0.72, n, Mat::cloth(d.uniform.coat));
        m.tube(knee, ankle, r * 0.76, r * 0.49, n, c(0x242237));
        m.push(ankle, foot_rot, 1.);
        {
            loft(
                m,
                &[
                    (-0.088, 0.066, 0.127, -0.049),
                    (-0.06, 0.07, 0.126, -0.05),
                    (-0.011, 0.062, 0.096, -0.026),
                    (0.078, 0.055, 0.058, 0.),
                ],
                c(INK),
            );
            m.beam(
                v(-0.05, -0.056, -0.18),
                v(0.05, -0.056, -0.18),
                0.011,
                0.009,
                c(EDGE),
            );
        }
        m.pop();
        if !d.far {
            let shin = ankle - knee;
            m.tube(
                knee + shin * 0.09,
                knee + shin * 0.16,
                r * 0.78,
                r * 0.8,
                6,
                if torn { c(GUM) } else { iron(&d) },
            );
            m.ball(knee, Vec3::splat(r * 0.763), 6, 4, joint);
            if torn {
                let thigh = (hip - knee).normalize();
                let side_axis = thigh.cross(Vec3::NEG_Z).normalize_or_zero();
                let front = side_axis.cross(thigh);
                for i in -2..=2 {
                    let edge = knee + (front * 0.77 + side_axis * (i as f32 * 0.19)) * r;
                    m.tri(
                        edge - side_axis * 0.014,
                        edge + side_axis * 0.014,
                        edge + thigh * (0.071 + 0.037 * (i as f32 * 1.9).sin()) - front * 0.007,
                        c(if i == 1 { RAW } else { BLOOD }),
                    );
                }
            }
        }
    }
    m.push(Vec3::ZERO, spine, 1.);
    if d.tiny {
        m.cuboid(
            v(0., 0.222, 0.),
            v(width * 0.347, 0.584, 0.255),
            Mat::cloth(d.uniform.coat),
        );
    } else {
        torso(m, &d, width);
    }
    special(m, &d, root, spine, cycle);
    m.pop();
    if p.kind == 7 {
        shield(m, &d, root);
    }
    for s in [-1., 1.] {
        let shoulder = spine
            * v(
                0.202 * s * width,
                0.477 + 0.035 * tremor * (s * side).max(0.) - 0.02 * landing,
                -0.043 * strike + 0.021 * wind,
            );
        let raised = if s == side { 1. } else { 0.22 };
        let reach = if runner { -0.42 } else { 0. };
        let swing = s * (cycle + 0.37).cos() * speed;
        let trail = s * (cycle - 0.21).cos() * speed;
        let upper = v(
            s * (0.31 + 0.21 * raised),
            -0.91 + 0.42 * raised + 0.05 * breath,
            -0.15 - 0.52 * raised + swing * if runner { 1.16 } else { 0.69 },
        );
        let lower = v(
            -0.14 * s,
            reach - 0.46 + 0.88 * raised + 0.15 * (clock * 4. + s).sin() - trail * 0.55,
            -0.83 + trail * 0.24,
        );
        let mutant = matches!(p.kind, 1 | 2 | 14) && s == side || matches!(p.kind, 17 | 22 | 23);
        let (upper, lower) = match p.kind {
            14 if s == side => (v(s * 0.83, -0.72, -0.32), v(s * 0.05, -0.16, -0.96)),
            15 | 21 => (
                v(s * 0.52, -0.86, 0.19 + swing * 0.38),
                v(s * 0.01, -0.73, -0.41 + breath * 0.19),
            ),
            16 => (
                v(s * 0.52, -0.66, -0.14),
                v(-s * 0.03, 0.37 + 0.43 * s, -0.77),
            ),
            17 | 22 => (
                v(s * 0.73, -0.83, -0.09 + swing * 0.4),
                v(s * 0.13, -0.38, -0.94),
            ),
            18 | 24 => (
                v(s * 0.92, 0.18 * s + 0.14 * breath, -0.31),
                v(s * 0.37, 0.72 * s + 0.13 * breath, -0.42),
            ),
            20 if hound => (
                v(s * 0.45, -0.78 + 0.14 * swing, 0.03 + swing * 0.38),
                v(-s * 0.21, -0.26 - 0.37 * swing, -0.93),
            ),
            20 => (
                v(s * 0.75, 0.18 + swing * 0.21, 0.15),
                v(-s * 0.27, 0.53, -0.81),
            ),
            23 => (v(s * 0.82, -0.87, 0.18), v(-s * 0.57, -0.19, -0.83)),
            5 | 8 | 11 => (
                v(s * 0.61, -1., -0.28 + swing * 0.41),
                v(-s * 0.12, -0.54, -0.75),
            ),
            6 => (v(s * 1.1, 0.08, -0.24), v(s * 0.31, 0.72, -0.43)),
            7 => (v(s * 0.42, -0.51, -0.84), v(-0.51 * s, 0.07, -0.89)),
            9 => (v(s * 0.91, -0.72, swing * 0.8), v(s * 0.15, -0.61, -0.92)),
            10 if s == side => (v(s * 0.16, -0.18, -0.91), v(-s * 0.24, 0.18, -0.91)),
            12 => (
                v(s * 0.8, -0.9, -0.06 + swing * 0.32),
                v(-0.09 * s, -0.15, -0.82),
            ),
            13 => (
                v(s * 0.77, -0.45, -0.18),
                v(-0.14 * s, 0.1 + 0.36 * breath, -0.71),
            ),
            _ => (upper, lower),
        };
        let (shrug, flick) = gesture(&d, s, rhythm, free);
        let upper = (shrug * upper)
            .lerp(v(s * 0.63, 0.39 - s * step, -0.28), climb)
            .lerp(v(s * 0.84, 0.33 - 0.61 * descending, -0.4), air);
        let lower = (flick * lower)
            .lerp(v(-s * 0.34, 0.71 - s * 0.6 * step, -0.83), climb)
            .lerp(v(s * 0.14, 0.3 - 0.54 * descending, -1.), air);
        // The casting silhouette anticipates what the enemy is about to do.
        // Keep the warden's muzzle forward and open the medic's arms to heal.
        let (pull, brace) = match p.kind {
            14 if s == side => (v(s, 0.31, -0.21), v(s * 0.34, 0.86, 0.43)),
            14 => (v(s * 0.32, -0.1, -0.94), v(-0.32 * s, 0.21, -0.93)),
            15 | 16 => (v(s, 0.39, 0.28), v(s * 0.65, 0.66, -0.21)),
            17 | 22 => (v(s * 0.38, -0.51, 0.68), v(s * 0.03, 0.23, -0.83)),
            18 => (v(s, 0.1, -0.02), v(-s * 0.13, 0.94, -0.38)),
            19 => (v(s, -0.31, 0.39), v(s * 0.17, -0.91, 0.1)),
            20 if hound => (v(s * 0.64, -0.38, 0.89), v(s * 0.34, -0.84, -0.5)),
            20 => (v(s, 0.43, 0.4), v(-s * 0.04, 0.94, 0.41)),
            21 => (v(0.23 * s, -0.34, -0.92), v(-s * 0.73, 0.82, -0.04)),
            23 => (v(s, -0.19, 0.38), v(s * 0.39, -0.67, -0.58)),
            24 => (v(s * 0.73, 0.98, -0.19), v(s * 0.15, 1., 0.21)),
            2 => (v(s * 0.73, 0.97, -0.12), v(-s * 0.37, 1., 0.43)),
            3 | 4 => (v(s * 0.66, -0.89, -0.14), v(s * 0.1, -0.58, -0.74)),
            5 | 6 => (v(s * 0.85, -0.32, 0.61), v(s * 0.41, -0.43, 0.7)),
            7 => (upper, lower),
            8 => (v(s * 0.51, -0.94, -0.36), v(-s * 0.91, -0.17, -0.78)),
            9 => (v(s, -0.09, 0.72), v(-s * 0.29, 0.42, -0.85)),
            10 if s == side => (v(s * 0.44, -0.41, -0.63), v(-s * 0.24, 0.14, -1.)),
            11 => (v(s * 0.93, 0.57, 0.), v(s * 0.58, 0.91, 0.04)),
            12 => (v(s * 0.46, -0.48, 0.79), v(-s * 0.17, 0.18, -0.87)),
            13 => (v(s * 0.09, -0.58, -0.83), v(-s * 0.87, 0.48, 0.09)),
            _ => (
                v(s * 1.21, 0.3 * raised - 0.1, 0.86),
                v(-s * 0.18, 1., -0.28),
            ),
        };
        let (jab, follow) = match p.kind {
            0 | 1 if s != side => (v(s * 0.68, -0.42, -0.48), v(-s * 0.27, -0.35, -0.79)),
            2 => (v(s * 0.32, -0.45, -0.98), v(-s * 0.14, -0.56, -1.)),
            3 => (v(s * 0.63, -0.35, -0.93), v(-s * 0.34, 0.29, -0.84)),
            4 | 15 => (v(s * 0.92, 0.34, -0.51), v(-s * 0.19, 0.11, -0.96)),
            5 | 8 => (v(s * 0.73, -0.68, 0.39), v(-s * 0.13, -0.88, -0.36)),
            10 if s == side => (v(s * 0.12, 0.05, -0.94), v(-0.15 * s, 0.05, -0.99)),
            19 => (v(s * 0.7, -0.48, 0.44), v(s * 0.1, -0.70, 0.53)),
            20 if hound => (v(s * 0.32, -0.42, -1.), v(-s * 0.16, -0.46, -1.)),
            14 => (v(s * 0.43, 0.13, -1.), v(s * 0.13, -0.37, -0.97)),
            16 | 21 => (v(s * 0.32, -0.05, -1.), v(-s * 0.34, 0.27, -0.97)),
            17 | 22 => (v(s * 0.34, -0.44, -0.73), v(-s * 0.22, 0.39, -0.86)),
            18 | 24 => (v(s, 0.48, -0.18), v(s * 0.8, 0.22, -0.41)),
            20 => (v(s * 0.32, -0.44, -1.), v(-s * 0.69, 0.13, -1.)),
            23 => (v(s, 0.03, -0.1), v(s * 0.41, -0.41, -0.67)),
            6 | 11 | 13 => (v(s, 0.26, -0.1), v(s, 0.44, -0.1)),
            9 => (v(s * 0.26, -0.29, -0.85), v(-s * 0.71, 0.17, -0.81)),
            12 => (v(s * 0.42, -0.36, -0.82), v(-s * 0.31, 0.19, -1.)),
            _ => (v(s * 0.15, 0.07, -1.), v(-s * 0.19, -0.155, -1.)),
        };
        // Shoulder leads, wrist catches up at impact. A spherical arc
        // keeps a nearly reversed forearm from flipping through the elbow.
        let delay = if s == side || matches!(p.kind, 2 | 6 | 7 | 11 | 17 | 22) {
            0.
        } else {
            0.041
        };
        let preparation = ease((attack - delay) / (onset * 0.92));
        let lead = ease((attack - onset + 0.041 - delay) / (0.7 - onset));
        let lag = ease((attack - onset - delay) / (0.7 - onset));
        let sweep = match p.kind {
            9 | 20 if !hound => ry(s * 0.52 * follow_through),
            2 | 12 | 14 | 24 => rx(-0.42 * follow_through),
            10 => rx(0.22 * follow_through),
            _ => rx(-0.18 * follow_through),
        };
        let dying = ease((p.dead - 0.115 - delay) / 0.62);
        let a = upper
            .normalize()
            .slerp(
                pull.normalize().slerp((sweep * jab).normalize(), lead),
                preparation * recover,
            )
            .slerp(v(s, 0.35, 0.37).normalize(), recoil)
            .slerp(
                v(s * 0.8, -0.7, if mutant { -0.065 } else { 0.12 }).normalize(),
                fall,
            );
        let b = lower
            .normalize()
            .slerp(
                brace.normalize().slerp((sweep * follow).normalize(), lag),
                preparation * recover,
            )
            .slerp(v(s * 0.3, -1., 0.53).normalize(), recoil)
            .slerp(
                v(-s * 0.3, -0.87, if mutant { -0.19 } else { -0.031 }).normalize(),
                dying,
            );
        let length = if mutant { 1.28 } else { 1. };
        let elbow = shoulder + a * (318. / 1000.) * length;
        let wrist = elbow + b * 0.29 * length;
        let (elbow, wrist, b) = if p.kind == 7 {
            // Grip two handles on the rear face of the plate.
            let e = elbow.lerp(v(0.34 * s, 1.02, -0.115) - root, 1. - fall);
            let w = wrist.lerp(v(0.202 * s, 1.16, -0.317) - root, 1. - fall);
            (e, w, (w - e).normalize_or_zero())
        } else {
            (elbow, wrist, b)
        };
        if p.kind >= 14 || p.kind == 2 {
            relic(m, &d, s, elbow, wrist);
        }
        if p.kind == 9 || p.kind == 10 && s == side || p.kind == 12 {
            weapon(m, &d, s, elbow, wrist);
        }
        if d.far {
            let r = if mutant { 0.15 } else { 0.109 };
            taper(m, shoulder, elbow, r, r * 0.75, Mat::cloth(d.uniform.coat));
            taper(
                m,
                elbow,
                wrist,
                r * 0.82,
                r * 0.53,
                c(if mutant { BLOOD } else { d.uniform.coat }),
            );
            taper(m, wrist, wrist + b * 0.146, r * 0.76, 0., c(SKIN));
            if !d.tiny {
                pod(m, &d, shoulder, Vec3::splat(r), Mat::cloth(d.uniform.coat));
                pod(
                    m,
                    &d,
                    elbow,
                    Vec3::splat(r * 0.75),
                    Mat::cloth(d.uniform.coat),
                );
                let out = b.cross(Vec3::Y).normalize_or_zero();
                for j in [-1., 0., 1.] {
                    let base = wrist + b * 0.06 + out * j * 0.022;
                    taper(
                        m,
                        base,
                        base + b * 0.126 + out * j * 0.044 - Vec3::Y * 0.034,
                        0.017,
                        0.,
                        c(if mutant { BONE } else { BLOOD }),
                    );
                }
            }
            continue;
        }
        arm(m, &d, s, shoulder, elbow, wrist, mutant);
        let hand = Quat::from_rotation_arc(Vec3::NEG_Z, b)
            * rz(s * (0.62 + 0.31 * breath + 0.55 * wind))
            * rx(-0.32 + 0.39 * strike - 0.33 * follow_through + 0.17 * trail + 0.25 * tremor);
        m.push(
            wrist,
            hand,
            if mutant {
                if boss { 1.97 } else { 1.51 }
            } else {
                1.09
            },
        );
        claw(
            m,
            &d,
            s,
            0.4 + 0.25 * (clock * 4. + s).sin() * (1. - fall) + wind * 0.36 - strike * 0.36,
            mutant,
        );
        m.pop();
    }
    let neck = spine * v(0., 0.51, 0.);
    let head = neck_target(root, spine, &d, tremor);
    if d.tiny {
        taper(m, neck, head, 0.094, 0.086, c(BRUISE))
    } else {
        m.tube(
            neck,
            head,
            0.09,
            0.067,
            if d.far { 5 } else { 8 },
            c(BRUISE),
        );
    }
    // The eyes lead. The neck catches up to a turn late, independently of
    // the gait. Rotate about the skull center so shots still land on it.
    let eye = pelvis.conjugate() * (ry(p.yaw) * (m.eye - p.pos) / scale - root) - head;
    let sight = eye.normalize_or_zero();
    let skull = ry(-0.124 * turn)
        * rx(0.085 * catch(rhythm - 0.09) * free - 0.085 * landing)
        * nightmare::neck(&d, sight, twist, breath, recoil, fold);
    d.gaze = skull.conjugate() * sight;
    let head_start = m.vertices.len();
    m.push(head, skull, if boss { 1.18 } else { 1. });
    let slack = ease((attack - 0.33) / 0.35) * (1. - ease((attack - 0.8) / 0.2)) * alive;
    match p.kind {
        20 if d.hound => nightmare::hound(m, &d, slack),
        0..=13 => {
            faces::draw(m, &d, slack, recoil);
            if p.kind == 0 && !d.tiny {
                station_cap(m, &d);
            }
        }
        _ => {
            visage(m, &d);
            if d.near {
                regalia::detail(m, &d);
            }
        }
    }
    if d.near {
        wounds::draw(m, &d, slack, recoil);
        m.head_surface(head_start);
    }
    m.pop();
    m.pop();
    m.pop();
    // Long appendages crumple against the same ground plane as the feet.
    // Only touch this actor's vertices while it is falling.
    if p.dead > 0. || p.kind == 19 {
        for vert in &mut m.vertices[start..] {
            vert.pos[1] = vert.pos[1].max(p.pos.y);
        }
    }
}

fn torso(m: &mut Mesh, d: &Detail, w: f32) {
    let side = d.side;
    let torn = d.runner || d.boss;
    let coat = d.uniform.coat;
    loft(
        m,
        &[
            (-0.1, 0.183 * w, 0.116, 0.),
            (0.139, 0.144 * w, 0.104, 0.),
            (0.386, 0.19 * w, 0.131, 0.),
            (0.5, 0.213 * w, 0.125, 0.007),
            (0.555, 0.117 * w, 0.096, 0.013),
        ],
        Mat::cloth(coat),
    );
    let front = |x: f32, y: f32, offset: f32| {
        let dy = ((y - 0.139) / 0.247).clamp(0., 1.);
        let depth = 0.104 + 0.027 * dy - 0.013 * ((y - 0.386) / 0.114).max(0.)
            + 0.012 * ((0.139 - y) / 0.239).max(0.);
        let waist = w * (0.144 + dy * 0.046);
        v(
            x,
            y,
            -depth + 1.08 * (x.abs() - waist * 0.58).max(0.) - offset,
        )
    };
    for s in [-1., 1.] {
        let tip = 0.047 * (d.phase * 3. + s).sin();
        m.tri(
            v(s * 0.18 * w, 0., -0.075),
            v(s * 0.025, -0.05, -0.126),
            v(s * 0.167 * w + tip, -0.198 + s * 0.041, -0.111),
            Mat::cloth(d.uniform.coat),
        );
        m.tri(
            v(s * 0.094, 0.53, -0.115),
            v(0., 0.496, -0.145),
            v(s * 0.061, 0.391, -0.14),
            c(if torn { BLOOD } else { BONE }),
        );
        m.tri(
            v(s * 0.145 * w, 0.504, -0.097),
            v(s * 0.087, 0.545, -0.117),
            v(0., 0.219, -0.133),
            c(EDGE),
        );
        if torn {
            for i in 0..if d.far { 3 } else { 6 } {
                let y = 0.422 - i as f32 * 0.042;
                let a = v(s * 0.14 * w, y, -0.095);
                let b = v(s * 0.073 * w, y - 0.008, -0.154);
                let z = v(s * 0.017, y - 0.053, -0.136);
                taper(
                    m,
                    a,
                    b,
                    0.024,
                    0.017,
                    c(if i % 3 == 0 { RAW } else { BONE }),
                );
                taper(m, b, z, 0.017, 0., c(BONE));
            }
        } else if !d.far {
            let center = v(s * 0.093, 0.373, -0.133);
            m.cuboid(
                center,
                v(0.074, 0.031, 0.009),
                c(if s > 0. { INK } else { BONE }),
            );
            m.cuboid(
                center + v(0., 0.008, -0.006),
                v(0.061, 0.006, 0.005),
                c(if s > 0. { BRASS } else { BLOOD }),
            );
            let top = v(s * 0.155, 0.512, -0.056);
            m.beam(
                top,
                top + v(s * 0.09, -0.018, -0.004),
                0.023,
                0.055,
                Mat::metal(d.uniform.trim),
            );
        }
    }
    if torn {
        m.tube(
            v(0., 0.167, -0.116),
            v(0., 0.45, -0.123),
            0.034,
            0.059,
            6,
            c(BLOOD),
        );
    } else {
        let swish = 0.032 * (d.phase * 3.).cos();
        m.tri(
            v(-0.051, 0.496, -0.13),
            v(0.051, 0.496, -0.13),
            v(0.0, 0.295, -0.144),
            c(BONE),
        );
        m.quad(
            v(-0.022, 0.489, -0.15),
            v(0.022, 0.489, -0.15),
            v(swish + 0.032, 0.237, -0.154),
            v(swish - 0.032, 0.237, -0.154),
            c(BLOOD),
        );
        m.tri(
            v(swish + 0.032, 0.237, -0.154),
            v(swish - 0.032, 0.237, -0.154),
            v(swish, 0.206, -0.153),
            c(RAW),
        );
        if !d.far {
            m.tube(
                v(0., 0.483, -0.148),
                v(0., 0.456, -0.149),
                0.029,
                0.015,
                5,
                c(RAW),
            );
            for y in [0.042, 0.102, 0.162, 0.222, 0.282, 0.342] {
                m.cuboid(
                    front(-0.045, y, 0.002),
                    Vec3::splat(0.013),
                    Mat::metal(d.uniform.trim),
                );
            }
        }
    }
    if !d.far {
        for i in 0..13 {
            let a = i as f32 * 2.4;
            let out = v(a.cos(), 0., a.sin());
            let t = out.cross(Vec3::Y);
            let p = v(0., 0.048, 0.) + out * v(0.177 * w, 0., 0.133);
            let hem = p - Vec3::Y * (0.14 + 0.07 * (a * 5.).cos()) + out * 0.014;
            let tear = hem - Vec3::Y * (0.05 + 0.047 * (a * 9.).cos())
                + out * 0.021
                + t * (0.024 * (d.phase * 4.1 + a).sin());
            m.quad(
                p + t * 0.046,
                p - t * 0.041,
                hem - t * 0.053,
                hem + t * 0.039,
                c(if i % 3 == 0 { INK } else { coat }),
            );
            m.tri(
                hem - t * 0.053,
                hem + t * 0.039,
                tear,
                c(if i % 2 == 0 { GUM } else { coat }),
            );
        }
    }
    // Asymmetric spray and long drips from the torn throat.
    for i in 0..if d.far { 4 } else { 12 } {
        let x = (i as f32 * 0.012 - 0.03) * side;
        let y = 0.431 + 0.048 * (i as f32 * 3.7).cos();
        let end = y - 0.177 - 0.116 * (i as f32 * 5.).sin();
        let stain = c(if i % 4 == 0 { RAW } else { BLOOD });
        let w = 0.012 + 0.007 * (i as f32 * 2.7).sin();
        let y_mid = y.min(0.376).max(end + 0.002);
        let a = front(x - w, y, 0.006);
        let b = front(x + w, y, 0.006);
        let l = front(x - w * 0.54, y_mid, 0.009);
        let r = front(x + w * 0.54, y_mid, 0.009);
        m.quad(a, b, r, l, stain);
        m.tri(l, r, front(x + 0.015 * side, end, 0.004), stain);
    }
    if !d.far {
        for s in [-1., 1.] {
            m.tri(
                v(0., 0.358, 0.134),
                v(0.192 * w * s, 0.47, 0.061),
                v(0.123 * w * s, 0.476, 0.138),
                c(if torn { BLOOD } else { INK }),
            );
            m.tri(
                v(0., 0.12, 0.109),
                v(0.11 * w * s, 0.205, 0.121),
                v(0.044 * w * s, 0.152, 0.112),
                Mat::cloth(d.uniform.coat),
            );
        }
        for i in 0..6 {
            let y = 0.436 - i as f32 * 0.051;
            let base = v(0., y, 0.088);
            let tip = v(
                0.032 * side,
                y + 0.093,
                if torn {
                    0.244 - i as f32 * 0.013
                } else {
                    0.153
                },
            );
            taper(m, base, tip, 0.052, 0., c(if torn { BONE } else { INK }));
        }
    }
    loft(
        m,
        &[(0.018, 0.168 * w, 0.118, 0.), (0.065, 0.165 * w, 0.118, 0.)],
        c(INK),
    );
    m.cuboid(
        v(0., 0.041, -0.12),
        v(0.073, 0.045, 0.011),
        Mat::metal(d.uniform.trim),
    );
    if d.kind == 2 && !d.far {
        m.ball(
            v(side * 0.249, 0.527, 0.),
            v(0.234, 0.213, 0.186),
            8,
            5,
            c(BLOOD),
        );
        for i in 0..4 {
            let a = i as f32 * 1.08;
            let base = v(
                side * (0.24 + 0.138 * a.cos()),
                0.588 + 0.11 * a.sin(),
                -0.105,
            );
            taper(
                m,
                base,
                base + v(side * (0.18 + 0.09 * a.cos()), 0.181 + 0.14 * a.sin(), 0.14),
                0.113,
                0.,
                c(BONE),
            );
            // Rusted sleeper nails burst through the shoulder in the
            // same direction as the torn bone underneath.
            let head = base
                + v(
                    side * (0.092 + 0.11 * a.cos()),
                    0.148 + 0.082 * a.sin(),
                    -0.03,
                );
            m.beam(base, head, 0.043, 0.043, c(STEEL));
            m.obox(
                head,
                v(0.076, 0.048, 0.073),
                rz(-side * (1. - a * 0.24)),
                c(OXIDE),
            );
            taper(m, base, head, 0.036, 0.012, glow(0xe82913, d.shine * 0.43));
        }
        for i in 0..3 {
            let a = (i as f32 - 1.) * 0.79;
            let pt = v(
                side * (0.25 + 0.108 * a.sin()),
                0.513 + 0.087 * a.sin(),
                -0.187 + 0.041 * a.sin().abs(),
            );
            m.ball(pt, Vec3::splat(0.045), 6, 4, c(BLACK));
            m.ball(
                pt - v(0., 0., 0.03),
                v(0.025, 0.016, 0.02),
                6,
                3,
                glow(0xff290a, d.shine),
            );
        }
    }
}

fn arm(m: &mut Mesh, d: &Detail, s: f32, a: Vec3, b: Vec3, h: Vec3, mutant: bool) {
    let n = if d.far {
        4
    } else if d.near {
        13
    } else {
        7
    };
    let r = if mutant {
        if d.boss { 0.144 } else { 0.097 }
    } else {
        0.083
    };
    let skin = if mutant { BRUISE } else { SKIN };
    let torn = d.runner || mutant;
    let u = b - a;
    let f = h - b;
    let cuff = if torn { 0.26 } else { 0.82 };
    m.tube(
        a,
        b,
        r * 0.92,
        r * 0.74,
        n,
        c(if torn { skin } else { d.uniform.coat }),
    );
    m.tube(b, h, r * 0.74, r * 0.478, n, c(skin));
    if !d.far {
        m.ball(
            b,
            Vec3::splat(r * 0.813),
            6,
            4,
            c(if torn { skin } else { d.uniform.coat }),
        );
    }
    m.ball(
        a,
        Vec3::splat(r * 1.14),
        n,
        4,
        c(if mutant { BLOOD } else { d.uniform.coat }),
    );
    m.tube(
        a,
        a + u * cuff,
        r * 1.17,
        r * 0.98,
        n,
        Mat::cloth(d.uniform.coat),
    );
    if torn {
        let axis = u.normalize();
        for i in 0..if d.far { 3 } else { 7 } {
            let p = Quat::from_axis_angle(axis, TAU * i as f32 / 7.) * axis.any_orthogonal_vector();
            let end = a + u * cuff + p * r;
            let q = p.cross(axis) * r * 0.5;
            m.tri(
                end + q,
                end - q,
                end + u * (0.23 + 0.151 * (i as f32 * 4.).cos()) + p * 0.02,
                Mat::cloth(d.uniform.coat),
            );
        }
    } else {
        m.tube(
            b,
            b + f * 0.657,
            r * 0.888,
            r * 0.771,
            n,
            Mat::cloth(d.uniform.coat),
        );
        m.tube(b + f * 0.64, b + f * 0.741, r * 0.781, r * 0.71, n, c(BONE));
        if !d.far {
            for k in [0.48, 0.56] {
                m.tube(
                    b + f * k,
                    b + f * (k + 0.031),
                    r * 0.835,
                    r * 0.82,
                    n,
                    Mat::metal(d.uniform.trim),
                )
            }
        }
    }
    if !d.far || mutant {
        m.tube(
            b + f * 0.759,
            b + f * 0.876,
            r * 0.603,
            r * 0.58,
            n,
            c(BLOOD),
        );
        for i in 0..if mutant { 5 } else { 2 } {
            let ang = (i as f32 - 2.) * 0.78;
            let p = v(s * ang.cos(), ang.sin(), -0.32);
            let base = b + p * r * 0.53;
            taper(m, base, base + f * 0.78, 0.029, 0., c(RAW));
            if mutant {
                taper(m, base, base - f * 0.36 + p * 0.174, 0.046, 0., c(BONE));
            }
        }
    }
}

fn claw(m: &mut Mesh, d: &Detail, s: f32, curl: f32, mutant: bool) {
    let flesh = c(if mutant { 0xb27984 } else { SKIN });
    if d.far {
        m.cuboid(v(0., 0., -0.041), v(0.088, 0.045, 0.103), flesh)
    } else {
        m.oval(
            v(0., 0., -0.043),
            v(0.052, 0.033, 0.072),
            Quat::IDENTITY,
            if d.near { 12 } else { 6 },
            if d.near { 7 } else { 4 },
            flesh,
        )
    }
    for i in 0..5 {
        let thumb = i == 0;
        let dx = (i as f32 - 2.5) * s;
        let len = if thumb {
            0.038
        } else {
            0.054 - 0.0058 * dx.abs()
        };
        let curl = curl + 0.112 * (d.phase * 4.1 - 0.62 * dx).sin() * (1. - d.fall);
        let a = if thumb {
            v(-s * 0.033, 0., -0.025)
        } else {
            v(dx * 0.02, 0., -0.085)
        };
        let b = a + v(dx * 0.019, 0.009 - 0.009 * curl, -len);
        let e = b + v(
            dx * 0.008,
            -0.017 - 0.032 * curl,
            -len * (0.74 - 0.31 * curl),
        );
        let tip = e + v(0., if mutant { -0.066 } else { -0.026 }, -0.014);
        if d.far {
            m.tri(a - v(0.019, 0., 0.), a + v(0.019, 0., 0.), tip, flesh)
        } else if d.near {
            let bruise = c(if thumb { BRUISE } else { BLOOD });
            let nail = if mutant {
                Mat::skin(BONE)
            } else {
                Mat::metal(0x211d29)
            };
            let end = e.lerp(tip, 0.42) - Vec3::Z * 0.006;
            m.tube(a, b, 0.013, 0.010, 7, flesh);
            m.tube(b, e, 0.010, 0.008, 7, bruise);
            m.ball(a, v(0.015, 0.016, 0.019), 7, 4, flesh);
            m.ball(b, v(0.012, 0.013, 0.013), 7, 4, flesh);
            m.ball(e, v(0.009, 0.010, 0.01), 6, 4, bruise);
            m.tube(e - Vec3::Z * 0.003, end, 0.008, 0.0059, 7, nail);
            taper(m, end, tip, 0.006, 0., nail);
            // The extensor rises and tightens with the knuckle, even mid-swing.
            let tendon = v(dx * 0.009, 0.026, -0.018);
            m.tube(tendon, a + Vec3::Y * 0.012, 0.0021, 0.0035, 5, c(BRUISE));
            m.tube(
                a + Vec3::Y * 0.012,
                b + Vec3::Y * 0.01,
                0.0036,
                0.0014,
                4,
                c(BONE),
            );
        } else {
            taper(m, a, b, 0.015, 0.012, flesh);
            taper(m, b, e, 0.012, 0.009, c(if thumb { BRUISE } else { BLOOD }));
            taper(m, e, tip, 0.011, 0., c(if mutant { BONE } else { BLACK }));
        }
    }
}

// The Walker keeps the hat of the district he died in.
fn station_cap(m: &mut Mesh, d: &Detail) {
    let s = d.side;
    if d.uniform.district == 0 {
        m.push(v(-s * 0.014, 0.084, 0.005), rz(-0.245 * s) * rx(0.104), 1.);
        loft(
            m,
            &[
                (0., 0.104, 0.114, 0.0),
                (0.046, 0.111, 0.115, 0.),
                (0.078, 0.14, 0.139, -0.012),
                (0.097, 0.126, 0.119, -0.017),
            ],
            c(COAT),
        );
        m.quad(
            v(-0.109, 0.0, -0.08),
            v(0.109, 0.0, -0.08),
            v(0.079, -0.017, -0.178),
            v(-0.079, -0.017, -0.178),
            c(INK),
        );
        m.beam(
            v(-0.076, 0.021, -0.118),
            v(0.076, 0.021, -0.118),
            0.008,
            0.008,
            c(BRASS),
        );
        m.cuboid(v(0., 0.056, -0.141), v(0.037, 0.041, 0.013), c(BRASS));
        m.cuboid(v(0., 0.055, -0.15), v(0.029, 0.008, 0.007), c(BLOOD));
        m.pop();
    }
    let trim = iron(d);
    let mask = c(INK);
    match d.uniform.district {
        1 | 4 => {
            pod(m, d, v(0., 0.103, 0.), v(0.134, 0.089, 0.143), trim);
            m.cuboid(v(0., 0.079, -0.055), v(0.25, 0.028, 0.203), trim);
            if d.uniform.district == 4 {
                m.cuboid(v(0., 0.076, -0.161), v(0.203, 0.071, 0.034), mask);
                m.cuboid(
                    v(0., 0.087, -0.181),
                    v(0.158, 0.012, 0.01),
                    glow(0xff8a28, 1.),
                );
            }
        }
        2 => {
            m.tube(
                v(0., 0.093, 0.),
                v(0., 0.206, 0.),
                0.247,
                0.038,
                10,
                c(0xd9a451),
            );
            m.tube(
                v(0., 0.077, 0.),
                v(0., 0.093, 0.),
                0.237,
                0.25,
                10,
                c(BLOOD),
            );
        }
        3 => {
            m.obox(v(0., 0.129, 0.), v(0.236, 0.089, 0.178), rx(0.28), c(BONE));
            m.cuboid(v(0., 0.13, -0.1), v(0.084, 0.022, 0.022), trim);
            m.cuboid(v(0., 0.13, -0.1), v(0.022, 0.065, 0.022), trim);
        }
        5 => {
            for s in [-1., 1.] {
                let a = v(s * 0.093, 0.102, 0.);
                let b = v(s * 0.161, 0.26, 0.026);
                taper(m, a, b, 0.081, 0., trim);
                m.tri(
                    a - v(0.048, 0., 0.039),
                    a + v(0.048, 0., -0.039),
                    b,
                    glow(0xff89cc, 1.),
                );
            }
        }
        _ => {}
    }
}

// Recurved petals and long pollen-bearing filaments, all anchored in the
// calyx. A slight pulse comes from the outermost section of each petal.
fn lily(m: &mut Mesh, at: Vec3, s: f32, size: f32, d: &Detail) {
    m.push(at, ry(-s * 0.58) * rx(0.36), size);
    let count = if d.far { 6 } else { 9 };
    let red = glow(0xec0822, 0.68 + d.shine * 0.24);
    let rim = glow(0xff3431, 1. + d.shine * 0.42);
    let stem = glow(0xff6125, 0.8 + d.shine * 0.4);
    for i in 0..count {
        let angle = i as f32 * TAU / count as f32;
        let (a, b) = angle.sin_cos();
        let dir = v(a, b, 0.);
        let t = v(b, -a, 0.);
        let z = Vec3::Z;
        let bend = 0.013 * (angle * 3. + d.phase * 4.).sin();
        let mid = dir * 0.058 - z * 0.046;
        let end = dir * (0.094 + bend) - t * 0.024 - z * 0.012;
        let tip = dir * (0.077 + bend) - t * 0.035 + z * 0.039;
        m.tri(Vec3::ZERO, mid - t * 0.017, mid + t * 0.017, red);
        m.quad(
            mid - t * 0.017,
            mid + t * 0.017,
            end + t * 0.011,
            end - t * 0.011,
            rim,
        );
        m.tri(end - t * 0.011, end + t * 0.011, tip, red);
        let arch = dir * 0.035 - t * 0.014 - z * 0.089;
        let pollen = dir * (0.121 + bend) - t * 0.07 - z * (0.108 + bend);
        if !d.far {
            m.quad(Vec3::ZERO, t * 0.003, arch + t * 0.003, arch, stem);
            m.quad(arch, arch + t * 0.003, pollen + t * 0.003, pollen, stem);
            if d.near {
                taper(
                    m,
                    pollen - t * 0.008,
                    pollen + t * 0.01,
                    0.006,
                    0.004,
                    glow(0xffc947, 1.81),
                )
            } else {
                m.tri(
                    pollen - dir * 0.005,
                    pollen + dir * 0.005,
                    pollen + t * 0.016,
                    glow(0xffba41, 1.8),
                )
            }
        }
    }
    if !d.far {
        m.ball(
            v(0., 0., -0.009),
            Vec3::splat(0.023),
            5,
            3,
            glow(0xff8531, d.shine),
        )
    }
    m.pop();
}

// Eight triangles for distant glands and skulls. The same animation and
// weak-point positions drive all detail levels.
fn pod(m: &mut Mesh, d: &Detail, p: Vec3, r: Vec3, mat: Mat) {
    if !d.far {
        m.ball(p, r, 7, 5, mat);
        return;
    }
    let x = Vec3::X * r.x;
    let y = Vec3::Y * r.y;
    let z = Vec3::Z * r.z;
    for (a, b) in [(x, z), (z, -x), (-x, -z), (-z, x)] {
        m.tri(p + a, p + b, p + y, mat);
        m.tri(p + a, p - y, p + b, mat);
    }
}
// The armor stays in the same plane as the frontal intercept used by
// gameplay. Keep the head and lower legs exposed.
fn shield(m: &mut Mesh, d: &Detail, root: Vec3) {
    let center = v(0., 1.02, -0.52) - root;
    m.push(
        center.lerp(v(0.35 * d.side, 0.19, -0.215), d.fall),
        rz(-d.side * d.fall * 0.36),
        1.,
    );
    m.cuboid(Vec3::ZERO, v(0.82, 1., 0.072), c(0x172538));
    let tape = glow(0x56d6ff, 1.2 + d.wind);
    for s in [-1., 1.] {
        m.cuboid(
            v(s * 0.381, 0., -0.04),
            v(0.058, 1., 0.044),
            Mat::metal(d.uniform.trim),
        );
        if !d.tiny {
            m.cuboid(
                v(s * 0.188, 0.014, -0.053),
                v(0.294, 0.86, 0.035),
                Mat::cloth(d.uniform.coat),
            );
            m.beam(
                v(0.348 * s, 0.13, -0.077),
                v(0., -0.081, -0.077),
                0.065,
                0.018,
                tape,
            );
            m.beam(
                v(0.348 * s, -0.046, -0.077),
                v(0., -0.257, -0.077),
                0.035,
                0.018,
                tape,
            );
            if !d.far {
                for i in 0..6 {
                    m.cuboid(
                        v(s * 0.378, 0.397 - i as f32 * 0.16, -0.067),
                        Vec3::splat(0.03),
                        c(INK),
                    );
                }
            }
        }
    }
    m.cuboid(v(0., 0.311, -0.074), v(0.62, 0.101, 0.023), c(BLACK));
    m.cuboid(v(0., 0.311, -0.088), v(0.544, 0.027, 0.01), tape);
    m.pop();
}

fn weapon(m: &mut Mesh, d: &Detail, s: f32, a: Vec3, b: Vec3) {
    let axis = (b - a).normalize_or_zero();
    match d.kind {
        9 => {
            // Crescent scythes, with a separate cutting edge.
            let mut last = b;
            let mut back = b + v(s * 0.09, 0., 0.049);
            let sections = if d.tiny { 3 } else { 7 };
            for i in 1..=sections {
                let t = i as f32 / sections as f32;
                let q = t * 2.44;
                let tip = b + v(s * 0.265 * q.sin(), 0.37 * (1. - q.cos()), -0.36 * t);
                let spine = tip + v(s * 0.112 * q.sin(), 0.076, 0.078) * (1. - t);
                let line = tip.lerp(spine, 0.2);
                m.quad(last, back, spine, tip, c(BONE));
                if !d.tiny {
                    m.quad(
                        last,
                        last.lerp(back, 0.2) - Vec3::Z * 0.004,
                        line - Vec3::Z * 0.004,
                        tip,
                        glow(0xff2849, 1.7),
                    )
                }
                last = tip;
                back = spine;
            }
        }
        10 => {
            let tip = b + axis * 0.31;
            taper(m, a, tip, 0.124, 0.145, c(INK));
            for sign in [-1., 1.] {
                let offset = v(sign * 0.096, 0., 0.);
                taper(
                    m,
                    b + offset,
                    tip + offset + axis * 0.14,
                    0.055,
                    0.021,
                    Mat::metal(d.uniform.trim),
                );
            }
            pod(
                m,
                d,
                tip,
                Vec3::splat(0.082 + 0.04 * d.wind),
                glow(0x4cdcff, 2.8 + d.shine),
            );
        }
        12 => {
            m.obox(
                b,
                v(0.264, 0.295, 0.38),
                Quat::from_rotation_arc(Vec3::NEG_Z, axis),
                c(0x352833),
            );
            for i in [-1., 0., 1.] {
                let base = b + axis * 0.171 + v(i * 0.082, 0., 0.);
                taper(m, base, base + axis * 0.146, 0.058, 0., glow(0xff6728, 1.));
            }
        }
        _ => {}
    }
}

// Mutations are anchored in the rib cage, so they follow both locomotion
// and the windup of the attack they advertise.
fn special(m: &mut Mesh, d: &Detail, root: Vec3, spine: Quat, cycle: f32) {
    let tape = glow(d.uniform.stripe, 1.05);
    let dark = c(INK);
    let t = d.phase;
    let power = d.shine + d.wind;
    let pulse = (t * 5.).sin() * 0.008;
    let alive = 1. - d.fall;
    let bone = c(BONE);
    if !d.far {
        for s in [-1., 1.] {
            let a = v(s * 0.115, 0.51, 0.105);
            let b = v(s * 0.104, 0.475, -0.115);
            m.beam(a, b, 0.043, 0.016, Mat::metal(d.uniform.trim));
            m.beam(a + Vec3::Y * 0.01, b + Vec3::Y * 0.01, 0.011, 0.013, tape);
        }
    }
    match d.kind {
        0 if !d.tiny => {
            // An extra hand tries to close the wound in its own neck.
            let s = -d.side;
            let palm = v(s * 0.14, 0.523, -0.102);
            let elbow = v(s * 0.284, 0.543, 0.064);
            taper(m, v(s * 0.07, 0.298, 0.084), elbow, 0.055, 0.039, c(GUM));
            taper(m, elbow, palm, 0.043, 0.05, c(BRUISE));
            for i in 0..4 {
                let u = i as f32 * 0.019;
                let a = palm + v(0., u - 0.018, 0.);
                let knuckle = a + v(-s * 0.047, u * 0.5, -0.033);
                let grip = 0.018 * (t * 4.8 + u * 20.).sin() * alive;
                let tip = knuckle + v(-s * (0.058 + grip), grip - u * 0.66, 0.017);
                taper(m, a, knuckle, 0.017, 0.013, c(SKIN));
                taper(m, knuckle, tip, 0.014, 0.004, c(BONE));
            }
        }
        1 => {
            // Backward-raked bone splinters rise as it winds up.
            for i in 0..if d.tiny { 1 } else { 4 } {
                let u = i as f32 * 0.053;
                let a = v(-d.side * 0.119, 0.492 - u, 0.063);
                let b = a + v(-d.side * (0.16 + u), 0.092 - u, 0.114);
                let tip = b + v(-d.side * 0.078, 0.066 + d.wind * 0.13, 0.238 - u);
                taper(m, a, b, 0.071, 0.034, c(GUM));
                taper(m, b, tip, 0.036, 0., bone);
            }
        }
        // Keep the boss's shoulder crest visible on the horizon.
        2 if d.far => {
            let shoulder = v(d.side * 0.261, 0.54, 0.);
            pod(m, d, shoulder, v(0.266, 0.221, 0.195), c(BLOOD));
            for i in 0..4 {
                let n = i as f32 * 0.76;
                let a = shoulder + v(d.side * 0.154 * n.cos(), 0.135 * n.sin(), -0.102);
                taper(
                    m,
                    a,
                    a + v(0.26 * d.side * n.cos(), 0.304 * n.sin(), 0.026),
                    0.121,
                    0.,
                    bone,
                );
                pod(m, d, a, Vec3::splat(0.108), glow(0xf91031, 1.51));
            }
        }
        3 => {
            // Four additional legs rake in diagonal pairs while scaling.
            for s in [-1., 1.] {
                for upper in [false, true] {
                    let sign = if upper { 1. } else { -1. };
                    let reach = ((t * 5. + 0.27 * sign).sin() * (1. - d.climb)
                        + (cycle + 0.46 + sign * 0.22).cos() * d.climb)
                        * s
                        * sign
                        * alive;
                    let a = v(s * 0.117, 0.335 + sign * 0.119, 0.095);
                    let high = v(
                        s * (0.42 + 0.058 * reach),
                        0.61 + sign * 0.233,
                        0.154 + reach * 0.108,
                    );
                    let mid = v(
                        s * (0.717 + 0.065 * reach),
                        0.39 + sign * 0.26 + 0.08 * reach,
                        -0.074,
                    );
                    let planted = v(
                        s * (0.601 + 0.09 * reach),
                        0.105 + 0.38 * sign + 0.18 * reach,
                        -0.34 - d.strike * 0.32,
                    );
                    let climbing = v(s * 0.422, 0.29 + 0.435 * reach, -0.285);
                    let tip = planted.lerp(climbing, d.climb);
                    taper(m, a, high, 0.066, 0.044, c(0x34264e));
                    taper(m, high, mid, 0.048, 0.029, dark);
                    taper(m, mid, tip, 0.041, 0., bone);
                    if !d.tiny {
                        pod(m, d, high, Vec3::splat(0.054), glow(0xb455ff, 1.4));
                        taper(m, mid, mid + (tip - mid) * 0.32, 0.043, 0.027, c(BLOOD));
                    }
                }
            }
        }
        4 => {
            for s in [-1., 1.] {
                // Folded flight feathers open during a leap.
                let root = v(s * 0.102, 0.405, 0.077);
                let elbow = root + v(s * (0.184 + 0.171 * d.air), 0.089, 0.149);
                taper(m, root, elbow, 0.074, 0.044, c(BLOOD));
                let count = if d.tiny { 3 } else { 6 };
                for i in 0..count {
                    let f = i as f32 / count as f32;
                    let base = elbow + v(-s * 0.065 * f, -0.134 * f, 0.);
                    let end = base
                        + v(
                            s * (0.226 + 0.354 * d.air + 0.173 * f),
                            0.32 - 0.51 * f,
                            0.45 - 0.101 * f,
                        );
                    let w = v(-s * 0.069, 0.088, 0.);
                    m.tri(base - w, base + w * 0.38, end, dark);
                    m.tri(base + w, base + w * 0.38, end, glow(0xffa51c, 1.44));
                }
            }
        }
        5 => {
            let toxin = glow(0x9dfb28, 1.1 + 0.29 * power);
            for s in [-1., 1.] {
                let a = v(0.226 * s, 0.52, 0.047);
                pod(
                    m,
                    d,
                    a,
                    Vec3::splat(0.14 + pulse + 0.033 * d.wind),
                    c(0x395627),
                );
                for i in 0..if d.tiny { 1 } else { 3 } {
                    let k = i as f32 * 2.094;
                    let p = a + v(s * 0.084 * k.cos(), 0.084 * k.sin(), -0.107);
                    pod(m, d, p, Vec3::splat(0.063 + pulse), toxin);
                }
                let tip = a + v(s * 0.135, 0.28, 0.166);
                taper(m, a, tip, 0.079, 0.042, dark);
                pod(m, d, tip, Vec3::splat(0.047), toxin);
            }
        }
        6 => {
            // A fan of flower throats flares before a call.
            for s in [-1., 1.] {
                for i in 0..if d.tiny { 2 } else { 4 } {
                    let x = i as f32 * if d.tiny { 0.59 } else { 0.37 };
                    let a = v(s * 0.114, 0.432, 0.103);
                    let b = a + v(s * (0.113 + 0.226 * x), 0.381 - 0.215 * x, 0.105);
                    let tip = b + v(s * 0.08, 0.118 - x * 0.14, -0.193);
                    let r = 0.088 + 0.038 * d.wind;
                    taper(m, a, b, 0.057, 0.027, c(BLOOD));
                    taper(m, b, tip, 0.028, r, c(0xbf753d));
                    let lip = tip + v(0., 0., -0.008);
                    taper(m, tip, lip, r, r * 0.69, glow(0xffd747, power));
                    taper(m, lip, tip + v(0., 0., -0.028), r * 0.69, 0., c(BLACK));
                }
            }
        }
        8 => {
            let center = v(0., 0.192, -0.027);
            pod(m, d, center, v(0.389, 0.39, 0.295), c(0x701e3f));
            for i in 0..if d.tiny { 5 } else { 10 } {
                let q = i as f32 * TAU / if d.tiny { 5. } else { 10. };
                let a = center + v(0.286 * q.cos(), 0.243 * q.sin(), -0.124);
                let b = a + v(0.154 * q.cos(), 0.139 * q.sin(), -0.079);
                taper(m, a, b, 0.089, 0.043, c(0x60102a));
                pod(m, d, b, Vec3::splat(0.05 + pulse), glow(0xff2910, power));
            }
            for y in [0.064, 0.176] {
                let a = v(-0.335, y, -0.132);
                let b = v(0., y - 0.062, -0.338);
                let z = v(0.335, y, -0.132);
                taper(m, a, b, 0.034, 0.026, dark);
                taper(m, b, z, 0.026, 0.034, dark);
            }
        }
        10 => {
            for s in [-1., 1.] {
                let a = v(s * 0.155, 0.503, 0.077);
                let b = v(s * 0.218, 0.942, 0.204);
                taper(m, a, b, 0.082, 0.026, dark);
                taper(m, b, b + v(0., 0.122, 0.), 0.027, 0., glow(0x4cdcff, 1.8));
            }
        }
        11 => {
            let mint = glow(0x42ffd8, 1.62 + 0.14 * power);
            for s in [-1., 1.] {
                let a = v(s * 0.222, 0.19, 0.138);
                let b = v(s * 0.226, 0.698, 0.143);
                taper(m, a, b, 0.112, 0.084, c(0xe1f3f7));
                taper(m, b, b + v(0., 0.09, 0.), 0.094, 0.081, mint);
                if !d.tiny {
                    m.cuboid(b - v(0., 0.052, 0.086), v(0.109, 0.032, 0.02), mint);
                    m.cuboid(b - v(0., 0.052, 0.086), v(0.032, 0.106, 0.02), mint);
                }
            }
            let center = v(0., 0.791 + 0.018 * (t * 4.).sin(), 0.032);
            let count = if d.tiny { 9 } else { 19 };
            let ring = |i: usize| {
                let a = i as f32 * TAU / count as f32;
                center + v(0.315 * a.sin(), 0.315 * a.cos(), 0.)
            };
            for i in 0..count {
                let a = ring(i);
                let b = ring(i + 1);
                m.quad(a, b, b.lerp(center, 0.073), a.lerp(center, 0.073), mint);
            }
            m.cuboid(center + v(0., 0.311, 0.), v(0.125, 0.047, 0.038), mint);
            m.cuboid(center + v(0., 0.311, 0.), v(0.047, 0.154, 0.038), mint);
        }
        12 => {
            for s in [-1., 1.] {
                let a = v(0.298 * s, 0.513, 0.);
                pod(m, d, a, v(0.244, 0.181, 0.184), c(0x43263c));
                let b = a + v(s * 0.219, 0.104, -0.139);
                let h = b + v(s * 0.053, 0.17, -0.133);
                taper(m, a, b, 0.149, 0.101, c(BLOOD));
                taper(m, b, h, 0.11, 0.065, bone);
                taper(m, h, h + v(-0.121 * s, 0.175, -0.151), 0.067, 0., bone);
                if !d.tiny {
                    for j in 0..3 {
                        let p = a + v(s * 0.107, 0.081 - j as f32 * 0.068, -0.164);
                        taper(
                            m,
                            p,
                            p + v(-s * 0.146, -0.052, -0.022),
                            0.018,
                            0.016,
                            glow(0xff6728, 1.67),
                        );
                    }
                }
            }
        }
        13 => {
            let count = if d.tiny { 6 } else { 14 };
            for i in 0..count {
                let theta = i as f32 * TAU / count as f32;
                let u = v(theta.cos(), 0., theta.sin());
                let a = u * 0.207 + v(0., 0.487, 0.);
                let b = u * 0.267 + v(0., -0.156 + 0.086 * (theta * 3. + t * 2.).cos(), 0.018);
                let tip = u * (0.354 + 0.092 * (t * 3. + theta).sin())
                    + v(0., -0.59 + 0.14 * (theta * 5. + t * 3.).cos(), 0.273);
                let w = u.cross(Vec3::Y) * 0.082;
                m.quad(
                    a - w,
                    a + w,
                    b + w,
                    b - w,
                    c(if i % 2 == 0 { 0x4c3a7c } else { 0x706aa3 }),
                );
                m.tri(b - w, b + w, tip, c(0x7468b7));
                m.tri(b - w, b - w * 0.76, tip, glow(0xcb85ff, 1.26));
                if !d.far {
                    let ghost = glow(0xcb85ff, 0.92).alpha(0.32 * alive);
                    let shift = v(0.04 * (theta + t * 4.).sin(), -0.039, 0.122);
                    m.tri(b - w + shift, b + w + shift, tip + shift, ghost);
                }
            }
        }
        _ => {}
    }
    if d.kind == 2 || d.kind >= 14 {
        apparition(m, d);
    }
    if matches!(d.kind, 2 | 5 | 8 | 11 | 12 | 14..=18 | 22..=24) {
        // Bright central pupil marks every rupturable chest, independently
        // of the district or attack colors.
        let anchor = v(0., 0.409, if d.kind == 8 { -0.267 } else { -0.162 });
        let r = if d.boss { 0.119 } else { 0.104 };
        // Let the eye follow the ribs within the vulnerable area. Counter
        // shoulder roll during lunges, when the torso pitches down sharply.
        let pupil = root + spine * (anchor - Vec3::Z * (r + 0.034));
        let target_y = if d.boss { 2.1 / 1.68 } else { 1.26 };
        let drift = v(pupil.x, pupil.y - target_y, 0.);
        let excess = drift - drift.clamp_length_max(0.109);
        let pos = anchor - spine.conjugate() * excess * alive;
        pod(m, d, pos, v(r * 1.24, r * 1.22, 0.055), c(0x62112b));
        pod(
            m,
            d,
            pos - Vec3::Z * 0.042,
            Vec3::splat(r * 0.825 + pulse),
            glow(0xff5a0b, power + 1.),
        );
        if !d.far {
            // The glowing aperture sits inside a cage of broken ribs.
            for i in 0..17 {
                let q = i as f32 * TAU / 17.;
                let out = v(q.cos(), q.sin(), 0.);
                let arc = v(-out.y, out.x, 0.);
                let base = pos + out * r * 1.19;
                let hinge = pos + out * r * 0.93 - Vec3::Z * 0.068;
                let tip = hinge - out * (0.018 + 0.007 * (q * 4. + t * 6.).sin()) + arc * 0.012
                    - Vec3::Z * 0.041;
                taper(
                    m,
                    base,
                    hinge,
                    0.025,
                    0.017,
                    if i % 3 == 0 { c(GUM) } else { c(BLOOD) },
                );
                taper(m, hinge, tip, 0.017, 0., c(MARROW));
            }
        }
        let eye = pos - Vec3::Z * (r + 0.034);
        pod(
            m,
            d,
            eye,
            v(0.027, 0.062, 0.021),
            glow(0xffeca3, 2.75 * alive),
        );
    }
}

// A chain of joined rings is cheaper than many individually capped tubes.
// Reuse the previous cross section's normal to avoid twists in horns and
// flexible hoses, even when an animated joint passes through vertical.
fn sweep(m: &mut Mesh, line: &[(Vec3, f32)], mat: Mat) {
    let mut prev = [Vec3::ZERO; 6];
    let mut u = (line[1].0 - line[0].0)
        .normalize_or_zero()
        .any_orthogonal_vector();
    for (i, &(center, radius)) in line.iter().enumerate() {
        let tangent =
            (line[(i + 1).min(line.len() - 1)].0 - line[i.saturating_sub(1)].0).normalize_or_zero();
        let w = tangent
            .cross(u)
            .try_normalize()
            .unwrap_or_else(|| tangent.any_orthogonal_vector());
        u = w.cross(tangent);
        let a = u * radius;
        let b = w * radius * 0.86603;
        let ring = [
            center + a,
            center + a * 0.5 + b,
            center - a * 0.5 + b,
            center - a,
            center - a * 0.5 - b,
            center + a * 0.5 - b,
        ];
        if i > 0 {
            for j in 0..6 {
                let k = (j + 1) % 6;
                if radius > 0. {
                    m.quad(prev[j], prev[k], ring[k], ring[j], mat)
                } else {
                    m.tri(prev[j], prev[k], center, mat)
                }
            }
        }
        prev = ring;
    }
}
fn rim(m: &mut Mesh, d: &Detail, center: Vec3, r: f32, w: f32, mat: Mat) {
    let n = if d.far { 10 } else { 22 };
    let mut a = Vec3::X;
    for i in 1..=n {
        let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
        let b = v(x, y, 0.);
        m.quad(
            center + a * r,
            center + b * r,
            center + b * (r - w),
            center + a * (r - w),
            mat,
        );
        a = b;
    }
}
fn flare(d: &Detail) -> Mat {
    glow(d.uniform.stripe, 1.03 + d.wind * 1.74 + d.strike * 0.85)
}
fn iron(d: &Detail) -> Mat {
    Mat::metal(d.uniform.trim)
}

// Old temple bells. The upper shoulder and lip are separate turned profiles.
fn bell(m: &mut Mesh, d: &Detail, p: Vec3, r: f32, rot: Quat) {
    m.push(p, rot, r);
    if d.far {
        m.tube(Vec3::Y * 0.68, Vec3::Y * (-0.79), 0.42, 1., 6, iron(d));
        taper(m, -Vec3::Y * 0.74, -Vec3::Y * 1.17, 0.38, 0., flare(d));
        m.pop();
        return;
    }
    let n = 12;
    let at = |y: f32| Vec3::Y * y;
    m.tube(at(0.67), at(-0.47), 0.49, 0.69, n, iron(d));
    m.tube(at(-0.46), at(-0.81), 0.69, 1., n, c(OXIDE));
    m.tube(at(-0.815), at(-0.876), 1., 1., n, iron(d));
    m.tube(at(-0.87), at(-0.9), 0.9, 0.9, n, c(BLACK));
    pod(m, d, at(-0.914), Vec3::splat(0.213), flare(d));
    if !d.tiny {
        m.tube(at(-0.27), at(-0.175), 0.704, 0.681, n, c(INK));
        m.tube(at(0.362), at(0.425), 0.579, 0.576, n, flare(d));
        for s in [-1., 1.] {
            taper(
                m,
                v(s * 0.29, 0.27, -0.44),
                v(s * 0.41, -0.36, -0.577),
                0.064,
                0.039,
                c(BLACK),
            );
        }
    }
    m.pop()
}

// Hair, ceremonial sleeves and funeral robes sway in overlapping strips.
// The missing front panels keep the vulnerable chest visible.
fn train(m: &mut Mesh, d: &Detail, r: f32, len: f32, base: Mat) {
    let n = if d.tiny {
        8
    } else if d.far {
        12
    } else {
        26
    };
    for i in 0..n {
        let f = i as f32 / n as f32;
        let q = TAU * f;
        let (a, b) = q.sin_cos();
        let out = v(a, 0., b);
        let t = v(b, 0., -a);
        let wave = (d.phase * 3. + q * 3.).sin();
        let w = t * r * 3.46 / n as f32;
        let h = r * (0.98 + 0.064 * wave);
        let p = out * h * 0.6 + Vec3::Y * 0.264;
        let k = out * h * 0.77 - v(0., 0.115, -0.026);
        let z = out * h * (1.14 + 0.127 * wave)
            + v(0.057 * wave, -len * (0.83 + 0.163 * (q * 5.).cos()), 0.134);
        let cloth = if i % 3 == 1 { c(HAIR) } else { base };
        m.quad(p - w * 0.71, p + w * 0.71, k + w, k - w, cloth);
        m.quad(k - w, k + w, z + w * 1.21, z - w * 1.19, cloth);
        m.tri(
            z - w * 1.19,
            z + w * 1.21,
            z - v(0.019, 0.069 + 0.059 * wave, 0.0),
            cloth,
        );
        if !d.far {
            let edge = z + out * 0.009;
            m.tri(
                k + w + out * 0.005,
                edge + w * 0.95,
                edge + w * 1.24,
                if i % 4 == 0 { iron(d) } else { c(EDGE) },
            );
            if i % 3 == 0 {
                m.quad(
                    edge - w,
                    edge + w,
                    edge + w + Vec3::Y * 0.023,
                    edge - w + Vec3::Y * 0.023,
                    iron(d),
                );
            }
        }
    }
}
fn wisp(m: &mut Mesh, d: &Detail, p: Vec3, n: usize, len: f32, mat: Mat) {
    for i in 0..n {
        let f = i as f32 / n as f32;
        let q = TAU * f;
        let (x, z) = q.sin_cos();
        let dir = v(x, 0., z);
        let t = v(z, 0., -x);
        let width = t * (0.294 / n as f32);
        let wave = (d.phase * 3.7 + q * 3.).sin();
        let a = p + dir * 0.074;
        let b = a + dir * 0.032 - Vec3::Y * len * 0.462;
        let end =
            b + v(x * 0.029, -len * (0.413 + 0.106 * (q * 4.).sin()), 0.04) + t * wave * 0.045;
        m.quad(
            a - width,
            a + width,
            b + width * 0.65,
            b - width * 0.65,
            mat,
        );
        m.tri(b - width * 0.65, b + width * 0.65, end, mat);
    }
}

// Lower jaw of a parasite. Front-facing teeth step around an elliptical rim.
fn maw(m: &mut Mesh, d: &Detail, p: Vec3, r: f32) {
    let n = if d.far { 10 } else { 23 };
    let point = |i: i32, r: f32| {
        let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
        v(x, y * 0.82, 0.) * r
    };
    for i in 0..n {
        let a = point(i, r);
        let b = point(i + 1, r);
        let u = p + a - Vec3::Z * r * 0.42;
        let w = p + b - Vec3::Z * r * 0.42;
        m.quad(
            p + a * 1.22,
            p + b * 1.22,
            w,
            u,
            if i % 3 == 0 { c(BLOOD) } else { c(GUM) },
        );
        m.tri(p, u, w, c(BLACK));
        let tip = p + (a + b) * (0.273 + 0.084 * (i as f32 * 4.3).sin()) - Vec3::Z * r * 0.56;
        m.tri(u, w, tip, c(if i % 4 == 0 { MARROW } else { BONE }));
    }
}

fn visage(m: &mut Mesh, d: &Detail) {
    let metal = iron(d);
    let light = flare(d);
    let bone = c(BONE);
    let pitch = (d.phase * 2.9).sin();
    let dim = c(BLACK);
    match d.kind {
        14 => {
            // Flooded brass helmet.
            pod(m, d, v(0., 0.031, 0.024), v(0.184, 0.181, 0.155), metal);
            let port = v(0., 0.024, -0.187);
            m.tube(
                port + Vec3::Z * 0.101,
                port + Vec3::Z * 0.049,
                0.151,
                0.15,
                12,
                dim,
            );
            // Something from the seabed is feeling its way through the grille.
            for i in 0..if d.far { 2 } else { 5 } {
                let f = i as f32;
                let side = d.side;
                let p = port + v((0.021 + 0.012 * f) * side, 0.006, 0.034);
                let k = p + v(0., 0.023 * (f * 2.).cos(), -0.078);
                let curl = k + v(side * (0.038 * f - 0.069), -0.134 + 0.054 * f, -0.035);
                let tip = curl
                    + v(
                        side * 0.06 * (f + d.phase * 2.).cos(),
                        -0.094 + 0.026 * f,
                        0.044 * pitch,
                    );
                sweep(
                    m,
                    &[(p, 0.017), (k, 0.014), (curl, 0.01), (tip, 0.)],
                    if i % 2 == 1 { c(0x639985) } else { c(0x405568) },
                );
                if !d.far {
                    for j in 0..4 {
                        let node = k.lerp(curl, 0.23 * j as f32) - Vec3::Z * 0.013;
                        nightmare::hollow(m, d, node, 0.006, 0.006, light, dim);
                    }
                }
            }
            for i in 0..5 {
                let f = i as f32;
                let a = port + v(-d.side * (0.021 + 0.012 * f), 0.077, 0.041);
                m.tri(
                    a,
                    a + Vec3::X * 0.007,
                    a - v(0., 0.148, 0.),
                    glow(0x227985, d.shine * 0.42),
                );
            }
            rim(m, d, port, 0.155, 0.037, metal);
            rim(m, d, port - Vec3::Z * 0.002, 0.122, 0.007, light);
            for i in -4i32..=4 {
                let x = i as f32 * 0.027;
                let h = (0.121f32.powi(2) - x * x).sqrt();
                if x * d.side > 0. && x * d.side < 0.088 {
                    let gap = v(x + 0.006 * d.side, 0.008, -0.013);
                    taper(
                        m,
                        port + v(x, h, 0.),
                        port + gap + Vec3::Y * 0.046,
                        0.009,
                        0.005,
                        c(STEEL),
                    );
                    taper(
                        m,
                        port + v(x, -h, 0.),
                        port + gap - Vec3::Y * 0.039,
                        0.009,
                        0.005,
                        c(OXIDE),
                    );
                    continue;
                }
                m.beam(
                    port + v(x, h, 0.),
                    port + v(x, -h, 0.),
                    0.012,
                    0.02,
                    c(STEEL),
                );
                if !d.far {
                    for s in [-1., 1.] {
                        let p = port + v(x, s * (h + 0.016), -0.007);
                        m.cuboid(p, Vec3::splat(0.013), c(STEEL));
                    }
                }
            }
            for s in [-1., 1.] {
                let a = v(0.166 * s, 0., 0.012);
                m.tube(a, a + Vec3::X * s * 0.061, 0.062, 0.084, 8, c(STEEL));
                sweep(
                    m,
                    &[
                        (a, 0.034),
                        (v(0.226 * s, 0.018, -0.017), 0.034),
                        (v(0.242 * s, -0.19, 0.046), 0.031),
                        (v(0.162 * s, -0.285, 0.108), 0.027),
                    ],
                    c(INK),
                );
            }
        }
        15 => {
            // A cracked bridal mask with inked lashes and a tiny lacquered mouth.
            pod(m, d, v(0., 0.022, 0.025), v(0.153, 0.196, 0.14), c(HAIR));
            let porcelain = c(0xe4d2b7);
            loft(
                m,
                &[
                    (-0.131, 0.029, 0.053, -0.073),
                    (-0.047, 0.085, 0.069, -0.071),
                    (0.049, 0.109, 0.074, -0.071),
                    (0.136, 0.081, 0.042, -0.076),
                ],
                porcelain,
            );
            for s in [-1., 1.] {
                let inner = v(s * 0.013, 0.008, -0.153);
                let outer = v(s * 0.091, 0.043, -0.145);
                let dip = v(s * 0.052, 0.003, -0.153);
                m.tri(inner, outer, dip, dim);
                m.tri(inner, outer, v(s * 0.051, 0.021, -0.156), dim);
                m.tri(
                    dip,
                    dip + v(0.011 * s, 0.007, 0.),
                    dip + v(0.012 * s, -0.085, 0.009),
                    c(BLOOD),
                );
                m.tri(
                    v(0., 0.023, -0.148),
                    v(s * 0.016, -0.039, -0.145),
                    v(0., -0.036, -0.174),
                    if s > 0. { bone } else { c(MARROW) },
                );
                m.tri(
                    v(0., -0.066, -0.151),
                    v(0.028 * s, -0.073, -0.152),
                    v(0., -0.089, -0.15),
                    c(0x821321),
                );
                if s == d.side {
                    nightmare::split(m, dip, v(s * 0.026, 0.13, -0.137), 0.004);
                }
                let a = v(s * 0.105, 0.115, 0.016);
                sweep(
                    m,
                    &[
                        (a, 0.042),
                        (a + v(0.093 * s, 0.111, 0.019), 0.034),
                        (a + v(0.09 * s, 0.209, -0.068), 0.022),
                        (a + v(0.046 * s, 0.286, -0.104), 0.),
                    ],
                    metal,
                );
                lily(m, a + v(0.028 * s, 0.01, -0.082), s, 0.72, d);
                let n = if d.far { 4 } else { 13 };
                for i in 0..n {
                    let k = i as f32 / n as f32;
                    let root = v(s * 0.093, 0.097, k * 0.207 - 0.092);
                    let b = root + v(s * (0.016 + 0.067 * k), -0.221, -0.012);
                    let z = b + v(
                        s * (0.053 + 0.079 * (d.phase * 3. + k).sin()),
                        -0.293 - 0.219 * (k * 12.).sin(),
                        0.17 + 0.09 * pitch,
                    );
                    let w = v(0.012 * s, 0., -0.024);
                    let hair = if i % 4 == 0 { c(0x342339) } else { c(HAIR) };
                    m.quad(root - w, root + w, b + w, b - w, hair);
                    m.tri(b - w, b + w, z, hair);
                }
            }
        }
        21 => {
            // Mourning hood. Two hands cover the mask from beneath.
            loft(
                m,
                &[
                    (-0.145, 0.062, 0.091, -0.023),
                    (-0.027, 0.127, 0.122, -0.003),
                    (0.103, 0.139, 0.136, 0.),
                    (0.236, 0.042, 0.055, 0.046),
                ],
                Mat::cloth(0x171322),
            );
            let face = v(0., -0.024, -0.137);
            nightmare::hollow(m, d, face, 0.089, 0.117, c(0x635151), c(0x260e1b));
            for s in [-1., 1.] {
                let elbow = v(s * 0.133, -0.239, 0.048);
                let palm = v(s * 0.076, -0.083, -0.127);
                taper(m, elbow, palm, 0.028, 0.038, c(0x817377));
                pod(m, d, palm, v(0.041, 0.059, 0.033), c(0x948079));
                for j in 0..5 {
                    let f = j as f32;
                    let p = palm + v((f - 2.) * 0.016 * s, 0., -0.022);
                    let k = p + v(-s * 0.026, 0.068, -0.021);
                    let z = k + v(
                        -s * (0.009 + 0.008 * pitch),
                        0.079 - 0.008 * (f - 2.).powi(2),
                        0.013,
                    );
                    taper(m, p, k, 0.012, 0.01, c(0x948079));
                    taper(m, k, z, 0.011, 0.008, c(0xbeafa1));
                    taper(m, z, z + v(0., 0.016, 0.009), 0.009, 0., c(HAIR));
                }
                let peak = v(0., 0.239, 0.);
                let hem = v(s * 0.231, -0.255, 0.084);
                let edge = v(s * 0.126, 0.041, -0.096);
                m.tri(edge, hem, peak, c(0x282136));
                m.tri(edge, peak, v(0., 0.095, -0.163), c(0xb6afa2));
                taper(m, edge, hem, 0.008, 0.002, c(GUM));
                let leak = v(s * 0.017, -0.018, -0.169);
                taper(
                    m,
                    leak,
                    leak - v(0., 0.087 + 0.017 * pitch, 0.),
                    0.005,
                    0.,
                    light,
                );
            }
        }
        16 => {
            // Circular bone saw around a blindfold stitched to the face.
            loft(
                m,
                &[
                    (-0.14, 0.067, 0.073, -0.021),
                    (0.01, 0.107, 0.102, 0.),
                    (0.117, 0.094, 0.104, 0.011),
                    (0.16, 0.049, 0.062, 0.011),
                ],
                Mat::flesh(0xad9b91),
            );
            let p = v(0., 0.02, 0.092);
            rim(m, d, p, 0.252, 0.026, metal);
            for i in 0..if d.far { 12 } else { 32 } {
                let (y, x) = (i as f32 * 2.39996 + d.phase * 2.).sin_cos();
                let a = v(x, y, 0.);
                let b = v(y, -x, 0.);
                m.tri(
                    p + a * 0.249,
                    p + a * 0.246 + b * 0.056,
                    p + a * 0.287 + b * 0.044,
                    c(MARROW),
                );
            }
            for i in -2..3 {
                let y = 0.028 * i as f32;
                m.obox(
                    v(0., y + 0.044, -0.101),
                    v(0.226, 0.028, 0.057),
                    rz(y * 2.),
                    if i == 0 { c(GUM) } else { bone },
                );
            }
            for i in -3..=3 {
                let x = i as f32 * 0.028;
                m.beam(
                    v(x, 0.082, -0.132),
                    v(x + 0.014, 0.022, -0.132),
                    0.006,
                    0.007,
                    c(BLACK),
                );
            }
            // The speculum separates the two halves of the lower jaw.
            let spread = 0.024 + 0.024 * d.wind;
            for s in [-1., 1.] {
                let a = v(s * spread, -0.035, -0.128);
                let b = v(s * (spread + 0.009), -0.125, -0.114);
                let k = v(s * 0.132, -0.101, -0.142);
                let hub = v(0., -0.084, -0.16);
                m.quad(a, b, v(0., -0.133, -0.107), v(0., -0.028, -0.125), c(GUM));
                taper(m, a, b, 0.01, 0.008, c(MARROW));
                m.beam(a, hub, 0.008, 0.012, c(STEEL));
                m.beam(hub, v(-k.x, k.y, k.z), 0.01, 0.012, c(STEEL));
                m.beam(a, k, 0.005, 0.007, metal);
                rim(m, d, k, 0.021, 0.005, metal);
                if !d.far {
                    for j in 1..5 {
                        let p = a.lerp(b, j as f32 * 0.19);
                        taper(
                            m,
                            p,
                            p - v(s * 0.014, 0.004, 0.005),
                            0.007,
                            0.004,
                            c(0x967055),
                        );
                    }
                }
            }
        }
        17 => {
            loft(
                m,
                &[
                    (-0.148, 0.092, 0.116, -0.015),
                    (0.031, 0.15, 0.149, 0.),
                    (0.151, 0.124, 0.112, 0.006),
                    (0.19, 0.082, 0.094, 0.),
                ],
                c(STEEL),
            );
            for i in -3..=3 {
                let x = i as f32 * 0.026;
                m.beam(v(x, -0.109, -0.145), v(x, 0.003, -0.163), 0.019, 0.026, dim);
                m.beam(
                    v(x, -0.084, -0.164),
                    v(x, -0.013, -0.18),
                    0.007,
                    0.01,
                    light,
                );
            }
            for s in [-1., 1.] {
                // The furnace is hollow. Its vents open under steam.
                let a = v(0., 0.068, -0.159);
                let b = v(s * 0.118, 0.07, -0.133);
                m.beam(a, b, 0.053, 0.036, dim);
                m.beam(
                    a - Vec3::Z * 0.023,
                    b - Vec3::Z * 0.024,
                    0.012 + 0.017 * d.wind,
                    0.009,
                    light,
                );
                let pipe = v(s * 0.119, 0.093, 0.036);
                let lip = pipe + v(s * 0.042, 0.129, 0.015);
                m.tube(pipe, lip, 0.039, 0.036, 7, c(OXIDE));
                m.tube(lip, lip + Vec3::Y * 0.011, 0.044, 0.044, 7, c(STEEL));
                for i in 0..3 {
                    let x = i as f32;
                    let rivet = v(
                        s * (0.033 + 0.032 * x),
                        0.13 - x * 0.008,
                        -0.124 + 0.012 * x,
                    );
                    m.tube(rivet, rivet - Vec3::Z * 0.011, 0.008, 0.008, 6, metal);
                }
            }
        }
        18 => {
            m.push(v(0.034, 0.133, 0.), rz(-0.29), 1.);
            m.tube(Vec3::ZERO, v(0., 0.024, 0.), 0.207, 0.207, 12, c(INK));
            m.tube(
                v(0., 0.012, 0.),
                v(0., 0.242, 0.),
                0.109,
                0.144,
                12,
                c(0x28132d),
            );
            for y in [0.053, 0.214] {
                m.tube(v(0., y, 0.), v(0., y + 0.015, 0.), 0.143, 0.143, 10, metal);
            }
            m.pop();
            // An old ventriloquist's dummy. The jaw slides out of the
            // painted wooden face on tarnished runners.
            loft(
                m,
                &[
                    (-0.103, 0.091, 0.092, -0.015),
                    (0.013, 0.126, 0.114, 0.),
                    (0.117, 0.094, 0.096, 0.),
                ],
                c(0xccae87),
            );
            let drop = 0.027 + 0.017 * pitch + 0.052 * d.strike;
            let chin = v(0., -0.074 - drop, -0.132);
            m.cuboid(v(0., -0.083, -0.119), v(0.11, 0.094, 0.028), dim);
            m.obox(chin, v(0.082, 0.069, 0.054), rx(-drop * 3.), c(0xb28867));
            for s in [-1., 1.] {
                let cheek = v(s * 0.091, -0.032, -0.083);
                pod(m, d, cheek, v(0.041, 0.047, 0.04), Mat::metal(0x6b1e27));
                let at = v(s * 0.052, 0.028, -0.119);
                let apex = at + v(s * 0.014, 0.069, 0.014);
                m.tri(at - v(0.031, 0., 0.), at + v(0.031, 0., 0.), apex, dim);
                m.tri(
                    at - v(0.031, 0., 0.),
                    at + v(0.031, 0., 0.),
                    at - v(0., 0.079, 0.003),
                    dim,
                );
                let pin = at + v(0.011 * d.gaze.x, 0.008 * d.gaze.y, -0.006);
                nightmare::hollow(m, d, pin, 0.008, 0.012, metal, light);
                let rail = chin + v(0.047 * s, 0.018, 0.);
                m.beam(rail, v(s * 0.047, -0.028, -0.122), 0.007, 0.014, metal);
                let corner = v(s * 0.096, -0.021, -0.127);
                m.tri(
                    corner,
                    v(0., -0.044, -0.14),
                    v(s * 0.044, -0.056, -0.14),
                    c(BLOOD),
                );
                nightmare::split(m, at, v(0.096 * s, 0.089, -0.096), 0.004);
            }
            m.obox(
                v(0., -0.01, -0.138),
                v(0.029, 0.058, 0.039),
                rx(0.54),
                c(0x883632),
            );
        }
        19 => {
            pod(m, d, v(0., 0.032, 0.), v(0.116, 0.121, 0.13), c(0x393044));
            for s in [-1., 1.] {
                let socket = v(s * 0.069, 0.034, -0.117);
                nightmare::hollow(m, d, socket, 0.037, 0.031, c(0x615252), dim);
                let slit = socket + v(d.gaze.x * 0.01, 0., -0.007);
                m.tri(
                    slit - v(0.021, 0., 0.),
                    slit + v(0.021, 0., 0.),
                    slit - v(0., 0.007, 0.),
                    light,
                );
                taper(
                    m,
                    v(s * 0.022, 0.051, -0.125),
                    v(s * 0.125, 0.092, -0.079),
                    0.017,
                    0.012,
                    bone,
                );
                for j in 0..4 {
                    let p = socket + v((j as f32 - 1.) * 0.017, -0.028, 0.009);
                    m.tri(
                        p - v(0.015, 0., 0.),
                        p + v(0.015, 0., 0.),
                        p + v(0.064 * s, -0.141 + j as f32 * 0.023, 0.071),
                        c(0x393748),
                    );
                }
            }
            sweep(
                m,
                &[
                    (v(0., 0.002, -0.073), 0.068),
                    (v(0., -0.035, -0.168), 0.051),
                    (v(0., -0.091, -0.235), 0.03),
                    (v(0., -0.173, -0.209), 0.),
                ],
                bone,
            );
            for s in [-1., 1.] {
                for i in 0..5 {
                    let a = i as f32 * 0.035;
                    m.tri(
                        v(0., 0.061, -0.114),
                        v(s * 0.105, 0.089 - a, -0.035),
                        v(s * (0.216 - a * 0.3), 0.292 - a * 2., 0.174),
                        if i == 0 { light } else { c(MARROW) },
                    );
                }
            }
        }
        20 => {
            loft(
                m,
                &[
                    (-0.115, 0.025, 0.041, -0.104),
                    (-0.038, 0.073, 0.079, -0.047),
                    (0.076, 0.131, 0.085, 0.015),
                    (0.108, 0.069, 0.068, 0.024),
                ],
                Mat::metal(0x677451),
            );
            for s in [-1., 1.] {
                let root = v(s * 0.032, -0.081, -0.149);
                let knee = root + v(s * 0.025, -0.037, 0.007);
                taper(m, root, knee, 0.014, 0.008, c(0x38523e));
                taper(
                    m,
                    knee,
                    knee + v(-s * 0.047, -0.041, 0.006),
                    0.009,
                    0.,
                    c(MARROW),
                );
                let tip = v(0., -0.051, -0.163);
                m.tri(
                    tip,
                    v(s * 0.051, 0.049, -0.103),
                    v(0., 0.103, -0.072),
                    c(0x99a960),
                );
                let a = v(s * 0.095, 0.054, -0.032);
                pod(m, d, a, v(0.072, 0.093, 0.085), Mat::metal(0x223919));
                for j in 0..if d.far { 2 } else { 5 } {
                    let q = j as f32;
                    let x = s * (0.069 + 0.018 * q);
                    taper(
                        m,
                        v(x, 0.096 - 0.004 * q * q, -0.114 + 0.003 * q),
                        v(x - s * 0.014, 0.024 - 0.011 * q, -0.119 + 0.003 * q),
                        0.006,
                        0.001,
                        light,
                    );
                }
                sweep(
                    m,
                    &[
                        (a, 0.013),
                        (a + v(0.065 * s, 0.16, 0.), 0.009),
                        (a + v(0.18 * s, 0.295, -0.147), 0.004),
                    ],
                    metal,
                );
                sweep(
                    m,
                    &[
                        (v(0.085 * s, -0.019, -0.074), 0.033),
                        (v(0.099 * s, -0.098, -0.171), 0.026),
                        (v(0.013 * s, -0.122, -0.198), 0.),
                    ],
                    bone,
                );
            }
        }
        22 => {
            for s in [-1., 1.] {
                let mut line = [(Vec3::ZERO, 0.); 16];
                for (i, item) in line.iter_mut().enumerate() {
                    let u = i as f32 / 15.;
                    let a = -1.42 + u * 5.4;
                    let r = 0.248 - u * 0.161;
                    *item = (
                        v(s * (0.288 + a.sin() * r), 0.044 + a.cos() * r, -0.19 * u),
                        0.084 * (1. - u),
                    );
                }
                sweep(m, &line, bone);
                if !d.far {
                    for i in 1..11 {
                        let (a, r) = line[i];
                        m.tube(a, a.lerp(line[i + 1].0, 0.227), r * 1.06, r, 7, c(0x584247));
                    }
                }
            }
            loft(
                m,
                &[
                    (-0.154, 0.042, 0.089, -0.096),
                    (-0.018, 0.058, 0.073, -0.097),
                    (0.087, 0.131, 0.082, -0.026),
                    (0.169, 0.1, 0.061, 0.013),
                ],
                bone,
            );
            for s in [-1., 1.] {
                m.tri(
                    v(0.018 * s, 0.039, -0.172),
                    v(0.097 * s, 0.061, -0.126),
                    v(0.057 * s, -0.005, -0.166),
                    dim,
                );
                let at = v(0.054 * s, 0.032, -0.175);
                m.tri(
                    at - v(0.019, 0., 0.),
                    at + v(0.019, 0., 0.),
                    at - v(0., 0.006, 0.),
                    light,
                );
                if s == d.side {
                    nightmare::split(
                        m,
                        v(s * 0.038, 0.022, -0.183),
                        v(s * 0.018, -0.104, -0.191),
                        0.004,
                    );
                }
                if !d.far {
                    for j in 0..5 {
                        let p = v(
                            s * (0.016 + j as f32 * 0.019),
                            0.11,
                            -0.098 + j as f32 * 0.002,
                        );
                        m.tri(p, p + Vec3::X * 0.009, p - v(0., 0.044, 0.041), c(0x694337));
                    }
                }
                let jaw = v(s * 0.044, -0.114, -0.145);
                taper(
                    m,
                    jaw,
                    jaw + v(-s * 0.019, -0.099, -0.047),
                    0.018,
                    0.,
                    c(MARROW),
                );
                m.tri(
                    v(0.013 * s, -0.131, -0.191),
                    v(0.033 * s, -0.133, -0.191),
                    v(0.019 * s, -0.081, -0.186),
                    dim,
                );
            }
        }
        23 => {
            pod(
                m,
                d,
                Vec3::ZERO,
                v(0.143, 0.123, 0.12),
                Mat::flesh(0x673244),
            );
            // A comb full of translucent egg cases, some already open.
            for s in [-1., 1.] {
                for i in 0..4 {
                    let f = i as f32;
                    let p = v(
                        (0.032 + f * 0.038) * s,
                        0.118 - f * 0.027,
                        -0.091 + f * 0.008,
                    );
                    let cap = p + v(s * 0.023, 0.113 - 0.019 * f, 0.056);
                    let end = cap + v(-0.021 * s, 0.074 - 0.012 * f, -0.068);
                    sweep(m, &[(p, 0.044), (cap, 0.018), (end, 0.)], c(0xa78154));
                    pod(m, d, p, v(0.043, 0.061, 0.041), c(0x65343b));
                    let opening = p - Vec3::Z * 0.043;
                    let intact = (i % 2 == 1) == (s == d.side);
                    nightmare::hollow(
                        m,
                        d,
                        opening,
                        0.033,
                        0.049,
                        c(0xb29163),
                        if intact { glow(0x90ac47, 0.71) } else { dim },
                    );
                    if intact && !d.far {
                        let a = opening + v(s * 0.009, 0.021, -0.006);
                        let b = a + v(-s * 0.017, -0.034, -0.002);
                        taper(m, a, b, 0.012, 0.005, c(GUM));
                        taper(m, b, b + v(s * 0.016, -0.012, -0.001), 0.006, 0., c(BLOOD));
                    }
                }
            }
            maw(m, d, v(0., -0.086, -0.115), 0.089);
        }
        24 => {
            bell(m, d, v(0., 0.167, 0.), 0.223, rz(0.12));
            // A tongue lashed to a swinging bronze clapper. The
            // paper charms around the rim flutter on the downbeat.
            let tongue = v(0.061 * pitch, -0.109, -0.154 - 0.064 * d.strike);
            sweep(
                m,
                &[
                    (v(0., 0.05, 0.), 0.051),
                    (v(0., -0.041, -0.117), 0.04),
                    (tongue, 0.023),
                ],
                c(GUM),
            );
            pod(m, d, tongue, Vec3::splat(0.049), metal);
            rim(m, d, tongue - Vec3::Z * 0.051, 0.029, 0.005, c(INK));
            for i in -5..=5 {
                let a = i as f32 * 0.271;
                let root = v(0.201 * a.sin(), -0.025 + 0.024 * a.sin(), -0.205 * a.cos());
                let tip = root
                    + v(
                        -0.016 * a.sin(),
                        -0.036 - 0.122 * a.abs(),
                        -0.023 + 0.021 * (d.phase * 6. + a).sin(),
                    );
                let w = v(a.cos(), 0., a.sin()) * 0.016;
                m.quad(root - w, root + w, tip + w, tip - w, c(0xc7a97a));
                let p = tip.lerp(root, 0.68) - Vec3::Z * 0.003;
                m.tri(p - w * 0.47, p + w * 0.47, tip - Vec3::Z * 0.004, c(BLOOD));
                if !d.far {
                    for j in 0..3 {
                        let a = p.lerp(tip, 0.053 + 0.17 * j as f32) - Vec3::Z * 0.004;
                        m.tri(a - w * 0.83, a + w * 0.61, a - v(0., 0.008, 0.), c(BLOOD));
                    }
                }
            }
            wisp(
                m,
                d,
                v(0., -0.074, 0.03),
                if d.far { 7 } else { 21 },
                0.279,
                c(INK),
            );
        }
        _ => {}
    }
}

fn relic(m: &mut Mesh, d: &Detail, s: f32, a: Vec3, b: Vec3) {
    let f = (b - a).normalize_or_zero();
    let metal = iron(d);
    let lit = flare(d);
    let g = c(STEEL);
    let main = s == d.side;
    match d.kind {
        14 if main => {
            m.push(
                b,
                rz(s * (0.28 + 0.82 * d.wind - 0.46 * d.strike)) * rx(0.19),
                1.,
            );
            let top = v(0., 0.35, 0.);
            let base = v(0., -0.37, 0.);
            m.beam(top, base, 0.073, 0.072, g);
            m.beam(
                v(-0.238, 0.194, 0.),
                v(0.238, 0.194, 0.),
                0.047,
                0.074,
                metal,
            );
            rim(m, d, top, 0.104, 0.032, metal);
            for sign in [-1., 1.] {
                let mid = v(sign * 0.194, -0.314, 0.);
                let end = v(sign * 0.326, -0.121, 0.);
                sweep(m, &[(base, 0.063), (mid, 0.054), (end, 0.031)], g);
                m.tri(
                    mid,
                    v(0.177 * sign, -0.18, -0.003),
                    v(0.371 * sign, -0.041, -0.002),
                    metal,
                );
                taper(m, end, v(sign * 0.38, -0.027, 0.), 0.044, 0., lit);
            }
            if !d.far {
                for j in 0..8 {
                    let t = j as f32 * 0.072;
                    let x = 0.071 * (t * 8. + d.phase * 2.).sin();
                    rim(m, d, v(x, 0.38 - t, 0.061), 0.045, 0.014, metal);
                }
            }
            m.pop();
        }
        15 | 21 => {
            wisp(m, d, b, if d.far { 5 } else { 14 }, 0.412, c(HAIR));
            for i in -2..=2 {
                let dx = i as f32 * 0.024;
                let nail = b + f * 0.094 + v(dx, 0., -0.025);
                taper(m, b + v(dx, 0., 0.), nail, 0.016, 0.009, c(MARROW));
                taper(m, nail, nail + v(dx, -0.127, -0.061), 0.011, 0., c(RAW));
            }
        }
        16 => {
            let x = f.any_orthogonal_vector();
            for s in [-1., 1.] {
                let h = b + f * 0.184;
                let tip = h + f * 0.334 + x * s * (0.067 + d.wind * 0.139);
                taper(m, b + x * s * 0.061, h, 0.027, 0.019, g);
                taper(m, h, tip, 0.034, 0., Mat::metal(0xcfd5df));
                taper(m, h - x * s * 0.012, tip, 0.015, 0., lit);
            }
        }
        17 | 22 => {
            let end = b + f * 0.173;
            let n = if d.far { 5 } else { 10 };
            m.tube(a, end, 0.144, 0.192, n, g);
            for i in 0..3 {
                let v = a.lerp(end, 0.36 + 0.287 * i as f32);
                m.tube(
                    v,
                    v + f * 0.033,
                    0.194,
                    0.195,
                    n,
                    if i == 1 { lit } else { metal },
                );
            }
            for j in 0..6 {
                let x = Quat::from_axis_angle(f, j as f32 * TAU / 6.) * f.any_orthogonal_vector();
                let p = end + x * 0.135;
                taper(
                    m,
                    p,
                    p + f * 0.138,
                    0.05,
                    0.,
                    if d.kind == 17 { g } else { c(MARROW) },
                );
            }
        }

        18 if main => {
            m.push(b, rz(s * (0.45 - d.wind * 0.58)), 1.);
            m.beam(v(0., -0.446, 0.), v(0., 0.49, 0.), 0.026, 0.029, metal);
            rim(m, d, v(0., 0.541, 0.), 0.115, 0.018, metal);
            pod(m, d, v(0., 0.54, 0.), Vec3::splat(0.053), lit);
            m.pop();
        }
        19 => {
            for i in -1..=1 {
                let dx = i as f32 * 0.046;
                let joint = b + f * 0.138 + v(dx, 0., -0.036);
                sweep(
                    m,
                    &[
                        (b + v(dx, 0., 0.), 0.019),
                        (joint, 0.018),
                        (joint + v(dx, -0.138, 0.022), 0.),
                    ],
                    c(BONE),
                );
            }
        }
        20 if d.hound => {
            // The forepaws have iron cuffs and a fan of hooked claws.
            let claw = b + f * 0.11;
            pod(m, d, claw, v(0.107, 0.083, 0.079), c(0x532331));
            let wrist = a.lerp(b, 0.74);
            m.tube(wrist, wrist + f * 0.052, 0.093, 0.088, 7, metal);
            m.tube(wrist + f * 0.017, wrist + f * 0.028, 0.095, 0.095, 7, lit);
            for i in -1..=1 {
                let offset = i as f32 * 0.062;
                let start = claw + v(offset, 0., 0.);
                let tip = start + f * 0.107 + v(offset * 0.27, -0.059, 0.);
                taper(m, start, tip, 0.041, 0.024, c(GUM));
                taper(
                    m,
                    tip,
                    tip + v(offset * 0.04, -0.101, -0.056),
                    0.026,
                    0.,
                    c(MARROW),
                );
            }
        }
        20 => {
            let p = b + v(0.147 * s, 0.071, -0.035);
            let q = p + v(s * 0.123, -0.34, -0.134);
            let end = q + v(-s * (0.22 + 0.19 * d.strike), -0.266, -0.258);
            sweep(
                m,
                &[(b, 0.081), (p, 0.1), (q, 0.071), (end, 0.)],
                Mat::metal(0x50695a),
            );
            for (u, w) in [(p, q), (q, end)] {
                let k = v(-s * 0.086, 0.021, 0.);
                m.quad(u, u + k, w + k * 0.42, w, lit);
                for i in 0..5 {
                    let h = u.lerp(w, i as f32 * 0.19);
                    m.tri(h, h + k * 1.42, h + v(0.011 * s, -0.067, 0.), c(BONE));
                }
            }
        }
        24 => {
            m.beam(b, b - Vec3::Y * 0.116, 0.032, 0.034, metal);
            bell(
                m,
                d,
                b - Vec3::Y * 0.209,
                0.173,
                rz(s * (0.121 + 0.23 * d.wind + 0.132 * (d.phase * 5.).sin())),
            );
        }
        _ => {}
    }
}

fn apparition(m: &mut Mesh, d: &Detail) {
    let steel = c(STEEL);
    let metal = iron(d);
    let lit = flare(d);
    let dark = c(INK);
    let marrow = c(MARROW);
    let t = d.phase;
    let pulse = (t * 3.4).sin();
    let side = d.side;
    if matches!(d.kind, 15 | 16 | 18 | 21 | 24) {
        let len = if d.kind == 16 { 0.487 } else { 0.706 };
        train(m, d, 0.343, len, Mat::cloth(d.uniform.coat));
    }
    match d.kind {
        2 => {
            // A railway signal has fused into the empty shoulder.
            let p = v(-side * 0.302, 0.632, 0.124);
            m.obox(p, v(0.164, 0.56, 0.105), rz(side * 0.21), steel);
            for i in -1..=1 {
                let y = i as f32 * 0.156;
                let center = p + v(-side * y * 0.207, y, -0.076);
                m.tube(center, center - Vec3::Z * 0.04, 0.077, 0.077, 9, c(BLACK));
                m.tube(
                    center - Vec3::Z * 0.042,
                    center - Vec3::Z * 0.051,
                    0.054,
                    0.054,
                    9,
                    if i == 1 { lit } else { c(GUM) },
                );
            }
            if !d.tiny {
                for i in -1..=1 {
                    let dx = 0.037 * i as f32;
                    sweep(
                        m,
                        &[
                            (p, 0.023),
                            (p + v(-side * 0.121, 0.143, 0.05), 0.021),
                            (p + v(-side * 0.15 + dx, -0.311, 0.156), 0.016),
                            (v(0.026, 0.133, 0.137), 0.013),
                        ],
                        dark,
                    );
                }
            }
        }
        14 => {
            for s in [-1., 1.] {
                let p = v(s * 0.281, 0.483, 0.007);
                pod(m, d, p, v(0.226, 0.169, 0.181), steel);
                m.tube(
                    p + v(0., -0.022, 0.),
                    p + v(0., 0.008, 0.),
                    0.234,
                    0.234,
                    9,
                    metal,
                );
                for i in 0..if d.tiny { 2 } else { 4 } {
                    let q = i as f32 * 1.44;
                    let high = if i % 2 == 0 { 1. } else { -1. };
                    let wave = (t * 2.1 + s + q).sin();
                    let elbow = p + v(0.212 * s, 0.29 * high, 0.18);
                    let u = p + v(
                        (0.422 + 0.072 * wave) * s,
                        0.363 * high + 0.114 * q.cos(),
                        0.083,
                    );
                    let tip = p + v(
                        s * (0.422 + 0.101 * q.sin() + 0.092 * wave),
                        0.232 * high + 0.152 * wave,
                        -0.154 - 0.201 * d.strike,
                    );
                    let barb = tip + v(-s * 0.093, -high * 0.081, -0.043);
                    sweep(
                        m,
                        &[
                            (p, 0.095),
                            (elbow, 0.068),
                            (u, 0.046),
                            (tip, 0.022),
                            (barb, 0.),
                        ],
                        c(0x214552),
                    );
                    if !d.far {
                        for j in 1..=5 {
                            let pos = u.lerp(tip, j as f32 * 0.154) - Vec3::Z * 0.029;
                            rim(
                                m,
                                d,
                                pos,
                                0.021,
                                0.008,
                                if j % 2 == 0 { lit } else { marrow },
                            );
                        }
                    }
                }
                if !d.far {
                    for i in 0..9 {
                        let f = i as f32 * 2.4;
                        let z = p + v(f.cos() * 0.106, 0.082 * f.sin(), -0.133);
                        m.tube(z, z - Vec3::Z * 0.052, 0.039, 0.022, 5, marrow);
                        rim(m, d, z - Vec3::Z * 0.054, 0.022, 0.012, c(0x462939));
                    }
                }
            }
        }

        15 => {
            for s in [-1., 1.] {
                for i in 0..4 {
                    let f = i as f32 / 3.;
                    let wave = (t * 2.7 + f * 3.12 + s).sin();
                    let root = v(s * 0.147, 0.493 - f * 0.17, 0.082);
                    let shoulder = v(s * (0.234 + f * 0.296), 0.919 - 0.483 * f, 0.182);
                    let peak = shoulder + v(s * (0.18 + 0.103 * f), 0.136 + 0.041 * wave, -0.108);
                    let joint = peak
                        + v(
                            s * (0.237 - f * 0.122),
                            -0.214 + 0.102 * wave,
                            -0.054 - 0.29 * d.wind,
                        );
                    let tip = joint
                        + v(
                            -s * (0.069 + 0.224 * f),
                            -0.302 - 0.066 * wave,
                            -0.194 - d.strike * 0.327,
                        );
                    sweep(
                        m,
                        &[
                            (root, 0.061),
                            (shoulder, 0.053),
                            (peak, 0.031),
                            (joint, 0.027),
                            (tip, 0.),
                        ],
                        c(HAIR),
                    );
                    taper(m, joint, tip, 0.017, 0., lit);
                    pod(m, d, peak, Vec3::splat(0.043), metal);
                    if !d.far {
                        taper(m, peak, peak + v(s * 0.035, 0.114, 0.), 0.019, 0., c(BONE));
                        let end = peak + v(0.039 * wave, -0.224, 0.019);
                        let w = v(0.019, 0., 0.);
                        m.quad(peak - w, peak + w, end + w, end - w, c(0xe8cfac));
                        for k in 1..5 {
                            let z = peak.lerp(end, 0.17 * k as f32) - Vec3::Z * 0.004;
                            m.tri(
                                z - w * 0.84,
                                z + w * 0.81,
                                z - v(0.006, 0.023, 0.),
                                c(BLOOD),
                            );
                        }
                    }
                }
                if !d.tiny {
                    lily(m, v(0.209 * s, 0.52, -0.057), s, 1., d);
                    lily(m, v(0.308 * s, 0.418, -0.031), s, 0.73, d);
                }
            }
        }
        16 => {
            for s in [-1., 1.] {
                let pole = v(s * 0.355, 0.958, 0.196);
                m.beam(pole, v(s * 0.12, 0.216, 0.111), 0.031, 0.028, metal);
                m.beam(
                    pole - Vec3::X * 0.103,
                    pole + Vec3::X * 0.103,
                    0.021,
                    0.027,
                    steel,
                );
                let bag = pole + v(s * 0.067, -0.136, 0.);
                m.cuboid(bag, v(0.12, 0.184, 0.073), c(0xccdeda));
                m.cuboid(bag - v(0., 0.035, 0.012), v(0.127, 0.104, 0.078), lit);
                sweep(
                    m,
                    &[
                        (bag, 0.012),
                        (bag + v(s * 0.048, -0.477, -0.062), 0.011),
                        (v(0.288 * s, 0.119, -0.133), 0.012),
                        (v(0.121 * s, 0.233, -0.113), 0.012),
                    ],
                    c(GUM),
                );
                for i in 0..3 {
                    let f = i as f32;
                    let base = v(s * 0.088, 0.376, 0.094);
                    let a = v(s * (0.449 + 0.071 * f), 0.62 - 0.216 * f, 0.157);
                    let h = a + v(s * 0.143, 0.182 - 0.143 * f, -0.159);
                    let tip = h + v(
                        -s * 0.105,
                        0.157 - 0.14 * f + 0.113 * (t * 3.7 + f).cos(),
                        -0.377 - 0.229 * d.strike,
                    );
                    m.beam(base, a, 0.067, 0.049, steel);
                    m.beam(a, h, 0.047, 0.041, metal);
                    pod(m, d, a, Vec3::splat(0.053), c(BONE));
                    let mid = h.lerp(tip, 0.47);
                    m.tube(h, mid, 0.036, 0.038, 6, lit);
                    taper(m, mid, tip, 0.018, 0., Mat::metal(0xdde0ee));
                    if !d.far {
                        for k in [0., 0.81] {
                            let u = h.lerp(mid, k);
                            m.tube(u, u + (mid - h) * 0.18, 0.047, 0.047, 7, steel);
                        }
                    }
                }
            }
        }

        17 => {
            for s in [-1., 1.] {
                let a = v(s * 0.293, 0.518, 0.035);
                m.obox(a, v(0.386, 0.3181, 0.367), rz(s * 0.176), steel);
                for i in 0..3 {
                    let x = i as f32 * 0.084;
                    let stack = a + v(s * x, 0.081, 0.142);
                    let end = stack + v(s * x * 0.56, 0.49 - x * 1.26, 0.101);
                    if d.far {
                        taper(m, stack, end, 0.079, 0.085, dark);
                        taper(m, end, end + Vec3::Y * 0.053, 0.088, 0.039, lit);
                        continue;
                    }
                    m.tube(stack, end, 0.058, 0.065, 8, dark);
                    m.tube(end, end + Vec3::Y * 0.045, 0.081, 0.084, 8, metal);
                    m.tube(
                        end + Vec3::Y * 0.046,
                        end + Vec3::Y * 0.057,
                        0.066,
                        0.065,
                        8,
                        lit,
                    );
                    for j in 0..4 {
                        let q = (j as f32 * 0.287 + t * 1.94 + x * 2.).fract();
                        let p = end + v(q * (0.113 * q.sin() + x) * s, 0.059 + 0.28 * q, 0.112 * q);
                        m.tri(p, p + v(0.014, 0., 0.), p + v(-0.011, 0.041, 0.), lit);
                    }
                    let p = a + v(s * x, -0.058, -0.201);
                    m.cuboid(p, v(0.049, 0.158, 0.04), dark);
                    m.cuboid(p - Vec3::Z * 0.023, v(0.017, 0.123, 0.008), lit);
                }
                let center = v(0., 0.11, -0.31);
                for i in 0..5 {
                    let f = i as f32 * 0.07;
                    let k = center + v(s * f, 0., f * 0.73);
                    let tip = k + v(0.057 * s, -0.392, -0.071);
                    taper(m, k, tip, 0.061, 0.022, steel);
                    taper(
                        m,
                        k - Vec3::Z * 0.052,
                        k.lerp(tip, 0.69) - Vec3::Z * 0.038,
                        0.013,
                        0.006,
                        lit,
                    );
                }
            }
        }
        18 => {
            // Counter-rotating carousel, with little grinning porcelain faces.
            let center = v(0., 0.605, 0.315);
            rim(m, d, center, 0.621, 0.043, metal);
            rim(m, d, center, 0.556, 0.011, lit);
            for i in 0..12 {
                let (y, x) = (i as f32 * TAU / 12. + t * 0.69 + d.wind).sin_cos();
                let p = center + v(x, y, 0.) * 0.592;
                taper(m, center, p, 0.017, 0.006, metal);
                pod(
                    m,
                    d,
                    p,
                    Vec3::splat(0.052),
                    if i % 2 == 0 { lit } else { marrow },
                );
                let q = p + v(0.198 * x, 0.198 * y, 0.);
                taper(
                    m,
                    p,
                    q,
                    0.047,
                    0.,
                    if i % 2 == 0 { c(BLOOD) } else { metal },
                );
                if !d.far && i % 2 == 1 {
                    let u = p - Vec3::Z * 0.053;
                    for s in [-1., 1.] {
                        m.tri(
                            u + v(s * 0.009, 0.012, 0.),
                            u + v(s * 0.034, 0.019, 0.),
                            u + v(s * 0.016, -0.004, 0.),
                            dark,
                        );
                    }
                    maw(m, d, u - v(0., 0.021, 0.), 0.022);
                }
            }
            for s in [-1., 1.] {
                pod(m, d, v(0.212 * s, 0.483, 0.), v(0.133, 0.128, 0.142), metal);
                wisp(m, d, v(0.24 * s, 0.507, -0.062), 15, 0.253, c(BLOOD));
            }
        }

        19 => {
            // Gnarled wings fold along a wrist joint on the downstroke.
            for s in [-1., 1.] {
                let beat = t * 7.7 + s * 0.058;
                let tuck = 0.64 * d.strike + d.fall;
                let flap = 0.403 * (1. - tuck);
                let root = v(0.102 * s, 0.424, 0.103);
                let elbow = v(
                    (0.477 - 0.079 * tuck) * s,
                    0.691 + beat.sin() * flap * 0.5,
                    0.044,
                );
                let wrist = v(
                    (0.824 - 0.304 * tuck) * s,
                    0.726 + (beat - 0.54).sin() * flap - 0.19 * tuck,
                    0.152 + 0.33 * tuck,
                );
                sweep(m, &[(root, 0.095), (elbow, 0.064), (wrist, 0.046)], marrow);
                let n = if d.far { 8 } else { 17 };
                for i in 0..n {
                    let f = i as f32 / n as f32;
                    let a = root
                        .lerp(elbow, (2. * f).min(1.))
                        .lerp(wrist, (2. * f - 1.).max(0.));
                    let mid = a + v(0.184 * s, -0.148 + 0.16 * f, 0.161);
                    let tip = a + v(
                        s * (0.293 + 0.302 * f) * (1. - 0.54 * tuck),
                        -0.742 + 0.703 * f + (beat - 0.67 - 0.55 * f).sin() * flap * 0.65,
                        0.527 + 0.228 * tuck,
                    );
                    let w = v(0.052 * s, 0.078, -0.026);
                    m.quad(
                        a - w,
                        a + w,
                        mid + w,
                        mid - w,
                        if i % 2 == 0 { steel } else { dark },
                    );
                    m.tri(
                        mid - w,
                        mid + w,
                        tip,
                        c(if i % 2 == 0 { HAIR } else { 0x304159 }),
                    );
                    taper(m, a, tip, 0.012, 0., if i % 3 == 1 { lit } else { marrow });
                }
            }
        }
        20 if d.hound => nightmare::hackles(m, d),
        20 => {
            for s in [-1., 1.] {
                for i in 0..3 {
                    let f = i as f32 * 0.11;
                    let a = v(0.137 * s, 0.429 - f, 0.132);
                    let h = a + v(s * 0.238, 0.246 - f, 0.143);
                    let b = h + v(0.226 * s, -0.048, 0.034);
                    let tip = b + v(s * 0.092, -0.413 + f * 0.648, -0.119 - 0.225 * d.strike);
                    sweep(
                        m,
                        &[(a, 0.049), (h, 0.041), (b, 0.019), (tip, 0.)],
                        c(0x496647),
                    );
                    taper(m, b, tip, 0.013, 0., lit);
                }
                let wing = v(0.129 * s, 0.401, 0.081);
                let tip = v(s * (0.299 + 0.023 * pulse), 1.147, 0.446);
                m.tri(wing, v(0.347 * s, 0.564, 0.117), tip, c(0x2e503b));
                taper(m, wing, tip, 0.017, 0., lit);
            }
        }
        21 => {
            // Disembodied hands reach out from behind the shroud.
            for s in [-1., 1.] {
                for i in 0..4 {
                    let u = i as f32 * 0.21;
                    let a = v(s * 0.121, 0.48 - u * 0.51, 0.111);
                    let b = a + v(s * (0.245 + 0.069 * (t + u).sin()), 0.346 - u, 0.074);
                    let h = b + v(0.047 * s, 0.114 - u * 0.32, -0.129 - 0.233 * d.wind);
                    sweep(m, &[(a, 0.047), (b, 0.024), (h, 0.019)], c(HAIR));
                    m.push(h, rz(-s * (u + 0.284)) * rx(0.65 - u), 0.81);
                    claw(m, d, s, 0.49 + pulse * 0.3, false);
                    m.pop();
                    taper(m, h, h + v(0., -0.122, 0.), 0.012, 0., lit);
                }
            }
        }

        22 => {
            for s in [-1., 1.] {
                let a = v(0.361 * s, 0.512, 0.018);
                pod(m, d, a, v(0.262, 0.197, 0.213), steel);
                for i in -2..=2 {
                    let q = i as f32 * 0.437;
                    let z = a + v(s * 0.113, 0.135 * q.sin(), -0.139 * q.cos());
                    let tip = z + v(0.198 * s, 0.24 * q.sin(), -0.261 * q.cos());
                    taper(m, z, tip, 0.082, 0., marrow);
                    taper(m, z, z.lerp(tip, 0.27), 0.089, 0.067, metal);
                }
                for i in 0..4 {
                    let y = i as f32 * 0.055;
                    let v = v(s * 0.251, 0.477 - y, -0.161);
                    taper(m, v, v + Vec3::X * s * 0.134, 0.019, 0.008, lit);
                }
            }
        }
        23 => {
            pod(m, d, v(0., 0.146, 0.076), v(0.324, 0.329, 0.3181), c(GUM));
            for s in [-1., 1.] {
                for j in 0..if d.tiny { 4 } else { 11 } {
                    let theta = j as f32 * 2.4;
                    let center = v(
                        s * (0.317 + 0.134 * theta.sin()),
                        0.483 + 0.272 * theta.cos(),
                        0.093 + j as f32 * 0.012,
                    );
                    let r = 0.108 + 0.021 * (t * 4. + theta).sin();
                    pod(m, d, center, Vec3::splat(r), c(0x592842));
                    pod(
                        m,
                        d,
                        center - Vec3::Z * r * 0.67,
                        Vec3::splat(r * 0.62),
                        lit,
                    );
                    if j % 3 == 1 {
                        maw(m, d, center - Vec3::Z * r * 1.25, r * 0.64)
                    }
                }
                for i in 0..4 {
                    let f = i as f32 * 0.1;
                    let a = v(s * 0.177, 0.192, 0.091);
                    let h = v(s * (0.48 + f), 0.981 - f * 2., 0.194);
                    let tip = h + v(0.14 * s, -0.338 + 0.06 * pulse, -0.236);
                    sweep(m, &[(a, 0.081), (h, 0.029), (tip, 0.)], marrow);
                }
            }
        }
        24 => {
            let left = v(-0.738, 0.864, 0.141);
            let right = v(0.738, 0.864, 0.141);
            m.beam(left, right, 0.071, 0.061, metal);
            for s in [-1., 1.] {
                m.beam(
                    v(s * 0.198, 0.389, 0.072),
                    v(s * 0.335, 0.901, 0.143),
                    0.071,
                    0.073,
                    dark,
                );
                for j in 0..3 {
                    let f = j as f32 * 0.166;
                    let p = v(s * (0.367 + f), 0.84, 0.143);
                    let h = p + v(0.044 * pulse, -0.132 - f * 0.732, -0.047);
                    m.beam(p, h, 0.022, 0.017, metal);
                    bell(
                        m,
                        d,
                        h,
                        0.074 + 0.086 * f,
                        rz(0.36 * (t * 3. + s + f).sin()),
                    );
                }
            }
        }
        _ => {}
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stride_and_attack_loops_meet_for_every_biped() {
        let mut mesh = Mesh::default();
        for kind in 0..=24 {
            for bound in [false, true] {
                if bound && kind != 20 {
                    continue;
                }
                let mut sample = |stride, attack| {
                    mesh.clear(v(0., 1.68, -5.), Vec3::X, Vec3::Y);
                    draw(
                        &mut mesh,
                        &Pose {
                            kind,
                            bound,
                            stride,
                            attack,
                            speed: 1.,
                            span: 2.78,
                            id: 13,
                            time: 1.06,
                            distance: 6.,
                            travel: v(0.6, 0., -0.8),
                            ..Pose::default()
                        },
                    );
                    mesh.vertices
                        .iter()
                        .map(|vertex| Vec3::from_array(vertex.pos))
                        .collect::<Vec<_>>()
                };
                let rest = sample(0., 0.);
                for next in [sample(0., 1.), sample(TAU, 0.)] {
                    assert_eq!(rest.len(), next.len(), "kind {kind}, bound {bound}");
                    let delta = rest
                        .iter()
                        .zip(next)
                        .map(|(a, b)| a.distance(b))
                        .fold(0f32, f32::max);
                    assert!(
                        delta < 0.0005,
                        "kind {kind}, bound {bound} jumped {delta} m"
                    );
                }
            }
        }
    }

    #[test]
    fn collapse_keeps_feet_at_ground_level() {
        let mut m = Mesh::default();
        for kind in 0..=24 {
            for i in 0..=20 {
                let dead = i as f32 / 20.;
                let p = Pose {
                    kind,
                    id: 1,
                    time: 3.,
                    distance: 4.,
                    dead,
                    hurt: (1. - dead * 3.).max(0.),
                    ..Pose::default()
                };
                m.vertices.clear();
                draw(&mut m, &p);
                let low = m
                    .vertices
                    .iter()
                    .map(|v| v.pos[1])
                    .fold(f32::INFINITY, f32::min);
                // Harriers tuck both feet in flight and touch down at the
                // end of the collapse.
                if kind == 19 && dead < 1. {
                    assert!(
                        (0.0..0.55).contains(&low),
                        "Harrier lowest point at {dead}: {low}"
                    );
                    continue;
                }
                assert!(
                    low.abs() < 0.025,
                    "kind {kind} collapse {dead} height {low}"
                );
            }
        }
    }

    #[test]
    fn every_uniform_supports_parkour() {
        let mut mesh = Mesh::default();
        for kind in 0..25 {
            for district in 0..6 {
                for (climb, vy, distance) in [(1., 0., 6.), (0., 9., 25.), (0., -8., 55.)] {
                    mesh.clear(Vec3::ZERO, Vec3::X, Vec3::Y);
                    draw(
                        &mut mesh,
                        &Pose {
                            kind,
                            district,
                            climb,
                            vy,
                            distance,
                            time: 2.3,
                            id: district as u32,
                            speed: 1.,
                            ..Pose::default()
                        },
                    );
                    assert!(!mesh.vertices.is_empty());
                    assert!(
                        mesh.vertices
                            .iter()
                            .chain(mesh.trans.iter())
                            .all(|v| Vec3::from_array(v.pos).is_finite()
                                && Vec3::from_array(v.normal).is_finite())
                    );
                }
            }
        }
    }

    #[test]
    fn amber_pupils_track_chest_targets() {
        let mut mesh = Mesh::default();
        for kind in [2, 5, 8, 11, 12, 14, 15, 16, 17, 18, 22, 23, 24] {
            let (height, radius) = if matches!(kind,2|14..=18|22..=24) {
                (2.1, 0.36)
            } else {
                (1.26, 0.21)
            };
            for attack in [0., 0.6, 0.85] {
                for id in 0..8 {
                    mesh.clear(Vec3::ZERO, Vec3::X, Vec3::Y);
                    draw(
                        &mut mesh,
                        &Pose {
                            kind,
                            attack,
                            id,
                            speed: if attack == 0.6 { 0. } else { 1. },
                            stride: id as f32 * 0.8,
                            time: id as f32,
                            ..Pose::default()
                        },
                    );
                    let mut center = Vec3::ZERO;
                    let mut n = 0;
                    for v in &mesh.vertices {
                        if v.rgba == [255, 236, 163, 255] {
                            center += Vec3::from_array(v.pos);
                            n += 1;
                        }
                    }
                    assert!(n > 0);
                    center /= n as f32;
                    let error = center.x.hypot(center.y - height);
                    assert!(
                        error < radius,
                        "kind {kind} attack {attack} id {id}: {center:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn only_the_marked_mantis_becomes_a_hound() {
        let mut m = Mesh::default();
        for kind in 0..25 {
            for distance in [3., 12., 23., 42.] {
                let mut render = |bound| {
                    m.clear(v(0., 1.6, -distance), Vec3::X, Vec3::Y);
                    draw(
                        &mut m,
                        &Pose {
                            kind,
                            bound,
                            distance,
                            attack: 0.7,
                            time: 1.23,
                            ..Pose::default()
                        },
                    );
                    assert!(
                        m.vertices
                            .iter()
                            .all(|p| Vec3::from_array(p.pos).is_finite()
                                && Vec3::from_array(p.normal).is_finite())
                    );
                    m.vertices.len()
                };
                assert_eq!(render(true) != render(false), kind == 20);
            }
        }
    }

    #[test]
    fn distant_mesh_reduces_cost_during_attacks() {
        for kind in 0..=24 {
            for attack in [0., 0.67, 0.86, 1.] {
                let mut m = Mesh::default();
                let p = Pose {
                    kind,
                    id: 2,
                    attack,
                    speed: 1.,
                    stride: 1.4,
                    distance: 3.,
                    ..Pose::default()
                };
                draw(&mut m, &p);
                let near = m.vertices.len();
                draw(&mut m, &Pose { distance: 30., ..p });
                let far = m.vertices.len() - near;
                assert!(far > 0 && 2 * far < near);
                assert!(
                    m.vertices
                        .iter()
                        .all(|v| Vec3::from_array(v.pos).is_finite()
                            && Vec3::from_array(v.normal).is_finite())
                );
            }
        }
    }
}
