//! District pavement, transport and perimeter. Thin surface layers keep the
//! physical floor flat. Only the provided car footprints and the outer fence
//! carry geometry that rises above ankle height.
use crate::district::{Block, District, LIMIT, Solid};
use crate::geo::{Mat as M, Mesh, v};
use sapphire_math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const BLACK: u32 = 0x161825;
const STEEL: u32 = 0x536272;
const CHROME: u32 = 0xb7c2c7;
const PAINT: u32 = 0xe5e5dc;
const PLAZA: f32 = 19.;
const WALL_HEIGHT: [f32; 6] = [2.35, 1.74, 2.37, 3.41, 2.84, 2.14];

/// Boundary panels sit behind the gameplay limit. Cars already have kind-5
/// blocks. All remaining ground dressing can be stepped over.
pub fn colliders(id: u8) -> Vec<Solid> {
    let h = WALL_HEIGHT[id as usize];
    let mut out = Vec::with_capacity(4);
    for s in [-1., 1.] {
        let edge = s * (LIMIT + 0.554);
        out.push(Solid {
            x: edge,
            z: 0.,
            w: 0.254,
            d: 2. * LIMIT,
            bottom: 0.,
            h,
        });
        out.push(Solid {
            x: 0.,
            z: edge,
            w: 2. * LIMIT,
            d: 0.254,
            bottom: 0.,
            h,
        });
    }
    out
}

struct Seed(u64);
impl Seed {
    fn unit(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 40) as f32 / 16777216.
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + self.unit() * (b - a)
    }
    fn pick(&mut self, c: &[u32]) -> u32 {
        c[(self.unit() * c.len() as f32) as usize]
    }
    fn angle(&mut self) -> f32 {
        self.unit() * TAU
    }
}
#[derive(Clone, Copy)]
struct Palette {
    base: u32,
    road: u32,
    curb: u32,
    edge: u32,
    trim: u32,
    lamp: u32,
    name: &'static str,
}
fn palette(id: u8) -> Palette {
    let (base, road, curb, edge, trim, lamp, name) = match id {
        0 => (
            0x384152,
            0x2f3542,
            0x697784,
            0x2a3e53,
            0xfbc14f,
            0x58eaff,
            "RAIL   08",
        ),
        1 => (
            0x384950, 0x334750, 0x627577, 0x175363, 0xff9736, 0x62ffff, "WHARF",
        ),
        2 => (
            0x51404c, 0x282436, 0x60565b, 0x562131, 0xf3462d, 0xff9c55, "HIGAN",
        ),
        3 => (
            0x93a4b6, 0x56677b, 0xb2c6d5, 0x697990, 0x009d9d, 0x85ffeb, "MED  24",
        ),
        4 => (
            0x473837, 0x28262a, 0x645044, 0x492f2c, 0xe89032, 0xff5817, "ORE  04",
        ),
        _ => (
            0x443551, 0x2e243f, 0x736589, 0x362450, 0xff447f, 0xf898ff, "HOSHIMI",
        ),
    };
    Palette {
        base,
        road,
        curb,
        edge,
        trim,
        lamp,
        name,
    }
}
fn rot(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
fn dir(a: f32) -> Vec3 {
    v(a.cos(), 0., a.sin())
}
fn patch(m: &mut Mesh, p: Vec3, w: Vec3, d: Vec3, t: M) {
    let x = w * 0.5;
    let z = d * 0.5;
    m.quad(p - x - z, p - x + z, p + x + z, p + x - z, t)
}
fn flat(m: &mut Mesh, p: Vec3, w: f32, d: f32, t: M) {
    patch(m, p, X * w, Z * d, t)
}
fn prop(m: &mut Mesh, p: Vec3, w: f32, h: f32, d: f32, t: M) {
    m.cuboid(p, v(w, h, d), t)
}
fn line(m: &mut Mesh, a: Vec3, b: Vec3, width: f32, t: M) {
    patch(
        m,
        (a + b) * 0.5,
        b - a,
        (b - a).cross(Y).normalize_or_zero() * width,
        t,
    )
}
fn pool(m: &mut Mesh, r: &mut Seed, p: Vec3, w: f32, d: f32, n: i32, t: M) {
    let mut a = p + X * w;
    for j in 1..=n {
        let k = if j == n { 1. } else { r.range(0.58, 1.21) };
        let b = p + dir(j as f32 * TAU / n as f32) * v(w, 0., d) * k;
        m.tri(p, b, a, t);
        a = b;
    }
}
fn outside(p: Vec3, r: f32) -> bool {
    p.x.abs().max(p.z.abs()) > PLAZA + r
}
fn star(m: &mut Mesh, p: Vec3, s: f32, t: M) {
    for i in 0..10 {
        let point = |j: i32| {
            p + dir(j as f32 * PI * 0.2 - FRAC_PI_2) * s * if j % 2 == 0 { 1. } else { 0.447 }
        };
        m.tri(p, point(i + 1), point(i), t);
    }
}

// Find long, clear streets using the actual generated facades. Movable clutter
// and cover can interrupt a lane but markings never run through a building.
#[derive(Clone, Copy)]
struct Lane {
    along_x: bool,
    offset: f32,
    start: f32,
    end: f32,
    half: f32,
}
impl Lane {
    fn length(self) -> f32 {
        self.end - self.start
    }
    fn point(self, z: f32) -> Vec3 {
        if self.along_x {
            v(z, 0., self.offset)
        } else {
            v(self.offset, 0., z)
        }
    }
    fn overlaps(self, other: Self) -> bool {
        self.along_x == other.along_x
            && (self.offset - other.offset).abs() < self.half + other.half + 2.6
            && self.start < other.end + 2.
            && self.end > other.start - 2.
    }
    fn crossing(self, other: Self) -> bool {
        self.along_x != other.along_x
            && self.start < other.offset + other.half
            && self.end > other.offset - other.half
            && other.start < self.offset + self.half
            && other.end > self.offset - self.half
    }
}
fn lanes(map: &District) -> Vec<Lane> {
    let mut candidates = Vec::new();
    let mut spans = Vec::new();
    for along_x in [true, false] {
        for j in -57..=57 {
            let offset = j as f32 * 2.;
            for half in [3.65, 2.48, 1.54] {
                if half < 2. && offset != 0. && !matches!(map.id, 0 | 3 | 5) {
                    continue;
                }
                spans.clear();
                if offset.abs() < PLAZA + half {
                    spans.push((-PLAZA, PLAZA));
                }
                for b in &map.blocks {
                    if !matches!(b.kind, 0 | 4 | 6) {
                        continue;
                    }
                    let (x, z, w, d) = if along_x {
                        (b.z, b.x, b.d, b.w)
                    } else {
                        (b.x, b.z, b.w, b.d)
                    };
                    if (x - offset).abs() < half + w * 0.5 + 0.76 {
                        spans.push((z - d * 0.5 - 0.8, z + d * 0.5 + 0.8))
                    }
                }
                spans.push((LIMIT - 1., LIMIT));
                spans.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
                let mut start = -LIMIT + 1.;
                for &(end, after) in &spans {
                    let entrance = offset == 0. && (start == PLAZA || end == -PLAZA);
                    if end - start > if entrance { 6. } else { 17. } {
                        candidates.push(Lane {
                            along_x,
                            offset,
                            start,
                            end,
                            half,
                        });
                    }
                    start = start.max(after);
                }
            }
        }
    }
    let score = |l: Lane| {
        l.length() + l.half * 8. + if l.offset == 0. { 130. } else { 0. }
            - if l.half < 2. { 51. } else { 0. }
    };
    candidates.sort_unstable_by(|a, b| score(*b).total_cmp(&score(*a)));
    let mut selected = Vec::new();
    let mut total = 0.;
    for l in candidates {
        if selected.iter().any(|&o| l.overlaps(o)) {
            continue;
        }
        selected.push(l);
        total += l.length();
        if total > 2910. || selected.len() >= 98 {
            break;
        }
    }
    selected
}

fn lanesurface(m: &mut Mesh, l: Lane, id: u8, c: Palette) {
    let width = l.half * 2.;
    let len = l.length();
    let center = Z * (len * 0.5);
    flat(
        m,
        center + Y * if l.along_x { 0.0025 } else { 0.003 },
        width,
        len,
        M::wet(c.road),
    );
    for s in [-1., 1.] {
        let edge = X * (s * (l.half - 0.131));
        flat(m, center + edge + Y * 0.0035, 0.217, len, M::wet(c.edge));
        if id == 2 {
            flat(m, center + edge + Y * 0.004, 0.071, len, M::wet(c.trim));
        } else if id == 5 {
            flat(
                m,
                center + edge + Y * 0.004,
                0.044,
                len,
                M::lit(c.lamp, 0.58),
            );
        }
    }
    if id == 2 {
        let count = (len / 1.422).round() as i32;
        let size = len / count as f32;
        let w = width * 0.334 - 0.191;
        for i in 0..count {
            for j in -1..=1 {
                let g = [0x6a6064, 0x534957, 0x756771, 0x605866]
                    [((i * 7 + j * 3).rem_euclid(4)) as usize];
                flat(
                    m,
                    v(
                        j as f32 * (w + 0.038),
                        if l.along_x { 0.0043 } else { 0.0047 },
                        size * (i as f32 + 0.5),
                    ),
                    w,
                    size - 0.046,
                    M::wet(g),
                );
            }
        }
    }
}

fn lane_paint(m: &mut Mesh, id: u8, c: Palette, half: f32, from: f32, to: f32) {
    let len = to - from;
    if len < 1. {
        return;
    }
    let mid = (from + to) * 0.5;
    let yellow = M::wet(c.trim);
    let white = M::wet(PAINT);
    let q = v(0., 0.005, mid);
    let n = (len / 3.).floor() as i32;
    if half < 2. {
        // In dense areas these strips form pedestrian alleys, with glazed
        // pavers on the sides and inlaid lights between every other pair.
        let steps = (len / 1.1).round().max(1.) as i32;
        let stride = len / steps as f32;
        for s in [-1., 1.] {
            let edge = X * s * (half - 0.48);
            flat(m, q + edge, 0.43, len, M::wet(c.curb));
            for i in 0..steps {
                let p = v(edge.x, 0.006, from + (i as f32 + 0.5) * stride);
                flat(m, p, 0.43, 0.054, M::wet(c.road));
                if i % 3 == 1 {
                    let color = if i % 2 == 1 && id == 5 {
                        c.trim
                    } else {
                        c.lamp
                    };
                    flat(m, p + Y * 0.0005, 0.215, 0.092, M::lit(color, 1.04));
                }
            }
        }
        if len > 5. {
            match id {
                3 => {
                    flat(m, q, 1., 0.33, white);
                    flat(m, q + Y * 0.001, 0.33, 1., white);
                }
                5 => star(m, q, 0.68, M::lit(c.trim, 0.62)),
                _ => flat(m, q, 0.19, len, yellow),
            }
        }
        return;
    }
    match id {
        0 => {
            for s in [-1., 1.] {
                flat(m, q + X * s * (half - 0.463), 0.087, len, white);
                if half > 3. {
                    flat(m, q + X * s * 0.114, 0.094, len, yellow)
                }
            }
            for i in 0..n {
                flat(
                    m,
                    v(
                        if half > 3. { -1.52 } else { 0. },
                        0.005,
                        from + 1.53 + i as f32 * 3.,
                    ),
                    0.097,
                    1.48,
                    white,
                );
            }
            if len > 15. {
                for i in -3..=3 {
                    flat(
                        m,
                        v(i as f32 * 0.441, 0.0057, from + 2.),
                        0.218,
                        2.721,
                        white,
                    )
                }
                flat(m, v(0., 0.0057, from + 3.981), half * 1.694, 0.17, white);
                m.text(q + Y * 0.001, X, -Z, "徐行", 0.973, white);
            }
        }
        1 => {
            for s in [-1., 1.] {
                flat(m, q + X * (half - 0.354) * s, 0.138, len, yellow);
                let p = q + X * s * (half - 0.855);
                flat(m, p, 0.218, len, M::wet(BLACK));
                flat(m, p + Y * 0.001, 0.097, len, M::wet(CHROME));
                for j in 0..n {
                    let z = from + 1.56 + j as f32 * 3.;
                    flat(m, v(p.x - 0.229 * s, 0.005, z), 0.142, 0.704, yellow);
                }
            }
            if len > 10. {
                m.text(q + Z * 2., X, -Z, "PORT", 0.719, white);
                m.text(
                    q,
                    X,
                    -Z,
                    &format!("{:02}", (from.abs() * 1.3) as u32 % 90 + 10),
                    1.533,
                    yellow,
                );
            }
        }
        2 => {
            for s in [-1., 1.] {
                for j in 0..n {
                    let p = v(s * (half - 0.447), 0.0057, from + 1.51 + 3. * j as f32);
                    patch(
                        m,
                        p,
                        v(0.176, 0., 0.176),
                        v(-0.176, 0., 0.176),
                        M::lit(0xff8552, 0.366),
                    );
                }
            }
        }
        3 => {
            for s in [-1., 1.] {
                flat(m, q + X * s * (half - 0.364), 0.224, len, yellow);
                flat(m, q + X * s * (half - 0.632), 0.091, len, white);
                flat(m, q + X * s * 0.864, 0.187, len, M::wet(0x46556c));
            }
            for j in 0..n {
                let p = v(0., 0.0055, from + 1.37 + j as f32 * 3.);
                if j % 5 == 0 {
                    flat(m, p, 1.14, 0.398, white);
                    flat(m, p + Y * 0.0004, 0.398, 1.14, white);
                } else {
                    flat(m, p, 0.115, 1.033, yellow)
                }
            }
        }
        4 => {
            for s in [-1., 1.] {
                flat(m, q + X * s * 0.782, 0.203, len, M::wet(BLACK));
                flat(
                    m,
                    q + Y * 0.0009 + X * s * 0.782,
                    0.093,
                    len,
                    M::wet(CHROME),
                );
                flat(m, q + X * s * (half - 0.474), 0.123, len, yellow);
            }
            for j in 0..(len / 0.829) as i32 {
                let p = v(0., 0.0047, from + 0.423 + j as f32 * 0.829);
                flat(m, p, 2.344, 0.199, M::wet(0x654033));
                if j % 4 == 0 {
                    flat(m, p + Y * 0.0019, 0.459, 0.041, M::lit(c.lamp, 1.587));
                }
            }
        }
        _ => {
            for s in [-1., 1.] {
                flat(m, q + X * s * (half - 0.358), 0.095, len, yellow);
                for j in 0..n {
                    let p = v(s * (half - 0.896), 0.0056, from + 1.49 + j as f32 * 3.);
                    let accent = if j % 2 == 0 { 0xffab50 } else { 0xc586ff };
                    star(m, p, 0.387, M::lit(accent, 0.473));
                }
            }
            if len > 10. {
                m.text(q, X, -Z, "HOSHIMI", 0.817, M::lit(0xffd3ef, 0.484));
            }
        }
    }
}

fn roadways(m: &mut Mesh, map: &District, c: Palette) {
    let all = lanes(map);
    for &l in &all {
        m.push(
            l.point(l.start),
            rot(if l.along_x { FRAC_PI_2 } else { 0. }),
            1.,
        );
        lanesurface(m, l, map.id, c);
        let mut cuts = Vec::new();
        for &other in &all {
            if l.crossing(other) {
                cuts.push((
                    other.offset - other.half - l.start,
                    other.offset + other.half - l.start,
                ));
            }
        }
        cuts.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut from: f32 = 0.054;
        for (z, after) in cuts {
            lane_paint(m, map.id, c, l.half, from, z - 0.069);
            from = from.max(after + 0.069);
        }
        lane_paint(m, map.id, c, l.half, from, l.length() - 0.054);
        m.pop();
    }
}

// Four separate slabs leave the existing station crossing untouched.
fn ground(m: &mut Mesh, map: &District, r: &mut Seed, c: Palette) {
    let len = LIMIT - PLAZA;
    for s in [-1., 1.] {
        let dist = (LIMIT + PLAZA) * 0.5 * s;
        flat(m, Z * dist, LIMIT * 2., len, M::wet(c.base));
        flat(m, X * dist, len, PLAZA * 2., M::wet(c.base));
    }
    // Slab joints and frost lines break up the broad foreground below rooftops.
    if matches!(map.id, 1 | 3 | 4 | 5) {
        let gap = if map.id == 5 { 2.4 } else { 4.8 };
        for j in -49..=49 {
            let x = j as f32 * gap;
            if x.abs() >= LIMIT {
                continue;
            }
            for d in [X, Z] {
                let across = d.cross(Y);
                for s in [-1., 1.] {
                    let start = if x.abs() < PLAZA { PLAZA } else { 0. };
                    let p = across * x + d * s * (start + LIMIT) * 0.5 + Y * 0.00035;
                    patch(m, p, d * (LIMIT - start), across * 0.037, M::wet(c.edge));
                }
            }
        }
    }
    for i in 0..1120 {
        let p = v(
            r.range(-117., 117.),
            0.0007 + i as f32 * 0.0000009,
            r.range(-117., 117.),
        );
        if !outside(p, 3.) || !map.free(p, 0.08) {
            continue;
        }
        let col = match map.id {
            0 => r.pick(&[0x313847, 0x424b59, 0x323a48]),
            1 => r.pick(&[0x24424c, 0x47555a, 0x2d424d]),
            2 => r.pick(&[0x514753, 0x634c55, 0x473b46, 0x394645]),
            3 => r.pick(&[0xc9d8de, 0xdfe5e5, 0xaebfc8]),
            4 => r.pick(&[0x352d2c, 0x33292d, 0x29282b]),
            _ => r.pick(&[0x533751, 0x3c2d52, 0x3e3450]),
        };
        let w = r.range(0.421, 2.68);
        let d = r.range(0.461, 2.18);
        if map.id == 5 {
            patch(m, p, (X + Z) * w * 0.539, (X - Z) * w * 0.539, M::wet(col));
        } else {
            pool(
                m,
                r,
                p,
                w,
                d,
                12,
                if map.id == 3 {
                    M::new(col)
                } else {
                    M::wet(col)
                },
            );
        }
    }
}

fn frontage(m: &mut Mesh, b: &Block, map: &District, c: Palette, r: &mut Seed) {
    let id = map.id;
    let depth = match id {
        1 | 4 => 0.76,
        2 => 1.31,
        _ => 1.18,
    };
    for (d, len, across) in [(X, b.d, b.w), (-X, b.d, b.w), (Z, b.w, b.d), (-Z, b.w, b.d)] {
        let side = d.cross(Y);
        let p = v(b.x, 0.007, b.z) + d * (across * 0.5 + depth * 0.5);
        let count = (len / 1.81).ceil() as i32;
        let width = len / count as f32;
        let h = if d.x != 0. { 0.0004 } else { 0. };
        let edge = if id == 3 {
            M::new(0xd2dde0)
        } else {
            M::wet(c.curb)
        };
        for i in 0..count {
            let q = p + side * (width * (i as f32 + 0.5) - len * 0.5) + Y * h;
            if !outside(q, width * 0.54) || q.x.abs().max(q.z.abs()) > LIMIT - 0.8 {
                continue;
            }
            patch(m, q, side * (width - 0.018), d * (depth - 0.034), edge);
            let lip = q + d * (depth * 0.5 - 0.123) + Y * 0.001;
            patch(m, lip, side * (width - 0.018), d * 0.171, M::wet(c.edge));
            if matches!(id, 1 | 4) {
                if i % 2 == 0 {
                    for t in [-0.343, 0., 0.343] {
                        patch(
                            m,
                            lip + Y * 0.0003 + side * width * t,
                            side * (width * 0.162),
                            (d + side) * 0.165,
                            M::wet(c.trim),
                        );
                    }
                }
            } else if id == 0 {
                patch(
                    m,
                    q + Y * 0.0008,
                    d * 0.279,
                    side * (width - 0.028),
                    M::wet(0xdeaa41),
                );
                patch(
                    m,
                    q + Y * 0.0013,
                    d * 0.041,
                    side * (width - 0.028),
                    M::wet(0xffdb6d),
                );
            } else if id == 5 || id == 3 {
                let glow = if (i % 3 == 1) && id == 5 {
                    c.trim
                } else {
                    c.lamp
                };
                patch(
                    m,
                    lip + Y * 0.0004,
                    side * (width - 0.165),
                    d * 0.049,
                    M::lit(glow, 0.82),
                );
            } else {
                for _ in 0..3 {
                    let dot =
                        q + side * r.range(-0.46, 0.46) + d * r.range(-0.337, 0.237) + Y * 0.0011;
                    patch(m, dot, side * 0.08, d * 0.039, M::lit(0xff85ad, 0.51));
                }
            }
        }
    }
}

// Small objects here are flat enough to step over without a new collider.
fn metalwork(m: &mut Mesh, p: Vec3, c: Palette, id: u8) {
    if id == 1 {
        // Mooring hawser, wet rope and a brass cleat set into the paving.
        for j in 0..4 {
            let s = 0.227 + j as f32 * 0.038;
            for i in 0..13 {
                let a = TAU * i as f32 / 13.;
                let b = TAU * (i + 1) as f32 / 13.;
                line(
                    m,
                    p + dir(a) * s,
                    p + dir(b) * s,
                    0.029,
                    M::new(if (i + j) % 2 == 0 { 0xb39a62 } else { 0x90734f }),
                );
            }
        }
        line(
            m,
            p + X * 0.344,
            p + v(0.487, 0., -0.627),
            0.029,
            M::new(0xa18862),
        );
        prop(m, p + Y * 0.039, 0.282, 0.078, 0.083, M::new(STEEL));
        return;
    }
    let inside = if id == 4 {
        M::lit(0xff5611, 2.414)
    } else {
        M::wet(BLACK)
    };
    flat(m, p, 1.803, 0.746, M::wet(STEEL));
    flat(m, p + Y * 0.001, 1.68, 0.636, inside);
    for i in -8..=8 {
        flat(
            m,
            p + Y * 0.003 + X * (i as f32 * 0.095),
            0.059,
            0.629,
            M::wet(STEEL),
        );
    }
    for s in [-1., 1.] {
        flat(
            m,
            p + Y * 0.004 + Z * (s * 0.142),
            1.689,
            0.052,
            M::wet(STEEL),
        )
    }
    if id == 4 {
        m.light(p + Y * 0.241, c.lamp, 1.46, 3.84)
    }
}
fn litter(m: &mut Mesh, r: &mut Seed, p: Vec3, id: u8, c: Palette) {
    let count = match id {
        2 | 5 => 22,
        _ => 7,
    };
    for j in 0..count {
        let a = dir(r.angle());
        let b = a.cross(Y);
        let q = p + dir(r.angle()) * r.range(0.116, 1.122) + Y * (j as f32 * 0.00027);
        match id {
            2 => {
                let col = r.pick(&[0xff8182, 0xeda6bc, 0xfc5071, 0xe4423c, 0xf8bccc]);
                m.quad(
                    q - a * 0.098,
                    q + b * 0.043,
                    q + a * 0.058 + Y * 0.018,
                    q - b * 0.044,
                    M::lit(col, 0.312),
                );
            }
            5 => {
                let col = r.pick(&[0xfd4185, 0xe68bfc, 0xffac4a, 0x5ef0ec]);
                patch(m, q, a * 0.094, b * 0.043, M::lit(col, 0.521));
            }
            1 | 4 => {
                let t = M::wet(r.pick(&[0x7f674c, 0x5a605d, 0x6f4635, 0x909898]));
                patch(m, q, a * r.range(0.14, 0.414), b * 0.111, t);
                patch(m, q + Y * 0.001, a * 0.093, b * 0.036, M::wet(BLACK));
            }
            _ => {
                let t = M::new(r.pick(&[0xbfc9c9, 0xd5d2ce, 0xabb6be]));
                patch(m, q, a * 0.229, b * 0.313, t);
                patch(
                    m,
                    q + Y * 0.001 + b * 0.094,
                    a * 0.165,
                    b * 0.045,
                    M::new(if id == 3 { 0xc02c27 } else { c.edge }),
                );
                for k in 0..3 {
                    patch(
                        m,
                        q + Y * 0.001 - b * 0.04 * k as f32,
                        a * 0.169,
                        b * 0.015,
                        M::new(STEEL),
                    );
                }
            }
        }
    }
}

fn trail(m: &mut Mesh, r: &mut Seed, p: Vec3, id: u8) {
    let blood = M::wet(if id == 3 { 0x921a30 } else { 0x6d1023 });
    pool(m, r, p, 0.62, 0.39, 15, blood);
    for i in 0..14 {
        let q = p + v(r.range(-0.411, 0.411), 0.0004, i as f32 * 0.172);
        let s = r.range(0.027, 0.104);
        pool(m, r, q, s, s * 1.45, 6, blood);
    }
    for i in 0..4 {
        let s = if i % 2 == 0 { 1. } else { -1. };
        let q = p + v(s * 0.133, 0.001, 0.531 + i as f32 * 0.612);
        let t = rot(s * 0.123);
        patch(m, q, t * X * 0.115, t * Z * 0.162, blood);
        patch(m, q + t * Z * 0.138, t * X * 0.072, t * Z * 0.071, blood);
    }
}

fn story(m: &mut Mesh, map: &District, c: Palette, r: &mut Seed) {
    for i in 0..938 {
        let p = v(
            r.range(-117., 117.),
            0.012 + r.unit() * 0.002,
            r.range(-117., 117.),
        );
        if !outside(p, 2.9) || !map.free(p, 0.61) {
            continue;
        }
        let turn = match i % 12 {
            0 | 1 => r.angle(),
            _ => FRAC_PI_2 * (i % 4) as f32,
        };
        m.push(p, rot(turn), 1.);
        match i % 12 {
            0 => trail(m, r, Vec3::ZERO, map.id),
            2 | 3 if map.id != 2 && map.id != 5 => metalwork(m, Vec3::ZERO, c, map.id),
            4..=6 => {
                let mut a = -Z;
                let col = M::wet(if map.id == 3 { 0x8aa1b4 } else { 0x232331 });
                for _ in 0..11 {
                    let b = a + v(r.range(-0.21, 0.21), 0., 0.174);
                    line(m, a, b, r.range(0.023, 0.056), col);
                    a = b;
                }
            }
            _ => litter(m, r, Vec3::ZERO, map.id, c),
        }
        m.pop();
    }
}

// Vehicle shells use clipped corners. Local front is +Z. Wheel faces omit
// the unseen inner cap and only show the profile needed at street level.
fn wheel(m: &mut Mesh, p: Vec3, s: f32, r: f32) {
    let facing = X * s;
    let dark = M::new(0x0c1019);
    let hub = M::new(0x82919e);
    let outer = |i: i32| {
        let a = i as f32 * TAU / 12.;
        v(0., a.cos(), a.sin()) * r
    };
    let axis = facing * 0.17;
    for j in 0..12 {
        let u = outer(j);
        let w = outer(j + 1);
        m.quad(p + u, p + w, p + w - axis, p + u - axis, dark);
        m.quad(p + u, p + w, p + w * 0.664, p + u * 0.664, M::new(BLACK));
        m.tri(p, p + u * 0.664, p + w * 0.664, hub);
        if j % 2 == 0 {
            m.tri(
                p + facing * 0.003 + u * 0.262,
                p + facing * 0.003 + u * 0.58,
                p + facing * 0.003 + w * 0.58,
                dark,
            )
        }
    }
}

// The glass plane runs between two tiers of the vehicle shell. Chip paths
// and streaks are laid out in that plane even on the short, steep truck cab.
fn weathered_glass(m: &mut Mesh, foot: Vec3, crown: Vec3, style: u32, tint: u32) {
    let mut r = Seed(style as u64);
    let up = crown - foot;
    let axis = up.normalize_or_zero();
    let middle = (foot + crown) * 0.5 + Z * 0.006;
    let cool = M::new(0x35506a);
    let chrome = M::new(0xd0e2df);
    let shade = M::new(0x122137);
    patch(
        m,
        crown - up * 0.06 + Z * 0.005,
        X * 1.48,
        up * 0.112,
        shade,
    );
    for i in 0..3 {
        let x = r.range(-0.56, 0.37);
        let p = middle + X * x;
        patch(m, p, X * 0.072, up * 0.723 + X * 0.158, cool);
        patch(
            m,
            p + X * 0.075,
            X * 0.018,
            up * 0.723 + X * 0.158,
            if i == 1 { M::lit(tint, 0.094) } else { cool },
        );
    }
    for _ in 0..18 {
        let p = middle + X * r.range(-0.679, 0.679) + up * r.range(-0.392, 0.351) + Z * 0.004;
        m.tri(
            p - X * 0.004,
            p + X * 0.004,
            p + up * r.range(0.012, 0.123),
            M::new(0x69849b),
        );
    }
    if style & 2 == 0 {
        return;
    }
    let p = middle + X * r.range(-0.492, 0.492) + Z * 0.017;
    let radial = |k: usize| {
        let angle = TAU * k as f32 / 13.;
        X * angle.cos() + axis * angle.sin()
    };
    for i in 0..13 {
        let a = radial(i);
        let b = radial(i + 1);
        let q = p + a * 0.064;
        let end = p + a * r.range(0.123, 0.193) + b * 0.017;
        m.tri(
            p,
            p + a * 0.053,
            p + b * 0.053,
            if i % 3 == 0 { chrome } else { M::new(BLACK) },
        );
        m.tri(p + a * 0.041, p + b * 0.042, end, chrome);
        if i % 2 == 0 {
            m.tri(q, p + b * 0.071, p + b * 0.078, M::new(0x88b2c4));
        }
    }
}

fn coach(m: &mut Mesh, b: &Block, map: &District, c: Palette) {
    let id = map.id;
    let h = b.h;
    let w = b.w.min(b.d) * 0.5;
    let f = b.w.max(b.d) * 0.5;
    let truck = id == 1 || id == 4;
    let tall = h > 1.81;
    let turn = if b.w > b.d { FRAC_PI_2 } else { 0. } + if b.style & 1 == 0 { 0. } else { PI };
    m.push(v(b.x, 0., b.z), rot(turn), 1.);
    let body = M::new(match id {
        0 => [0x184760, 0xe2b847, 0x1f222e, 0x126450][(b.style >> 3) as usize % 4],
        1 => [0x347779, 0xf0a33a][(b.style >> 2) as usize % 2],
        2 => 0x231e2d,
        3 => 0xe1eeee,
        4 => 0x9e462b,
        _ => [0xa94479, 0x703fa4, 0xcf2b67][(b.style >> 4) as usize % 3],
    });
    let trim = M::new(if id == 2 { 0xd99f53 } else { c.trim });
    let silver = M::new(CHROME);
    let dark = M::new(BLACK);
    let glass = M::new(0x172e43);
    let top = if id == 0 || id == 3 { h - 0.128 } else { h };
    let belt = h * 0.541;
    let cab_back = if truck {
        f * 0.17
    } else {
        f * if tall || id == 2 { -0.957 } else { -0.767 }
    };
    let wind = if tall || truck { f * 0.927 } else { f * 0.566 };
    let roof_front = wind - f * if tall { 0.174 } else { 0.33 };
    let roof_back = cab_back
        + f * if tall || truck || id == 2 {
            0.059
        } else {
            0.251
        };
    let screen_foot = v(0., belt + 0.016, wind);
    let screen_top = v(0., top - 0.114, roof_front);
    weathered_glass(m, screen_foot, screen_top, b.style, c.lamp);
    let outline = |height: f32, width: f32, rear: f32, front: f32| {
        let k = 0.128;
        [
            v(width - k, height, front),
            v(width, height, front - k),
            v(width, height, rear + k),
            v(width - k, height, rear),
            v(k - width, height, rear),
            v(-width, height, rear + k),
            v(-width, height, front - k),
            v(k - width, height, front),
        ]
    };
    let mut hull = outline(0.182, w * 0.813, -f * 0.91, f * 0.944);
    let mut ring = |m: &mut Mesh, next: [Vec3; 8], t: M| {
        for j in 0..8 {
            let k = (j + 1) % 8;
            m.quad(hull[j], hull[k], next[k], next[j], t);
        }
        hull = next;
    };
    for (y, width, rear, front, t) in [
        (0.316, w * 0.93, -f * 0.988, f * 0.988, dark),
        (belt * 0.702, w * 0.92, -f * 0.978, f * 0.969, body),
        (belt * 0.84, w * 0.92, -f * 0.978, f * 0.969, trim),
        (belt, w * 0.885, -f * 0.948, f * 0.95, body),
        (belt + 0.016, w * 0.844, cab_back, wind, body),
        (top - 0.114, w * 0.746, roof_back, roof_front, glass),
        (top, w * 0.683, roof_back + 0.042, roof_front - 0.036, body),
    ] {
        ring(m, outline(y, width, rear, front), t);
    }
    for j in 1..7 {
        m.tri(hull[0], hull[j], hull[j + 1], body)
    }
    flat(m, v(0., 0.016, 0.), w * 1.973, f * 1.936, M::wet(0x101421));
    for s in [-1., 1.] {
        let radius = (h * 0.232).min(0.404);
        for z in [-0.619, 0.619] {
            wheel(m, v(s * w * 0.992, radius, z * f), s, radius);
        }
        let right = -Z * s;
        let side = X * s;
        for u in if truck {
            &[0.018, 0.99][..]
        } else {
            &[0.018, 0.384, 0.582, 0.99][..]
        } {
            let z = cab_back + 0.126 + (wind - cab_back - 0.254) * u;
            let z2 = roof_back + 0.126 + (roof_front - roof_back - 0.254) * u;
            let a = v(w * 0.848 * s, belt + 0.014, z);
            let b = v(w * 0.752 * s, top - 0.104, z2);
            patch(m, (a + b) * 0.5, b - a, Z * 0.093, dark);
        }
        for z in [-0.157, 0.42] {
            patch(
                m,
                v(s * w * 0.913, belt * 0.91, f * z),
                Z * 0.185,
                Y * 0.039,
                silver,
            )
        }
        for z in [-0.325, 0.039, 0.427] {
            let a = v(s * w * 0.936, 0.324, z * f);
            let b = v(s * w * 0.921, belt * 0.839, z * f);
            patch(m, (a + b) * 0.5, b - a, Z * 0.013, dark);
        }
        let face = screen_top - screen_foot;
        let blade = screen_foot + v(s * w * 0.326, 0., 0.025) + face * 0.103;
        patch(
            m,
            blade,
            X * 0.553 + face * 0.061,
            face.normalize_or_zero() * 0.022,
            dark,
        );
        patch(
            m,
            blade - X * 0.085 - face * 0.034,
            X * 0.208 + face * 0.061,
            face.normalize_or_zero() * 0.018,
            dark,
        );
        let marker = screen_top + v(s * w * 0.508, 0., 0.013) - face * 0.048;
        patch(
            m,
            marker,
            X * 0.326,
            face.normalize_or_zero() * 0.017,
            M::lit(0xffcd61, 0.723),
        );
        let mirror = v(s * w * 0.921, belt + 0.119, wind - 0.384);
        prop(m, mirror, 0.17, 0.113, 0.084, body);
        patch(m, mirror - Z * 0.044, X * 0.139, Y * 0.083, silver);
        patch(
            m,
            mirror - X * s * 0.109 - Y * 0.047,
            X * 0.141 + Y * s * 0.074,
            Y * 0.027,
            dark,
        );
        // Edge trim and reflections follow the actual front and rear extents.
        for u in [0.186, 0.503, 0.746] {
            let a = v(
                w * 0.848 * s,
                belt + 0.026,
                cab_back + (wind - cab_back) * u,
            );
            let b = v(
                w * 0.75 * s,
                top - 0.128,
                roof_back + (roof_front - roof_back) * u,
            );
            patch(m, (a + b) * 0.5, Z * 0.048, b - a, M::new(0x355269));
        }
        let sill = v(w * 0.942 * s, 0.277, 0.);
        patch(m, sill, Y * 0.047, Z * (f * 0.871), M::new(STEEL));
        for k in 0..15 {
            let p = v(
                s * w * 0.935,
                0.396 + (k % 3) as f32 * 0.027,
                (k as f32 - 7.) * 0.109,
            );
            patch(m, p, Y * 0.015, Z * 0.063 + Y * 0.017, M::new(0x393849));
        }
        let pos = side * (w * 0.925) + Y * belt * 0.768;
        if id == 0 {
            for j in -7..=7 {
                patch(m, pos + Z * (j as f32 * 0.265), Z * 0.123, Y * 0.076, dark)
            }
        } else {
            let tag = match id {
                1 => "KASUMI",
                2 => "HIGAN",
                3 => "119   救急",
                4 => "ORE 04",
                _ => "HOSHIMI",
            };
            m.text(
                pos,
                right,
                Y,
                tag,
                0.107,
                if id == 2 { dark } else { M::lit(PAINT, 0.464) },
            );
        }
        let light = if s > 0. {
            M::lit(0xedffff, 2.47)
        } else {
            M::lit(0xff1023, 2.14)
        };
        let end = Z * (s * f * 0.981);
        for i in [-1., 1.] {
            let center = end + X * w * 0.622 * i + Y * (belt * 0.712);
            patch(m, center, X * 0.443, Y * 0.149, dark);
            patch(m, center + Z * 0.005 * s, X * 0.393, Y * 0.104, light);
            for j in -3..=3 {
                patch(
                    m,
                    center + v(j as f32 * 0.041, 0., 0.006 * s),
                    X * 0.006,
                    Y * 0.104,
                    silver,
                );
            }
            patch(
                m,
                center + Z * 0.007 * s + X * i * 0.156,
                X * 0.065,
                Y * 0.098,
                M::lit(0xff7f18, 1.41),
            );
        }
        patch(m, end + Y * (belt * 0.711), X * 0.791, Y * 0.182, dark);
        for j in -1..=1 {
            patch(
                m,
                end + Y * (belt * 0.711 + j as f32 * 0.052) + Z * s * 0.009,
                X * 0.697,
                Y * 0.015,
                silver,
            );
        }
        let plate = v(0., 0.412, f * 0.991 * s);
        patch(m, plate, X * 0.422, Y * 0.148, M::new(0x0c5647));
        m.text(
            plate + Z * s * 0.003,
            X * s,
            Y,
            &format!("{:02}-{:02}", b.style % 87 + 11, (b.style >> 8) % 73 + 20),
            0.099,
            M::new(PAINT),
        );
    }
    match id {
        0 | 3 => {
            let ambulance = id == 3;
            let width = if ambulance { 1.487 } else { 0.557 };
            let roof = Y * (h - 0.064) + Z * (roof_front + roof_back) * 0.5;
            let color = if ambulance { 0xff1938 } else { 0xffc048 };
            prop(m, roof, width, 0.126, 0.206, M::lit(color, 1.9));
            for s in [-1., 1.] {
                if ambulance {
                    patch(m, roof + Z * s * 0.105, X * 0.521, Y * 0.119, silver);
                } else {
                    m.text(roof + Z * s * 0.105, X * s, Y, "TAXI", 0.109, dark);
                }
            }
        }
        1 | 4 => {
            let load = if id == 1 {
                M::new(0x11606d)
            } else {
                M::new(0x5f463b)
            };
            let d = f * 1.051;
            prop(
                m,
                v(0., (h + belt) * 0.5, -f * 0.437),
                w * 1.746,
                h - belt - 0.027,
                d,
                load,
            );
            for j in -2..=2 {
                let z = -f * 0.437 + j as f32 * d * 0.191;
                flat(m, v(0., h - 0.007, z), w * 1.747, 0.065, trim);
                for s in [-1., 1.] {
                    patch(
                        m,
                        v(s * w * 0.878, (h + belt) * 0.5, z),
                        Z * 0.064,
                        Y * (h - belt),
                        trim,
                    );
                }
            }
            patch(m, v(0., h * 0.762, -f * 0.966), X * 1.67, Y * 0.384, dark);
            m.text(
                v(0., h * 0.762, -f * 0.969),
                -X,
                Y,
                if id == 4 { "CAUTION" } else { "CARGO" },
                0.194,
                M::new(PAINT),
            );
        }
        2 => {
            for s in [-1., 1.] {
                patch(
                    m,
                    v(s * w * 0.758, top - 0.111, (roof_back + roof_front) * 0.5),
                    Z * (roof_front - roof_back - 0.264),
                    Y * 0.07,
                    trim,
                );
                for i in -3..=3 {
                    let z = (roof_back + roof_front) * 0.5 + i as f32 * 0.257;
                    let a = v(s * w * 0.858, belt + 0.034, z);
                    let b = v(s * w * 0.76, top - 0.098, z);
                    patch(m, (a + b) * 0.5, b - a, Z * 0.034, trim)
                }
            }
        }
        _ => {
            for s in [-1., 1.] {
                for j in -3..=3 {
                    let p = v(w * 0.927 * s, belt * 0.914, j as f32 * 0.29);
                    patch(
                        m,
                        p,
                        Y * 0.057,
                        Z * 0.113,
                        M::lit(if j % 2 == 0 { 0xffac19 } else { c.lamp }, 1.93),
                    )
                }
            }
        }
    }
    m.light(v(0., 0.824, f + 0.387), 0xd7f4ff, 2.42, 5.04);
    m.pop();
}

// The physical limit is at local z=0. Every part of this barrier is beyond
// the player volume, including the handles, eaves and illuminated panels.
fn fence_panel(m: &mut Mesh, id: u8, c: Palette, index: i32) {
    let dark = M::new(BLACK);
    let wall = M::new(c.edge);
    let trim = M::new(c.trim);
    let lamp = M::lit(c.lamp, 1.89);
    let pale = M::lit(PAINT, 0.38);
    let h = WALL_HEIGHT[id as usize];
    prop(m, v(0., h * 0.5, -0.554), 10.001, h, 0.254, wall);
    prop(
        m,
        v(-4.826, h * 0.54, -0.362),
        0.341,
        h * 1.116,
        0.322,
        dark,
    );
    prop(m, v(0., h, -0.442), 10., 0.141, 0.302, trim);
    prop(m, v(-4.818, h * 1.097, -0.366), 0.377, 0.166, 0.343, lamp);
    let upper = v(0., h * 0.788, -0.413);
    match id {
        0 => {
            for j in -4..=4 {
                patch(m, v(j as f32, h * 0.5, -0.42), X * 0.064, Y * h, dark)
            }
            for level in [2.64, 2.83, 3.03] {
                patch(m, v(0., level, -0.425), X * 10., Y * 0.038, M::new(STEEL));
            }
            prop(m, v(-4.827, 2.703, -0.423), 0.08, 0.903, 0.081, dark);
            patch(m, upper, X * 9.49, Y * 0.227, trim);
            patch(m, upper - Y * 0.234, X * 9.49, Y * 0.105, lamp);
        }
        1 | 4 => {
            for s in [-1., 1.] {
                let q = v(s * 2.418, h * 0.519, -0.361);
                patch(
                    m,
                    q,
                    X * 4.582,
                    Y * (h - 0.36),
                    M::new(if id == 4 { 0x2e2221 } else { 0x1c3944 }),
                );
                for j in -5..=5 {
                    let x = 0.384 * j as f32;
                    patch(m, q + X * x + Z * 0.005, X * 0.236, Y * (h - 0.406), wall);
                }
                patch(
                    m,
                    q + Z * 0.021,
                    v(4.416, s * (h - 0.417), 0.),
                    Y * 0.143,
                    M::new(STEEL),
                );
            }
            patch(m, v(0., 0.213, -0.212), X * 9.174, Y * 0.284, dark);
            for j in -8..=8 {
                patch(
                    m,
                    v(j as f32 * 0.526, 0.213, -0.201),
                    X * 0.277,
                    (Y - X) * 0.267,
                    trim,
                );
            }
        }
        2 => {
            prop(m, v(0., h + 0.182, -0.432), 10., 0.225, 0.769, dark);
            prop(m, v(0., h + 0.345, -0.436), 10., 0.117, 0.433, wall);
            for j in -13..=13 {
                patch(
                    m,
                    v(j as f32 * 0.345, h * 0.5, -0.416),
                    X * 0.151,
                    Y * (h - 0.085),
                    trim,
                )
            }
            for y in [0.34, 1.918] {
                patch(m, v(0., y, -0.381), X * 9.715, Y * 0.208, dark);
            }
            let p = v(-4.816, h + 0.667, -0.348);
            prop(m, p, 0.426, 0.57, 0.484, lamp);
            prop(m, p + Y * 0.333, 0.68, 0.146, 0.669, dark);
        }
        3 => {
            patch(m, upper, X * 9.483, Y * 0.689, trim);
            patch(m, upper + Z * 0.01, X * 9.474, Y * 0.067, lamp);
            for s in [-1., 1.] {
                let q = v(s * 3.332, 1.196, -0.414);
                patch(m, q, X * 1.387, Y * 0.424, pale);
                patch(m, q + Z * 0.008, X * 0.424, Y * 1.387, pale);
            }
            for j in 0..6 {
                patch(
                    m,
                    v(0., 0.117 + j as f32 * 0.092, -0.421),
                    X * 9.487,
                    Y * 0.036,
                    dark,
                );
            }
            prop(
                m,
                v(0., h + 0.13, -0.473),
                10.,
                0.115,
                0.621,
                M::new(0xe2eff4),
            );
        }
        _ => {
            for j in -5..=5 {
                let x = j as f32 * 0.844;
                let a = if (j + index) % 2 == 0 {
                    M::lit(c.trim, 1.783)
                } else {
                    lamp
                };
                patch(
                    m,
                    v(x, h * 0.519, -0.417),
                    X * 0.463,
                    Y * (h - 0.21),
                    M::new(0x6d3063),
                );
                patch(m, v(x, 1.044, -0.396), (X + Y) * 0.365, (X - Y) * 0.365, a);
            }
            for y in [0.177, h - 0.171] {
                patch(m, v(0., y, -0.351), X * 9.487, Y * 0.068, lamp);
            }
        }
    }
    if index % 2 == 0 {
        let p = v(0., h * 0.534, -0.194);
        patch(m, p, X * 3.097, Y * 0.884, pale);
        patch(m, p + Z * 0.011, X * 3.032, Y * 0.811, dark);
        m.text(
            p + Y * 0.127 + Z * 0.016,
            X,
            Y,
            "立入禁止",
            0.337,
            M::lit(c.trim, 1.211),
        );
        m.text(
            p - Y * 0.218 + Z * 0.016,
            X,
            Y,
            &format!("{}   {:02}", c.name, index + 1),
            0.158,
            pale,
        );
        m.light(v(-4.717, h + 0.223, 0.54), c.lamp, 2.34, 5.892);
    }
    flat(m, v(0.012, 0.012, 0.575), 9.934, 0.173, M::wet(c.trim));
}

fn boundary(m: &mut Mesh, map: &District, c: Palette) {
    for i in 0..4 {
        m.push(Vec3::ZERO, rot(i as f32 * FRAC_PI_2), 1.);
        flat(
            m,
            v(0., -0.012, -LIMIT - 0.475),
            LIMIT * 2. + 2.,
            1.044,
            M::new(BLACK),
        );
        for j in 0..24 {
            m.push(
                v(-LIMIT + 5. + j as f32 * 10., 0., -LIMIT),
                Quat::IDENTITY,
                1.,
            );
            fence_panel(m, map.id, c, i * 24 + j);
            m.pop();
        }
        m.pop();
    }
}

fn vehicle_light(m: &mut Mesh, b: &Block, id: u8, t: f32) {
    let p = v(b.x, 0., b.z);
    let a = if b.w > b.d { FRAC_PI_2 } else { 0. } + if b.style & 1 == 0 { 0. } else { PI };
    m.push(p, rot(a), 1.);
    let f = b.w.max(b.d) * 0.5;
    let w = b.w.min(b.d) * 0.5;
    let phase = (t * 0.917 + (b.style % 23) as f32 * 0.071).fract();
    if id == 3 {
        let z = f * if b.h > 1.81 {
            (-0.957 + 0.059 + 0.927 - 0.174) * 0.5
        } else {
            (-0.767 + 0.251 + 0.566 - 0.33) * 0.5
        };
        let s = if phase < 0.5 { -1. } else { 1. };
        let p = v(s * 0.53, b.h - 0.061, z);
        let e = if (phase * 4.).fract() < 0.55 {
            4.1
        } else {
            1.2
        };
        prop(m, p, 0.429, 0.125, 0.216, M::lit(0xff1d3a, e));
        m.glow(p, 0.685, 0xff2631, e * 0.244);
        m.light(p + Y * 0.416, 0xff1e2b, e, 4.771);
    } else if phase < 0.429 {
        for s in [-1., 1.] {
            let pos = v(
                s * (w * 0.622 + 0.156),
                b.h * 0.541 * 0.712,
                -f * 0.981 - 0.013,
            );
            patch(m, pos, X * 0.109, Y * 0.101, M::lit(0xff941d, 3.74));
            m.glow(pos, 0.223, 0xff982a, 0.774);
        }
    }
    m.pop();
}

pub fn animate(m: &mut Mesh, map: &District, t: f32, eye: Vec3) {
    for b in &map.blocks {
        if b.kind == 5 && eye.distance_squared(b.top()) < 43. * 43. {
            vehicle_light(m, b, map.id, t)
        }
    }
    // Loose cloth at the perimeter ripples from the post to its free end.
    if eye.x.abs().max(eye.z.abs()) < LIMIT - 49. {
        return;
    }
    let c = palette(map.id);
    for i in 0..4 {
        let turn = rot(i as f32 * FRAC_PI_2);
        for j in 0..12 {
            let p = turn * v(-LIMIT + 0.176 + j as f32 * 20., 0., -LIMIT - 0.405);
            if eye.distance_squared(p) > 51. * 51. {
                continue;
            }
            m.push(p, turn, 1.);
            let height = if map.id == 3 { 5.391 } else { 4.862 };
            prop(
                m,
                Y * (height * 0.5 + 0.872),
                0.061,
                height - 1.452,
                0.067,
                M::new(STEEL),
            );
            let corner = |k: i32| {
                let u = k as f32 / 10.;
                let wave = (u * 9.371 - t * 3.943 + p.x + p.z).sin();
                v(
                    2.34 * u,
                    height + u * (wave * 0.119 - 0.127),
                    u * (wave * 0.186 - 0.117),
                )
            };
            for k in 0..10 {
                let a = corner(k);
                let b = corner(k + 1);
                let stripe = Y * 0.777;
                m.quad(a, b, b - stripe, a - stripe, M::lit(c.trim, 0.412));
                if k % 3 == 0 {
                    m.quad(
                        a - stripe * 0.753,
                        b - stripe * 0.753,
                        b - stripe * 0.914,
                        a - stripe * 0.914,
                        M::lit(c.lamp, 0.91),
                    );
                }
            }
            m.pop();
        }
    }
}

pub fn build(m: &mut Mesh, map: &District) {
    let start = m.vertices.len();
    let c = palette(map.id);
    let mut r = Seed(map.seed ^ (map.id as u64).wrapping_mul(0xc492038e13a61221));
    ground(m, map, &mut r, c);
    roadways(m, map, c);
    for b in &map.blocks {
        match b.kind {
            0 | 4 => frontage(m, b, map, c, &mut r),
            5 => coach(m, b, map, c),
            _ => {}
        }
    }
    boundary(m, map, c);
    story(m, map, c, &mut r);
    for b in &map.blocks {
        // Keep the budget stable even when a layout exposes most facades.
        if m.vertices.len() - start > 128_000 * 3 {
            break;
        }
        if b.kind <= 4 {
            threshold(m, map, b, c, &mut r);
        }
    }
}

// Debris accumulates against the lee side of cover. Each patch stays inside
// a checked radius and leaves objective platforms and jump equipment clear.
fn threshold(m: &mut Mesh, map: &District, b: &Block, c: Palette, r: &mut Seed) {
    let n = if b.kind == 0 { 2 } else { 1 };
    for j in 0..n {
        let idx = ((b.style >> 3) as i32 + 2 * j).rem_euclid(4);
        let angle = idx as f32 * FRAC_PI_2;
        let (depth, width) = if idx % 2 == 0 { (b.d, b.w) } else { (b.w, b.d) };
        let p = v(b.x, 0.017, b.z)
            + rot(angle) * v(r.range(-0.311, 0.311) * width, 0., depth * 0.5 + 1.266);
        if !outside(p, 1.227)
            || !map.free(p, 1.172)
            || map
                .pads
                .iter()
                .chain(&map.sites)
                .chain(&map.traps)
                .chain(&map.drums)
                .any(|&q| q.distance_squared(p) < 4.92)
        {
            continue;
        }
        m.push(p, rot(angle), 1.);
        let dark = M::wet(BLACK);
        match map.id {
            0 => {
                // Cast-iron access plates with raised petals, bolt slots and a bright edge.
                let hub = Z * 0.117;
                for i in 0..16 {
                    let a = dir(i as f32 * TAU / 16.);
                    let b = dir((i + 1) as f32 * TAU / 16.);
                    m.tri(hub, hub + b * 0.479, hub + a * 0.479, dark);
                    m.quad(
                        hub + a * 0.507,
                        hub + b * 0.507,
                        hub + b * 0.479,
                        hub + a * 0.479,
                        M::wet(STEEL),
                    );
                    line(
                        m,
                        hub + Y * 0.001 + a * 0.334,
                        hub + Y * 0.001 + b * 0.334,
                        0.036,
                        M::wet(STEEL),
                    );
                    if i % 2 == 0 {
                        let q = hub + a * 0.191 + Y * 0.001;
                        patch(m, q, a * 0.171, a.cross(Y) * 0.069, M::wet(0x586679));
                    }
                }
                for s in [-1., 1.] {
                    let p = v(s * 0.617, 0., -0.535);
                    flat(m, p, 0.217, 0.139, M::wet(STEEL));
                    flat(m, p + Y * 0.002, 0.17, 0.059, M::lit(c.lamp, 1.06));
                }
            }
            1 => {
                // A torn net and floats in a dark wash of brine.
                pool(m, r, Vec3::ZERO, 0.961, 0.72, 15, M::wet(0x21414b));
                let knot = |i: i32, j: i32| {
                    v(
                        i as f32 * 0.159,
                        0.008,
                        j as f32 * 0.142 + i as f32 * 0.023 * (i as f32).cos(),
                    )
                };
                let twine = M::new(0x9e9168);
                for j in -3..=3 {
                    for i in -4..4 {
                        if j == 3 || r.unit() > 0.773 {
                            break;
                        }
                        line(m, knot(i, j), knot(i + 1, j), 0.012, twine);
                        line(m, knot(i, j), knot(i, j + 1), 0.012, twine);
                    }
                }
                for j in [-2, 0, 2] {
                    let q = knot(-4, j) + Y * 0.045;
                    m.tube(
                        q - Z * 0.049,
                        q + Z * 0.049,
                        0.054,
                        0.042,
                        5,
                        M::new(if j == 0 { PAINT } else { c.trim }),
                    );
                }
            }
            2 => {
                pool(m, r, Vec3::ZERO, 1.01, 0.672, 13, M::wet(0x343c39));
                for i in 0..21 {
                    let d = dir(i as f32 * 2.4);
                    let start = d * r.range(0.081, 0.653);
                    let tip = start + Y * r.range(0.061, 0.221) + d * 0.211;
                    let a = d.cross(Y) * 0.06;
                    m.tri(
                        start - a,
                        tip,
                        start + a,
                        M::new(r.pick(&[0x477c54, 0x3a6646, 0x719052])),
                    );
                }
                let q = v(0.317, 0.021, 0.247);
                patch(m, q, X * 0.165, Z * 0.494, M::new(0xf0e3ba));
                patch(m, q + Y * 0.002, X * 0.138, Z * 0.451, M::new(0x922f26));
                patch(m, q + Y * 0.004, X * 0.117, Z * 0.429, M::new(0xf0e3ba));
                m.text(q + Y * 0.006, -Z, -X, "桜", 0.104, M::new(0xa42a2a));
            }
            3 => {
                // Banked powder, with a pair of interrupted trolley tracks through it.
                let frost = M::new(0xdde9ed);
                let w = r.range(0.7, 1.);
                let mut a = X * w;
                for i in 1..=18 {
                    let b = if i == 18 {
                        X * w
                    } else {
                        dir(i as f32 * TAU / 18.) * v(w, 0., 0.713) * r.range(0.829, 1.101)
                    };
                    let c = a * 0.539 + Y * 0.063;
                    let d = b * 0.539 + Y * 0.063;
                    m.quad(a, c, d, b, frost);
                    m.tri(c, Y * 0.086, d, frost);
                    a = b;
                }
                for s in [-1., 1.] {
                    for i in -3..=3 {
                        let q = v(
                            i as f32 * 0.099,
                            0.092 - 0.005 * (i as f32).abs(),
                            s * 0.156,
                        );
                        patch(
                            m,
                            q,
                            v(0.078, -0.005 * (i as f32).signum(), 0.),
                            Z * 0.058,
                            M::new(0x829aaa),
                        );
                    }
                }
            }
            4 => {
                pool(m, r, Vec3::ZERO, 0.972, 0.913, 17, M::wet(0x201d21));
                // Hot cuttings under a warped inspection grate.
                for i in -4..=4 {
                    let p = v(i as f32 * 0.124, 0.006, 0.);
                    let a = p + Z * r.range(0.334, 0.693);
                    let b = p - Z * r.range(0.213, 0.547);
                    line(m, a, b, 0.094, M::wet(STEEL));
                    if r.unit() > 0.517 {
                        line(m, a + Y * 0.004, b + Y * 0.004, 0.027, M::lit(c.lamp, 1.51));
                    }
                }
                for i in -1..=1 {
                    let p = v(0., 0.019, i as f32 * 0.159);
                    line(m, p - X * 0.652, p + X * 0.652, 0.072, M::wet(0x726665));
                }
                for _ in 0..9 {
                    let start = dir(r.angle()) * r.range(0.617, 0.963);
                    let side = dir(r.angle()) * r.range(0.044, 0.098);
                    m.tri(
                        start + side,
                        start - side,
                        start + v(0.074, 0.071, 0.049),
                        M::new(0x774736),
                    );
                }
            }
            _ => {
                // Terrazzo star medallions and inset bulbs around venue thresholds.
                for i in 0..16 {
                    let a = dir(i as f32 * TAU / 16.);
                    let b = dir((i + 1) as f32 * TAU / 16.);
                    m.tri(Vec3::ZERO, b * 0.747, a * 0.747, M::wet(c.edge));
                    m.quad(a * 0.79, b * 0.79, b * 0.747, a * 0.747, M::new(0xe2b669));
                    let q = (a + b) * 0.441;
                    patch(
                        m,
                        q,
                        a * 0.052,
                        a.cross(Y) * 0.092,
                        M::lit(if i % 2 == 0 { c.lamp } else { c.trim }, 1.82),
                    );
                }
                star(m, Y * 0.002, 0.688, M::wet(0xffc593));
                star(m, Y * 0.004, 0.526, M::wet(c.trim));
                if b.style.is_multiple_of(4) {
                    m.light(Y * 0.293, c.lamp, 1.33, 3.15)
                }
            }
        }
        m.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_streets_respect_plaza_and_collision_bounds() {
        for id in 0..6 {
            let map = District::new(0xe614, id);
            let mut m = Mesh::default();
            build(&mut m, &map);
            assert!(m.trans.is_empty());
            assert!(m.vertices.len() < 130_000 * 3);
            for vertex in &m.vertices {
                let p = Vec3::from_array(vertex.pos);
                let extent = p.x.abs().max(p.z.abs());
                assert!(p.is_finite() && extent >= PLAZA - 0.001);
                if p.y > 0.24 && extent < LIMIT - 0.001 {
                    assert!(
                        map.near(p)
                            .any(|b| b.kind == 5 && b.contains(p, 0.001) && p.y <= b.h + 0.001),
                        "district {id}: unregistered obstruction at {p}"
                    );
                }
            }
        }
    }
}
