//! Street cases. Millimetres in head space. Each profile carries its own
//! outline at long range. Leave the finer tissue to the portrait camera.
use super::nightmare::{hollow, seam};
use super::*;
// A narrow highlighted ridge above a crease. Both edges follow the animated
// landmarks. Use a tapered end so the highlight disappears into the skin.
fn crease(m: &mut Mesh, path: [Vec3; 3], width: f32, shadow: Mat, edge: Mat) {
    let [a, b, c] = path;
    let mut last = [a, a, a];
    for i in 1..=7 {
        let t = i as f32 / 7.;
        let left = a.lerp(b, t);
        let right = b.lerp(c, t);
        let point = left.lerp(right, t);
        let size = width * (0.11 + 3.56 * t * (1. - t));
        let off = (right - left).cross(Vec3::Z).normalize_or(Vec3::Y) * size;
        let row = [point - off, point - Vec3::Z * size * 0.8, point + off];
        if i == 1 {
            m.tri(a, row[0], row[1], edge);
            m.tri(a, row[1], row[2], shadow);
        } else {
            m.quad(last[0], row[0], row[1], last[1], edge);
            m.quad(last[1], row[1], row[2], last[2], shadow);
        }
        last = row;
    }
}

fn catchlight(m: &mut Mesh, d: &Detail, at: Vec3, r: f32) {
    let x = Vec3::X * r;
    let y = Vec3::Y * r;
    m.quad(
        at + x,
        at + y,
        at - x,
        at - y,
        Mat::eye(0xfff4dc, d.shine * 1.3),
    );
    let second = at - x * 1.8 - y * 0.8;
    m.tri(
        second - x * 0.5,
        second + y * 0.5,
        second + x * 0.4,
        Mat::eye(0xb0e7ff, d.shine * 0.72),
    );
}

pub(super) fn draw(m: &mut Mesh, d: &Detail, slack: f32, recoil: f32) {
    m.push(Vec3::ZERO, Quat::IDENTITY, 0.001);
    let breath = (d.phase * 3.7).sin() * (1. - d.fall);
    let open = 0.1 + 0.1 * breath + slack + 0.25 * recoil;
    match d.kind {
        0 => walker(m, d, open),
        1 => runner(m, d, open),
        2 => brute(m, d, open),
        3 => spider(m, d, open),
        4 => leaper(m, d, open),
        5 => spitter(m, d, open),
        6 => screamer(m, d, open),
        7 => bulwark(m, d),
        8 => bloater(m, d, breath),
        9 => reaper(m, d, open),
        10 => warden(m, d),
        11 => medic(m, d, open),
        12 => crusher(m, d, open),
        13 => ghost(m, d, breath),
        _ => unreachable!(),
    }
    m.pop();
}

// Sunken cheeks, half-shut lids, and the slack lip of a man who
// stapled his jaw back on at the wrong angle.
fn walker(m: &mut Mesh, d: &Detail, open: f32) {
    let skin = Mat::flesh(0xbabab0);
    let tilt = d.side;
    loft(
        m,
        &[
            (-116., 48., 56., -17.),
            (-52., 69., 78., -9.),
            (4., 91., 101., 0.),
            (88., 87., 96., 10.),
            (137., 56., 68., 11.),
        ],
        skin,
    );
    let chin = v(tilt * 13., -106. - open * 30., -103.);
    let lip = chin + v(0., 25., -10.);
    for s in [-1., 1.] {
        let ear = v(94. * s, 6., -7.);
        taper(
            m,
            ear + Vec3::Y * 22.,
            ear - Vec3::Y * 46.,
            18.,
            9.,
            c(BRUISE),
        );
        let cheek = v(s * 71., -13., -98.);
        let tear = v(s * 43., -56. - s * tilt * 15., -105.);
        let nose = v(-4., -34., -137.);
        let nostril = v(18. * s, -32., -112.);
        let at = v(s * 40., 9. - s * tilt * 4., -108.);
        let brow = v(8. * s, 30., -113.);
        m.tri(
            nose,
            nostril,
            v(0., 30., -109.),
            if s > 0. { skin } else { c(0x7e7175) },
        );
        m.tri(nose, nostril, v(1., -43., -118.), c(BLACK));
        m.tri(cheek, nostril, tear, c(0x80676a));
        m.tri(cheek, tear, ear, c(BRUISE));
        m.tri(ear, tear, chin, c(GUM));
        m.tri(tear, lip, v(-6., -56., -114.), c(BLACK));
        m.tri(tear, lip, chin, skin);
        taper(m, chin, chin + v(s * 44., 5., 24.), 17., 12., skin);
        hollow(m, d, at, 32., 18., c(0x483041), c(0x150f1a));
        if d.tiny {
            continue;
        }
        let edge = v(s * 71., 34. - s * tilt * 8., -98.);
        taper(m, brow, edge, 12., 9., skin);
        let iris = at + v(7. * d.gaze.x, 2. * d.gaze.y, -3.);
        let faded = Mat::eye(0xd3ceab, 0.27 * d.shine);
        if d.near {
            // Only the eye on the intact side can focus.
            let eye = iris - Vec3::Z * 3.;
            m.ball(eye, v(18., 8., 6.), 10, 5, faded);
            if s != tilt {
                let pupil = eye - Vec3::Z * 6.;
                m.ball(pupil, v(7., 7., 2.), 8, 4, c(0x476169));
                m.ball(pupil - Vec3::Z * 2., v(3., 4., 1.), 7, 3, c(BLACK));
            } else {
                for i in 0..3 {
                    let a = eye + v(-10. + 6. * i as f32, 4., -6.);
                    m.tri(a, a + Vec3::X * 2., a + v(s * 7., -8., 1.), c(0x92544d));
                }
            }
            catchlight(m, d, eye + v(3., 3., -9.), 2.2);
            for j in 0..2 {
                let base = at - v(0., 8. + j as f32 * 8., 6.);
                crease(
                    m,
                    [
                        base - v(25., 0., 0.),
                        base - v(0., 16., 3.),
                        base + v(25., 1., 2.),
                    ],
                    3.,
                    c(0x3b1d32),
                    c(0x9b7d75),
                );
            }
            let corner = v(-6., -56., -118.);
            crease(
                m,
                [
                    corner,
                    corner.lerp(tear, 0.6) + v(0., 6., -4.),
                    tear - Vec3::Z * 6.,
                ],
                4.,
                c(GUM),
                c(0xb68d80),
            );
            crease(
                m,
                [lip, lip.lerp(tear, 0.34) - v(0., 13., 5.), tear],
                5.,
                c(0x512135),
                c(0xad6665),
            );
            m.oval(
                nostril + v(0., -3., -9.),
                v(6., 3., 3.),
                rz(s * 0.5),
                6,
                3,
                c(BLACK),
            );
        }
        m.tri(
            iris - v(16., 0., 0.),
            iris + v(17., 1., 0.),
            iris + v(-2., 8., -1.),
            faded,
        );
        m.tri(
            iris - v(16., 0., 0.),
            iris + v(17., 1., 0.),
            iris - v(2., 4., 1.),
            faded,
        );
        m.tri(
            at + v(-14., -11., -2.),
            at + v(12., -10., -2.),
            tear,
            c(0x6c454e),
        );
        if !d.far {
            let start = v(-6., -56., -115.);
            for k in 0..3 {
                let a = start.lerp(tear, k as f32 * 0.22 + 0.18);
                if s == tilt && k == 1 {
                    continue;
                }
                m.quad(
                    a - v(4., 0., 2.),
                    a + v(4., 0., -2.),
                    a + v(3., -10. + k as f32, -4.),
                    a - v(4., 9., 4.),
                    c(MARROW),
                );
            }
            if s == tilt {
                seam(
                    m,
                    d,
                    cheek - v(0., 0., 7.),
                    chin + v(s * 22., 7., -7.),
                    3.,
                    c(STEEL),
                );
            } else {
                nightmare::split(m, at + v(-6., 7., -5.), v(s * 24., 110., -101.), 3.);
            }
            for i in 0..5 {
                let b = v(s * (82. + i as f32 * 3.), 77., -47. + i as f32 * 27.);
                m.tri(
                    b - v(11., 0., 11.),
                    b + v(9., 0., 16.),
                    b + v(s * 7., -98. - 43. * (i as f32 * 2.).cos(), 21.),
                    c(HAIR),
                );
            }
        }
    }
}

// The cheek retracts all the way past the ear. The long cut widens
// on a lunge. This is the only human smile in the lineup.
fn runner(m: &mut Mesh, d: &Detail, open: f32) {
    let meat = Mat::flesh(0x9a3434);
    loft(
        m,
        &[
            (-99., 46., 63., -10.),
            (-2., 96., 94., -3.),
            (95., 80., 112., 29.),
            (123., 45., 83., 68.),
        ],
        meat,
    );
    let top = v(0., -28., -143.);
    let bottom = v(0., -94. - 45. * open, -135.);
    for s in [-1., 1.] {
        let hinge = v(s * (107. + 10. * open), 23. + open * 19., -48.);
        let mid = v(s * 67., -12., -111.);
        let jaw = v(s * 57., bottom.y + 29., -109.);
        if d.near {
            // An extra row of short palatal teeth and two strands of saliva
            // pull apart with the jaw. The runner has no visible eyes.
            for (root, corner, sign) in [(top, mid, -1.), (bottom, jaw, 1.)] {
                let a = root - v(0., sign * 2., 7.);
                let b = corner - v(0., sign * 3., 8.);
                crease(
                    m,
                    [a, a.lerp(b, 0.55) + v(0., -sign * 4., -5.), b],
                    6.,
                    c(0x581728),
                    c(0xc26868),
                );
                for i in 0..6 {
                    let f = i as f32;
                    let pin = a.lerp(b, 0.08 + 0.159 * f) + v(0., sign * 3., -1.);
                    let end = pin + v(s * (f - 3.) * 1.3, sign * (16. + 5. * (f * 3.5).cos()), -3.);
                    taper(m, pin, end, 3.4, 0., Mat::eye(0xecdbb8, 0.14));
                }
            }
            let tongue = bottom.lerp(top, 0.2) - Vec3::Z * 5.;
            crease(
                m,
                [tongue, tongue + v(19. * s, 21., -6.), jaw - Vec3::Z * 6.],
                8.,
                c(0x4a0e22),
                c(0xa1283b),
            );
            let thread = mid.lerp(top, 0.35) - v(0., 15., 16.);
            let knot = thread.lerp(jaw - Vec3::Z * 23., 0.67);
            taper(m, thread, knot, 1.8, 0.7, c(0xe0ccb2));
            taper(m, knot, jaw - Vec3::Z * 23., 0.7, 2.2, c(0x866d68));
            catchlight(m, d, knot - Vec3::Z, 1.2);
        }
        m.quad(top, mid, jaw, bottom, c(BLACK));
        m.tri(mid, jaw, hinge, c(0x280b17));
        taper(m, hinge, jaw, 13., 20., c(BLOOD));
        taper(m, jaw, bottom, 21., 14., meat);
        let crown = v(21. * s, 125., 103.);
        taper(m, crown, v(s * 16., 7., -117.), 41., 18., c(MARROW));
        for j in 0..if d.far { 2 } else { 5 } {
            let f = j as f32;
            let a = v(s * (8. + f * 18.), -18. + f * 10., -129. + f * 12.);
            let b = v(s * (19. + f * 17.), 88. - f * 6., -85. + 10. * f);
            let tip = v(s * (17. + f * 19.), 116. - f * 16., 186. + f * 19.);
            taper(
                m,
                a,
                b,
                9.,
                19.,
                if j % 2 == 1 { c(0x632734) } else { meat },
            );
            taper(m, b, tip, 19., 0., if j == 1 { c(MARROW) } else { c(GUM) });
            if !d.far {
                let ridge = (a + b) * 0.5 - Vec3::Z * 15.;
                m.tri(
                    a - Vec3::Z * 9.,
                    ridge - Vec3::X * 5.,
                    ridge + Vec3::X * 5.,
                    c(0xc48271),
                );
                m.tri(
                    b - Vec3::Z * 17.,
                    ridge - Vec3::X * 5.,
                    ridge + Vec3::X * 5.,
                    c(0x581626),
                );
            }
        }
        if d.tiny {
            continue;
        }
        for (a, b, sign, n) in [
            (top, mid, -1., 7),
            (mid, hinge, -1., 4),
            (bottom, jaw, 1., 6),
            (jaw, hinge, 1., 4),
        ] {
            let w = (b - a) * (0.46 / n as f32);
            for i in 0..n {
                let p = a.lerp(b, (i as f32 + 0.5) / n as f32) - Vec3::Z * 6.;
                let h = if i == 4 && sign < 0. {
                    33.
                } else {
                    13. + 5. * (i as f32 * 2.3 + s).sin()
                };
                let tip = p + v(-s * 4., sign * h, -4.);
                let mat = if i % 3 == 1 { c(0xb49974) } else { c(0xe1d2b2) };
                m.quad(p - w, p + w, tip + w * 0.45, tip - w * 0.75, mat);
                if d.near {
                    m.tri(p - w, tip - w * 0.75, tip + Vec3::Z * 8., c(0x987153));
                }
            }
        }
        m.tri(hinge, mid, v(s * 9., 1., -132.), c(GUM));
        if !d.far {
            let wire = mid.lerp(hinge, 0.35);
            for i in 0..4 {
                let u = i as f32 * 0.11;
                let a = wire.lerp(top, u) - Vec3::Z * 8.;
                let b = jaw.lerp(bottom, u) - Vec3::Z * 10.;
                m.tri(a, a + Vec3::X * 3., b, c(0xbc8f76));
            }
        }
    }
}

// A rail runs through both temples. Riveted plates move with
// the dead weight of the lower jaw.
fn brute(m: &mut Mesh, d: &Detail, open: f32) {
    loft(
        m,
        &[
            (-135., 106., 102., -14.),
            (-28., 138., 108., 0.),
            (102., 121., 95., 13.),
            (147., 94., 78., 11.),
        ],
        Mat::flesh(0x918478),
    );
    let iron = c(0x593738);
    let lower = v(0., -92. - 18. * open, -142.);
    m.cuboid(lower, v(193., 78., 58.), c(STEEL));
    for s in [-1., 1.] {
        let stud = v(s * 194., 69., -27.);
        m.beam(v(0., 30., -15.), stud, 47., 47., c(STEEL));
        m.obox(stud, v(39., 82., 74.), rz(0.18 * s), c(OXIDE));
        let a = v(s * 98., 34., -121.);
        let b = lower + v(s * 76., -19., -11.);
        taper(m, a, b, 23., 19., iron);
        m.tri(
            a + v(0., 25., 0.),
            v(0., 2., -132.),
            v(0., -47., -125.),
            c(BLACK),
        );
        m.tri(v(0., -47., -125.), a, b, c(BLOOD));
        let brow = v(9. * s, 27., -145.);
        taper(
            m,
            brow,
            a + v(21. * s, 27., 43.),
            27.,
            32.,
            Mat::flesh(0x766869),
        );
        let slit = v(s * 49., 19., -138.);
        if d.near {
            // A burned filament behind the face plate echoes the station clock.
            let core = slit - v(0., 4., 5.);
            m.oval(
                core,
                v(24., 7., 5.),
                rz(0.19 * s),
                9,
                4,
                Mat::eye(0xbc170a, d.shine),
            );
            m.oval(
                core - Vec3::Z * 5.,
                v(12., 2., 2.),
                rz(0.19 * s),
                7,
                3,
                Mat::eye(0xffc050, d.shine),
            );
            for i in 0..3 {
                let at = lower + v(s * (11. + 19. * i as f32), 16., -39.);
                taper(
                    m,
                    at,
                    at - Vec3::Y * (25. - 4. * i as f32),
                    1.6,
                    0.7,
                    Mat::eye(0xc5361a, 0.68 * d.shine),
                );
                let mark = lower + v(s * (23. + 19. * i as f32), -28., -30.);
                m.tri(
                    mark,
                    mark + Vec3::X * 5.,
                    mark + v(4. * s, 16., 0.),
                    c(0x929287),
                );
            }
            for i in 0..6 {
                let (x, y) = ((i as f32 + 0.5) * TAU / 12.).sin_cos();
                let p = v(0., 99., -112.5);
                let ray = v(x * s, y, 0.);
                taper(m, p + ray * 20., p + ray * 26., 1.3, 0.9, c(BRASS));
            }
            crease(
                m,
                [
                    a - Vec3::Z * 21.,
                    a.lerp(b, 0.4) - v(7. * s, 0., 26.),
                    b - Vec3::Z * 23.,
                ],
                3.,
                c(INK),
                Mat::metal(0xa2715d),
            );
        }
        m.tri(
            slit - v(23., 6., 0.),
            slit + v(23., 6., 0.),
            slit - Vec3::Y * 10.,
            glow(0xff260b, d.shine),
        );
        if d.far {
            continue;
        }
        for p in [a - Vec3::Z * 20., b - Vec3::Z * 22.] {
            m.tube(p, p - Vec3::Z * 13., 14., 14., 6, c(STEEL));
        }
        for i in 0..3 {
            let a = v(s * (15. + i as f32 * 29.), 101., -98.);
            taper(m, a, a + v(5., -53., -14.), 4., 1., c(GUM));
            let p = lower + v(s * (11. + 19. * i as f32), 22., -33.);
            m.beam(p, p - Vec3::Y * (41. - 5. * i as f32), 10., 9., c(BLACK));
        }
    }
    m.obox(v(0., -8., -142.), v(33., 114., 37.), rx(0.17), c(OXIDE));
    if !d.far {
        m.tube(v(0., 99., -77.), v(0., 99., -105.), 35., 34., 10, c(BRASS));
        m.tube(v(0., 99., -105.), v(0., 99., -111.), 28., 28., 10, c(INK));
        m.beam(v(-17., 112., -114.), v(19., 85., -114.), 6., 4., c(BRASS));
        m.beam(v(0., 99., -114.), v(-7., 118., -114.), 4., 4., c(BRASS));
    }
}

fn spider(m: &mut Mesh, d: &Detail, open: f32) {
    let shell = Mat::metal(0x38263f);
    pod(m, d, v(0., 45., 18.), v(130., 111., 137.), shell);
    for s in [-1., 1.] {
        let fang = v(s * (53. + open * 20.), -91., -142.);
        let tip = v(s * (7. + open * 27.), -152., -198.);
        if d.near {
            for j in 0..7 {
                let f = j as f32;
                let p = fang.lerp(tip, 0.075 + 0.116 * f)
                    + v(-s * (17. - 2. * f), 0., -(0.98 - f * 0.12) * 14.);
                taper(
                    m,
                    p,
                    p + v(-s * (12. - f), 8., -5.),
                    3.8 - f * 0.34,
                    0.,
                    c(0xdfb29f),
                );
            }
            let base = fang + v(s * 8., 10., -25.);
            crease(
                m,
                [base, base.lerp(tip, 0.52) - Vec3::Z * 7., tip],
                3.,
                c(0x5a2336),
                c(0xd09f86),
            );
        }
        sweep(
            m,
            &[
                (v(55. * s, 0., -54.), 48.),
                (v(71. * s, -52., -137.), 41.),
                (fang, 26.),
                (tip, 0.),
            ],
            c(0x9e5c50),
        );
        taper(m, fang, tip, 27., 0., c(MARROW));
        taper(
            m,
            v(s * 86., 12., -15.),
            v(s * 144., -61., -109.),
            27.,
            16.,
            shell,
        );
        taper(
            m,
            v(s * 144., -61., -109.),
            v(s * 87., -127., -149.),
            17.,
            0.,
            c(0x675779),
        );
        for (x, y, z, r) in [
            (43., 39., -104., 39.),
            (103., 51., -65., 22.),
            (74., 99., -76., 18.),
            (21., 110., -87., 13.),
        ] {
            let p = v(s * x, y, z);
            pod(m, d, p, Vec3::splat(r), Mat::metal(0x090414));
            let focus = p + v(d.gaze.x * 0.28, d.gaze.y * 0.28, -0.98) * r;
            if d.near {
                // The facets turn in the same direction as the moving reflection.
                let lens = focus - Vec3::Z * r * 0.07;
                for k in 0..9 {
                    let (a, b) = (k as f32 * TAU / 9.).sin_cos();
                    let dir = v(a, b, 0.) * r;
                    let tangent = v(b, -a, 0.) * r * 0.051;
                    m.tri(
                        lens + dir * 0.17,
                        lens + dir * 0.41 + tangent,
                        lens + dir * 0.41 - tangent,
                        Mat::eye(0xab58ee, d.shine * 0.4),
                    );
                }
                catchlight(m, d, lens + v(0.2, -0.14, -0.01) * r, 0.1 * r);
            }
            m.tri(
                focus - v(0.56, 0., 0.) * r,
                focus + v(0., 0.44, 0.) * r,
                focus + v(0.12, 0.21, -0.1) * r,
                Mat::eye(0xf99bff, d.shine),
            );
            if d.near {
                rim(
                    m,
                    d,
                    focus + Vec3::Z * r * 0.05,
                    r * 0.46,
                    r * 0.05,
                    Mat::eye(0x993cdb, d.shine),
                );
            }
        }
        if !d.far {
            for i in 0..12 {
                let f = i as f32;
                let p = v(97. * s, 83. - f * 9., -36.);
                taper(
                    m,
                    p,
                    p + v(s * (48. + (9. * f).sin() * 19.), 53. - 9. * f, -34.),
                    4.,
                    0.,
                    c(0x69516b),
                );
            }
        }
    }
}

fn leaper(m: &mut Mesh, d: &Detail, open: f32) {
    let pelt = Mat::flesh(0x99635a);
    loft(
        m,
        &[
            (-106., 51., 66., -43.),
            (-25., 106., 104., -13.),
            (42., 88., 93., 2.),
            (112., 42., 56., 22.),
        ],
        pelt,
    );
    // Cartilage fans open with the wings.
    for s in [-1., 1.] {
        let a = v(s * 55., 19., -35.);
        let b = v(s * (173. + 52. * d.air), 199. - 52. * d.air, 62.);
        let cox = v(s * 153., 37., -26.);
        let root = v(s * 91., -33., -21.);
        m.quad(a, b, cox, root, c(0x5c192a));
        taper(m, a, b, 29., 0., pelt);
        taper(m, root, cox, 21., 12., pelt);
        taper(m, cox, b, 13., 0., c(0xa2796e));
        for j in 1..if d.far { 2 } else { 6 } {
            let end = cox.lerp(b, j as f32 / 6.);
            m.tri(a - Vec3::Z * 9., end, end + Vec3::Y * 6., c(0xa54a44));
        }
        let lid = v(s * 48., 17., -109.);
        if d.near {
            let ember = lid + v(4. * d.gaze.x, 2. * d.gaze.y, -5.);
            m.oval(
                ember,
                v(13., 7., 3.),
                rz(s * 0.28),
                9,
                4,
                Mat::eye(0xff8f11, d.shine),
            );
            taper(
                m,
                ember + v(1., 6., -3.),
                ember - v(1., 7., 3.),
                2.3,
                0.3,
                c(BLACK),
            );
            catchlight(m, d, ember + v(4., 1., -4.), 1.9);
            let root = lid + v(-s * 25., 5., -7.);
            crease(
                m,
                [
                    root,
                    root + v(30. * s, 12., -3.),
                    lid + v(s * 28., 11., -1.),
                ],
                3.,
                c(0x471121),
                c(0xbc7c65),
            );
            for k in 0..3 {
                let p = lid + v(19. * s, -4. - k as f32 * 4., -5.);
                taper(
                    m,
                    p,
                    p + v(s * (25. + 6. * k as f32), -7., 15.),
                    1.8,
                    0.,
                    c(0x5e2431),
                );
            }
        }
        hollow(m, d, lid, 26., 11., c(GUM), c(BLACK));
        m.tri(
            lid - v(7., 0., 2.),
            lid + v(7., 0., -2.),
            lid - v(0., 5., 2.),
            Mat::eye(0xff8f11, d.shine),
        );
        let jaw = v(s * 54., -63., -136.);
        let cheek = v(s * 85., -16., -85.);
        m.tri(jaw, cheek, v(0., -41., -139.), c(0x57202b));
        taper(m, cheek, lid + v(-s * 34., 11., 0.), 13., 8., c(0x85443b));
        if !d.far {
            for j in 0..5 {
                let f = j as f32;
                let a = lid + v(s * (f - 2.) * 10., 12., -4.);
                let b = a + v(-s * 14., 39. + 6. * f, 14.);
                m.tri(a, a + Vec3::X * 6., b, c(0x531127));
                let lip = jaw.lerp(v(0., -49., -153.), 0.185 * (f + 1.));
                taper(
                    m,
                    lip,
                    lip + v(-s * 9., -16. - 5. * f, -9.),
                    5.,
                    0.,
                    c(0xa78b71),
                );
            }
        }
        let chin = v(0., -121. - open * 37., -114.);
        m.tri(jaw, chin, v(0., -49., -153.), c(BLACK));
        taper(m, jaw, chin, 13., 10., c(GUM));
        taper(m, jaw, jaw + v(-s * 25., -75., -27.), 17., 0., c(BONE));
        let nose = v(s * 19., -28., -166.);
        taper(m, v(17. * s, -41., -81.), nose, 53., 23., c(0x89514a));
        hollow(m, d, nose - Vec3::Z * 8., 13., 16., c(GUM), c(BLACK));
        m.tri(
            nose + Vec3::X * s * 18.,
            nose - Vec3::X * s * 12.,
            v(s * 11., 103., -94.),
            pelt,
        );
    }
}

fn spitter(m: &mut Mesh, d: &Detail, open: f32) {
    let rind = Mat::flesh(0x52634a);
    let acid = glow(0xbeed32, d.shine);
    pod(m, d, v(0., 24., 22.), v(125., 93., 137.), rind);
    let lip = v(0., -58. + 13. * d.wind, -199. - 54. * open);
    let r = 44. + 18. * d.wind;
    if d.near {
        // The aperture has two alternating rows of inward hooks.
        for i in 0..18 {
            let (x, y) = (i as f32 * TAU / 18.).sin_cos();
            let ray = v(x, y * 0.89, 0.) * r;
            let root = lip + ray * 0.63 - Vec3::Z * 15.;
            let tip = lip + ray * (if i % 2 == 0 { 0.38 } else { 0.49 }) - Vec3::Z * 17.;
            taper(m, root, tip, 4., 0., Mat::eye(0xdbe76a, 0.48 * d.shine));
            if i % 3 == 1 {
                let p = lip + ray * 0.85 - Vec3::Z * 10.;
                m.ball(p, Vec3::splat(4.), 6, 3, Mat::eye(0xb9d53c, 0.27 * d.shine));
                catchlight(m, d, p + v(1., 2., -4.), 1.5);
            }
        }
    }
    m.tube(v(0., -19., -52.), lip, 87., r, 9, rind);
    hollow(m, d, lip - Vec3::Z * 4., r, r * 0.89, c(0x85953d), c(GUM));
    hollow(
        m,
        d,
        lip - Vec3::Z * 8.,
        r * 0.73,
        r * 0.64,
        acid,
        c(0x182609),
    );
    for s in [-1., 1.] {
        let p = v(91. * s, 60., -42.);
        pod(m, d, p, v(57., 61., 65.), rind);
        let lid = p - Vec3::Z * 64.;
        hollow(m, d, lid, 39., 18., c(0x162229), c(BLACK));
        let flash = lid + v(d.gaze.x * 8., d.gaze.y * 4., -4.);
        if d.near {
            let iris = flash - Vec3::Z * 3.;
            m.ball(
                iris,
                v(20., 11., 5.),
                9,
                5,
                Mat::eye(0xc4e328, 0.86 * d.shine),
            );
            m.oval(
                iris - Vec3::Z * 4.,
                v(14., 3.5, 3.),
                rz(s * 0.12),
                7,
                4,
                c(0x112014),
            );
            catchlight(m, d, iris + v(5., 3., -8.), 2.7);
            crease(
                m,
                [
                    lid - v(36., 6., 2.),
                    lid - v(0., 25., 7.),
                    lid + v(36., -6., -2.),
                ],
                4.,
                c(0x22261c),
                c(0x8c9a5d),
            );
        }
        m.tri(
            flash - v(21., 0., 0.),
            flash + v(21., 0., 0.),
            flash - v(0., 6., 0.),
            acid,
        );
        let brow = p + v(s * 22., 34., -45.);
        taper(m, lid - v(41. * s, 1., 0.), brow, 9., 19., rind);
        if !d.far {
            let gland = v(39. * s, 8., -117.);
            for j in 0..4 {
                let f = j as f32;
                let q = gland + v(12. * f * s, 6. * f, -1.);
                let a = lip + v(r * (0.45 + 0.12 * f) * s, r * (0.81 - 0.16 * f), 6.);
                taper(
                    m,
                    q,
                    a,
                    7.,
                    2.,
                    if j % 2 == 0 { c(0x2b3225) } else { c(0x8e9755) },
                );
                let k = lid + v(s * (f - 2.) * 11., -8., 0.);
                m.tri(k, k + Vec3::X * 4., q, c(0x3a2431));
            }
        }
        let sac = v(s * 91., -41., -41.);
        pod(
            m,
            d,
            sac,
            Vec3::splat(67. + 17. * d.wind),
            Mat::flesh(0x96a63a),
        );
        for i in 0..if d.far { 1 } else { 4 } {
            let f = i as f32;
            let a = sac + v(s * (54. - f * 18.), -22. + 14. * f, -52. - 6. * f);
            pod(m, d, a, Vec3::splat(11. + 5. * (f * 5.).cos()), c(0x334127));
        }
        let drip = lip + v(s * r * 0.35, -r * 0.65, -8.);
        let tip = drip + v(5. * (d.phase * 6.).cos(), -29. - 19. * s - 13. * open, 3.);
        taper(m, drip, tip, 5., 1., acid);
        taper(m, tip, tip - Vec3::Y * 12., 6., 0., acid);
    }
}

fn screamer(m: &mut Mesh, d: &Detail, open: f32) {
    let skin = Mat::flesh(0xd1c6b2);
    loft(
        m,
        &[
            (-65., 54., 64., 0.),
            (47., 88., 98., 0.),
            (127., 74., 78., -6.),
            (176., 35., 51., 8.),
        ],
        skin,
    );
    let center = v(0., -70. - 32. * open, -121.);
    let h = 105. + 32. * open;
    let w = 54. + 18. * open;
    if d.near {
        // The folds form a second, contracting opening inside the first.
        let pulse = (d.phase * 12.).sin() * (0.025 + 0.062 * d.wind);
        for i in 0..24 {
            let rim = |u: f32| {
                let (x, y) = (u * TAU / 24.).sin_cos();
                v(x * w, y * h, 0.)
            };
            let f = i as f32;
            let at = center - Vec3::Z * 16.;
            let a = at + rim(f) * 0.84;
            let b = at + rim(f + 1.) * 0.84;
            let q = at + rim(f + 0.5) * (0.54 + pulse);
            m.tri(
                a,
                b,
                q,
                Mat::eye(if i % 2 == 0 { 0x6d1c37 } else { 0x431326 }, 0.16),
            );
            taper(m, a, b, 3.8, 3.7, c(0xa54651));
            if i % 4 == 0 {
                catchlight(m, d, a - Vec3::Z * 4., 2.);
            }
            if !(4..=8).contains(&i) && !(16..=20).contains(&i) {
                continue;
            }
            let p = a.lerp(b, 0.5);
            taper(m, p, p.lerp(q, 0.39) - Vec3::Z * 3., 4.7, 2.5, c(0xc9a382));
        }
    }
    // The larynx pulls down before the call. Tendons run continuously
    // from the temples to the displaced jaw.
    for s in [-1., 1.] {
        let a = v(68. * s, 44., -68.);
        let b = v(s * (w + 8.), center.y, -107.);
        let low = center + v(24. * s, -h, 9.);
        sweep(
            m,
            &[(a, 21.), (b, 16.), (low, 11.), (center - v(0., h, 0.), 9.)],
            c(GUM),
        );
        m.tri(a, b, low + v(0., 10., 68.), skin);
        if !d.far {
            let lid = v(s * 39., 64., -104.);
            if d.near {
                let edge = lid - Vec3::Z * 3.;
                crease(
                    m,
                    [
                        edge - v(28., 0., 0.),
                        edge - v(0., 11., 3.),
                        edge + v(28., 0., 0.),
                    ],
                    5.,
                    c(0x33162a),
                    c(0xb3918a),
                );
                let tear = edge + v(6. * s, -9., -5.);
                taper(m, tear, tear + v(s * 3., -34., -8.), 2.2, 0.6, c(0x810d2d));
                catchlight(m, d, tear - Vec3::Z * 3., 1.7);
            }
            m.tri(
                lid - v(27., 0., 0.),
                lid + v(27., 0., 0.),
                lid - v(1., 9., 2.),
                c(0x60414a),
            );
            for j in 0..6 {
                let a = lid + v((j as f32 - 2.) * 7., -4., 0.);
                m.tri(
                    a,
                    a + Vec3::X * 3.,
                    a - v(0., 14. + 9. * (j as f32 * 5.).sin(), 0.),
                    c(BLOOD),
                );
            }
            for j in 0..3 {
                let a = b + Vec3::Y * 31. * j as f32;
                let tip = low - v(5. * s * j as f32, 0., 19.);
                m.tri(a, a + v(4. * s, 0., -8.), tip, c(MARROW));
            }
        }
    }
    hollow(m, d, center, w + 8., h + 9., c(0x993141), c(GUM));
    hollow(m, d, center - Vec3::Z * 6., w, h, c(0x390c1e), c(BLACK));
    if !d.tiny {
        // Paired vocal folds recede down the throat.
        let throat = center - Vec3::Z * 12.;
        for s in [-1., 1.] {
            let a = throat + v(8. * s, 24., -2.);
            let b = throat + v(s * (9. + open * 11.), -16., -2.);
            let tip = throat + v(2. * s, -60., 0.);
            m.tri(a, b, tip, glow(0x7e1424, 0.22 * d.shine));
            m.tri(a, b, b + Vec3::X * s * 9., c(0x351125));

            let a = center + v(s * w * 0.7, 24., -10.);
            m.tri(
                a,
                a + Vec3::X * s * 4.,
                center + v(s * w * 0.5, -h * 0.65, -9.),
                c(0x92736b),
            );
        }
    }
}

fn bulwark(m: &mut Mesh, d: &Detail) {
    loft(
        m,
        &[
            (-99., 80., 84., -5.),
            (61., 111., 109., 1.),
            (117., 89., 81., 9.),
        ],
        c(0x3d2933),
    );
    let shell = Mat::metal(0x2b3442);
    loft(
        m,
        &[
            (61., 132., 148., -8.),
            (119., 125., 118., -1.),
            (161., 72., 92., 5.),
        ],
        shell,
    );
    let trim = iron(d);
    m.cuboid(v(0., 60., -153.), v(211., 18., 18.), trim);
    m.cuboid(v(0., -2., -126.), v(215., 119., 28.), Mat::metal(0x101825));
    // Fingers trapped behind the fractured riot visor.
    for s in [-1., 1.] {
        m.obox(v(109. * s, -1., -55.), v(40., 173., 102.), rx(-0.1), shell);
        let edge = v(s * 109., 52., -153.);
        let crack = v(s * 23., 12. - s * 26., -149.);
        let low = v(s * 99., -79., -139.);
        if d.near {
            // Splinters on the broken visor catch a second copy of its red eye.
            let glass = Mat::metal(0x93bdc4);
            for j in 0..4 {
                let t = 0.13 + j as f32 * 0.19;
                let root = crack.lerp(edge, t) - Vec3::Z * 4.;
                let tip = root + v(-s * (7. + 4. * (t * 8.).cos()), 8. + 7. * t, -4.);
                m.tri(root, tip, root.lerp(edge, 0.12), glass);
                let glint = root.lerp(tip, 0.44) - Vec3::Z * 2.;
                m.tri(
                    glint,
                    glint + Vec3::X * 3.,
                    tip - Vec3::Z * 3.,
                    Mat::eye(0xf94b1a, d.shine * 0.33),
                );
                let scratch = crack.lerp(low, t) - Vec3::Z * 4.;
                taper(m, scratch, scratch + v(17. * s, 12., 2.), 1.7, 0., glass);
            }
            let brow = edge + v(-s * 15., 11., -12.);
            taper(
                m,
                brow,
                brow - v(78. * s, 0., 0.),
                1.7,
                1.,
                Mat::metal(0xf1b474),
            );
        }
        m.tri(edge, crack, low, Mat::metal(0x536270));
        m.tri(edge, v(0., 52., -155.), crack, Mat::metal(0x35455b));
        taper(m, edge, crack, 3., 1., c(SKIN));
        taper(m, low, crack, 4., 1., c(0x899896));
        m.tube(
            v(111. * s, 47., -76.),
            v(138. * s, 47., -76.),
            25.,
            25.,
            7,
            trim,
        );
        if d.far {
            continue;
        }
        nightmare::split(m, crack - Vec3::Z * 9., edge - v(0., 28., 7.), 3.);
        for i in 0..3 {
            let f = i as f32;
            let a = v(s * (14. + 15. * f), -91., -92.);
            let k = a + v(s * 3., 42. + f * 4., -58.);
            let tip = k + v(s * 12., 39. - f * 8., -21.);
            if d.near {
                let nail = tip.lerp(k, 0.26) - Vec3::Z * 8.;
                m.oval(nail, v(5., 9., 2.), rz(-s * 0.29), 7, 4, c(0x977272));
                m.oval(
                    nail - Vec3::Z * 2.,
                    v(3.6, 6., 1.),
                    rz(-s * 0.29),
                    6,
                    3,
                    c(0xd6ccac),
                );
                m.ball(k, v(11., 10., 11.), 7, 4, c(0x957779));
                let fold = k - Vec3::Z * 11.;
                taper(
                    m,
                    fold - Vec3::X * 7.,
                    fold + Vec3::X * 7.,
                    1.9,
                    0.7,
                    c(0x502942),
                );
            }
            taper(m, a, k, 13., 10., c(BRUISE));
            taper(m, k, tip, 10., 7., c(SKIN));
            taper(m, tip, tip + v(6. * s, 6., 7.), 8., 0., c(BLOOD));
        }
    }
    m.tri(
        v(-17., 11., -141.),
        v(31., 19., -141.),
        v(1., 4., -142.),
        glow(0xf33611, d.shine),
    );
    if d.near {
        let at = v(4. + d.gaze.x * 5., 13. + d.gaze.y * 3., -145.);
        m.oval(
            at,
            v(17., 8., 3.),
            rz(0.17),
            10,
            5,
            Mat::eye(0xeb310d, d.shine),
        );
        m.ball(at - Vec3::Z * 3., v(6., 7., 2.), 8, 4, c(0x380910));
        catchlight(m, d, at + v(3., 4., -6.), 2.5);
    }
}

fn bloater(m: &mut Mesh, d: &Detail, breath: f32) {
    let swollen = Mat::flesh(0xae7f7d);
    pod(m, d, v(0., 12., 8.), v(145., 145., 146.), swollen);
    let pinch = v(-d.side * 32., 39., -140.);
    // The face is crushed into the last patch of skin between the sacs.
    for s in [-1., 1.] {
        let eye = pinch + v(s * 27., 3., 0.);
        if d.near {
            let line = eye - v(0., 4., 6.);
            let depth = if s == d.side { 6. } else { 3. };
            m.oval(
                line,
                v(15., depth, 5.),
                rz(s * 0.17),
                9,
                5,
                Mat::eye(0xdeb3a0, 0.19 * d.shine),
            );
            m.ball(
                line + v(-3. * s, 0., -5.),
                v(4., depth, 2.),
                7,
                4,
                c(0x401623),
            );
            catchlight(m, d, line + v(-s * 4., 1., -7.), 1.6);
            crease(
                m,
                [
                    line - v(19., 0., 0.),
                    line - v(2., 18., 5.),
                    line + v(20., 2., 0.),
                ],
                5.,
                c(0x702839),
                c(0xd39d8a),
            );
        }
        m.tri(
            eye - Vec3::X * 19.,
            eye + Vec3::X * 19.,
            eye - v(0., 7., 2.),
            c(GUM),
        );
        taper(
            m,
            eye + v(-18., 8., 0.),
            eye + v(17., 9., 0.),
            9.,
            11.,
            swollen,
        );
        let n = if s == d.side { 3 } else { 2 };
        for j in 0..n {
            let f = j as f32;
            let r = 53. + 14. * (f * 2. + s).sin() + 4. * breath;
            let p = v(
                s * (78. + 30. * (2. * f).sin()),
                -58. + 65. * f,
                -86. + f * 8.,
            );
            pod(
                m,
                d,
                p,
                Vec3::splat(r),
                if j % 2 == 0 {
                    Mat::flesh(0x915467)
                } else {
                    swollen
                },
            );
            if !d.far {
                nightmare::split(m, p - v(19., 27., r), p + v(15., 26., -r), 2.);
                for k in 0..if d.near { 4 } else { 1 } {
                    let z = k as f32 * 1.96;
                    if d.near {
                        let ray = v(z.cos(), z.sin(), 0.);
                        let pock = p + ray * 22. - Vec3::Z * (r * 0.9 + 8. + 4. * z.sin());
                        m.ball(pock, v(3., 3., 1.6), 6, 3, c(0x6e2b3e));
                        catchlight(m, d, pock + v(2., 3., -1.), 1.6);
                        let kink = p + ray * 33. + v(3., -3., -r * 0.85);
                        taper(m, pock + Vec3::Z * 4., kink, 1.9, 1.5, c(0x812443));
                        taper(
                            m,
                            kink,
                            p + ray * (r * 0.87) - Vec3::Z * r * 0.56,
                            1.5,
                            0.,
                            c(0x812443),
                        );
                    }
                    m.ball(
                        p + v(22. * z.cos(), 22. * z.sin(), -r * 0.9),
                        Vec3::splat(8. + 4. * z.sin()),
                        5,
                        3,
                        Mat::flesh(0xdeb881),
                    );
                }
            }
        }
    }
    let lip = pinch - v(0., 44., 5.);
    if d.near {
        let edge = lip - Vec3::Z * 5.;
        crease(
            m,
            [
                edge - v(32., 0., 0.),
                edge - v(0., 34., 4.),
                edge + v(30., 2., 0.),
            ],
            5.,
            c(0x730e2e),
            c(0xcc7968),
        );
        for i in 0..5 {
            let p = edge + v(-21. + 10. * i as f32, 9., -1.);
            taper(
                m,
                p,
                p + v(2., -9. - 3. * (i as f32 * 4.).sin(), -1.),
                3.7,
                3.,
                c(0xc69e80),
            );
        }
    }
    hollow(m, d, lip, 32., 23., c(0x752438), c(0x330c1c));
    seam(
        m,
        d,
        lip - v(25., 0., 2.),
        lip + v(25., 9., -3.),
        4.,
        c(0xaca095),
    );
    let nostril = pinch - v(0., 19., 5.);
    taper(m, pinch, nostril, 8., 17., swollen);
    taper(m, nostril, nostril - v(0., 1., 11.), 14., 9., c(GUM));
    if !d.far {
        seam(
            m,
            d,
            pinch + v(26., 10., -3.),
            v(-d.side * 17., 131., -76.),
            3.,
            c(0x57343b),
        );
        for j in 0..5 {
            let f = j as f32;
            let p = v(d.side * (65. - 11. * f), 106. + 7. * f, -42.);
            m.ball(
                p,
                Vec3::splat(38. - 3. * f + breath * 3.),
                6,
                4,
                if j == 2 {
                    Mat::flesh(0x936053)
                } else {
                    swollen
                },
            );
        }
    }
}

fn reaper(m: &mut Mesh, d: &Detail, open: f32) {
    // An executioner's cowl and an eroded maxilla. No lower jaw.
    loft(
        m,
        &[
            (-111., 62., 72., 10.),
            (41., 106., 114., 6.),
            (156., 97., 75., 53.),
            (200., 37., 39., 144.),
        ],
        c(HAIR),
    );
    let skull = c(0xc4b99c);
    for s in [-1., 1.] {
        let brow = v(0., 56., -125.);
        let edge = v(s * 102., 62., -111.);
        let temple = v(s * 88., -16., -83.);
        let gum = v(s * 51., -76., -153.);
        let bridge = v(0., -7., -157.);
        let nose = v(s * 18., -64., -163.);
        if d.near {
            // The cowl is empty. Deep orbital ledges and a sliver of cold
            // reflection leave a hollow instead of a pair of living eyes.
            let socket = v(49. * s, 21., -128.);
            m.oval(socket, v(34., 27., 9.), rz(s * 0.25), 10, 5, c(0x03020b));
            let corner = bridge + v(17. * s, 22., 7.);
            let outer = temple + v(-8. * s, 41., -34.);
            crease(
                m,
                [corner, socket - v(0., 51., 20.), outer],
                6.,
                c(0x5c4740),
                c(0xbaa58a),
            );
            crease(
                m,
                [corner, socket + v(-8. * s, 48., -7.), outer],
                4.,
                c(0x241c29),
                c(0x59454b),
            );
            let frost = socket + v(3. * s, -9., -11.);
            m.tri(
                frost - Vec3::X * 8.,
                frost + Vec3::X * 9.,
                frost - v(s * 5., 2., 0.5),
                Mat::eye(0x91a4bb, 0.26 * d.shine),
            );
            let split = nose + v(7. * s, 6., -2.);
            nightmare::split(m, split, split + v(26. * s, 32., 13.), 2.);
            for i in 0..5 {
                let t = (i as f32 + 0.5) / 5.;
                let root = v(0., -74., -175.).lerp(gum, t);
                let web = root + v(1., 14. + 6. * (i as f32 * 2.).cos(), 1.);
                taper(m, root, web, 5., 2., c(0x927c60));
                m.tri(
                    web,
                    root - v(2., 1., 6.),
                    root + v(3., 0., -7.),
                    c(0xe7d6b7),
                );
            }
            for k in 0..4 {
                let pt = brow.lerp(edge, 0.17 + 0.21 * k as f32) - Vec3::Z * 8.;
                taper(
                    m,
                    pt - Vec3::X * 4.,
                    pt + Vec3::X * 4.,
                    1.2,
                    1.2,
                    c(0xb99567),
                );
            }
        }
        m.tri(brow, edge, temple, c(0x05030a));
        m.tri(brow, bridge, temple, c(BLACK));
        m.tri(bridge, nose, v(0., -74., -177.), c(BLACK));
        m.quad(bridge, temple, gum, nose, skull);
        m.tri(brow, bridge, bridge + v(s * 32., 3., 21.), skull);
        taper(m, temple, gum, 19., 10., c(MARROW));
        let hood = v(s * 132., -88., -89.);
        let end = hood + v(s * 32., -199., 93. + open * 53.);
        m.tri(brow, edge, v(0., 151., -62.), c(INK));
        m.quad(edge, hood, end, v(s * 103., 96., 128.), c(INK));
        m.tri(edge, hood, temple, c(HAIR));
        taper(m, edge, brow, 8., 3., c(OXIDE));
        taper(m, edge, hood, 7., 2., c(BLOOD));
        if d.tiny {
            continue;
        }
        for i in 0..5 {
            let a = v(0., -74., -175.).lerp(gum, 0.1 + 0.2 * i as f32);
            taper(
                m,
                a,
                a + v(
                    s * 4.,
                    if i == 3 { -57. } else { -24. + i as f32 * 2. },
                    -4.,
                ),
                8.,
                if i == 3 { 0. } else { 4. },
                skull,
            );
        }
        for i in 0..3 {
            let a = hood + v(-s * 12. * i as f32, 0., 13. * i as f32);
            m.tri(
                a - Vec3::X * 14.,
                a + Vec3::X * 9.,
                end + v(22. * i as f32 * s, 61. * i as f32, -43.),
                c(0x301727),
            );
        }
    }
}

fn warden(m: &mut Mesh, d: &Detail) {
    // Three rangefinders articulate on a single gimbal.
    loft(
        m,
        &[
            (-131., 48., 65., -23.),
            (-17., 91., 102., 0.),
            (113., 97., 106., 11.),
            (139., 65., 79., 20.),
        ],
        Mat::metal(0x293445),
    );
    let steel = c(STEEL);
    m.push(
        v(0., 18., -115.),
        ry(-0.45 * d.gaze.x) * rx(0.33 * d.gaze.y),
        1.,
    );
    m.cuboid(Vec3::ZERO, v(166., 55., 85.), c(INK));
    for i in -1..=1 {
        let p = v(i as f32 * 55., 0., -38.);
        if d.near {
            // Independent camera shutters stop down before the barrage.
            let lens = p - Vec3::Z * 33.;
            let aperture = 7. + 3. * (d.phase * 2. + i as f32).sin() - 2. * d.wind;
            for k in 0..8 {
                let a = (k as f32 + d.wind * 0.67) * TAU / 8.;
                let ray = |angle: f32| v(angle.cos(), angle.sin(), 0.);
                m.quad(
                    lens + ray(a) * 14.,
                    lens + ray(a + 0.785) * 14.,
                    lens + ray(a + 1.12) * aperture,
                    lens + ray(a + 0.335) * aperture,
                    if k % 2 == 0 {
                        Mat::metal(0x275668)
                    } else {
                        c(0x14293a)
                    },
                );
                let pin = lens + ray(a) * 21.;
                taper(m, pin, pin - ray(a) * 3., 1.1, 0.7, Mat::metal(0x94bfca));
            }
            m.ball(lens, v(aperture, aperture, 2.), 8, 4, c(0x091321));
            catchlight(m, d, lens + v(3., 3., -3.), 2.2);
        }
        if !d.far {
            m.tube(p, p - Vec3::Z * 26., 26., 24., 8, steel);
        }
        hollow(
            m,
            d,
            p - Vec3::Z * 28.,
            22.,
            22.,
            c(BLACK),
            Mat::eye(0x48d8ff, d.shine),
        );
    }
    m.pop();
    for s in [-1., 1.] {
        let p = v(91. * s, 62., 0.);
        taper(m, p, p + v(21. * s, 108. + s * 27., 47.), 13., 5., steel);
        let base = v(54. * s, -58., -88.);
        let link = v(93. * s, -136., -58.);
        if d.near {
            let cheek = v(57. * s, -59., -112.);
            m.tube(cheek, cheek - Vec3::Z * 6., 16., 16., 8, steel);
            for k in 0..4 {
                let p = cheek + v(0., -8. + 5. * k as f32, -7.);
                m.beam(p - Vec3::X * 9., p + Vec3::X * 9., 2., 2., c(0x07121c));
            }
        }
        sweep(
            m,
            &[
                (base, 26.),
                (link, 22.),
                (v(114. * s, -197., 84.), 15.),
                (v(s * 46., -198., 163.), 11.),
            ],
            c(INK),
        );
        for i in 0..if d.far { 0 } else { 5 } {
            let a = base.lerp(link, 0.17 * i as f32);
            m.tube(
                a,
                a + v(4. * s, -9., 3.),
                27.,
                27.,
                6,
                if i == 1 { glow(0x61d6df, 1.) } else { steel },
            );
        }
        m.tri(
            v(0., 67., -112.),
            p + v(0., 65., -79.),
            v(s * 89., 54., -123.),
            iron(d),
        );
        m.tri(v(0., -17., -147.), base, v(0., -121., -112.), c(0x7a6c61));
        if !d.far {
            for i in 0..4 {
                let f = i as f32;
                let p = v(0., -46. - f * 16., -141. + f * 5.);
                m.tri(
                    p,
                    p - Vec3::Y * 7.,
                    p + v(s * (39. - f * 5.), -7., 29.),
                    c(0x311927),
                );
            }
        }
    }
}

fn medic(m: &mut Mesh, d: &Detail, open: f32) {
    let gauze = Mat::cloth(0xb3d2c5);
    loft(
        m,
        &[
            (-122., 43., 74., -23.),
            (-33., 84., 93., -11.),
            (75., 97., 104., 1.),
            (128., 68., 77., 15.),
        ],
        Mat::flesh(0xbca9a4),
    );
    m.obox(v(0., 132., 12.), v(221., 85., 173.), rx(0.21), c(BONE));
    for size in [v(74., 20., 6.), v(20., 61., 6.)] {
        m.cuboid(v(0., 137., -86.), size, c(0x8a1427));
    }
    for s in [-1., 1.] {
        let a = v(10. * s, 17., -108.);
        let b = v(74. * s, 22., -98.);
        if d.near {
            // Stitches bridge thick, closed lids. The suture holes track
            // the spacing used by the thread rather than forming eyelashes.
            let dark = c(0x652039);
            let scar = c(0xbc8176);
            let mid = a.lerp(b, 0.47);
            crease(m, [a, mid + v(0., 21., -6.), b], 7., dark, scar);
            crease(m, [a, mid - v(1., 20., 6.), b], 5., dark, c(0xc89b98));
            for i in 0..6 {
                let p = a.lerp(b, (i as f32 + 0.5) / 6.) - Vec3::Z * 5.;
                let needle = v(1.6, s * (6. + (i as f32 * 3.7).sin()), 0.);
                let k = p + needle;
                let l = p - needle;
                m.ball(k, v(2., 2., 1.), 5, 3, dark);
                m.ball(l, v(2., 2., 1.), 5, 3, dark);
                taper(m, k, l, 1.4, 1.2, c(0x271428));
                if i == 1 || i == 4 {
                    let drop = p + v(0., -7., 0.);
                    taper(
                        m,
                        drop,
                        drop - v(s * 2., 10. + i as f32 * 3., 3.),
                        2.,
                        0.6,
                        c(0x933047),
                    );
                }
            }
            let brow = mid + v(0., 25., -3.);
            crease(
                m,
                [a + v(0., 25., 2.), brow + Vec3::Y * 9., b + v(0., 12., 4.)],
                3.,
                c(0x442435),
                c(0x88535a),
            );
        }
        seam(m, d, a, b, 3., c(0x371622));
        let ear = v(95. * s, -16., -4.);
        let chin = v(0., -119. - 8. * open, -118.);
        let lip = v(0., -22., -142.);
        m.quad(
            lip,
            v(77. * s, -13., -104.),
            v(64. * s, -95., -82.),
            chin,
            gauze,
        );
        taper(m, lip, ear, 7., 4., c(BONE));
        taper(m, chin, ear, 9., 5., gauze);
        let port = v(s * 43., -60., -127.);
        if d.near {
            let gasket = port - Vec3::Z * 23.;
            rim(m, d, gasket, 17., 3., Mat::metal(0x8fa3a6));
            m.ball(gasket, v(11., 11., 2.), 8, 4, c(0x10212b));
            for i in 0..3 {
                let p = gasket + v(0., 5. * i as f32 - 5., -3.);
                m.beam(
                    p - Vec3::X * 9.,
                    p + Vec3::X * 9.,
                    2.,
                    1.,
                    Mat::metal(0x78a6a5),
                );
            }
            let fold = lip.lerp(chin, 0.63);
            for i in 0..4 {
                let p = fold + v((8. + 8. * i as f32) * s, -9., 3. * i as f32);
                taper(
                    m,
                    p,
                    p + v(5. * s, -16. - i as f32 * 3., 7.),
                    1.,
                    0.4,
                    c(0x839f93),
                );
            }
        }
        sweep(
            m,
            &[
                (port, 14.),
                (port + v(42. * s, -39., -32.), 13.),
                (v(142. * s, -155., -12.), 11.),
                (v(206. * s, -115., 115.), 9.),
            ],
            c(0x307771),
        );
        if d.far {
            continue;
        }
        m.tube(port, port - Vec3::Z * 21., 22., 19., 8, c(STEEL));
        for i in 0..3 {
            let p = lip.lerp(chin, 0.15 + 0.22 * i as f32);
            taper(
                m,
                p,
                p + v((74. - 10. * i as f32) * s, 6., 28.),
                3.,
                1.,
                c(0x618684),
            );
        }
        for i in 0..6 {
            let a = v((91. + 3. * i as f32) * s, 83., -30. + 18. * i as f32);
            m.tri(
                a - Vec3::X * 12.,
                a + Vec3::X * 18.,
                a + v(s * 12., -206. - 51. * (2. * i as f32).cos(), 6.),
                c(0x402a34),
            );
        }
    }
    m.tri(
        v(-11., -25., -144.),
        v(19., -22., -143.),
        v(-7., -97., -138.),
        c(BLOOD),
    );
}

fn crusher(m: &mut Mesh, d: &Detail, open: f32) {
    let rock = Mat::flesh(0x83736b);
    loft(
        m,
        &[
            (-104., 98., 80., -16.),
            (16., 124., 124., 7.),
            (98., 104., 107., 18.),
            (136., 58., 76., 14.),
        ],
        rock,
    );
    let jaw = v(0., -102. - 22. * open, -128.);
    m.obox(jaw, v(236., 86., 101.), rx(0.18), Mat::flesh(0x694843));
    m.obox(v(0., 28., -99.), v(203., 74., 76.), rx(-0.26), rock);
    for s in [-1., 1.] {
        let snout = v(27. * s, -26., -171.);
        taper(m, v(0., 0., -88.), snout, 54., 26., c(0x71363a));
        hollow(m, d, snout - v(0., 0., 11.), 14., 16., c(GUM), c(BLACK));
        let tusk = jaw + v(91. * s, 12., -16.);
        sweep(
            m,
            &[
                (tusk, 34.),
                (tusk + v(32. * s, 52., -29.), 23.),
                (tusk + v(37. * s, 109., -32.), 15.),
                (tusk + v(13. * s, 161., -8.), 0.),
            ],
            c(MARROW),
        );
        let brow = v(79. * s, 70., -97.);
        if d.near {
            // Two beady eyes embedded in horizontal fissures in the brow.
            let eye = v(61. * s, 40., -145.);
            m.oval(eye, v(21., 8., 4.), rz(0.28 * s), 9, 4, c(0x180c18));
            let pupil = eye + v(4. * d.gaze.x, 2. * d.gaze.y, -5.);
            m.ball(
                pupil,
                v(6., 6., 3.),
                7,
                4,
                Mat::eye(0xd98758, 0.37 * d.shine),
            );
            m.ball(pupil - Vec3::Z * 3., v(3., 4., 1.), 6, 3, c(BLACK));
            catchlight(m, d, pupil + v(2., 2., -4.), 1.8);
            crease(
                m,
                [
                    eye - v(s * 34., 3., 0.),
                    eye + v(s * 6., 9., -8.),
                    eye + v(36. * s, 17., 3.),
                ],
                5.,
                c(0x3e222a),
                c(0x937870),
            );
            let socket = snout - Vec3::Z * 15.;
            crease(
                m,
                [
                    socket - v(15., 0., 0.),
                    socket + v(3., 26., -5.),
                    socket + Vec3::X * 15.,
                ],
                4.,
                c(0x5d2628),
                c(0xb88477),
            );
            for k in 0..4 {
                let pin = tusk + v((25. + 2.2 * k as f32) * s, 42. + 13. * k as f32, -51.);
                taper(
                    m,
                    pin - v(s * 13., 0., 0.),
                    pin + v(s * 15., -4., 1.),
                    2.,
                    1.,
                    c(0x816856),
                );
            }
            let base = jaw + v(6. * s, 29., -54.);
            crease(
                m,
                [
                    base,
                    base + v(29. * s, -4., -11.),
                    base + v(68. * s, 5., 1.),
                ],
                6.,
                c(0x3f1321),
                c(0x9a4447),
            );
        }
        taper(m, brow, brow + v(s * 54., 97., 37.), 31., 10., c(OXIDE));
        m.tri(
            v(s * 19., 40., -141.),
            v(s * 102., 63., -130.),
            v(s * 70., 26., -143.),
            c(BLACK),
        );
        if !d.far {
            nightmare::split(m, brow - v(0., 0., 37.), v(21. * s, 114., -89.), 6.);
            for i in 0..3 {
                let a = jaw + v(s * (13. + 21. * i as f32), 36., -52.);
                taper(
                    m,
                    a,
                    a + v(s * 6., 24. + i as f32 * 6., -11.),
                    12.,
                    7.,
                    c(0x958373),
                );
                let p = a - v(0., 24., 2.);
                m.tri(p, p + Vec3::X * 6., p - v(8., 48., 2.), c(GUM));
            }
        }
    }
}

fn ghost(m: &mut Mesh, d: &Detail, breath: f32) {
    // A face struggling through two layers of a winding sheet.
    let linen = Mat::cloth(0xc6c5d4);
    let fold = Mat::cloth(0x827b9d);
    loft(
        m,
        &[
            (-139., 63., 73., -32.),
            (-18., 96., 104., 0.),
            (97., 93., 107., 8.),
            (155., 54., 67., 7.),
        ],
        linen,
    );
    let nose = v(0., -26., -149. - 8. * breath);
    let brow = v(0., 49., -125.);
    let lip = v(0., -67., -124.);
    for s in [-1., 1.] {
        let temple = v(101. * s, 33., -57.);
        let cheek = v(63. * s, -32., -110.);
        if d.near {
            // Distort the fabric over the sockets, with a thin lavender
            // line of light escaping through the pleat at the waterline.
            let fold_at = v(39. * s, 14. + 2. * breath, -118.);
            let inner = fold_at + v(-23. * s, 5., -10.);
            let outer = fold_at + v(29. * s, -6., 4.);
            crease(
                m,
                [inner, fold_at + v(0., -15., -10.), outer],
                6.,
                c(0x463757),
                fold,
            );
            crease(
                m,
                [inner, fold_at + v(0., 14., -9.), outer],
                4.,
                fold,
                linen,
            );
            let glimmer = fold_at - v(0., 2., 10.);
            m.tri(
                glimmer - Vec3::X * 11.,
                glimmer + Vec3::X * 12.,
                glimmer - v(2., 4., 1.),
                Mat::eye(0xd9c6ff, 0.36 * d.shine),
            );
            for i in 0..3 {
                let t = (i as f32 + 1.) * 0.23;
                let anchor = lip.lerp(cheek, t) - Vec3::Z * 4.;
                let end = anchor + v(s * (7. + i as f32 * 3.), -45. + 14. * t, 14.);
                crease(
                    m,
                    [anchor, anchor.lerp(end, 0.58) - v(2. * s, 0., 4.), end],
                    3.,
                    fold,
                    linen,
                );
            }
            let gap = lip - Vec3::Z * 5.;
            let hem = gap + v(s * 22., 4., 2.);
            let draw = gap - v(0., 12. + breath * 6., 0.);
            m.tri(gap, hem, draw, c(0x40314e));
            crease(m, [draw, draw + v(s * 14., -6., -3.), hem], 3., fold, linen);
        }
        m.tri(temple, brow, nose, linen);
        m.tri(temple, cheek, nose, fold);
        m.tri(cheek, nose, lip, linen);
        m.tri(cheek, lip, v(s * 38., -131., -107.), fold);
        let point = v(0., 208., -28.);
        let side = v(136. * s, 32., -89.);
        let hem = v(s * (159. + breath * 17.), -234., 69.);
        m.tri(point, side, v(0., 104., -145.), linen);
        m.tri(side, point, v(s * 117., -81., 151.), fold);
        m.quad(side, temple, hem, v(s * 117., -81., 151.), linen);
        taper(m, side, hem, 12., 0., glow(0x9271c4, 0.6));
        for i in 0..if d.far { 1 } else { 5 } {
            let f = i as f32;
            let p = v(s * (21. + 13. * f), 78. - 10. * f, -118. + 3. * f);
            let end = p + v(s * 13., -62. - 4. * f, -6.);
            m.tri(p, p + Vec3::X * s * 7., end, fold);
            m.tri(p, p - Vec3::X * s * 9., end, c(0xe3dfdc));
        }
    }
    m.tri(
        lip - v(17., 0., 3.),
        lip + v(21., 4., -3.),
        lip - v(3., 5., 3.),
        c(0x40314e),
    );
}
