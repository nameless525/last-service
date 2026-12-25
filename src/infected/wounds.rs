//! Small relief meshes baked in Blender by tools/wounds.py and instanced
//! along two attachment points. Coordinates on a skull are in millimetres.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
enum Shape {
    Rent,
    Staples,
    Flake,
    Horn,
    Vein,
    Fringe,
    Rivet,
    Blister,
}
struct Piece {
    points: Vec<Vec3>,
    faces: &'static [[u8; 4]],
}

fn pieces() -> &'static [Piece; 8] {
    static PIECES: OnceLock<[Piece; 8]> = OnceLock::new();
    PIECES.get_or_init(|| {
        let mut data = include_bytes!("../../assets/wounds.bin").as_slice();
        let shapes = std::array::from_fn(|_| {
            let (points, rest) = data[2..].split_at(data[0] as usize * 6);
            let (indices, rest) = rest.split_at(data[1] as usize * 4);
            data = rest;
            let points = points
                .as_chunks::<6>()
                .0
                .iter()
                .map(|p| {
                    let n = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]) as f32 * 0.0001;
                    v(n(0), n(2), n(4))
                })
                .collect();
            Piece {
                points,
                faces: bytemuck::cast_slice(indices),
            }
        });
        assert!(data.is_empty());
        shapes
    })
}

fn fit(m: &mut Mesh, shape: Shape, paint: [Mat; 4], a: Vec3, b: Vec3, width: f32) {
    let piece = &pieces()[shape as usize];
    let x = b - a;
    let y = Vec3::Z.cross(x).normalize_or_zero() * x.length();
    let z = y.cross(x).normalize_or_zero() * x.length();
    let mut world = [Vec3::ZERO; 96];
    for (dst, p) in world.iter_mut().zip(&piece.points) {
        *dst = a + x * p.x + y * (p.y * width) + z * p.z;
    }
    for &[a, b, c, slot] in piece.faces {
        m.tri(
            world[a as usize],
            world[b as usize],
            world[c as usize],
            paint[slot as usize],
        );
    }
}

pub(super) fn draw(m: &mut Mesh, d: &Detail, slack: f32, recoil: f32) {
    use Shape::*;
    let flesh = [c(0x280919), c(0x683039), Mat::flesh(0xa64c50), c(0xd5856a)];
    let bone = [c(0x371721), c(0x775550), c(0xb29c80), c(0xe1d0aa)];
    let wire = [
        c(GUM),
        c(0x410e1b),
        Mat::metal(0xb38a64),
        Mat::metal(0xe7dac5),
    ];
    let steel = [c(INK), c(OXIDE), c(STEEL), Mat::metal(0xabab9d)];
    let brass = [c(0x151422), c(0x5f342a), iron(d), Mat::metal(0xf5c887)];
    let chitin = [c(0x140e20), c(0x43303a), Mat::metal(0x724351), c(0xb3736f)];
    let s = d.side;
    m.push(Vec3::ZERO, Quat::IDENTITY, 0.001);
    match d.kind {
        0 => {
            fit(
                m,
                Staples,
                wire,
                v(-55. * s, 24., -97.),
                v(-19. * s, 73., -90.),
                0.72,
            );
            fit(
                m,
                Vein,
                flesh,
                v(9. * s, 38., -96.),
                v(55. * s, 70., -87.),
                0.83,
            );
        }
        1 => {
            for x in [-1., 1.] {
                fit(
                    m,
                    Horn,
                    flesh,
                    v(x * 56., 48., -70.),
                    v(x * (98. + 8. * x * s), 115., 11.),
                    0.62,
                );
            }
        }
        2 => {
            for x in [-1., 1.] {
                let y = -95.
                    - 18.
                        * (0.1
                            + 0.1 * (d.phase * 3.7).sin() * (1. - d.fall)
                            + slack
                            + 0.25 * recoil);
                fit(
                    m,
                    Rivet,
                    brass,
                    v(x * 54., y, -172.),
                    v(x * 90., y, -172.),
                    1.,
                );
            }
        }
        3 => {
            for x in [-1., 1.] {
                fit(
                    m,
                    Fringe,
                    chitin,
                    v(x * 102., 65., -53.),
                    v(x * 168., 114., -27.),
                    if x == s { 1.2 } else { 0.85 },
                );
            }
        }
        4 => {
            let wing = v(s * (173. + 52. * d.air), 199. - 52. * d.air, 62.);
            fit(
                m,
                Vein,
                flesh,
                v(128. * s, 43., -32.),
                wing - v(s * 13., 31., 24.),
                0.59,
            );
            fit(
                m,
                Rent,
                flesh,
                v(-38. * s, 35., -98.),
                v(-14. * s, 94., -67.),
                0.91,
            );
        }
        5 => {
            let acid = [c(0x24311a), c(0x5b6319), c(0x97a441), glow(0xb6e852, 0.74)];
            fit(
                m,
                Blister,
                acid,
                v(-49., 54., -84.),
                v(53., 58., -81.),
                0.72,
            );
            fit(
                m,
                Vein,
                acid,
                v(s * 82., -6., -99.),
                v(s * 116., -73., -98.),
                0.77,
            );
        }
        6 => fit(
            m,
            Vein,
            flesh,
            v(s * 68., 64., -71.),
            v(s * 12., 131., -86.),
            0.62,
        ),
        7 => {
            let glass = [
                c(0x131629),
                c(0x293340),
                Mat::metal(0x789198),
                Mat::metal(0xc0c8bd),
            ];
            fit(
                m,
                Flake,
                glass,
                v(98. * s, 38., -154.),
                v(46. * s, -9., -151.),
                1.2,
            );
            fit(
                m,
                Rivet,
                steel,
                v(-96. * s, 86., -143.),
                v(-68. * s, 86., -143.),
                0.95,
            );
        }
        8 => fit(
            m,
            Rent,
            flesh,
            v(-52. * s, -27., -134.),
            v(-17. * s, -101., -94.),
            1.37,
        ),
        9 => {
            fit(
                m,
                Flake,
                bone,
                v(72. * s, -31., -122.),
                v(21. * s, -56., -160.),
                0.76,
            );
            fit(
                m,
                Fringe,
                [c(INK), c(0x402332), c(0x672b33), c(0x9d4a43)],
                v(-s * 99., 36., -104.),
                v(-s * 129., -94., -95.),
                0.57,
            );
        }
        10 => fit(
            m,
            Rivet,
            brass,
            v(s * 48., 84., -106.),
            v(s * 81., 86., -100.),
            0.88,
        ),
        11 => fit(
            m,
            Staples,
            wire,
            v(-s * 53., 26., -103.),
            v(s * 21., 82., -101.),
            0.72,
        ),
        12 => {
            let rock = [c(0x322b33), c(0x604f46), c(0x93806f), c(0xb8aa93)];
            fit(
                m,
                Flake,
                rock,
                v(66. * s, 69., -105.),
                v(-42. * s, 97., -94.),
                1.1,
            );
            fit(
                m,
                Horn,
                rock,
                v(-98. * s, 15., -75.),
                v(-156. * s, 64., -25.),
                0.9,
            );
        }
        13 => {
            let linen = [
                c(0x392b53),
                Mat::cloth(0x585176),
                Mat::cloth(0xa59fbd),
                c(0xddd2df),
            ];
            fit(
                m,
                Fringe,
                linen,
                v(s * 54., -88., -104.),
                v(s * 82., -192., -74.),
                0.75,
            );
            fit(
                m,
                Rent,
                linen,
                v(-s * 29., 64., -122.),
                v(-s * 81., 21., -91.),
                0.75,
            );
        }
        14 => {
            let salt = [c(0x1a2121), c(0x435452), c(0x8d9f8f), c(0xc3c9b4)];
            fit(
                m,
                Blister,
                salt,
                v(-123. * s, 77., -187.),
                v(-139. * s, 3., -187.),
                0.91,
            );
            fit(
                m,
                Flake,
                salt,
                v(13. * s, 160., -188.),
                v(83. * s, 134., -188.),
                0.83,
            );
        }
        15 => {
            let ivory = [c(GUM), c(0x8d674e), c(0xead8bf), c(0xffedca)];
            fit(
                m,
                Flake,
                ivory,
                v(72. * s, -12., -139.),
                v(30. * s, -58., -141.),
                0.92,
            );
            fit(
                m,
                Rent,
                ivory,
                v(-18. * s, 97., -130.),
                v(-57. * s, 44., -144.),
                0.38,
            );
        }
        16 => fit(
            m,
            Staples,
            steel,
            v(-s * 82., -5., -131.),
            v(-s * 49., 98., -135.),
            0.8,
        ),
        17 => {
            for x in [-1., 1.] {
                let soot = [
                    c(INK),
                    c(OXIDE),
                    c(0x663931),
                    glow(0xe34b18, 0.57 * d.shine),
                ];
                fit(
                    m,
                    Vein,
                    soot,
                    v(x * 58., 88., -142.),
                    v(x * 89., 157., -92.),
                    x * s * 0.84,
                );
            }
        }
        18 => {
            let wood = [c(0x361619), c(0x854731), c(0xbc9268), c(0xe9be89)];
            fit(
                m,
                Flake,
                wood,
                v(2. * s, 86., -103.),
                v(42. * s, 57., -113.),
                1.35,
            );
            fit(
                m,
                Rivet,
                brass,
                v(-108. * s, -29., -124.),
                v(-79. * s, -29., -124.),
                1.,
            );
        }
        19 => fit(
            m,
            Fringe,
            bone,
            v(-s * 84., 64., -99.),
            v(-s * 176., 154., 23.),
            0.6,
        ),
        20 if d.hound => {
            fit(
                m,
                Staples,
                wire,
                v(-s * 19., 68., -110.),
                v(-s * 46., 129., -80.),
                0.88,
            );
            fit(
                m,
                Rent,
                flesh,
                v(s * 28., 73., -107.),
                v(s * 85., 79., -64.),
                0.85,
            );
        }
        20 => {
            for x in [-1., 1.] {
                let shell = [c(0x1c2113), c(0x39452b), c(0x717e48), c(0xa6b067)];
                fit(
                    m,
                    Horn,
                    shell,
                    v(33. * x, 79., -69.),
                    v(61. * x, 156. + x * s * 13., -42.),
                    0.62,
                );
            }
        }
        21 => fit(
            m,
            Fringe,
            [c(HAIR), c(INK), c(0x493141), c(0x713342)],
            v(-s * 104., 55., -104.),
            v(-s * 138., -116., -98.),
            0.42,
        ),
        22 => {
            fit(
                m,
                Flake,
                bone,
                v(-s * 28., -5., -170.),
                v(-s * 11., -79., -180.),
                0.74,
            );
            fit(
                m,
                Horn,
                bone,
                v(91. * s, 79., -78.),
                v(139. * s, 157., -31.),
                0.53,
            );
        }
        23 => {
            let sac = [c(0x351622), c(0x723d31), c(0xa07741), c(0xbabd53)];
            fit(
                m,
                Blister,
                sac,
                v(-41. * s, -2., -124.),
                v(61. * s, 28., -122.),
                0.86,
            );
            fit(
                m,
                Vein,
                sac,
                v(65. * s, 119., -121.),
                v(94. * s, 162., -79.),
                0.64,
            );
        }
        24 => {
            fit(m, Rivet, brass, v(-23., 89., -162.), v(23., 95., -162.), 1.);
            fit(
                m,
                Rent,
                [c(INK), c(OXIDE), iron(d), c(0xe5b870)],
                v(s * 89., -6., -195.),
                v(s * 54., 77., -147.),
                0.84,
            );
        }
        _ => unreachable!(),
    }
    m.pop();
}

// A hock built between the solved knee and ankle keeps the paw planted
// through all phases of the stride. Mantis legs fold along the outer edge.
pub(super) fn hunter(
    m: &mut Mesh,
    d: &Detail,
    s: f32,
    hip: Vec3,
    knee: Vec3,
    ankle: Vec3,
    sole: f32,
) {
    if d.hound {
        let joint = knee.lerp(ankle, 0.58) + v(s * 0.041, 0.024, 0.153);
        let hide = Mat::flesh(0x63202a);
        taper(m, hip, knee, 0.145, 0.091, hide);
        taper(m, knee, joint, 0.101, 0.057, c(GUM));
        taper(m, joint, ankle, 0.061, 0.053, c(0x552534));
        if !d.far {
            pod(m, d, knee, v(0.081, 0.089, 0.096), hide);
            m.tube(
                joint.lerp(ankle, 0.57),
                joint.lerp(ankle, 0.74),
                0.063,
                0.061,
                7,
                iron(d),
            );
            for i in 0..4 {
                let f = i as f32;
                let a = hip.lerp(knee, 0.16 * f) + v(0.071 * s, 0., 0.);
                taper(
                    m,
                    a,
                    a + v(s * 0.071, -0.137 + 0.015 * f, 0.134),
                    0.055,
                    0.,
                    c(HAIR),
                );
            }
        }
        m.push(ankle, ry(-s * 0.155) * rx(sole), 1.);
        pod(m, d, v(0., -0.029, -0.029), v(0.101, 0.062, 0.105), c(HAIR));
        for j in -1..=1 {
            let p = v(j as f32 * 0.052, -0.049, -0.095);
            let claw = p + v(j as f32 * 0.016, -0.002, -0.063);
            taper(m, p + Vec3::Z * 0.041, claw, 0.042, 0.028, hide);
            taper(m, claw, claw + v(0., -0.036, -0.054), 0.029, 0., c(MARROW));
        }
        m.pop();
    } else {
        let joint = knee.lerp(ankle, 0.58) + v(s * 0.138, 0.055, 0.103);
        let shell = Mat::metal(0x475739);
        taper(m, hip, knee, 0.076, 0.056, shell);
        taper(m, knee, joint, 0.063, 0.029, c(0x203529));
        taper(m, joint, ankle, 0.041, 0.019, shell);
        let barb = knee + v(0.149 * s, 0.141, -0.081);
        m.tri(knee, joint, barb, c(0x839155));
        taper(m, barb, joint, 0.007, 0.013, flare(d));
        if !d.far {
            for i in 0..4 {
                let p = knee.lerp(joint, 0.2 * i as f32);
                taper(m, p, p + v(-s * 0.019, -0.097, -0.069), 0.022, 0., c(BONE));
            }
        }
        m.push(ankle, ry(-s * 0.155) * rx(sole), 1.);
        for sign in [-1., 1.] {
            taper(
                m,
                Vec3::ZERO,
                v(sign * 0.041, -0.087, -0.161),
                0.033,
                0.,
                c(MARROW),
            );
        }
        taper(m, Vec3::ZERO, v(0., -0.087, 0.06), 0.027, 0., shell);
        m.pop();
    }
}

pub(super) fn leg(m: &mut Mesh, d: &Detail, s: f32, hip: Vec3, knee: Vec3, ankle: Vec3) {
    use Shape::*;
    let front = Vec3::NEG_Z * 0.067;
    let outside = Vec3::X * (s * 0.062);
    let color = Mat::cloth(d.uniform.coat);
    let calf = knee.lerp(ankle, 0.4);
    let thigh = hip.lerp(knee, 0.55);
    match d.kind {
        1 | 3 | 4 => {
            let spike = if d.kind == 3 { c(0x4b2f62) } else { c(GUM) };
            let tip = calf + outside * 1.8 + v(0., 0.157, 0.115);
            taper(m, calf, tip, 0.058, 0., spike);
            if d.near && s == d.side {
                fit(
                    m,
                    Horn,
                    [c(GUM), c(BLOOD), c(MARROW), c(BONE)],
                    knee + front * 0.6,
                    knee + outside * 1.8 + v(0., 0.081, -0.114),
                    0.78,
                );
            }
        }
        5 | 8 => {
            let blight = if d.kind == 5 {
                c(0x5b702b)
            } else {
                c(0x882b41)
            };
            pod(
                m,
                d,
                if d.kind == 5 {
                    calf + outside * 0.54
                } else {
                    thigh + outside
                },
                Vec3::splat(if d.kind == 5 { 0.076 } else { 0.113 }),
                blight,
            );
            if d.near && s == d.side {
                fit(
                    m,
                    Blister,
                    [c(GUM), blight, blight, c(MARROW)],
                    knee + front,
                    calf + front,
                    0.78,
                );
            }
        }
        6 | 11 | 13 | 15 | 16 | 18 | 21 | 24 => {
            // Ragged apron, livery tails or a funeral hem.
            let long = matches!(d.kind, 6 | 13 | 15 | 21 | 24);
            let end = if long { knee.lerp(ankle, 0.73) } else { knee };
            for j in 0..3 {
                let f = j as f32;
                let a = hip + outside * (f - 0.35) + front * 1.39;
                let b = end + outside * f + front * 1.27;
                let w = outside * 0.67;
                let cloth = if j == 2 { iron(d) } else { color };
                m.quad(a - w, a + w, b + w, b - w, cloth);
                m.tri(
                    b - w,
                    b + w,
                    b + v(0.018 * s, -0.045 - 0.024 * f, 0.02),
                    cloth,
                );
                if d.near && long && j == 1 {
                    fit(
                        m,
                        Fringe,
                        [c(INK), color, c(COAT), iron(d)],
                        b + Vec3::Y * 0.027,
                        b + v(s * 0.048, -0.068, 0.024),
                        1.4,
                    );
                }
            }
        }
        7 | 10 | 12 => {
            let size = if d.kind == 12 { 0.104 } else { 0.074 };
            m.tube(
                knee.lerp(ankle, 0.19),
                knee.lerp(ankle, 0.81),
                size,
                size * 0.75,
                7,
                c(STEEL),
            );
            let rail = knee + outside * 1.12;
            m.beam(rail, ankle + outside * 0.76, 0.033, 0.048, iron(d));
            if d.kind == 10 {
                taper(
                    m,
                    rail,
                    rail + v(0.081 * s, 0.116, 0.049),
                    0.038,
                    0.,
                    glow(0x66e5fa, 0.97),
                );
            }
        }
        9 => {
            let end = knee + v(0.118 * s, -0.245, 0.172);
            m.quad(hip + front, hip + outside * 1.54, end, knee + front, c(INK));
            taper(m, knee + front, end, 0.009, 0.003, c(OXIDE));
        }
        _ => (),
    }
}

#[cfg(test)]
#[test]
fn baked_parts_match_attachment_budget() {
    for piece in pieces() {
        assert!(!piece.points.is_empty() && piece.points.len() <= 96);
        assert!(!piece.faces.is_empty() && piece.faces.len() <= 160);
        for &[a, b, c, paint] in piece.faces {
            assert!(paint < 4);
            let [p, q, r] = [a, b, c].map(|i| piece.points[i as usize]);
            assert!((q - p).cross(r - p).length_squared() > 0.);
        }
    }
}
