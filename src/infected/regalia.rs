//! Portrait details in millimetres in the skull frame. Parts which attach to
//! moving jaws, headgear and fingers use the same landmarks as visage.
use super::*;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const GILT: Mat = Mat::metal(0xe4b968);
const VERDIGRIS: Mat = Mat::metal(0x4b796d);
const DARK: Mat = Mat::skin(0x130e19);
const IVORY: Mat = Mat::skin(0xe8d8b7);
const PEARL: Mat = Mat::skin(0xffefd5);

fn screw(m: &mut Mesh, at: Vec3, r: f32, metal: Mat) {
    m.tube(at + Z * r * 0.32, at - Z * r * 0.45, r, r * 0.83, 6, metal);
    let tip = at - Z * r * 0.52;
    let angle = (at.x + at.y) * 0.16;
    let offset = v(angle.sin(), angle.cos(), 0.) * r * 0.63;
    m.beam(tip - offset, tip + offset, r * 0.16, r * 0.14, DARK);
}

// Turned bevel around a socket, with an inward shadow.
fn bezel(m: &mut Mesh, at: Vec3, rx: f32, ry: f32, metal: Mat) {
    let edge = |i: usize| {
        let (y, x) = (TAU * i as f32 / 18.).sin_cos();
        let v = v(x * rx, y * ry, 0.);
        let depth = Z * rx.min(ry) * 0.19;
        [at + v, at + v * 0.89 - depth, at + v * 0.73 + depth * 0.25]
    };
    let mut a = edge(0);
    for j in 1..=18 {
        let b = edge(j);
        m.quad(a[0], b[0], b[1], a[1], metal);
        m.quad(a[1], b[1], b[2], a[2], DARK);
        a = b;
    }
}

fn lens(m: &mut Mesh, d: &Detail, at: Vec3, r: f32, slit: bool) {
    m.push(at, Quat::IDENTITY, r);
    m.ball(
        Vec3::ZERO,
        v(1., 1., 0.54),
        10,
        5,
        Mat::eye(d.uniform.stripe, 0.48 * d.shine),
    );
    let pupil = v(d.gaze.x * 0.17, d.gaze.y * 0.14, -0.49);
    m.ball(
        pupil,
        if slit {
            v(0.81, 0.22, 0.14)
        } else {
            v(0.49, 0.54, 0.16)
        },
        8,
        4,
        DARK,
    );
    m.ball(
        pupil + v(0.24, 0.26, -0.12),
        Vec3::splat(0.139),
        5,
        3,
        Mat::eye(0xfff5df, d.shine),
    );
    m.pop();
}

fn undertow(m: &mut Mesh, d: &Detail) {
    let port = v(0., 24., -187.);
    // Recessed porthole wall, two brass sealing rings, and salt-stained nuts.
    let edge = |i: usize| {
        let (y, x) = (TAU * i as f32 / 36.).sin_cos();
        let axis = v(x, y, 0.);
        [
            port + axis * 116. + Z * 48.,
            port + axis * 116.,
            port + axis * 123. - Z * 5.,
            port + axis * 128.,
            port + axis * 150.,
            port + axis * 156. - Z * 5.,
            port + axis * 160. + Z * 7.,
            port + axis * 156. + Z * 90.,
        ]
    };
    let mut a = edge(0);
    for j in 1..=36 {
        let b = edge(j);
        for (k, mat) in [
            (0, VERDIGRIS),
            (1, GILT),
            (2, iron(d)),
            (4, iron(d)),
            (5, VERDIGRIS),
            (6, c(STEEL)),
        ] {
            m.quad(a[k], a[k + 1], b[k + 1], b[k], mat);
        }
        if j % 3 == 1 {
            screw(m, port.lerp(a[4], 0.925) - Z * 3., 7., GILT);
        }
        a = b;
    }
    // A single eye looks through the intact half of the grille.
    let eye = port + v(-d.side * 47., 14., 29.);
    m.ball(eye, v(43., 49., 17.), 10, 6, Mat::flesh(0x8e8981));
    lens(m, d, eye - Z * 15., 24., true);
    for s in [-1., 1.] {
        for j in 0..6 {
            let a = v(228. * s, -8., -11.).lerp(v(242. * s, -190., 46.), j as f32 * 0.143);
            m.tube(
                a,
                a + v(0., -6., 2.),
                35.,
                34.,
                9,
                if j == 0 { GILT } else { iron(d) },
            );
        }
    }
}

fn widow(m: &mut Mesh, d: &Detail) {
    for s in [-1., 1.] {
        let inner = v(s * 13., 8., -153.);
        let apex = v(s * 54., 18., -156.);
        let corner = v(s * 91., 43., -145.);
        sweep(
            m,
            &[
                (inner, 2.1),
                (apex, 4.5),
                (corner, 1.8),
                (corner + v(s * 14., 11., 7.), 0.),
            ],
            DARK,
        );
        for i in 0..7 {
            let k = i as f32 / 7.;
            let start = apex.lerp(corner, k);
            let mid = start + v(s * (6. + k * 4.), 9., -5.);
            taper(m, start, mid, 1.8, 1.1, DARK);
            taper(m, mid, mid + v(s * (6. + k * 4.), 4., -6.), 1.1, 0., DARK);
        }
        // Hairline repairs in gold lacquer around the fracture.
        let split = v(s * 61., -18., -145.);
        let elbow = v(s * 41., -37., -144.);
        sweep(
            m,
            &[
                (corner, 1.),
                (split, 1.7),
                (elbow, 1.3),
                (v(s * 36., -77., -137.), 0.),
            ],
            GILT,
        );
        taper(m, elbow, v(s * 22., -39., -148.), 1.3, 0., GILT);
        let tear = v(s * 54., 1., -154.);
        let drop = tear + v(s * 8., -42. - 13. * s * d.side, 6.);
        sweep(
            m,
            &[(tear, 2.1), (drop, 1.4), (drop - Y * 7., 0.)],
            c(BLOOD),
        );
        m.ball(drop, v(3.1, 6., 3.), 7, 4, Mat::flesh(0xae1931));
        taper(m, drop - Z * 3., drop + v(0., 4., -2.), 1., 0., PEARL);
        // Fine lacquered lips and a dark nostril below the blade of the nose.
        sweep(
            m,
            &[
                (v(0., -68., -152.), 3.),
                (v(s * 9., -68., -153.), 4.),
                (v(s * 28., -73., -152.), 0.),
            ],
            c(0xaf1626),
        );
        m.oval(
            v(s * 8., -38., -157.),
            v(5., 1.9, 3.),
            ry(-0.68 * s),
            7,
            3,
            c(0x623636),
        );

        // Hanging kanzashi. The pearls lag the violent roll of the head.
        for j in 0..3 {
            let root = v(s * (115. + j as f32 * 15.), 109., -87.);
            let end = root
                + v(s * (12. + 6. * j as f32), -104. - j as f32 * 26., -19.)
                + v(
                    19. * (d.phase * 3.1 + j as f32 * 0.3).sin(),
                    0.,
                    15. * d.wind,
                );
            taper(m, root, end, 1.5, 1., GILT);
            for k in 1..=4 {
                let q = root.lerp(end, k as f32 * 0.25);
                m.ball(q, v(3.9, 5.2, 3.9), 6, 3, if k == 4 { GILT } else { IVORY });
            }
            let tip = end + v(s * 4., -27., 2.);
            taper(m, end, tip, 4.3, 1., c(0xa92332));
        }
    }
    for j in 0..5 {
        let a = TAU * j as f32 / 5.;
        m.oval(
            v(7. * a.sin(), 98. + 7. * a.cos(), -136.),
            v(4., 7., 2.5),
            rz(-a),
            6,
            3,
            c(0x9f1625),
        );
    }
    m.ball(v(0., 98., -139.), Vec3::splat(3.7), 6, 4, GILT);
}

fn director(m: &mut Mesh, d: &Detail) {
    // The blindfold is drawn together with surgical wire through small eyelets.
    for i in -3..=3 {
        let a = v(i as f32 * 28., 82., -132.);
        let b = a + v(14., -60., 0.);
        for q in [a, b] {
            m.tube(q + Z * 4., q - Z * 3., 6., 5., 7, Mat::metal(0xb89265));
            m.ball(q - Z * 4., v(3.3, 3.3, 1.9), 5, 2, DARK);
        }
        let mid = a.lerp(b, 0.5) - Z * 9.;
        sweep(
            m,
            &[(a - Z * 3., 1.8), (mid, 2.1), (b - Z * 3., 1.4)],
            Mat::metal(0xc0cbc9),
        );
        if i < 3 {
            taper(
                m,
                a + v(6., -37., -4.),
                b + v(21., -1., 0.),
                1.1,
                0.7,
                c(OXIDE),
            );
        }
    }
    let spread = 24. + 24. * d.wind;
    for s in [-1., 1.] {
        let a = v(s * spread, -35., -128.);
        let b = v(s * (spread + 9.), -125., -114.);
        for j in 1..=4 {
            let p = a.lerp(b, j as f32 * 0.19) - Z * 4.;
            m.oval(p, v(8., 8.7, 6.), rz(0.26 * s), 6, 3, c(0x973b38));
            m.oval(
                p - v(s * 10., 2., 4.),
                v(8., 5.6, 4.),
                rz(s * 0.33),
                6,
                3,
                IVORY,
            );
        }
        bezel(m, v(s * 132., -101., -142.), 23., 23., Mat::metal(0xb3c0c5));
        // Wavering saliva stays attached to both halves of the split jaw.
        for j in [0.36, 0.72] {
            let p = a.lerp(b, j) - Z * 6.;
            let end = v(0., p.y - 15. - 7. * d.wind, p.z + 2.);
            taper(m, p, end, 0.92, 0.52, Mat::skin(0xd5b692));
        }
    }
    screw(m, v(0., -84., -169.), 10., GILT);
    for i in 0..8 {
        let (y, x) = (TAU * i as f32 / 8. + d.phase * 2.).sin_cos();
        screw(m, v(x * 239., 20. + y * 239., 89.), 5., c(STEEL));
    }
}

fn furnace(m: &mut Mesh, d: &Detail) {
    let band = Mat::metal(0xb77b50);
    for s in [-1., 1.] {
        let a = v(0., 68., -181.);
        let b = v(s * 118., 70., -157.);
        for sign in [-1., 1.] {
            let off = Y * sign * 23.;
            taper(m, a + off, b + off, 6., 5., band);
            for i in [0.13, 0.89] {
                screw(m, a.lerp(b, i) + off - Z * 5., 4.5, c(STEEL));
            }
        }
        for i in 0..8 {
            let mid = a.lerp(b, (i as f32 + 0.5) / 8.) - Z * 6.;
            let deep = Y * (11. + d.wind * 8.);
            taper(m, mid + deep, mid - deep, 1.4, 2., DARK);
        }
        let plate = v(94. * s, -6., -168.);
        let corner = v(87. * s, -115., -146.);
        m.beam(plate, corner, 15., 14., iron(d));
        m.beam(corner, v(0., -125., -151.), 9., 11., band);
        for u in [0.08, 0.54, 0.93] {
            screw(m, plate.lerp(corner, u) - Z * 7., 5., band);
        }
        for i in 1..4 {
            let pipe = v(119. * s, 93., 36.) + v(42. * s, 129., 15.) * (0.2 * i as f32);
            m.tube(pipe, pipe + v(2. * s, 7., 1.), 42., 42., 8, iron(d));
        }
        let mouth = v(161. * s, 234., 51.);
        m.tube(mouth, mouth + Y * 3., 34., 34., 9, DARK);
        m.tube(
            mouth + Y * 3.,
            mouth + Y * 4.,
            25.,
            24.,
            9,
            Mat::eye(0xff6722, d.wind),
        );
    }
    for j in -3..=3 {
        let a = v(j as f32 * 26., -1., -175.);
        let b = v(a.x, -106., -159.);
        for f in [0.08, 0.91] {
            m.cuboid(a.lerp(b, f), v(18., 7., 8.), iron(d));
        }
        let slit = a.lerp(b, 0.48) - Z * 11.;
        taper(
            m,
            slit + Y * 28.,
            slit - Y * 31.,
            1.7,
            1.3,
            Mat::eye(0xffc765, d.shine),
        );
    }
}

fn ringmaster(m: &mut Mesh, d: &Detail) {
    let drop = 27. + 17. * (d.phase * 2.9).sin() + 52. * d.strike;
    let chin = v(0., -74. - drop, -132.);
    for s in [-1., 1.] {
        let eye = v(52. * s, 28., -124.) + v(11. * d.gaze.x, 8. * d.gaze.y, 0.);
        bezel(m, eye, 19., 22., GILT);
        lens(m, d, eye - Z * 3., 12.5, false);
        let cheek = v(91. * s, -32., -125.);
        let mut last = cheek;
        for j in 1..=21 {
            let t = j as f32 / 21.;
            let q =
                cheek + v(s * (t * 11.).cos(), (t * 11.).sin(), 0.) * t * 26. + Z * (8. * t * t);
            taper(m, last, q, 1.8, 1.8, c(0xe06f51));
            last = q;
        }
        let lip = v(s * 46., -47., -141.);
        taper(m, lip, v(0., -46., -144.), 6., 4., c(0x9f2831));
        screw(m, chin + v(s * 31., -1., -28.), 5., GILT);
        for i in 0..3 {
            let x = s * (6.5 + i as f32 * 13.);
            m.oval(
                v(x, -55., -140.),
                v(6.4, 9., 6.),
                rz(0.13 * x.sin()),
                6,
                3,
                IVORY,
            );
            m.oval(
                chin + v(x, 30., -20.),
                v(6.3, 8., 5.),
                rx(-drop * 0.003),
                6,
                3,
                PEARL,
            );
        }
    }
    m.push(v(34., 133., 0.), rz(-0.29), 1.);
    let ribbon = Mat::cloth(0x843251);
    m.tube(Y * 68., Y * 109., 131., 132., 12, ribbon);
    for i in -3..=3 {
        let x = i as f32 * 0.35;
        let p = v(x.sin() * 131., 89., -x.cos() * 131.);
        m.obox(p, v(17., 17., 5.), ry(-x) * rz(0.785), GILT);
    }
    m.pop();
}

fn harrier(m: &mut Mesh, d: &Detail) {
    for s in [-1., 1.] {
        let eye = v(s * 69., 34., -121.);
        bezel(m, eye, 35., 29., Mat::metal(0x867367));
        lens(m, d, eye + v(d.gaze.x * 10., 0., -6.), 17., true);
        // The ivory cere is pierced by narrow nares.
        let nostril = v(s * 27., -26., -182.);
        m.oval(
            nostril,
            v(11., 18., 8.),
            ry(-s * 0.51) * rx(0.59),
            8,
            5,
            c(MARROW),
        );
        m.oval(
            nostril + v(s * 3., 4., -5.),
            v(6., 13., 5.),
            ry(-s * 0.51) * rx(0.59),
            8,
            5,
            DARK,
        );
        sweep(
            m,
            &[
                (v(s * 49., -21., -133.), 2.8),
                (v(s * 41., -57., -184.), 2.9),
                (v(s * 24., -96., -235.), 2.),
                (v(0., -172., -209.), 0.),
            ],
            c(0x604645),
        );
        // Split vanes over the eye, with the shafts curving around the crown.
        for i in 0..7 {
            let f = i as f32 / 6.;
            let a = v(s * (28. + f * 69.), 64. + f * 19., -119. + f * 22.);
            let b = a + v(s * 32., 46. - f * 15., 32.);
            let end = b + v(s * (12. + f * 41.), 49. - f * 34., 53. + d.wind * 14.);
            let across = v(s * 11., -5., 2.);
            let mat = if i % 2 == 0 {
                c(0x8c8292)
            } else {
                Mat::cloth(0x454050)
            };
            m.quad(a - across, a + across, b + across, b - across, mat);
            m.tri(b - across, b + across, end, mat);
            taper(m, a - Z * 2., b - Z * 3., 2., 1.5, IVORY);
            taper(m, b - Z * 3., end, 1.5, 0., IVORY);
            for j in 1..5 {
                let q = a.lerp(b, j as f32 * 0.2) - Z * 2.;
                m.tri(q, q + across + Y * 12., q + Y * 2., DARK);
            }
        }
    }
}

fn mantis(m: &mut Mesh, d: &Detail) {
    for s in [-1., 1.] {
        // Each facet sits on the elliptical cornea, leaving the original
        // vertical strips of luminous tissue between the facets.
        for i in -3..=3 {
            for j in -2..=2 {
                let x = j as f32 * 20. + (i % 2) as f32 * 9.;
                let y = i as f32 * 19.;
                let depth = (1. - (x / 72.).powi(2) - (y / 93.).powi(2)).sqrt();
                let at = v(s * (95. + x), 54. + y, -35. - 85. * depth);
                let normal = v(s * x / 61., y / 102., -depth).normalize();
                m.push(at, Quat::from_rotation_arc(-Z, normal), 1.);
                let cap = if (i + j) % 3 == 0 {
                    Mat::metal(0x718947)
                } else {
                    Mat::metal(0x3a592c)
                };
                for k in 0..6 {
                    let edge = |a: usize| {
                        let (y, x) = (a as f32 * TAU / 6.).sin_cos();
                        v(x * 10., y * 10., 0.)
                    };
                    m.tri(edge(k), edge(k + 1), -Z * 4., cap);
                }
                if j <= 0 && i == 1 {
                    m.ball(
                        v(0., 3., -4.),
                        v(2.7, 3.7, 1.3),
                        4,
                        2,
                        Mat::eye(0xefffb7, d.shine),
                    );
                }
                m.pop();
            }
        }
        let mandible = v(99. * s, -98., -171.);
        let fang = v(13. * s, -122., -198.);
        for j in 0..5 {
            let q = mandible.lerp(fang, 0.19 + j as f32 * 0.137);
            let root = q + v(0., 10., -10.);
            taper(
                m,
                root,
                root + v(-s * 11., 23. - j as f32 * 2., 2.),
                7.,
                0.,
                IVORY,
            );
        }
        for i in 0..6 {
            let a = v(160. * s, 214., -32.);
            let along = v(115. * s, 135., -147.);
            let start = a + along * (0.15 * i as f32);
            m.tube(
                start,
                start + along * 0.026,
                10. - i as f32 * 0.7,
                9. - i as f32 * 0.7,
                6,
                Mat::metal(0x4e552b),
            );
        }
        for j in 0..4 {
            let root = v(s * 30., -71. - 10. * j as f32, -155.);
            taper(m, root, root + v(-s * 16., -14., -17.), 5., 0., c(BONE));
        }
    }
}

fn mourner(m: &mut Mesh, d: &Detail) {
    let pitch = (d.phase * 2.9).sin();
    for s in [-1., 1.] {
        let palm = v(s * 76., -83., -127.);
        for i in 0..5 {
            let f = i as f32;
            let root = palm + v(s * (f - 2.) * 16., 0., -22.);
            let joint = root + v(-s * 26., 68., -21.);
            let end = joint + v(-s * (9. + 8. * pitch), 79. - 8. * (f - 2.).powi(2), 13.);
            m.ball(joint, v(10.9, 12., 11.), 6, 4, Mat::flesh(0xa48d81));
            let nail = end.lerp(joint, 0.14) - Z * 7.;
            m.oval(nail, v(6.4, 10.5, 3.3), rz(0.2 * s), 6, 3, c(0x523646));
            taper(
                m,
                nail + v(0., 6., -2.),
                nail + v(-s * 4., 21., 3.),
                5.,
                0.,
                DARK,
            );
            for j in [0.28, 0.39] {
                let a = joint.lerp(end, j) - Z * 9.;
                taper(m, a - X * 6., a + X * 6., 1., 0.7, c(BRUISE));
            }
            if i == 3 {
                let ring = root.lerp(joint, 0.37);
                m.tube(ring, ring + v(-s * 3., 7., -2.), 13., 13., 8, GILT);
                m.ball(
                    ring + v(-s * 2., 5., -13.),
                    Vec3::splat(5.4),
                    6,
                    4,
                    c(0xa21743),
                );
            }
        }
        let edge = v(s * 126., 41., -96.);
        let crown = v(0., 95., -163.);
        let hem = v(s * 231., -255., 84.);
        for (a, b) in [(crown, edge), (edge, hem)] {
            taper(m, a, b, 4., 5., c(0x7b5451));
            for i in 0..10 {
                let p = a.lerp(b, (i as f32 + 0.4) * 0.1) - Z * 4.;
                taper(
                    m,
                    p + v(-s * 5., 5., 0.),
                    p + v(s * 6., -3., 0.),
                    1.9,
                    1.5,
                    GILT,
                );
            }
        }
        let tear = v(s * 17., -101. - 17. * pitch, -170.);
        m.ball(
            tear,
            v(3., 7., 3.),
            6,
            3,
            Mat::eye(0xac1232, d.shine * 0.64),
        );
    }
}

fn ram(m: &mut Mesh, d: &Detail) {
    for s in [-1., 1.] {
        let brow = v(s * 14., 43., -175.);
        let corner = v(s * 104., 66., -123.);
        // A thick, swept orbital ridge above the rectangular goat pupil.
        sweep(
            m,
            &[
                (brow, 6.),
                (v(51. * s, 55., -162.), 10.),
                (corner, 12.),
                (v(112. * s, 87., -79.), 4.),
            ],
            IVORY,
        );
        sweep(
            m,
            &[
                (corner, 8.),
                (v(s * 70., 4., -156.), 6.),
                (v(s * 54., -8., -166.), 3.),
                (v(s * 35., -39., -179.), 0.),
            ],
            c(MARROW),
        );
        let eye = v(s * 54., 32., -173.);
        m.ball(eye, v(22., 11., 7.), 10, 5, DARK);
        lens(m, d, eye - Z * 7., 8., true);
        let nostril = v(21. * s, -127., -193.);
        sweep(
            m,
            &[
                (nostril + v(-8. * s, -6., 0.), 2.),
                (nostril + v(13. * s, -8., 1.), 4.),
                (nostril + v(9. * s, 17., 2.), 3.),
                (nostril + v(-3. * s, 47., 5.), 0.),
            ],
            c(MARROW),
        );
        for j in 0..3 {
            let p = v(s * (5. + 10. * j as f32), -156., -182. + j as f32 * 2.);
            m.oval(p, v(5., 12. - j as f32, 6.), rz(s * 0.085), 6, 3, IVORY);
        }
        for i in [2, 4, 6, 8, 10] {
            let at = |k: f32| {
                let u = k / 15.;
                let r = 248. - 161. * u;
                let angle = -1.42 + u * 5.4;
                v(
                    s * (288. + r * angle.sin()),
                    44. + r * angle.cos(),
                    -190. * u,
                )
            };
            let r = 84. * (1. - i as f32 / 15.);
            let start = at(i as f32 + 0.23);
            let end = at(i as f32 + 0.36);
            m.tube(start, end, r * 1.067, r, 8, iron(d));
            screw(m, start - Z * r * 1.04, 4., GILT);
        }
    }
}

fn matron(m: &mut Mesh, d: &Detail) {
    for s in [-1., 1.] {
        for i in 0..4 {
            let f = i as f32;
            let at = v((32. + f * 38.) * s, 118. - f * 27., -134. + f * 8.);
            let twitch = (d.phase * 4.1 + f * 1.8 + s).sin();
            if (i % 2 == 1) == (s == d.side) {
                let head = at + v(7. * s, 13. + 4. * twitch, -7.);
                m.oval(
                    head,
                    v(12., 15., 9.),
                    rz(s * 0.41),
                    7,
                    4,
                    Mat::flesh(0xb5bc7b),
                );
                m.ball(head + v(-s * 5., 2., -8.), Vec3::splat(4.5), 6, 3, DARK);
                m.ball(
                    head + v(-s * 4., 3., -12.),
                    Vec3::splat(1.7),
                    5,
                    2,
                    Mat::eye(0xf6fdc4, d.shine),
                );
                for j in 0..4 {
                    let p = head + v(-s * (j as f32 * 5.), -12. - j as f32 * 6., 0.);
                    m.ball(p, v(9. - j as f32, 5., 6.), 5, 3, c(0x91724c));
                }
            } else {
                for sign in [-1., 1.] {
                    let root = at + X * sign * 5.;
                    let joint = root + v(sign * 12., 8. * twitch, -17. - 17. * d.wind);
                    let tip = joint + v(sign * 8., -22., -6.);
                    sweep(
                        m,
                        &[
                            (root, 4.),
                            (joint, 3.),
                            (tip, 1.9),
                            (tip + v(-sign * 8., -5., 0.), 0.),
                        ],
                        c(0x72433f),
                    );
                }
            }
        }
    }
    // A second row of translucent hooks rises inside the outer teeth.
    let center = v(0., -86., -115.);
    for j in 0..23 {
        let (y, x) = (TAU * (j as f32 + 0.45) / 23.).sin_cos();
        let dir = v(x, y * 0.82, 0.);
        let root = center + dir * 68. - Z * 34.;
        let tip = center + dir * (32. + 8. * d.wind) - Z * (53. + 11. * d.strike);
        taper(m, root, tip, 5., 0., c(0xc4a274));
        if j % 3 == 0 {
            m.ball(root + dir * 23., v(6., 5., 8.), 5, 3, Mat::flesh(0xbe6653));
        }
    }
}

fn bellman(m: &mut Mesh, d: &Detail) {
    m.push(v(0., 167., 0.), rz(0.12), 1.);
    // Cast lotus relief follows the flare below the shoulder of the bell.
    for j in -5..=5 {
        let a = j as f32 * 0.254;
        m.push(Vec3::ZERO, ry(-a), 1.);
        let top = v(0., -107., -155.);
        let bottom = v(0., -171., -218.);
        for s in [-1., 1.] {
            let mid = v(s * 20., -145., -191.);
            m.tri(
                top,
                mid,
                bottom,
                Mat::metal(if s > 0. { 0x99714c } else { 0x584139 }),
            );
            taper(m, top, mid, 1.5, 2.2, GILT);
            taper(m, mid, bottom, 2., 0.9, GILT);
        }
        screw(m, v(0., -136., -187.), 6., GILT);
        let stud = v(0., 21., -130.);
        m.ball(stud, Vec3::splat(9.), 6, 3, iron(d));
        m.pop();
    }
    for (y, r) in [(-180., 225.), (-105., 157.), (84., 131.)] {
        m.tube(Y * y, Y * (y + 4.), r, r - 1., 20, GILT);
    }
    m.pop();
    let clapper = v(61. * (d.phase * 2.9).sin(), -109., -154. - 64. * d.strike);
    bezel(m, clapper - Z * 50., 29., 29., GILT);
    lens(m, d, clapper - Z * 52., 17., false);
}

pub(super) fn detail(m: &mut Mesh, d: &Detail) {
    if !d.near || d.hound {
        return;
    }
    m.push(Vec3::ZERO, Quat::IDENTITY, 0.001);
    match d.kind {
        14 => undertow(m, d),
        15 => widow(m, d),
        16 => director(m, d),
        17 => furnace(m, d),
        18 => ringmaster(m, d),
        19 => harrier(m, d),
        20 => mantis(m, d),
        21 => mourner(m, d),
        22 => ram(m, d),
        23 => matron(m, d),
        24 => bellman(m, d),
        _ => {}
    }
    m.pop();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regalia_budget() {
        let mut m = Mesh::default();
        for kind in 14..=24 {
            for side in [-1., 1.] {
                let mut d = Detail {
                    kind,
                    hound: false,
                    gaze: -Z,
                    uniform: uniform(0, 1, kind),
                    tiny: false,
                    wind: 1.,
                    strike: 0.,
                    climb: 0.,
                    air: 0.,
                    fall: 0.,
                    far: false,
                    near: true,
                    runner: false,
                    boss: true,
                    phase: 0.6,
                    side,
                    shine: 1.,
                };
                m.clear(Vec3::ZERO, X, Y);
                detail(&mut m, &d);
                let n = m.vertices.len() / 3;
                assert!((1..=1800).contains(&n), "kind {kind} adds {n} triangles");
                assert!(
                    m.vertices
                        .iter()
                        .all(|p| Vec3::from_array(p.pos).is_finite()
                            && Vec3::from_array(p.normal).is_finite())
                );
                d.near = false;
                detail(&mut m, &d);
                assert_eq!(m.vertices.len(), n * 3);
            }
        }
    }
}
