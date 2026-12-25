//! Keep familiar human landmarks in a face whose other parts no longer agree.
//! Everything here is in head space except the Hound's shoulder girdle.
use super::*;

const LIVER: u32 = 0x390e20;
const ENAMEL: u32 = 0xeddfb8;

pub(super) fn neck(
    d: &Detail,
    sight: Vec3,
    twist: f32,
    breath: f32,
    recoil: f32,
    fold: f32,
) -> Quat {
    // A pause at each end of the motion, then a quick catch-up. Successive
    // turns vary in length. The jaw has its own later recovery curve.
    let t = d.phase;
    let living = 1. - d.fall;
    let tic = |t: f32| ease(0.5 + 2.1 * (t * 1.86 + 0.77 * (t * 1.21).sin()).sin());
    let delayed = tic(t - 0.16);
    let roll = match d.kind {
        20 if d.hound => 0.08 + 0.76 * delayed,
        0 => 0.17 + 0.38 * delayed,
        3 | 13 | 15 | 21 => 0.13 + 0.73 * delayed,
        1 | 9 | 20 => 0.27 - 0.52 * delayed,
        6 | 11 | 18 | 23 => 0.39 - 0.33 * delayed,
        2 | 7 | 14 | 17 | 22 | 24 => 0.09,
        _ => 0.12 + 0.13 * delayed,
    };
    let focus = ease((0.25 - sight.z) * 1.6) * living;
    let turn = -sight.x * focus * if d.hound { 0.86 } else { 0.51 };
    let lift = sight.y * focus * 0.47;
    let recoil_roll = d.side * (roll * living * (1. - d.strike) + 0.42 * recoil + 0.036 * breath);
    ry(turn + 0.22 * twist + d.side * (tic(t) - delayed) * 0.17 * living)
        * rx(lift - 0.04 - 0.11 * d.wind + 0.51 * recoil + 0.09 * d.strike - 0.36 * fold)
        * rz(recoil_roll)
}

// Elliptical opening recessed behind a bevel. Offset the rear fan
// relative to the radius so the same construction works in mm and m.
pub(super) fn hollow(m: &mut Mesh, d: &Detail, at: Vec3, w: f32, h: f32, bevel: Mat, inside: Mat) {
    if d.tiny {
        let a = Vec3::X * w;
        let b = Vec3::Y * h;
        m.quad(at - a, at + b, at + a, at - b, inside);
        return;
    }
    let n = if d.far {
        6
    } else if d.near {
        16
    } else {
        10
    };
    let mut a = Vec3::X * w;
    let depth = Vec3::Z * h.min(w) * 0.11;
    let point = at + depth;
    for i in 1..=n {
        let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
        let b = v(x * w, y * h, 0.);
        let u = at + a * 0.79 - depth;
        let t = at + b * 0.79 - depth;
        m.quad(at + a, at + b, t, u, bevel);
        m.tri(u, t, point, inside);
        a = b;
    }
}

pub(super) fn seam(m: &mut Mesh, d: &Detail, a: Vec3, b: Vec3, r: f32, thread: Mat) {
    let normal = (b - a).cross(Vec3::Z).normalize_or_zero() * r;
    m.quad(a - normal, a + normal, b + normal, b - normal, c(GUM));
    if d.far {
        return;
    }
    for j in 0..6 {
        let p = a.lerp(b, (0.5 + j as f32) / 6.) - Vec3::Z * r;
        let off = normal * (2.1 + 0.5 * (j as f32 * 3.7).sin()) + (b - a) * 0.021;
        taper(m, p - off, p + off, r * 0.45, r * 0.43, thread);
        if d.near {
            m.tri(
                p - off - normal,
                p - off + Vec3::X * r,
                p - off + normal * 2.,
                c(BLOOD),
            );
        }
    }
}

// Broken porcelain and open sutures share a jagged split; branch at the
// widest point and let the dark backing show through the edge.
pub(super) fn split(m: &mut Mesh, a: Vec3, b: Vec3, w: f32) {
    let off = (b - a).cross(Vec3::Z).normalize_or_zero() * w;
    let knee = a.lerp(b, 0.37) + off * 2.2;
    let bend = a.lerp(b, 0.57) - off * 0.7;
    m.tri(a, knee - off, knee + off, c(BLACK));
    m.quad(
        knee - off,
        knee + off,
        bend + off * 0.4,
        bend - off * 0.4,
        c(LIVER),
    );
    m.tri(
        knee - off * 0.57,
        knee + off * 0.53,
        knee + off * 6. + (b - a) * 0.35,
        c(BLACK),
    );
    m.tri(bend - off * 0.4, bend + off * 0.4, b, c(BLACK));
}

// An arcade of distinct incisors, canines and broken stumps. Pin the upper
// row to the skull, articulate the lower row with the offset mandible.
fn teeth(m: &mut Mesh, d: &Detail, a: Vec3, b: Vec3, upper: bool, length: f32) {
    let count = if d.far { 3 } else { 5 };
    let sign = if upper { -1. } else { 1. };
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
        let w = (b - a) * (0.45 / count as f32);
        let canine = i == count - 2;
        let h = if canine {
            1.64
        } else if i == 1 && p.x * d.side < 0. {
            0.46
        } else {
            0.99 - i as f32 * 0.09
        };
        let tip = p + v(-p.x * 0.068, sign * h * length, -0.006);
        let mat = c(if i == count - 1 { MARROW } else { ENAMEL });
        if d.far || canine {
            m.tri(p - w, p + w, tip, mat);
        } else {
            m.quad(p - w, p + w, tip + w * 0.82, tip - w * 0.72, mat);
            if d.near {
                m.tri(p + w, tip + w * 0.82, tip + Vec3::Z * 0.009, c(MARROW));
            }
        }
    }
}

pub(super) fn hackles(m: &mut Mesh, d: &Detail) {
    // An inside-out rib cage. Each shoulder lifts separately, like a second
    // set of jaws. Three red notches carry through to the distant silhouette.
    for s in [-1., 1.] {
        for i in 0..5 {
            let f = i as f32 * 0.25;
            let lag = (d.phase * 4. - f * 2.6 + s * 0.4).sin() * (1. - d.fall);
            let a = v(s * 0.087, 0.52 - 0.31 * f, 0.073);
            let b = a + v(s * (0.184 + f * 0.146), 0.154 - 0.106 * f, 0.113);
            let coxa = b + v(s * 0.077, 0.303 - 0.385 * f + 0.052 * lag, 0.067);
            let tip = coxa + v(-s * 0.069, 0.159 - 0.196 * f, -0.16 - 0.14 * d.strike);
            taper(m, a, b, 0.084, 0.057, c(LIVER));
            taper(m, b, coxa, 0.055, 0.03, c(MARROW));
            taper(m, coxa, tip, 0.031, 0., c(ENAMEL));
            if i < 3 {
                taper(m, b, b.lerp(coxa, 0.39), 0.061, 0.052, flare(d));
            }
        }
    }
}

pub(super) fn hound(m: &mut Mesh, d: &Detail, slack: f32) {
    // A flensed muzzle held together by wire. The metal collar
    // stays tight against the neck as the loose end of the leash swings.
    let bite = slack * 0.092 + 0.019 * (d.phase * 7.7).sin() * (1. - d.fall);
    let nose = v(0., -0.064, -0.263);
    let chin = v(0.017 * d.side, -0.154 - bite, -0.246);
    loft(
        m,
        &[
            (-0.076, 0.092, 0.091, -0.014),
            (0.023, 0.122, 0.113, -0.003),
            (0.123, 0.088, 0.09, 0.003),
            (0.156, 0.044, 0.052, 0.006),
        ],
        Mat::flesh(0x733431),
    );
    for s in [-1., 1.] {
        let ear = v(s * 0.091, 0.085, 0.021);
        let tip = ear
            + if s == d.side {
                v(s * 0.094, 0.248, 0.11)
            } else {
                v(s * 0.125, 0.146, 0.08)
            };
        taper(m, ear, tip, 0.071, 0., c(HAIR));
        m.tri(
            ear + v(0., 0., -0.064),
            ear + v(s * 0.044, 0., -0.035),
            tip,
            c(RAW),
        );
        if !d.far {
            for k in 0..4 {
                let point = ear.lerp(tip, 0.16 * k as f32);
                m.tri(
                    point,
                    point + Vec3::Y * 0.059,
                    point + v(s * 0.062, -0.024, 0.017),
                    c(0x481723),
                );
            }
        }
        let hinge = v(s * 0.094, -0.029, -0.073);
        let end = nose + v(s * 0.063, -0.013, 0.026);
        let base = chin + v(s * 0.041, 0.008, 0.026);
        let brow = v(0., 0.061, -0.116);
        m.quad(brow, hinge, end, nose, c(0x9b7866));
        m.quad(hinge, end, base, hinge - Vec3::Y * 0.063, c(LIVER));
        m.quad(end, nose, chin, base, c(BLACK));
        taper(m, hinge, base, 0.029, 0.024, c(GUM));
        taper(m, base, chin, 0.021, 0.017, c(MARROW));
        let z = Vec3::Z * 0.006;
        teeth(m, d, nose - z, end - z, true, 0.032);
        teeth(m, d, chin - z, base - z, false, 0.023);
        if !d.far {
            teeth(m, d, end, hinge, true, 0.029);
        }
        let socket = v(s * 0.068, 0.031, -0.128);
        let ridge = v(0., 0.044, -0.141);
        m.tri(ear, socket, ridge, c(0xa69782));
        m.tri(socket, hinge, ridge, c(GUM));
        hollow(m, d, socket, 0.041, 0.025, c(LIVER), c(BLACK));
        let glint = socket + v(d.gaze.x * 0.011, d.gaze.y * 0.007, -0.007);
        hollow(
            m,
            d,
            glint,
            0.008,
            0.008,
            c(BLOOD),
            Mat::eye(0xff3d14, d.shine),
        );
        taper(m, ridge, ear - v(0., 0., 0.085), 0.017, 0.027, c(MARROW));
        if !d.far {
            for j in 0..5 {
                let f = j as f32;
                let a = ear + v(0., -0.023 * f, 0.);
                let b = a + v(s * (0.054 + f * 0.013), 0.112 - 0.057 * f, 0.124);
                taper(m, a, b, 0.024, 0., c(0x3d1a22));
                let wire = hinge.lerp(end, 0.16 + 0.142 * f);
                let top = ridge.lerp(nose, 0.16 + 0.142 * f);
                taper(m, wire, top - Vec3::Z * 0.016, 0.003, 0.002, c(STEEL));
            }
        }
        let collar = v(s * 0.116, -0.104, 0.);
        taper(m, ear, collar, 0.023, 0.018, c(OXIDE));
        taper(m, collar, v(0., -0.104, -0.133), 0.024, 0.022, flare(d));
        if s == d.side && !d.tiny {
            let loose = collar + v(s * 0.089, -0.218, 0.092);
            let tag = loose + v(0.058 * (d.phase * 4.).sin(), -0.125, 0.056);
            taper(m, collar, loose, 0.011, 0.009, c(STEEL));
            taper(m, loose, tag, 0.009, 0.008, c(STEEL));
            m.obox(tag, v(0.052, 0.063, 0.015), rz(0.46), iron(d));
        }
    }
    pod(
        m,
        d,
        nose + Vec3::Y * 0.019,
        v(0.037, 0.025, 0.021),
        c(BLACK),
    );
    split(m, v(0., 0.129, -0.094), nose - Vec3::Z * 0.006, 0.006);
}
