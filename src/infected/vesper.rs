//! Vesper. The forewings carry two screaming death masks. On the reverse,
//! the same veins run through a field of watching eyes. Dimensions in cm.
use super::*;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const JET: Mat = Mat::cloth(0x100c19);
const SILK: Mat = Mat::cloth(0xe3caaa);
const ASH: Mat = Mat::cloth(0x988078);
const SOOT: Mat = Mat::cloth(0x453749);
const DOWN: Mat = Mat::cloth(0x756267);
const LIP: Mat = Mat::flesh(0x85464b);
const CHITIN: Mat = Mat::metal(0x372738);

struct Motion {
    lod: usize,
    t: f32,
    charge: f32,
    fire: f32,
    life: f32,
    beat: f32,
    phase: f32,
    fold: f32,
}

// Each entry is an intersection of a wing vein with the outer fringe.
// The streamers share a hinge with the hindwing but trail its beat.
#[rustfmt::skip]
const UPPER:&[(f32,f32)]=&[
 (13.,152.),(30.,171.),(55.,197.),(78.,218.),(104.,236.),(132.,251.),
 (151.,257.),(168.,258.),(182.,255.),(193.,249.),(199.,242.),(200.,234.),
 (193.,226.),(189.,218.),(188.,208.),(189.,201.),(182.,194.),(178.,186.),
 (177.,177.),(178.,172.),(170.,165.),(166.,157.),(164.,147.),(157.,143.),
 (152.,136.),(149.,128.),(141.,125.),(134.,119.),(124.,117.),(116.,116.),
 (101.,118.),(81.,121.),(59.,128.),(30.,132.),(13.,133.)
];
#[rustfmt::skip]
const LOWER:&[(f32,f32)]=&[
 (17.,142.),(44.,135.),(78.,122.),(105.,109.),(125.,95.),(135.,81.),
 (131.,78.),(136.,68.),(134.,65.),(140.,53.),(137.,51.),(141.,44.),
 (130.,51.),(123.,54.),(116.,52.),(109.,57.),(99.,60.),(92.,55.),
 (89.,61.),(82.,62.),(70.,70.),(62.,76.),(53.,86.),(45.,96.),(32.,116.),(18.,128.)
];

fn membrane(m: &mut Mesh, d: &Motion, s: f32, upper: bool) {
    let contour = if upper { UPPER } else { LOWER };
    let point = |x, y| v(x * s, y, 0.);
    let center = if upper {
        point(99., 182.)
    } else {
        point(83., 87.)
    };
    let hinge = if upper {
        point(14., 143.)
    } else {
        point(18., 133.)
    };
    let stride = [1, 1, 2][d.lod];
    let tint = if d.lod == 0 {
        [
            Mat::cloth(0x756566),
            DOWN,
            Mat::cloth(0x8d7776),
            ASH,
            DOWN,
            Mat::cloth(0x948383),
        ]
    } else {
        [SOOT, DOWN, ASH, DOWN, SOOT, ASH]
    };
    for i in (0..contour.len()).step_by(stride) {
        let j = if i + stride >= contour.len() {
            0
        } else {
            i + stride
        };
        let a = point(contour[i].0, contour[i].1);
        let b = point(contour[j].0, contour[j].1);
        let edge = |u: Vec3, id| center.lerp(u, if id % 3 == 0 { 0.76 } else { 0.83 });
        let (p, q) = (edge(a, i), edge(b, j));
        m.tri(center, p, q, tint[i % 6]);
        let u = a.lerp(p, 0.23);
        let w = b.lerp(q, 0.23);
        m.quad(p, u, w, q, if i % 4 == 1 { DOWN } else { SOOT });
        m.quad(u, a, b, w, if i % 4 == 0 { ASH } else { SILK });
        if d.lod == 0 {
            // Scales along the scalloped margin and the frayed silk rim.
            for k in 0..5 {
                let f = k as f32 / 5.;
                let z = Z * 0.27;
                let r = p.lerp(q, f);
                let t = a.lerp(b, f);
                let height = 0.35 + 0.3 * (i as f32 + k as f32 * 4.).sin();
                m.tri(r - z, p.lerp(q, f + 0.14) - z, r.lerp(t, height) - z, ASH);
                m.tri(
                    t - z,
                    a.lerp(b, f + 0.12) - z,
                    t.lerp(r, -0.18 * height) - z,
                    DOWN,
                );
            }
        }
        if i % 3 == 0 && i > 0 && i + 3 < contour.len() && d.lod < 2 {
            let bent = hinge.lerp(a, 0.52) + Y * if upper { 7. } else { -3. };
            for side in [-1., 1.] {
                if d.lod == 0 && side < 0. {
                    continue;
                }
                let z = Z * side * 0.5;
                m.quad(
                    hinge + z,
                    hinge + Y * 1.7 + z,
                    bent + Y * 0.72 + z,
                    bent + z,
                    JET,
                );
                m.tri(bent + z, bent + Y * 0.72 + z, a + z, JET);
            }
        }
    }
    if !upper {
        let tip =
            point(168., 3.) + Z * ((d.phase - 1.31 + 0.12 * s).sin() * d.life * 14. + d.fire * 11.);
        let notch = point(135., 51.);
        m.tri(point(123., 54.), tip, notch, SILK);
        m.tri(point(141., 44.), tip, notch, ASH);
        taper(m, notch, tip, 1.65, 0., SOOT);
    }
}

// Two taut strands flank each vein. The forks angle out towards the scallops
// and become progressively finer over the cheek and throat.
fn tracery(m: &mut Mesh, s: f32, upper: bool) {
    let contour = if upper { UPPER } else { LOWER };
    let hinge = if upper {
        v(14. * s, 145., -0.8)
    } else {
        v(20. * s, 132., -0.86)
    };
    let indices: &[usize] = if upper {
        &[5, 9, 12, 15, 18, 22, 26, 29]
    } else {
        &[3, 6, 9, 14, 17, 21]
    };
    for (j, &index) in indices.iter().enumerate() {
        let point = |i: usize| v(s * contour[i].0, contour[i].1, -0.86);
        let end = point(index);
        let control = hinge.lerp(end, 0.57) + Y * if upper { 9. - j as f32 * 2. } else { -4. };
        let path = |t: f32| hinge.lerp(control, t).lerp(control.lerp(end, t), t);
        let mut last = path(0.);
        for i in 1..=18 {
            let t = i as f32 / 18.;
            let next = path(t);
            let offset = (next - last).cross(Z).normalize_or_zero();
            let w = 0.73 - 0.55 * t;
            let edge = offset * w;
            m.quad(last - edge, next - edge, next + edge, last + edge, SOOT);
            m.quad(
                last + edge,
                next + edge,
                next + edge * 1.55,
                last + edge * 1.55,
                ASH,
            );
            if i % 3 == 0 && i < 17 {
                let branch = path(t + 0.1) + offset * if i % 2 == 0 { 4. } else { -5. };
                m.tri(last, last + edge, branch, DOWN);
                m.tri(
                    branch,
                    branch + edge * 0.52,
                    path(t + 0.18) + offset * 7.,
                    DOWN,
                );
            }
            last = next;
        }
    }
}

fn iris_detail(m: &mut Mesh, cloudy: bool, center: Vec3, h: f32, light: f32) {
    let core = if cloudy { 0.14 } else { 0.51 };
    let strength = if cloudy { 0.54 } else { 0.84 };
    let edge = if cloudy { 0x6a7983 } else { 0x462828 };
    let gold = if cloudy { 0xdbeaf2 } else { 0xffc366 };
    let circle = |f: f32| v(f.cos(), f.sin(), 0.) * h * 0.89;
    for j in 0..36 {
        let t = j as f32 * TAU / 36.;
        let a = circle(t);
        let b = circle(t + TAU / 36.);
        let rim = center - Z * 0.011;
        m.quad(
            rim + a,
            rim + b,
            rim + b * 0.88,
            rim + a * 0.88,
            Mat::eye(edge, light * strength),
        );
        let r = 0.58 + 0.3 * (j as f32 * 4.3).cos().abs();
        let root = center - Z * 0.026;
        let fiber = Mat::eye(if j % 3 == 0 { edge } else { gold }, light * strength);
        m.tri(root + a * core, root + b * core, root + a * r, fiber);
        if j % 3 == 0 {
            let sclera = |x: Vec3| v(x.x, h * x.y * (1. - 0.34 * x.x.abs()), -0.068);
            let x = sclera(a / (h * 0.89));
            let y = sclera(b / (h * 0.89));
            m.tri(
                x,
                x.lerp(y, 0.42),
                x.lerp(center, 0.31) - Z * 0.006,
                Mat::eye(0x814f53, light * 0.61),
            );
        }
    }
    let spark = Mat::eye(0xfffdf1, 2.54 * light);
    let q = center + v(-0.11, h * 0.4, -0.039);
    m.ball(q, v(0.053, 0.047, 0.019), 7, 3, spark);
    let p = center + v(0.17, -0.034, -0.04);
    m.tri(p - X * 0.026, p + X * 0.026, p + Y * 0.049, spark);
}

// Almond lids, with a raised tear duct, a movable iris and two pin lights.
fn eye(m: &mut Mesh, d: &Motion, at: Vec3, tilt: f32, size: f32, cloudy: bool) {
    m.push(at, rz(tilt), size);
    let blink = if cloudy {
        0.
    } else {
        ease(1. - ((d.t + size * 0.041).rem_euclid(4.1) - 0.12).abs() * 9.)
    };
    let h = (0.43 + 0.11 * d.charge) * (1. - 0.85 * blink * (1. - d.charge) * d.life);
    let detailed = d.lod == 0 && (cloudy || size >= 20.);
    let n = if detailed { 32 } else { [18, 12, 8][d.lod] };
    let light = d.life * (0.44 + d.charge * 1.8 + d.fire);
    let white = if cloudy {
        Mat::eye(0xdef5fc, light)
    } else {
        Mat::skin(0xb08878)
    };
    let iris = if cloudy {
        Mat::eye(0x9aadb8, light)
    } else {
        Mat::eye(0xd27c39, 0.57 * light)
    };
    let center = v(
        0.09 * (d.t * 1.71 + size).sin() * d.life * (1. - d.charge),
        0.045,
        -0.104,
    );
    let circle = |i| {
        let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
        v(x, y, 0.)
    };
    let rim = |a: Vec3| {
        v(
            a.x,
            h * a.y * (1. - 0.34 * if detailed { a.x * a.x } else { a.x.abs() }),
            -0.064,
        )
    };
    let rad = |a: Vec3| v(a.x, a.y, 0.) * h * 0.89;
    let mut a = circle(0);
    for i in 1..=n {
        let b = circle(i);
        let (u, w) = (rim(a), rim(b));
        let lid = |v: Vec3| v * 1.14 + Y * v.y * 0.64 + Z * 0.087;
        if !detailed {
            m.quad(u, w, lid(w), lid(u), if i <= n / 2 { JET } else { SOOT });
        }
        m.tri(u, w, center, white);
        let pupil = center - Z * 0.021;
        let (r, t) = (rad(a), rad(b));
        let core = if cloudy { 0.14 } else { 0.51 };
        m.quad(
            center + r,
            center + t,
            pupil + t * core,
            pupil + r * core,
            if !cloudy && i % 4 == 1 && !detailed {
                LIP
            } else {
                iris
            },
        );
        m.tri(pupil, pupil + r * core, pupil + t * core, JET);
        if detailed {
            let top = i <= n / 2;
            let curve = |p: Vec3| p * 1.065 + Y * p.y * if top { 0.39 } else { 0.18 } - Z * 0.017;
            let lower = |p: Vec3| p * 1.16 + Y * p.y * if top { 0.88 } else { 0.41 } + Z * 0.039;
            m.quad(
                u - Z * 0.004,
                w - Z * 0.004,
                curve(w),
                curve(u),
                if top { JET } else { Mat::cloth(0x623f48) },
            );
            m.quad(
                curve(u),
                curve(w),
                lower(w),
                lower(u),
                if top { SOOT } else { Mat::cloth(0xb49481) },
            );
            if top {
                let curl = u.lerp(w, 0.41);
                let tip = curl + v(0.21 * curl.x, 0.26 + 0.13 * (i as f32 * 2.).cos(), -0.035);
                m.tri(u - Z * 0.04, curl - Z * 0.04, tip, JET);
            } else {
                m.tri(u - Z * 0.02, w - Z * 0.02, u * 1.09 - Z * 0.03, SILK);
            }
        } else if d.lod == 0 {
            m.quad(
                lid(u),
                lid(w),
                lid(w) * 1.2 - Z * 0.02,
                lid(u) * 1.2 - Z * 0.02,
                if i <= n / 2 { DOWN } else { SILK },
            );
        }
        a = b;
    }
    if detailed {
        iris_detail(m, cloudy, center, h, light);
        m.pop();
        return;
    }
    let white = Mat::eye(0xfff9e8, 2.4 * light);
    let glint = center + v(-0.09, h * 0.29, -0.036);
    m.tri(glint - X * 0.074, glint + X * 0.074, glint + Y * 0.1, white);
    if d.lod == 0 {
        let dot = glint + v(0.16, -0.08, 0.);
        m.tri(dot - X * 0.038, dot + X * 0.038, dot + Y * 0.056, white);
    }
    m.pop();
}

// The inner cheek, glabella and alae are raised straight out of the wing.
// A compact profile lets the folds merge without introducing hard edges.
fn bump(x: f32, y: f32) -> f32 {
    (1. - x * x - y * y).max(0.).powi(2)
}

fn relief(x: f32, y: f32) -> f32 {
    let a = x.abs();
    3.1 + 6.7 * bump(x / 9.5, (y - 12.) / 25.)
        + 7.9 * bump(x / 7.7, (y - 3.) / 8.6)
        + 5.2 * bump((a - 7.) / 6.4, (y - 0.8) / 6.6)
        + 2.2 * bump((a - 21.) / 22., (y - 30. + (a - 15.) * 0.32) / 9.)
        + 2.1 * bump((a - 28.) / 15., (y - 2.) / 17.)
        - 1.5 * bump((a - 22.) / 19., (y - 19.) / 11.)
        + 1.1 * bump((a - 3.) / 3., (y + 6.) / 6.)
        - 1.1 * bump((a - 12. + y * 0.44) / 3., (y + 11.) / 15.)
}

// A point on the pleated membrane. The shading normal follows the sculpt,
// while the pigment goes from chalk to soot at the edge of the face.
#[derive(Clone, Copy, Default)]
struct Scale {
    at: Vec3,
    normal: Vec3,
    rgba: [u8; 4],
}
fn face_surface(m: &mut Mesh, s: f32) {
    const N: usize = 60;
    const K: usize = 20;
    let shape = |m: &Mesh, x: f32, y: f32, r: f32, streak: f32| {
        let fade = ease((r - 0.61) / 0.39);
        let z = relief(x, y);
        let normal = m.normal(v(
            relief(x - 0.5, y) - relief(x + 0.5, y),
            relief(x, y - 0.5) - relief(x, y + 0.5),
            -1.,
        ));
        let a = x.abs();
        let socket = bump((a - 22.) / 25., (y - 19. + (a - 22.) * 0.24) / 18.);
        let lip = bump((a - 16.) / 9., (y + 24.) / 21.);
        let grime = 0.69 * socket + 0.24 * lip + 0.33 * bump((a - 26.) / 5., (y + 12.) / 24.);
        let pale = (1. - grime) * (1. - fade * (0.51 + streak * 0.12));
        let light = (z - 3.) * 2.6;
        let shade = |t: f32| (t * pale + light) as u8;
        Scale {
            at: v(x, y, -0.28 - (z - 0.28) * (1. - fade)),
            normal,
            rgba: [shade(229.), shade(208.), shade(191.), 255],
        }
    };
    let mut strip = [Scale::default(); K + 1];
    let tilt = rz(-0.18 * s);
    for j in 0..=N {
        let a = TAU * (j % N) as f32 / N as f32;
        let (y, x) = a.sin_cos();
        let extent = v((55. + 9. * y) * x, 59. * y, 0.);
        let rotated = tilt * extent;
        let p = extent * (59. / (rotated.y - 0.82 * rotated.x * s).max(59.));
        let streak = (a * 19.).sin();
        let mut prev = strip[0];
        let mut inner = Scale::default();
        for (k, slot) in strip.iter_mut().enumerate() {
            let r = k as f32 / K as f32;
            let q = p * r;
            let next = shape(m, q.x, q.y, r, streak);
            if j != 0 && k != 0 {
                let first = m.vertices.len();
                let order = if k == 1 {
                    m.tri(inner.at, next.at, slot.at, SILK);
                    [inner, next, *slot, prev, inner, inner]
                } else {
                    m.quad(inner.at, next.at, slot.at, prev.at, SILK);
                    [inner, next, *slot, inner, *slot, prev]
                };
                for (vertex, p) in m.vertices[first..].iter_mut().zip(order) {
                    vertex.rgba = p.rgba;
                    vertex.normal = p.normal.to_array();
                    vertex.data[2] = 0.5 + p.at.x / 130.;
                    vertex.data[3] = 0.5 + p.at.y / 130.;
                }
            }
            prev = *slot;
            *slot = next;
            inner = next;
        }
    }
}

// Curved ink strokes cling to the face, thinning at the end of each run.
fn stroke(m: &mut Mesh, points: [Vec3; 3], width: f32, raise: f32, tint: Mat) {
    let [p, q, r] = points;
    let mut left = Vec3::ZERO;
    let mut right = Vec3::ZERO;
    for i in 0..=12 {
        let t = i as f32 / 12.;
        let a = p.lerp(q, t);
        let b = q.lerp(r, t);
        let mut at = a.lerp(b, t);
        if raise > 1. {
            at.x += 0.28 * (i as f32 * 1.8 + p.x).sin();
        }
        at.z -= relief(at.x, at.y) + raise;
        let w = (b - a).cross(Z).normalize_or_zero()
            * width
            * (1. - 0.94 * t)
            * (1. + 0.21 * (i as f32 * 2.4).sin());
        if i > 0 {
            m.quad(left, right, at + w, at - w, tint);
        }
        left = at - w;
        right = at + w;
    }
}

fn face_marks(m: &mut Mesh, d: &Motion, s: f32) {
    let at = |x, y| v(s * x, y, 0.);
    let bruise = Mat::cloth(0x73585a);
    let half = Mat::cloth(0xa79485);
    let glint = Mat::eye(0xfff5d9, 0.3 * d.life);
    for k in 0..4 {
        let f = k as f32;
        let a = at(7. + 2.7 * f, 24. + f);
        stroke(
            m,
            [a, at(3. + 2.6 * f, 28. + f), at(5. + 3.3 * f, 40. + f)],
            0.54,
            0.56,
            bruise,
        );
        stroke(
            m,
            [
                at(29. + f, 17. - f),
                at(37. + 1.9 * f, 18. - f),
                at(43. + 2.4 * f, 17. - 3. * f),
            ],
            0.53,
            0.54,
            SOOT,
        );
        stroke(
            m,
            [
                at(10. + f, -1.),
                at(19. + f, -9.),
                at(26. + 1.3 * f, -36. + 3. * f),
            ],
            0.31,
            0.69,
            if k % 2 == 1 { half } else { bruise },
        );
    }
    stroke(
        m,
        [at(13., -1.), at(24., -13.), at(23., -28.)],
        0.61,
        0.65,
        bruise,
    );
    stroke(
        m,
        [at(13.7, -1.), at(25., -13.), at(24., -28.)],
        0.68,
        0.67,
        SILK,
    );
    stroke(
        m,
        [at(6., 0.), at(6., -4.), at(3., -8.)],
        0.66,
        0.75,
        bruise,
    );
    // The center track stays wet, the two older stains branch and dry out.
    for j in 0..3 {
        let x = [23.7, 25.2, 30.3][j];
        let y = [-24., -35., -14.][j];
        let top = at(x, 13.8);
        let hinge = at(x + [2.4, 5.7, -1.1][j], 3.);
        let low = at(x + [-0.6, 3.2, 5.4][j], y);
        let bend = at(x + 4.3, 0.62 * y);
        stroke(m, [top, hinge, low], [1.6, 2.3, 1.36][j], 1.06, SOOT);
        stroke(m, [top, hinge - X * s * 0.57, low], 0.92, 1.25, JET);
        stroke(m, [hinge, bend, low], 0.63, 1.1, bruise);
        stroke(m, [top + X * s * 0.42, hinge, low], 0.24, 1.38, glint);
        if j == 1 {
            let bead = at(28., -12. - 4. * (d.t * 1.7).sin() * d.life);
            let pt = bead - Z * (relief(bead.x, bead.y) + 1.37);
            m.ball(pt, v(0.76, 1.85, 0.68), 7, 4, Mat::metal(0x351a21));
            m.tri(
                pt + Y * 1.1 - Z * 0.8,
                pt - X * 0.44 - Z * 0.8,
                pt + X * 0.28 - Z * 0.8,
                glint,
            );
        }
    }
    // Small bifurcations bind the bruise to the membrane.
    for j in 0..4 {
        let y = -24. + 11. * j as f32;
        let a = at(29. + (j % 3) as f32, y);
        let b = at(42., y + 4.);
        stroke(m, [a, b, at(51., y + 3.)], 0.51, 0.44, bruise);
        stroke(
            m,
            [a.lerp(b, 0.35), at(42., y + 6.), at(44., y + 11.)],
            0.27,
            0.37,
            half,
        );
    }
    let nostril = v(6.3 * s, -0.69, -8.13);
    m.oval(nostril, v(3.05, 1.86, 1.26), rz(-0.69 * s), 12, 5, JET);
    stroke(m, [at(10., 0.), at(10., 5.), at(7., 5.2)], 0.59, 0.75, half);
    stroke(
        m,
        [at(1., 5.1), at(3., 5.6), at(5., 4.9)],
        0.48,
        0.59,
        glint,
    );
    stroke(m, [at(2., 11.), at(3., 15.), at(4., 24.)], 0.53, 0.76, SILK);
}

fn lips(m: &mut Mesh, d: &Motion) {
    let open = 0.87 + 0.12 * d.charge + 0.13 * d.fire + 0.035 * (d.t * 5.).sin() * d.life;
    m.push(v(0., -12. - 18. * open, -3.93), Quat::IDENTITY, 1.);
    let rim = |i: usize| {
        let (y, x) = (TAU * i as f32 / 48.).sin_cos();
        let dip = 1.26 * bump(x / 0.22, (y - 1.) / 0.17);
        let p = v((17.1 - 3.3 * y) * x, 21.8 * open * y - dip, -1.);
        let ray = v(x, y, 0.);
        [
            p + ray * 5.1 + Z * 1.4,
            p + ray * 2.5 - Z * 1.6,
            p - Z * 1.2,
            p - ray * 1.4 + Z * 0.65,
        ]
    };
    let mut a = rim(0);
    for i in 1..=48 {
        let b = rim(i);
        let top = i <= 24;
        m.tri(a[3], b[3], Vec3::ZERO, JET);
        for (k, tint) in [
            Mat::cloth(0xb68b7d),
            if top {
                Mat::cloth(0x603f49)
            } else {
                Mat::cloth(0x94585b)
            },
            Mat::cloth(0x361a2a),
        ]
        .into_iter()
        .enumerate()
        {
            let first = m.vertices.len();
            m.quad(a[k], b[k], b[k + 1], a[k + 1], tint);
            let radial = |pt: Vec3| v(pt.x, pt.y, 0.).normalize_or_zero();
            let ns = |pt: Vec3, u: usize| m.normal(radial(pt) * [1., 0.36, -0.31, -1.][u] - Z);
            let norms = [
                ns(a[k], k),
                ns(b[k], k),
                ns(b[k + 1], k + 1),
                ns(a[k + 1], k + 1),
            ];
            for (vert, j) in m.vertices[first..].iter_mut().zip([0, 1, 2, 0, 2, 3]) {
                vert.normal = norms[j].to_array();
            }
        }
        if !top && i % 2 == 0 {
            m.tri(
                a[1] - Z * 0.12,
                a[1].lerp(a[2], 0.42) - Z * 0.18,
                a[1].lerp(b[1], 0.42) - Z * 0.18,
                Mat::cloth(0xc18c81),
            );
        }
        a = b;
    }
    for i in 0..8 {
        let x = i as f32 - 3.5;
        let tooth = v(3.09 * x, open * (18.7 - 0.48 * x * x), -1.24);
        m.oval(
            tooth,
            v(1.55, 2.34, 0.69),
            rz(-0.081 * x),
            7,
            4,
            if i == 1 || i == 6 {
                ASH
            } else {
                Mat::skin(0xcbb394)
            },
        );
    }
    for s in [-1., 1.] {
        m.oval(
            v(s * 4., -11. * open, -0.28),
            v(7.2, 4.81, 1.26),
            rz(-0.22 * s),
            12,
            5,
            Mat::flesh(0x73323e),
        );
    }
    let tip = v(0., -8. * open, -1.66);
    m.tri(
        tip - X * 6.,
        tip - X * 1.8,
        tip - X * 4.5 + Y * 0.8,
        Mat::skin(0xe0a794),
    );
    m.pop();
}

fn portrait(m: &mut Mesh, d: &Motion, s: f32) {
    face_surface(m, s);
    lips(m, d);
    for b in [-1., 1.] {
        face_marks(m, d, b);
        eye(m, d, v(b * 22., 19., -5.36), -b * 0.24, 14., true);
    }
}

fn scream(m: &mut Mesh, d: &Motion, s: f32) {
    m.push(v(110. * s, 181., 0.), rz(-0.18 * s), 1.);
    if d.lod == 0 {
        portrait(m, d, s);
        m.pop();
        return;
    }
    // Concentric panels give the face a shallow relief in side view.
    let n = if d.lod == 1 { 18 } else { 12 };
    let ring = |i| {
        let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
        let p = v((49. + 7. * y) * x, 53. * y, 0.);
        // Taper the inside brow where the leading edge runs down to the hinge.
        let offset = rz(-0.18 * s) * p;
        let rise = offset.y - 0.82 * offset.x * s;
        p * (51. / rise.max(51.))
    };
    let mut a = ring(0);
    for i in 1..=n {
        let b = ring(i);
        let (u, w) = (a * 0.68 - Z * 3., b * 0.68 - Z * 3.);
        m.tri(u, w, -Z * 3., SILK);
        m.quad(
            u,
            w,
            b - Z,
            a - Z,
            if i % 5 == 0 {
                ASH
            } else {
                Mat::cloth(0xcbb29e)
            },
        );
        let ridge = |pt: Vec3| pt * 1.13 - Z * 0.33;
        m.quad(
            a - Z,
            b - Z,
            ridge(b),
            ridge(a),
            if i % 3 == 2 { DOWN } else { ASH },
        );

        a = b;
    }
    let open = 0.81 + 0.16 * d.charge + 0.18 * d.fire + 0.035 * (d.t * 5.).sin() * d.life;
    let mouth = |i| {
        let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
        v((19. - 2.2 * y) * x, 22. * open * y, 0.)
    };
    m.push(v(0., -13. - 18. * open, -3.4), Quat::IDENTITY, 1.);
    let mut a = mouth(0);
    for i in 1..=n {
        let b = mouth(i);
        let (u, w) = (a - Z * 2., b - Z * 2.);
        m.tri(u, w, Vec3::ZERO, JET);
        m.quad(u, w, b * 1.15, a * 1.15, if i < n / 2 { SOOT } else { LIP });
        if d.lod != 2 && i > n / 8 && i <= 3 * n / 8 {
            m.quad(
                u,
                w,
                w * 0.94 - Y * 3.9,
                u * 0.94 - Y * 3.4,
                if i % 2 == 0 { SILK } else { ASH },
            );
        }
        a = b;
    }
    if d.lod < 2 {
        m.ball(v(0., -10. * open, -1.1), v(11., 4.9, 1.4), 10, 4, LIP);
    }
    m.pop();
    for b in [-1., 1.] {
        let inner = v(6. * b, 33., -4.);
        let outer = v(41. * b, 16., -3.7);
        let arch = v(17. * b, 32., -5.);
        let cheek = v(32. * b, -6., -3.6);
        m.tri(inner, arch, outer, DOWN);
        m.tri(arch, outer, cheek, ASH);
        m.tri(inner, cheek, v(7. * b, 12., -4.), DOWN);
        m.tri(outer, cheek, v(42. * b, -19., -2.), DOWN);
        eye(m, d, v(22. * b, 19., -5.), -0.23 * b, 14., true);
        for j in 0..if d.lod == 2 { 1 } else { 3 } {
            let at = v((24. + j as f32 * 3.) * b, 15., -5.7);
            let run = at + v(1.4 * b, -12., 0.5);
            let end = v((29. + j as f32 * 3.) * b, -34. + j as f32 * 9., -3.8);
            m.quad(at, at + X * 2., run + X * 1.3, run, SOOT);
            m.tri(run, run + X * 1.3, end, JET);
        }
        let nose = v(0., 5., -11.);
        let ala = v(11. * b, 0., -4.7);
        let base = v(0., -3., -7.);
        m.tri(nose, ala, v(0., 30., -4.), if b < 0. { ASH } else { SILK });
        m.tri(nose, ala, base, DOWN);
        m.oval(
            v(6. * b, -0.3, -8.8),
            v(3.25, 2.1, 1.1),
            rz(-0.7 * b),
            6,
            3,
            JET,
        );
        if d.lod < 2 {
            m.tri(
                v(11. * b, 2., -4.),
                v(18. * b, -13., -4.),
                v(25. * b, -34., -4.),
                DOWN,
            );
            for k in 0..3 {
                let wrinkle = v((3. + k as f32 * 3.) * b, 29., -4.);
                m.tri(
                    wrinkle,
                    wrinkle + X * 1.3,
                    wrinkle + v(3. * b, 11., 1.),
                    ASH,
                );
            }
        }
    }
    m.pop();
}

fn wing(m: &mut Mesh, d: &Motion, s: f32, upper: bool) {
    let pivot = v(14. * s, 139., 7.);
    let phase = d.phase - if upper { 0. } else { 0.62 } + 0.063 * s;
    let beat = phase.sin() * d.life;
    let feather = phase.cos() * d.life * (1. - d.charge);
    let fold = if upper { d.fold } else { 1. - d.life };
    let twist =
        0.04 + beat * (0.175 - 0.12 * d.charge) + 0.27 * d.charge - 0.35 * d.fire + 0.41 * fold;
    m.push(
        pivot,
        ry(-twist * s)
            * rz(s * (0.031 * beat + 0.04 * d.charge - 0.115 * fold))
            * rx(0.048 * feather),
        1.,
    );
    m.push(
        -pivot + Z * if upper { 6. } else { 10. },
        Quat::IDENTITY,
        1.,
    );
    membrane(m, d, s, upper);
    if d.lod == 0 {
        tracery(m, s, upper);
    }
    if upper {
        scream(m, d, s);
    } else {
        eye(m, d, v(92. * s, 86., -1.), -0.25 * s, 24., false);
    }
    m.push(Vec3::ZERO, ry(TAU * 0.5), 1.);
    if upper {
        eye(m, d, v(-110. * s, 186., -0.62), -0.12 * s, 36., false);
        if d.lod < 2 {
            for (x, y, r) in [
                (130., 148., 17.),
                (127., 234., 12.),
                (51., 161., 10.),
                (162., 216., 8.),
            ] {
                eye(m, d, v(-x * s, y, -1.), 0.17 * s, r, false);
            }
        }
    } else {
        eye(m, d, v(-92. * s, 86., -1.), 0.25 * s, 24., false);
        if d.lod < 2 {
            eye(m, d, v(-57. * s, 112., -1.), 0.5 * s, 11., false);
        }
    }
    m.pop();
    m.pop();
    m.pop();
}

fn head(m: &mut Mesh, d: &Motion) {
    let flash = d.charge + d.fire;
    let n = [12, 8, 6][d.lod];
    m.ball(Vec3::ZERO, v(16., 18., 14.), n, n / 2, DOWN);
    for s in [-1., 1.] {
        // Comb antennae, bending back as the tongue uncoils.
        let antenna = |f: f32| {
            v(
                s * (4. + 49. * f + 6. * f * f),
                14. + 151. * f - 71. * f * f,
                17. * f * d.charge
                    + 6. * f * (d.t * 3. + s - f).sin() * d.life
                    + f * f * (7. * (d.phase - 1.46 * f).sin() * d.life - 21. * d.fire),
            )
        };
        let mut a = antenna(0.);
        for j in 1..=n {
            let f = j as f32 / n as f32;
            let b = antenna(f);
            taper(m, a, b, 1.34 - f, 1.28 - f, ASH);
            if d.lod < 2 {
                for side in [-1., 1.] {
                    let fringe = v(s * (7. - 3. * f) * side + 1., -4. * side + f * 5., -0.5)
                        * ((1. - f) * 1.8).min(1.);
                    m.tri(a, a.lerp(b, 0.46), b + fringe, SILK);
                    m.tri(a.lerp(b, 0.5), b, b + fringe + Y * 1.8, ASH);
                }
            }
            a = b;
        }
        let at = v(s * 11.7, 4., -9.);
        m.ball(at, v(7.9, 9.4, 7.3), n, n / 2, JET);
        if d.lod < 2 {
            for i in 0..22 {
                let u = i as f32 * 2.4;
                let r = (i as f32 / 23.).sqrt();
                let pt = at
                    + v(
                        r * u.cos() * 7.9,
                        r * u.sin() * 9.4,
                        -7.3 * (1. - r * r).sqrt(),
                    );
                m.tri(
                    pt - X * 0.66,
                    pt + X * 0.66,
                    pt + Y * 1.18,
                    Mat::metal(0x725769),
                );
            }
        }
        m.ball(
            at + v(-1.4, 2.4, -6.6),
            Vec3::splat(1.73 + flash),
            5,
            3,
            Mat::eye(0xffead3, d.life + 2. * flash),
        );
        let elbow = v(s * 16., -54., -1.);
        let knuckle = v(s * (2. + 10. * d.charge), -29., -12.);
        taper(m, v(10. * s, -20., 10.), elbow, 3.4, 2.8, CHITIN);
        taper(m, elbow, knuckle, 3.1, 1.4, CHITIN);
        taper(m, knuckle, knuckle + v(2. * s, -10., -4.), 1.5, 0., SILK);
    }
    let mouth = v(0., -10., -12.);
    m.ball(mouth, v(10., 10. + flash * 3., 5.), n, 5, LIP);
    m.ball(mouth - Z * 2., v(8., 8. + flash * 3., 5.), n, 4, JET);
    if d.lod < 2 {
        for i in -3i32..=3 {
            let tooth = mouth + v(i as f32 * 1.85, 6.7 - i.abs() as f32 * 0.68, -5.);
            taper(m, tooth, tooth - Y * 2.4, 0.98, 0.26, SILK);
        }
    }
    let emitter = mouth - Z * 7.;
    let hot = Mat::eye(0xff6238, 3.2 * flash);
    m.ball(emitter, Vec3::splat(2.4 + 4.7 * flash), n, 4, hot);
    if flash > 0.05 {
        m.glow(emitter - Z * 7., 27. * flash, 0xff543d, flash * 1.42);
        m.light(emitter - Z * 13., 0xff4020, flash * 2., 1.05 * 100.);
    }
    let mut a = emitter;
    let steps = [26, 16, 9][d.lod];
    for i in 1..=steps {
        let f = i as f32 / steps as f32;
        let u = f * 8.7;
        let radius = 9.6 - 7. * f;
        let b = emitter
            + v(
                6. * f + radius * u.sin() * 0.42,
                -14. - radius * u.sin(),
                -13. + radius * u.cos() - 4. * f,
            );
        // Uncoil from the root; the tip is last to straighten.
        let draw = 0.52 * d.charge + d.fire;
        let b = b.lerp(
            emitter - Z * 43. * f,
            draw + (0.71 - 1.42 * f) * draw * (1. - draw),
        );
        // The straightened tube points down -Z. A generic orthogonal
        // axis can flip 90 degrees there as the coil starts to relax.
        let axis = (b - a).normalize_or(-Z);
        let cross = axis.cross(X).normalize_or(Y);
        let normal = axis.cross(cross);
        let rim = [cross, normal, -cross, -normal];
        let r = 1.84 - 0.96 * f;
        for k in 0..4 {
            let (u, w) = (rim[k], rim[(k + 1) % 4]);
            m.quad(
                a + u * r,
                a + w * r,
                b + w * (r - 0.11),
                b + u * (r - 0.11),
                if flash > 0.5 { hot } else { LIP },
            );
        }
        a = b;
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let t = p.time + (p.id % 137) as f32 * 2.39996;
    let fall = ease(p.dead);
    let life = 1. - fall;
    let charge = ease(attack / 0.63) * (1. - ease((attack - 0.65) / 0.07)) * tension;
    let fire = ease((attack - 0.65) / 0.07) * (1. - ease((attack - 0.78) / 0.22)) * tension;
    // A brief power stroke and a longer return. Use the same phase
    // for the wings, abdomen and feelers rather than drifting oscillators.
    let cycle = t * 9.5 + 0.41 * (t * 2.3).sin();
    let phase = cycle + 0.28 * cycle.sin();
    let beat = phase.sin() * life;
    let d = Motion {
        phase,
        fold: ease((p.dead - 0.19) / 0.81),
        t,
        life,
        charge,
        fire,
        beat,
        lod: if p.distance > 21. || p.dead > 0.84 {
            2
        } else if p.distance > 9. {
            1
        } else {
            0
        },
    };
    let center = v(0., 126., 0.);
    m.push(
        p.pos
            + Y * (1.26 * life + 0.19 * fall + 0.025 * (phase - 0.87).sin() * life * (1. - charge)),
        ry(-p.yaw) * rx(1.52 * fall),
        0.01,
    );
    let bank = rz(life * 0.035 * (t * 3.).sin() * (1. - charge));
    m.push(bank * -center, bank, 1.);
    for s in [-1., 1.] {
        wing(m, &d, s, false);
        wing(m, &d, s, true);
        for i in 0..3 {
            let f = i as f32;
            let wave = (t * 4. + f * 2.1 + s).sin() * life;
            let trail = 13. * p.speed * life + 7. * (phase - f * 0.33 - 1.5).sin() * life;
            let tuck = 11. * charge + 17. * fall;
            let hip = v(s * 11., 93. + f * 7., f * 7.);
            let knee = v(s * (22. + 6. * f), 85. + f * 13. + wave * 3., -9. + f * 15.);
            let ankle = v(
                s * (26. + f * 14. + 2. * wave),
                39. + 3. * f + wave * 5. + 0.45 * tuck,
                -20. + f * 25. + trail * 0.36,
            );
            let foot = v(
                s * (31. + f * 19. + wave * 5.),
                6. + wave * 3. + tuck,
                -24. + f * 29. + 7. * wave + trail - 18. * fire,
            );
            taper(m, hip, knee, 4., 3.1, CHITIN);
            taper(m, knee, ankle, 2.9, 1.99, CHITIN);
            taper(m, ankle, foot, 2.38, 1.55, CHITIN);
            taper(m, foot, foot + v(s * 3., -5., -4.), 1.74, 0., JET);
            if d.lod < 2 {
                for point in [knee, ankle] {
                    m.ball(point, Vec3::splat(3.2), 6, 3, CHITIN);
                    taper(m, point, point + v(4. * s, -7., -1.), 1.57, 0., ASH);
                }
            }
        }
    }
    m.oval(v(0., 119., 0.), v(25., 40., 23.), rx(-0.25), 12, 7, SOOT);
    taper(m, v(0., 105., 3.), v(0., 54., 12.), 19., 0., DOWN);
    // Shingled tufts of velvet, shorter at the base of the abdomen.
    let count = [26, 14, 6][d.lod];
    for j in 0..8 {
        let y = 149. - j as f32 * 10.;
        let radius = [17., 24., 26., 25., 23., 19., 15., 10.][j];
        for i in 0..count {
            let angle = i as f32 * TAU / count as f32 + j as f32 * 2.4;
            let radial = v(angle.sin(), 0., angle.cos());
            let pt = v(0., y, (119. - y) * 0.26) + radial * radius;
            let side = radial.cross(Y) * radius * (3.3 / count as f32);
            let tip =
                pt - Y * (17. + 4. * (angle * 7.).sin()) + radial * (4. + d.beat * 2.) + Z * 4.;
            m.tri(
                pt - side,
                pt + side,
                tip,
                [JET, DOWN, SOOT, SOOT, ASH][(i + j) % 5],
            );
            if d.lod == 0 {
                m.tri(
                    pt,
                    pt + side * 0.41,
                    tip + radial * 2.1 - Y * 3.,
                    if i % 2 == 0 { DOWN } else { SOOT },
                );
            }
        }
    }
    // The cast follows the same world-space target as the beam. Once
    // target acquisition stops, the proboscis keeps pointing at that spot.
    let aim = if p.reach.length_squared() > 0.001 {
        let target = ry(p.yaw) * p.reach - v(0., 1.28, -0.26);
        let lock = ease(attack / 0.36) * (1. - ease((attack - 0.8) / 0.2)) * tension;
        let yaw = (-target.x).atan2(-target.z).clamp(-0.85, 0.85);
        let pitch = target.y.atan2(target.x.hypot(target.z)).clamp(-1.1, 0.8);
        ry(yaw * lock) * rx(pitch * lock)
    } else {
        Quat::IDENTITY
    };
    m.push(
        v(0., 140. + 2.3 * d.beat, -22. + 5. * charge - 6. * fire),
        aim * rx(0.16 * p.hurt * life - 0.08 * fire) * rz(0.09 * (t * 2.).cos() * life),
        1.,
    );
    head(m, &d);
    m.pop();
    m.pop();
    m.pop();
    for pt in &mut m.vertices[start..] {
        let y = pt.pos[1] - p.pos.y;
        if y < 0.03 {
            pt.pos[1] = p.pos.y + 0.03 / (2. - y / 0.03);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn vesper_locks_on_then_folds() {
        let mut m = Mesh::default();
        let mut p = Pose {
            kind: 35,
            attack: 0.73,
            time: 2.,
            ..Default::default()
        };
        for side in [-1., 1.] {
            p.reach = v(5. * side, -2., -7.);
            m.clear(Vec3::ZERO, X, Y);
            draw(&mut m, &p);
            let hot = m.lights[0].0;
            assert!(hot[0] * side > 0.07 && hot[1] < 1.28);
        }
        for i in 0..=12 {
            p.dead = i as f32 / 12.;
            m.clear(Vec3::ZERO, X, Y);
            draw(&mut m, &p);
            assert!(m.vertices.iter().all(|p| p.pos[1] >= 0.));
        }
        assert!(m.vertices.iter().all(|p| p.pos[1] < 0.92) && m.lights.is_empty());
    }
    #[test]
    fn vesper_beam_and_wings() {
        let mut m = Mesh::default();
        for distance in [3., 12., 31.] {
            for i in 0..=20 {
                m.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut m,
                    &Pose {
                        kind: 35,
                        distance,
                        time: i as f32 * 0.61,
                        attack: i as f32 * 0.05,
                        ..Default::default()
                    },
                );
                assert!(
                    m.vertices.len()
                        < if distance > 21. {
                            10000
                        } else if distance > 9. {
                            16000
                        } else {
                            72000
                        },
                    "{}",
                    m.vertices.len()
                );
                assert!(
                    m.vertices
                        .iter()
                        .all(|p| Vec3::from_array(p.pos).is_finite()
                            && Vec3::from_array(p.normal).is_finite()
                            && p.pos[1] >= 0.)
                );
                assert!(m.vertices.iter().any(|p| p.pos[0] > 1.65));
                if i == 14 {
                    let beam = m.lights[0].0;
                    assert!(beam[0].abs() < 0.11 && (beam[1] - 1.28).abs() < 0.13);
                }
            }
        }
    }
}
