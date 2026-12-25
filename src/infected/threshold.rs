//! The seventh hand works the latch. Modelled in millimetres, with all
//! contact points measured from the moving lock stile, not from the spine.
use super::{auntie::Portrait, lure::cord, *};

const OAK: Mat = Mat::cloth(0x51372e);
const STAIN: Mat = Mat::cloth(0x31222a);
const GRAIN: Mat = Mat::skin(0x735447);
const CHIP: Mat = Mat::skin(0xb28962);
const GOLD: Mat = Mat::metal(0xcc964c);
const AGED: Mat = Mat::metal(0x805438);
const WELL: Mat = Mat::skin(0x140f19);
const WOOL: Mat = Mat::cloth(0x252634);
const TUCK: Mat = Mat::cloth(0x15131f);
const SEAM: Mat = Mat::cloth(0x42404a);
const WAX: Mat = Mat::skin(0xc09e90);
const LIVER: Mat = Mat::skin(0x80525a);
const HINGE: Vec3 = v(392., 0., 113.);
const LEAF: f32 = 782.;

struct Rig {
    near: bool,
    far: bool,
    t: f32,
    life: f32,
    wind: f32,
    impact: f32,
    hide: f32,
    gait: f32,
    recoil: f32,
    angle: f32,
    attack: f32,
}

impl Rig {
    fn n(&self, high: usize, med: usize, low: usize) -> usize {
        if self.near {
            high
        } else if self.far {
            low
        } else {
            med
        }
    }
    fn wave(&self, rate: f32) -> f32 {
        (self.t * rate).sin() * self.life
    }
    fn turn(&self) -> Quat {
        ry(-self.angle)
    }
    fn edge(&self) -> Vec3 {
        HINGE - self.turn() * Vec3::X * LEAF
    }
}

// Mitred, stepped mouldings. The section is a series of (inset, relief)
// samples. Travelling around the corners leaves no end grain poking through.
fn mould(m: &mut Mesh, center: Vec3, w: f32, h: f32, section: &[(f32, f32, Mat)]) {
    let ring = |inset: f32, relief: f32| {
        let (x, y) = (w * 0.5 - inset, h * 0.5 - inset);
        [(-x, -y), (-x, y), (x, y), (x, -y)].map(|(a, b)| center + v(a, b, -relief))
    };
    let mut a = ring(section[0].0, section[0].1);
    for &(x, z, mat) in &section[1..] {
        let b = ring(x, z);
        for j in 0..4 {
            let k = (j + 1) % 4;
            m.quad(a[j], a[k], b[k], b[j], mat);
        }
        a = b;
    }
}

// Scratches follow the timber even when the door is moving.
fn grain(m: &mut Mesh, at: Vec3, w: f32, h: f32, count: usize) {
    for i in 0..count {
        let k = i as f32 + at.x * 0.33 + at.y;
        let t = (k * 1.751).sin();
        let u = (k * 5.117).cos();
        let l = h * (0.007 + 0.115 * t.powi(4));
        let p = at + v((k * 7.37).sin() * 0.483 * w, u * (h * 0.5 - l), -0.65);
        let dy = v(0.022 * t * l, l, 0.);
        let dx = v(0.6 + 1.8 * u * u, 0., 0.);
        let tint = match i % 11 {
            0 => CHIP,
            1..=5 => STAIN,
            _ => GRAIN,
        };
        m.tri(p - dy, p - dx, p + dy, tint);
        if i % 4 == 0 {
            m.tri(p + dy, p + dx, p - dy * 0.7, tint);
        }
    }
}

fn casing(m: &mut Mesh, d: &Rig) {
    // The figure stands on the well-worn section of the sill.
    m.cuboid(v(0., 1194., 193.), v(820., 2248., 9.), Mat::cavity());
    m.cuboid(v(0., 34., 318.), v(972., 68., 584.), STAIN);
    m.cuboid(v(0., 68., 318.), v(957., 14., 566.), OAK);
    m.cuboid(v(0., 29., 27.), v(978., 13., 14.), GRAIN);
    for s in [-1., 1.] {
        m.cuboid(v(445. * s, 1199., 147.), v(86., 2256., 135.), STAIN);
    }
    m.cuboid(v(0., 2348., 147.), v(976., 64., 135.), OAK);
    if d.far {
        return;
    }
    mould(
        m,
        v(0., 1221., 79.),
        974.,
        2316.,
        &[
            (0., 0., STAIN),
            (7., 10., GRAIN),
            (13., 10., CHIP),
            (15., 5., OAK),
            (23., 8., STAIN),
            (52., 14., OAK),
            (57., 11., GRAIN),
            (64., 3., WELL),
            (70., 7., STAIN),
            (76., 10., GRAIN),
            (82., 6., OAK),
            (85., 0., STAIN),
        ],
    );
    for s in [-1., 1.] {
        m.cuboid(v(405. * s, 1197., 206.), v(27., 2242., 27.), OAK);
        if d.near {
            grain(m, v(s * 445., 1210., 64.), 33., 2234., 77);
        }
    }
    for y in [316., 1190., 2118.] {
        m.cuboid(v(401., y, 96.), v(35., 126., 34.), AGED);
        m.tube(
            v(393., y - 72., 76.),
            v(393., y + 72., 76.),
            14.,
            14.,
            9,
            GOLD,
        );
        for sign in [-1., 1.] {
            m.ball(v(393., y + sign * 72., 76.), v(16., 12., 16.), 7, 4, AGED);
        }
    }
}

fn door(m: &mut Mesh, d: &Rig) {
    m.cuboid(v(391., 1198., 0.), v(LEAF, 2232., 51.), OAK);
    for y in [667., 1735.] {
        let h = if y < 1100. { 944. } else { 953. };
        let at = v(391., y, -26.);
        m.cuboid(at, v(560., h, 9.), STAIN);
        if !d.far {
            mould(
                m,
                at,
                583.,
                h + 25.,
                &[
                    (0., 0., OAK),
                    (8., 6., GRAIN),
                    (14., 14., OAK),
                    (18., 15., CHIP),
                    (24., 10., GRAIN),
                    (33., 5., WELL),
                    (40., 8., STAIN),
                    (47., 12., GRAIN),
                    (52., 13., OAK),
                ],
            );
            for j in 0..6 {
                let mid = at + v((j as f32 - 2.5) * 80., 0., -9.);
                m.cuboid(
                    mid,
                    v(79., h - 77., 8.),
                    Mat::cloth([0x47312c, 0x49312a, 0x432e2b][j % 3]),
                );
                if d.near {
                    grain(m, mid - Vec3::Z * 4., 76., h - 80., 47);
                }
            }
            m.cuboid(v(391., y, 26.), v(539., h, 7.), STAIN);
        }
    }
    for x in [49., 733.] {
        m.cuboid(v(x, 1198., -28.), v(98., 2232., 10.), OAK);
        m.cuboid(v(x - 42., 1198., -33.), v(5., 2228., 4.), GRAIN);
        if d.near {
            grain(m, v(x, 1198., -33.), 90., 2216., 146);
        }
    }
    if d.far {
        return;
    }
    // A tarnished room number and two slotted fasteners.
    let plaque = v(391., 2004., -43.);
    m.cuboid(plaque, v(216., 82., 9.), AGED);
    m.cuboid(plaque - Vec3::Z * 5., v(206., 72., 4.), STAIN);
    for side in [-1., 1.] {
        let p = plaque + v(92. * side, 0., -8.);
        m.ball(p, v(6., 6., 3.), 6, 3, GOLD);
        m.beam(p + v(-3., 2., -3.), p + v(3., -2., -3.), 1.6, 1.6, WELL);
    }
    // Engraved strokes keep the number visible in mesh exports too.
    for (i, digit) in [0b0111111, 0b1101101, 0b1111101].into_iter().enumerate() {
        let a = plaque + v((i as f32 - 1.) * 50., 0., -9.);
        let points = [
            (-16., 26.),
            (16., 26.),
            (16., 0.),
            (16., -26.),
            (-16., -26.),
            (-16., 0.),
        ];
        for (bit, (l, r)) in [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (5, 2)]
            .into_iter()
            .enumerate()
        {
            if digit & (1 << bit) != 0 {
                let point = |j: usize| a + v(points[j].0, points[j].1, 0.);
                m.beam(point(l), point(r), 6., 4., GOLD);
            }
        }
    }
    let lock = v(70., 1160., -40.);
    m.cuboid(lock, v(63., 239., 14.), AGED);
    m.cuboid(lock - v(0., 0., 7.), v(55., 222., 5.), GOLD);
    m.ball(lock + v(0., -71., -10.), v(10., 11., 4.), 9, 4, WELL);
    m.cuboid(lock + v(0., -84., -10.), v(9., 24., 6.), WELL);
    let hub = lock + v(0., 16., -7.);
    m.tube(hub, hub - Vec3::Z * 32., 27., 22., 12, AGED);
    m.tube(hub - Vec3::Z * 17., hub - Vec3::Z * 67., 17., 21., 12, GOLD);
    m.push(
        hub - Vec3::Z * 63.,
        rz(-0.47 * d.wind + 0.095 * d.impact),
        1.,
    );
    cord(
        m,
        &[
            (v(-16., 0., 0.), 4.),
            (Vec3::ZERO, 22.),
            (v(36., 0., 0.), 12.),
            (v(163., 0., 0.), 14.),
            (v(178., 0., 0.), 19.),
            (v(188., 0., 0.), 0.),
        ],
        10,
        |j, _| if j == 4 { AGED } else { GOLD },
    );
    m.pop();
}

// A shaped fabric shell. The upper and lower edges move with their own
// support points, leaving enough ease for folds at the waist and knees.
fn tailor(m: &mut Mesh, d: &Rig, rows: &[(Vec3, f32, f32)], coat: bool) {
    let n = d.n(30, 14, 8);
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 30];
    for (j, &(center, w, depth)) in rows.iter().enumerate() {
        let rise = rows[(j + 1).min(rows.len() - 1)].0 - rows[j.saturating_sub(1)].0;
        let mut row = prev;
        for (i, pt) in row[..n].iter_mut().enumerate() {
            let a = i as f32 * TAU / n as f32;
            let (s, c) = a.sin_cos();
            let fold =
                0.034 * (a * 8. + j as f32 * 0.36).sin() + 0.025 * (a * 5. - j as f32 * 1.46).cos();
            let vent = if coat && j < 3 {
                [138., 136., 62.][j] * ease((c - 0.93) / 0.07)
            } else {
                0.
            };
            let p = center
                + v(
                    w * s * (1. + fold),
                    vent + 6. * (a * 4. + j as f32).cos(),
                    depth * c * (1. + fold),
                );
            let across = v(c * w, 0., -s * depth);
            *pt = (p, m.normal(across.cross(rise)));
        }
        if j != 0 {
            for i in 0..n {
                let k = (i + 1) % n;
                let (a, b, c, e) = (prev[i], prev[k], row[k], row[i]);
                let start = m.vertices.len();
                let mat = if j == 1 || i == n / 2 {
                    TUCK
                } else if i == 0 && coat {
                    Mat::cloth(0x2c2c39)
                } else {
                    WOOL
                };
                m.quad(a.0, b.0, c.0, e.0, mat);
                for (pt, p) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, e]) {
                    pt.normal = p.1.to_array();
                }
                if d.near && (j + i * 3) % 7 == 2 {
                    m.tri(
                        a.0 + (a.0 - center).normalize_or_zero() * 2.,
                        b.0.lerp(a.0, 0.79) + (b.0 - center).normalize_or_zero() * 3.,
                        e.0.lerp(a.0, 0.29) + (a.0 - center).normalize_or_zero() * 3.,
                        SEAM,
                    );
                }
            }
            if !d.far && (j > 2 || !coat) {
                let i = if coat { 0 } else { n / 2 };
                cord(m, &[(prev[i].0, 3.4), (row[i].0, 3.4)], 5, |_, _| SEAM);
            }
        }
        prev = row;
    }
}

fn suit(m: &mut Mesh, d: &Rig, spine: Vec3) {
    for side in [-1., 1.] {
        let bend = d.gait * side;
        // Shoes stay planted on the plinth as it walks on its corners.
        let foot = v(side * 119., 76., 401.);
        m.push(foot, ry(-side * 0.18), 1.);
        m.cuboid(v(0., 12., 27.), v(123., 24., 139.), WELL);
        m.ball(
            v(0., 27., -74.),
            v(78., 19., 179.),
            d.n(15, 9, 6),
            d.n(6, 4, 3),
            TUCK,
        );
        m.ball(
            v(0., 59., -62.),
            v(75., 50., 169.),
            d.n(16, 10, 6),
            d.n(8, 5, 4),
            Mat::metal(0x221b25),
        );
        if !d.far {
            m.ball(
                v(0., 71., -201.),
                v(65., 25., 45.),
                11,
                4,
                Mat::metal(0x322833),
            );
            for j in 0..4 {
                let a = v(0., 106. - j as f32 * 3., -83. - j as f32 * 17.);
                m.beam(a + v(-40., -7., 4.), a + v(40., -7., -5.), 5., 5., STAIN);
            }
        }
        m.pop();
        let ankle = foot + v(0., 67., -9.);
        let knee = v(
            side * (197. + 24. * d.wind),
            824. - 25. * d.wind + 13. * bend,
            204. + 27. * bend,
        );
        let hip = v(side * 119., 1370. - 37. * d.wind, 444. + 18. * d.wave(2.2));
        tailor(
            m,
            d,
            &[
                (ankle, 82., 100.),
                (ankle + v(0., 14., 0.), 87., 104.),
                (ankle + v(0., 41., -10.), 78., 95.),
                (ankle + v(0., 65., -13.), 87., 99.),
                (ankle.lerp(knee, 0.53), 83., 95.),
                (ankle.lerp(knee, 0.91), 78., 93.),
                (knee + v(0., -15., -3.), 86., 106.),
                (knee + v(0., 9., -4.), 77., 104.),
                (knee + v(0., 35., 2.), 88., 102.),
                (knee.lerp(hip, 0.44), 103., 122.),
                (hip - v(0., 80., 30.), 119., 146.),
                (hip, 125., 142.),
            ],
            false,
        );
    }
    let seat = v(0., 1300. - 42. * d.wind, 431. + 15. * d.wave(2.2));
    m.ball(
        seat,
        v(234., 223., 167.),
        d.n(18, 12, 7),
        d.n(9, 6, 4),
        TUCK,
    );
    let hem = seat - v(0., 188., 9.);
    tailor(
        m,
        d,
        &[
            (hem, 262., 183.),
            (hem + v(0., 14., 2.), 257., 181.),
            (hem + v(0., 107., 7.), 249., 182.),
            (seat, 237., 177.),
            (seat + v(0., 123., 0.), 217., 146.),
            (seat.lerp(spine, 0.38), 215., 145.),
            (seat.lerp(spine, 0.55), 229., 163.),
            (seat.lerp(spine, 0.76), 266., 182.),
            (spine - v(0., 48., 0.), 286., 191.),
            (spine, 293., 182.),
            (spine + v(0., 83., -23.), 267., 168.),
            (spine + v(0., 141., -59.), 221., 121.),
            (spine + v(0., 182., -80.), 127., 78.),
            (spine + v(0., 196., -86.), 5., 4.),
        ],
        true,
    );
    if !d.far {
        for j in 0..4 {
            let at = seat + v(0., 138. + j as f32 * 69., 150. + j as f32 * 2.);
            m.ball(at, v(12., 12., 6.), 8, 4, AGED);
        }
    }
}

fn sleeve(m: &mut Mesh, d: &Rig, index: usize, spine: Vec3, wrist: Vec3) {
    let k = index as f32;
    let s = if index.is_multiple_of(2) { -1. } else { 1. };
    let shoulder = spine + v(s * 202., 95. - k * 125., -48. + k * 14.);
    let elbow = v(
        s * (312. + 32. * d.wind + 10. * d.wave(2.1 + k * 0.12)),
        wrist.y * 0.56 + shoulder.y * 0.44 - 117. + 22. * (d.t * 2. + k).cos() * d.life,
        317. + 42. * d.recoil,
    );
    let towards = (wrist - elbow).normalize_or(Vec3::NEG_Z);
    let cuff = wrist - towards * 58.;
    if d.far {
        cord(
            m,
            &[(shoulder, 70.), (elbow, 56.), (cuff, 44.), (wrist, 30.)],
            5,
            |j, _| if j == 3 { WAX } else { WOOL },
        );
        return;
    }
    let cap = shoulder + v(45. * s, 8., -17.);
    let in_fold = elbow.lerp(cap, 0.16);
    let out_fold = elbow.lerp(cuff, 0.14);
    cord(
        m,
        &[
            (shoulder - v(38. * s, 15., 0.), 61.),
            (shoulder, 84.),
            (cap, 78.),
            (cap.lerp(elbow, 0.53), 65.),
            (in_fold, 55.),
            (elbow.lerp(cap, 0.07), 62.),
            (elbow, 54.),
            (elbow.lerp(cuff, 0.075), 59.),
            (out_fold, 51.),
            (elbow.lerp(cuff, 0.52), 52.),
            (cuff - towards * 13., 44.),
            (cuff, 46.),
            (cuff + towards, 31.),
        ],
        d.n(12, 7, 5),
        |j, i| {
            if j == 12 || (j == 6 && i % 3 == 1) {
                TUCK
            } else {
                WOOL
            }
        },
    );
    let outside = towards.cross(Vec3::Y).normalize_or(Vec3::X) * s;
    if d.near {
        for j in 0..3 {
            let a = cuff - towards * (19. + j as f32 * 23.) + outside * 45.;
            m.tube(a - outside * 4., a + outside * 4., 8., 9., 7, AGED);
            m.tube(a + outside * 3., a + outside * 5., 5., 5., 5, STAIN);
        }
        cord(
            m,
            &[
                (cuff + outside * 44., 2.),
                (elbow.lerp(cuff, 0.5) + outside * 52., 2.),
                (out_fold + outside * 52., 2.),
            ],
            4,
            |_, _| SEAM,
        );
    }
    cord(
        m,
        &[
            (cuff - towards * 8., 33.),
            (cuff + towards * 16., 31.),
            (wrist, 32.),
        ],
        8,
        |j, i| if j == 1 || i % 3 == 1 { LIVER } else { WAX },
    );
}

fn hands(m: &mut Mesh, d: &Rig, spine: Vec3) {
    for (i, y) in [2211., 1519., 1327., 1176., 916., 676., 421.]
        .into_iter()
        .enumerate()
    {
        let k = i as f32;
        let lock = i == 3;
        let lift = if lock {
            0.
        } else {
            d.life * (5. * (d.t * 2.4 + k * 1.32).sin() + 9. * (k * 4.).cos() * d.wind)
        };
        let root = d.edge() + Vec3::Y * (y + lift);
        let wrist = v(-33., -8., 81.);
        sleeve(m, d, i, spine, root + d.turn() * wrist);
        m.push(root, d.turn(), 1.);
        if !d.far {
            m.ball(wrist, v(32., 32., 34.), d.n(10, 7, 5), 5, WAX);
        }
        let depth = if lock { -84. } else { -20. };
        // Flatten the palm as it crosses the stile. The lock hand
        // continues round the projecting spindle before closing its grip.
        let n = d.n(14, 9, 5);
        let mut prev = [(Vec3::ZERO, Vec3::ZERO); 14];
        for (r, (center, w, h)) in [
            (wrist, 30., 31.),
            (v(-30., -5., 57.), 27., 35.),
            (v(-28., -3., 29.), 24., 44.),
            (v(-26., 0., depth * 0.23), 24., 49.),
            (v(-25., 0., depth - 2.), 22., 52.),
            (v(-19., 0., depth - 14.), 15., 47.),
            (v(-17., 0., depth - 23.), 4., 38.),
        ]
        .into_iter()
        .enumerate()
        {
            let mut row = prev;
            for (l, point) in row[..n].iter_mut().enumerate() {
                let (sin, cos) = (l as f32 * TAU / n as f32).sin_cos();
                *point = (
                    center + v(w * cos, h * sin, 0.),
                    m.normal(v(cos, sin * w / h, -0.8 * ease((r as f32 - 4.) * 0.5))),
                );
            }
            if r > 0 {
                for l in 0..n {
                    let next = (l + 1) % n;
                    let (a, b, c, e) = (prev[l], row[l], row[next], prev[next]);
                    let start = m.vertices.len();
                    m.quad(
                        a.0,
                        b.0,
                        c.0,
                        e.0,
                        if r == 1 { Mat::skin(0xad827a) } else { WAX },
                    );
                    for (pt, p) in m.vertices[start..].iter_mut().zip([a, b, c, a, c, e]) {
                        pt.normal = p.1.to_array();
                    }
                }
            }
            prev = row;
        }
        if !d.far {
            // The thumb braces the other side of the wood.
            cord(
                m,
                &[
                    (v(-28., 22., 22.), 19.),
                    (v(-8., 36., 53.), 18.),
                    (v(37., 42., 56.), 16.),
                    (v(71., 41., 43.), 13.),
                    (v(82., 39., 39.), 0.),
                ],
                d.n(8, 5, 4),
                |j, _| if j == 2 { LIVER } else { WAX },
            );
        }
        for j in 0..4 {
            let f = j as f32;
            let row = 1.5 - f;
            let u = row * 27.;
            let phase = k * 0.92 + f * 0.37;
            let pulse = ease(((d.t * 2.7 + phase).sin() - 0.66) * 3.) * d.life;
            // Knuckles unlock top to bottom and relock just before impact.
            let spread = ease((d.attack - 0.022 * k - 0.017 * f - 0.07) / 0.19)
                * (1. - ease((d.attack - 0.49 - 0.009 * k - 0.006 * f) / 0.086))
                * d.life;
            let extension = if lock { 0. } else { spread };
            let gap = if lock { -90. + 18. * row.abs() } else { 0. };
            let curl = if lock {
                0.
            } else {
                pulse * 11. + extension * 67. + 3. * (phase * 4.).sin()
            };
            let spread_y = extension * (18. * row + 23. * (k * 2.7).cos())
                + if lock {
                    -12. * d.wind
                } else {
                    (k * 2.36 + 0.76).sin() * 25. + 5. * (phase + d.t * 1.9).sin() * d.life
                };
            let reach = [109., 122., 117., 96.][j] + extension * 27. + if lock { 24. } else { 0. };
            let base = v(-29., u * 0.81, depth + 12.);
            let knuckle = v(
                -18.,
                u,
                -44. + gap - 10. * extension + 2.1 * (phase * 2.1).sin(),
            );
            let pivot = v(
                20.,
                u + 4. * row + 0.26 * spread_y,
                -68. + gap - curl * 0.44,
            );
            let hinge = v(
                reach * 0.59,
                u + 4. * row + 0.64 * spread_y,
                -59. + gap - curl * 0.92,
            );
            let tip = v(
                reach,
                u - 4. + 3. * row + spread_y,
                -46. + gap - curl + if lock { 9. } else { 0. },
            );
            if d.far {
                cord(m, &[(base, 16.), (pivot, 16.), (tip, 10.)], 4, |_, _| WAX);
                continue;
            }
            cord(
                m,
                &[
                    (base, 15.),
                    (knuckle, 15.),
                    (knuckle.lerp(pivot, 0.42), 14.),
                    (pivot, 14.),
                    (pivot.lerp(hinge, 0.39), 11.5),
                    (hinge, 12.),
                    (hinge.lerp(tip, 0.6), 11.4),
                    (tip, 8.),
                    (tip + (tip - hinge).normalize_or(Vec3::X) * 7., 0.),
                ],
                d.n(8, 5, 4),
                |a, b| {
                    if b == 1 {
                        Mat::skin(0xa78078)
                    } else if a == 5 || a == 3 {
                        Mat::skin(0xb88d82)
                    } else {
                        WAX
                    }
                },
            );
            let axis = (tip - hinge).normalize_or(Vec3::X);
            let up = axis.cross(Vec3::NEG_Y).normalize_or(Vec3::NEG_Z);
            m.oval(
                tip - axis * 6. + up * 9.,
                v(14., 7., 3.),
                Quat::from_rotation_arc(Vec3::X, axis),
                d.n(8, 5, 4),
                d.n(4, 3, 2),
                Mat::skin(0xc59c72),
            );
            if d.near {
                let tendon = knuckle - v(13., 0., 4.);
                cord(
                    m,
                    &[
                        (wrist + v(-21., u * 0.41, -17.), 1.5),
                        (base - v(20. - row * row * 2., 0., 0.), 2.8),
                        (tendon, 3.),
                        (knuckle, 1.),
                    ],
                    5,
                    |_, _| Mat::skin(0xc4a092),
                );
                for joint in [pivot, hinge] {
                    let a = joint - v(0., 0., 14.);
                    m.tri(
                        a - v(2., 8., -1.),
                        a + v(3., -1., -3.),
                        a + v(-1., 8., 3.),
                        LIVER,
                    );
                }
            }
        }
        m.pop();
    }
}

// The forehead is high and the hair is almost gone at the part. Loose,
// damp ends lag behind the head instead of rotating rigidly with it.
fn wisps(m: &mut Mesh, d: &Rig, rotation: Quat) {
    let dark = Mat::cloth(0x15121a);
    let glint = Mat::cloth(0x342b32);
    let scalp = |a: f32, t: f32| {
        let (s, c) = a.sin_cos();
        let edge = 1.75 - 1.1 * c + 0.061 * (a * 8.).sin() + 0.11 * (a * 3.).cos();
        let b = 0.045 + edge * t;
        let (u, h) = b.sin_cos();
        v(202. * s * u, 277. * h + 7., 16. - 221. * c * u)
    };
    let n = d.n(48, 21, 10);
    let steps = d.n(8, 5, 3);
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let b = (i + 1) as f32 * TAU / n as f32;
        for j in 0..steps {
            let t = j as f32 / steps as f32;
            let u = (j + 1) as f32 / steps as f32;
            m.quad(
                scalp(a, t),
                scalp(a, u),
                scalp(b, u),
                scalp(b, t),
                if i % 7 == 0 {
                    Mat::cloth(0x211c24)
                } else {
                    dark
                },
            );
        }
        if d.far {
            continue;
        }
        let root = scalp(a, 0.9);
        let anchor = scalp(a + 0.052, 1.02);
        let sway = (d.t * 3. + a * 3.).sin() * d.life;
        let gravity =
            rotation.conjugate() * v(0.055 * sway - 0.22 * d.impact, -1., 0.05 + 0.16 * d.recoil);
        let flow = v(a.sin(), 0., -a.cos());
        let fall = (0.33 - 0.71 * a.sin() - 0.19 * a.cos()).max(0.);
        let length = (50. + 315. * fall) * (0.77 + 0.25 * (a * 22.).sin());
        let shade = if i % 4 == 0 { glint } else { dark };
        let edge = anchor + flow * 21.;
        let lock = |u: f32| {
            edge + gravity * (u * length)
                + flow * (13. * (u * 14. + a).sin() + u * u * sway * 14.)
                + v(-24. * u, 0., u * 16.)
        };
        cord(
            m,
            &[
                (scalp(a - 0.38, 0.32), 4.),
                (scalp(a - 0.15, 0.65), 9.),
                (root, 9.),
                (anchor, 6.),
                (lock(0.17), 4.5),
                (lock(0.34), 3.),
                (lock(0.58), 2.6),
                (lock(0.83), 1.6),
                (lock(1.), 0.),
            ],
            d.n(5, 3, 3),
            |_, _| shade,
        );
        if d.near && fall > 0.3 {
            for j in 0..2 {
                let mut at = anchor;
                for k in 1..10 {
                    let f = k as f32 / 9.;
                    let end = lock(f)
                        + v(
                            17. * (a * 2. + 12. * f + j as f32).cos(),
                            -31. * f * j as f32,
                            17. * (a + f * 6.).sin(),
                        );
                    let w = Vec3::X * (2.6 - 1.8 * f);
                    m.quad(at - w, at + w, end + w, end - w, shade);
                    at = end;
                }
            }
        }
    }
}

fn watcher(m: &mut Mesh, d: &Rig, spine: Vec3) {
    let head = v(
        -358. + 14. * d.wave(1.2) + 38. * d.wind + 22. * d.recoil,
        1763. + 13. * d.wave(2.1) + 44. * d.wind + 33. * d.recoil + 9. * d.gait,
        -175. + 11. * d.wave(2.6) - 137. * d.wind + 45. * d.recoil,
    )
    // Follow a shallow arc around the left jamb during withdrawal.
    .lerp(v(-157., 1730., 372.), d.hide)
        + Vec3::X * (285. * d.hide * (1. - d.hide));
    let tilt = 0.775 + 0.076 * d.wave(1.7) + 0.032 * d.wave(5.3) + 0.34 * d.wind - 0.55 * d.hide
        + 0.26 * d.recoil;
    let rotation = ry(-0.16 + 0.07 * d.wave(1.1) + 0.17 * d.recoil)
        * rx(-0.053 - 0.07 * d.wind + 0.27 * d.recoil)
        * rz(tilt);
    let throat = head + rotation * v(0., -79., 56.);
    let base = spine + v(-67., -74., -98.);
    let mid = v(-213., 1754. + 20. * d.gait, 117.).lerp(base.lerp(throat, 0.5), d.hide);
    cord(
        m,
        &[
            (base, 111.),
            (base.lerp(mid, 0.55), 82.),
            (mid, 67.),
            (mid.lerp(throat, 0.6), 61.),
            (throat, 79.),
        ],
        d.n(13, 8, 5),
        |j, i| {
            if j == 1 {
                TUCK
            } else if i % 4 == 1 {
                LIVER
            } else {
                Mat::skin(0x9d7972)
            }
        },
    );
    if !d.far {
        for s in [-1., 1.] {
            let offset = v(46. * s, -40., 0.);
            cord(
                m,
                &[
                    (base + offset, 11.),
                    (mid + offset, 9.),
                    (throat + offset, 6.),
                ],
                6,
                |_, _| WAX,
            );
        }
    }
    m.push(head, rotation, 0.765);
    if d.far {
        m.ball(v(0., 0., 0.), v(173., 245., 185.), 9, 6, WAX);
        for s in [-1., 1.] {
            let a = v(76. * s, 8., -155.);
            m.ball(a, v(64., 60., 29.), 6, 4, WELL);
            m.ball(
                a - v(0., 0., 20.),
                v(36., 36., 19.),
                6,
                4,
                Mat::eye(0xf3ddc8, 0.39 * d.life),
            );
            m.ball(a - v(0., 0., 41.), v(17., 18., 9.), 5, 3, WELL);
        }
        m.oval(
            v(0., -114., -154.),
            v(112., 12., 36.),
            rz(0.09),
            8,
            3,
            LIVER,
        );
    } else {
        let start = m.vertices.len();
        // Sample the head frame before sculpting. The casebook can nest
        // this rig under a scaled transform. Discard the calibration face.
        m.tri(Vec3::ZERO, Vec3::X * 200., Vec3::Y * 200., WAX);
        let origin = Vec3::from_array(m.vertices[start].pos);
        let scale = origin.distance(Vec3::from_array(m.vertices[start + 1].pos)) / 200.;
        m.vertices.truncate(start);
        let grin = 0.175 + 0.055 * d.wave(3.7) + 0.73 * d.wind + 0.17 * d.recoil;
        Portrait {
            guest: true,
            near: d.near,
            far: false,
            fear: d.wind + 0.4 * d.recoil,
            life: d.life,
            time: d.t,
        }
        .face(m);
        // Give the shared facial anatomy a long narrow jaw, hooked nose
        // and a tight-lipped, lopsided smile that parts before the strike.
        let x = m.normal(Vec3::X);
        let y = m.normal(Vec3::Y);
        let z = m.normal(Vec3::Z);
        for pt in &mut m.vertices[start..] {
            let pos = Vec3::from_array(pt.pos);
            let p = (pos - origin) / scale;
            let (a, b, c) = (x.dot(p), y.dot(p), z.dot(p));
            let u = (a / 135.).clamp(-1., 1.);
            let delta = b + 128. - 74. * u * u - 4. * u;
            let lip =
                ease((-c - 103.) / 54.) * ease((69. - delta.abs()) / 35.) * ease((-b - 55.) / 25.);
            let nose = ease((-c - 178.) / 33.) * ease((b + 91.) / 22.);
            let jaw = ease((-b - 66.) / 130.);
            let dx = -0.045 * a * jaw - 0.10 * a * lip;
            let dy = lip * (delta * (grin - 1.) - 31. * u * u + 7. * u) - 8. * nose - 5. * jaw;
            pt.pos = (pos + (x * dx + y * dy - z * (nose * 11.)) * scale).to_array();
            if pt.rgba[0..3] == [126, 165, 178] {
                pt.rgba = [113, 121, 127, 255];
            }
            if lip > 0.7 && pt.rgba[0] > 210 && pt.rgba[1] > 175 {
                pt.rgba[0] = 211;
                pt.rgba[1] = 188;
                pt.rgba[2] = 164;
            }
        }
    }
    wisps(m, d, rotation);
    m.pop();
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let fall = ease(p.dead);
    let life = 1. - fall;
    let t = p.time + (p.id % 127) as f32 * 2.497 - p.dead / 0.95;
    let a = p.attack;
    let hold = ease(a / 0.46);
    let slam = ease((a - 0.59) / 0.11);
    let release = ease((a - 0.754) / 0.246);
    let impact = ease((a - 0.644) / 0.056) * (1. - ease((a - 0.70) / 0.154)) * life;
    let recoil = p.hurt * life;
    let wind = hold * (1. - slam) * life;
    let hide = ease((a - 0.435) / 0.139) * (1. - ease((a - 0.833) / 0.167)) * life + fall;
    let gait = p.stride.sin() * p.speed.clamp(0., 1.) * life;
    let settle = (a - 0.70).max(0.);
    let bounce = (settle * 46.).sin().powi(2) * (-settle * 18.).exp() * (1. - release);
    let resting = 0.769 + 0.032 * (t * 1.9).sin() + 0.012 * (t * 4.1).cos() + 0.019 * gait;
    let angle = resting * (1. - hold + release)
        + (1.269 + 0.033 * (a * 12.).sin()) * hold * (1. - slam)
        + 0.206 * (slam - release)
        + 0.247 * bounce
        + 0.092 * recoil;
    let d = Rig {
        near: p.distance <= 8.5 && fall < 0.95,
        far: p.distance > 20. || fall >= 0.95,
        t,
        life,
        wind,
        impact,
        hide,
        gait,
        recoil,
        attack: a,
        angle: angle * life + 0.218 * fall,
    };
    let roll = 0.023 * gait + 0.012 * impact + 0.018 * recoil;
    let pitch = 0.027 * wind - 0.031 * impact + 0.056 * recoil + fall * 1.558;
    let rotation = ry(-p.yaw - 0.041 * gait + 0.025 * wind) * rx(pitch) * rz(roll);
    let base = 486. * roll.sin().abs() * pitch.cos()
        + if pitch > 0. {
            610. * pitch.sin()
        } else {
            26. * pitch.sin()
        };
    let spine = v(
        19. * gait - 34. * wind,
        1958. + 9. * d.wave(2.1) - 48. * wind - 29. * impact - 84. * fall,
        410. + 54. * recoil + 36. * impact - 21. * wind,
    );
    let start = m.vertices.len();
    let frame_pos = p.pos + Vec3::Y * (base * 0.001);
    m.push(frame_pos, rotation, 0.001);
    casing(m, &d);
    m.push(d.edge(), d.turn(), 1.);
    door(m, &d);
    m.pop();
    suit(m, &d, spine);
    hands(m, &d, spine);
    watcher(m, &d, spine);
    m.pop();
    if fall > 0. {
        let min_y = m.vertices[start..]
            .iter()
            .map(|pt| pt.pos[1])
            .fold(f32::INFINITY, f32::min);
        for pt in &mut m.vertices[start..] {
            pt.pos[1] += p.pos.y - min_y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slam_recovers_to_idle_and_collapse_pivots_to_the_ground() {
        let mut m = Mesh::default();
        let pose = Pose {
            kind: 55,
            distance: 5.,
            pos: v(-26., 1.6, 14.),
            yaw: 2.46,
            time: 2.75,
            ..Pose::default()
        };
        draw(&mut m, &pose);
        let idle = std::mem::take(&mut m.vertices);
        draw(&mut m, &Pose { attack: 1., ..pose });
        assert_eq!(idle.len(), m.vertices.len());
        for (a, b) in idle.iter().zip(&m.vertices) {
            assert!(Vec3::from_array(a.pos).distance(Vec3::from_array(b.pos)) < 0.0001);
        }
        for i in 1..=10 {
            let dead = i as f32 / 10.;
            m.vertices.clear();
            draw(
                &mut m,
                &Pose {
                    dead,
                    attack: 0.5,
                    hurt: 1. - dead,
                    ..pose
                },
            );
            let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
            for pt in &m.vertices {
                assert!(Vec3::from_array(pt.pos).is_finite());
                low = low.min(pt.pos[1]);
                high = high.max(pt.pos[1]);
            }
            assert!((low - pose.pos.y).abs() < 0.0001);
            if i == 10 {
                assert!(high - low < 1.);
            }
        }
    }

    #[test]
    fn the_sill_stays_grounded_through_the_slam() {
        let mut m = Mesh::default();
        for distance in [2., 12., 27.] {
            for j in 0..=20 {
                let a = j as f32 * 0.05;
                m.vertices.clear();
                draw(
                    &mut m,
                    &Pose {
                        kind: 55,
                        attack: a,
                        time: a + 4.,
                        speed: 0.65,
                        stride: a * TAU,
                        distance,
                        ..Pose::default()
                    },
                );
                let triangles = m.vertices.len() / 3;
                assert!(
                    triangles < if distance > 25. { 4000 } else { 47000 },
                    "{distance} m: {triangles} triangles"
                );
                let h = m
                    .vertices
                    .iter()
                    .map(|pt| pt.pos[1])
                    .fold(f32::INFINITY, f32::min);
                assert!(h.abs() < 0.006);
                assert!(
                    m.vertices
                        .iter()
                        .all(|pt| Vec3::from_array(pt.pos).is_finite()
                            && Vec3::from_array(pt.normal).length() > 0.5)
                );
            }
        }
    }
}
