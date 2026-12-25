//! Seeded architecture. Walls face local +Z. Rooftop patterns are authored in the
//! same coordinates, then rotated onto the surface used by the movement solver.
use crate::district::{Block, District, LIMIT, Solid};
use crate::geo::{Mat as M, Mesh, v};
use sapphire_math::{Pcg32, Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const NIGHT: M = M::new(0x101324);
const STEEL: M = M::new(0x303749);
const WHITE: u32 = 0xfff0d4;
const RED: u32 = 0xff2243;
const PATH: M = M::lit(0xffdb61, 1.22);

#[derive(Clone, Copy)]
struct Scheme {
    wall: u32,
    base: u32,
    trim: u32,
    accent: u32,
    light: u32,
}

// The wall proper is recessed. Mullions, drain pipes and corner trim sit inside
// the movement footprint, while projecting objects get separate collision boxes.
const REVEAL: f32 = 0.166;

// Keep both yellow grips at ±0.32 of the frontage reachable. The centre of a
// marquee or eave projects over the door. Beyond it, a flush band carries on.
fn canopy(w: f32) -> f32 {
    w * 0.46
}

#[derive(Clone, Copy)]
struct Wall {
    origin: Vec3,
    rotation: Quat,
    width: f32,
    style: u32,
    primary: bool,
    public: bool,
    plaza: bool,
    high: bool,
    side: u32,
}

fn walls(b: Block, id: u8) -> impl Iterator<Item = Wall> {
    let front = if b.x.abs() > b.z.abs() {
        if b.x > 0. { 3 } else { 1 }
    } else if b.z > 0. {
        2
    } else {
        0
    };
    let second = (front + if b.style.is_multiple_of(2) { 1 } else { 3 }) % 4;
    (0..4).map(move |side| {
        let (width, depth) = if side % 2 == 0 {
            (b.w, b.d)
        } else {
            (b.d, b.w)
        };
        let rotation = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let origin = v(b.x, 0., b.z) + rotation * v(0., 0., depth * 0.5 - REVEAL);
        let primary = side == front;
        let plaza = id == 0 && b.x.abs() < 38. && b.z < 0. && b.z > -19. && primary;
        Wall {
            origin,
            rotation,
            width,
            side,
            style: b.style.wrapping_add(side * 173),
            primary,
            public: primary || side == second,
            plaza,
            high: primary && !plaza && (b.kind == 4 || (b.h > 8.3 && b.style.is_multiple_of(3))),
        }
    })
}

fn solid(center: Vec3, size: Vec3) -> Solid {
    Solid {
        x: center.x,
        z: center.z,
        w: size.x,
        d: size.z,
        h: center.y + size.y * 0.5,
        bottom: center.y - size.y * 0.5,
    }
}

impl Wall {
    fn bounds(self, center: Vec3, size: Vec3) -> Solid {
        let extent = if self.side.is_multiple_of(2) {
            size
        } else {
            v(size.z, size.y, size.x)
        };
        solid(self.origin + self.rotation * center, extent)
    }
}

fn palette(id: u8, style: u32) -> Scheme {
    let (wall, base, trim, accent, light) = match id {
        0 => (
            [0x455770, 0x614358, 0x34445a],
            0x223652,
            0x7f96a7,
            0xffad3b,
            0x4beaff,
        ),
        1 => (
            [0x286077, 0x387a82, 0x415878],
            0x16384c,
            0xa7bdb5,
            0xff7626,
            0x34ffe7,
        ),
        2 => (
            [0x703831, 0x562c39, 0x542930],
            0x30203b,
            0xf3af58,
            0xff3015,
            0xffb34f,
        ),
        3 => (
            [0xc6e4e8, 0xb4cedf, 0x85a9c2],
            0x485d76,
            0xf5fbff,
            0x13c8be,
            0x8fffea,
        ),
        4 => (
            [0x673838, 0x45394a, 0x813f2f],
            0x211f2e,
            0x98665a,
            0xff411d,
            0xff932d,
        ),
        _ => (
            [0x77398f, 0x4c397e, 0x602f64],
            0x2e234e,
            0xb27ed2,
            0xff277f,
            0xaa74ff,
        ),
    };
    Scheme {
        wall: wall[style as usize % 3],
        base,
        trim,
        accent,
        light,
    }
}

fn rect(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, mat: M) {
    let p = v(x, y, z);
    let a = Vec3::X * w * 0.5;
    let b = Vec3::Y * h * 0.5;
    m.quad(p - a - b, p + a - b, p + a + b, p - a + b, mat);
}

fn stripe(m: &mut Mesh, a: Vec3, b: Vec3, w: f32, mat: M) {
    let d = (b - a).cross(Vec3::Z).normalize_or_zero() * (w * 0.5);
    m.quad(a - d, a + d, b + d, b - d, mat);
}

fn text(m: &mut Mesh, x: f32, y: f32, z: f32, s: &str, h: f32, mat: M) {
    m.text(v(x, y, z), Vec3::X, Vec3::Y, s, h, mat);
}

fn star(m: &mut Mesh, p: Vec3, r: f32, n: usize, mat: M) {
    let tip = |i: usize| {
        let a = i as f32 * PI / n as f32;
        p + v(a.sin(), a.cos(), 0.) * if i.is_multiple_of(2) { r } else { r * 0.48 }
    };
    for i in 0..n * 2 {
        m.tri(p, tip(i), tip(i + 1), mat);
    }
}

fn cross(m: &mut Mesh, x: f32, y: f32, z: f32, d: f32, mat: M) {
    rect(m, x, y, z, d, d / 3., mat);
    for s in [-1., 1.] {
        rect(m, x, y + s * d / 3., z, d / 3., d / 3., mat);
    }
}

fn ring(m: &mut Mesh, p: Vec3, r: f32, w: f32, n: usize, mat: M) {
    let radial = |i: usize| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        v(c, s, 0.)
    };
    for j in 0..n {
        let a = radial(j);
        let b = radial(j + 1);
        m.quad(p + a * r, p + b * r, p + b * (r - w), p + a * (r - w), mat);
    }
}

fn safety_stripe(m: &mut Mesh, x: f32, y: f32, z: f32, w: f32, h: f32, mat: M) {
    let count = (w / (1.4 * h)).round().clamp(2., 22.) as i32;
    let step = w / count as f32;
    rect(m, x, y, z, w, h, NIGHT);
    for i in 0..count {
        let p = v(x - w * 0.5 + i as f32 * step, y - h / 2., z + 0.008);
        let a = v(step * 0.47, 0., 0.);
        let b = v(step * 0.46, h, 0.);
        m.quad(p, p + a, p + a + b, p + b, mat);
    }
}

// A shared pair of broken yellow bands identifies every reachable edge from either side.
fn lip(m: &mut Mesh, w: f32, h: f32, p: Scheme) {
    m.cuboid(v(0., h - 0.124, 0.035), v(w, 0.245, 0.206), M::new(p.base));
    rect(
        m,
        0.,
        h - 0.16,
        0.147,
        w - 0.1,
        0.033,
        M::lit(p.light, 0.63),
    );
    for s in [-1., 1.] {
        let x = s * w * 0.32;
        m.cuboid(v(x, h - 0.043, 0.045), v(w * 0.134, 0.11, 0.245), PATH);
        for i in 0..2 {
            let a = x - s * (w * 0.07 + 0.087 + i as f32 * 0.15);
            rect(m, a, h - 0.07, 0.154, 0.064, 0.112, PATH);
        }
    }
}

fn roof(m: &mut Mesh, b: Block, id: u8, p: Scheme) {
    m.push(b.top(), Quat::from_rotation_x(-FRAC_PI_2), 1.);
    let (w, d) = (b.w, b.d);
    let r = w.min(d) * 0.255;
    let base = M::new(p.base);
    let trim = M::new(p.trim);
    let color = M::lit(p.accent, 0.73);
    let mut ribs = match id {
        1 => 24,
        2 => 15,
        4 => 11,
        _ => 6,
    };
    if w < 10. {
        ribs /= 2;
    }
    rect(
        m,
        0.,
        0.,
        0.006,
        w - 0.12,
        d - 0.12,
        if id == 3 {
            M::new(0xc9e3ec)
        } else {
            M::new(p.wall)
        },
    );
    for j in 1..ribs {
        rect(
            m,
            w * (j as f32 / ribs as f32 - 0.5),
            0.,
            0.012,
            0.048,
            d - 0.35,
            base,
        );
    }
    for j in 1..=5 {
        rect(
            m,
            0.,
            d * (j as f32 / 6. - 0.5),
            0.012,
            w - 0.35,
            0.046,
            base,
        );
    }
    for s in [-1., 1.] {
        rect(m, 0., s * (d / 2. - 0.29), 0.018, w - 0.52, 0.12, base);
        rect(m, s * (w / 2. - 0.29), 0., 0.018, 0.12, d - 0.52, base);
        for t in [-1., 1.] {
            rect(
                m,
                t * w * 0.32,
                s * (d / 2. - 0.25),
                0.029,
                w * 0.134,
                0.37,
                PATH,
            );
            rect(
                m,
                t * (w / 2. - 0.25),
                s * d * 0.32,
                0.029,
                0.37,
                d * 0.134,
                PATH,
            );
        }
    }
    match id {
        0 => {
            for s in [-1., 1.] {
                let x = s * w * 0.258;
                rect(m, x, d * 0.22, 0.021, 2.22, 1.95, trim);
                rect(m, x, d * 0.22, 0.023, 2.04, 1.74, base);
                for j in -4..=4 {
                    rect(m, x, d * 0.22 + j as f32 * 0.174, 0.034, 1.88, 0.053, STEEL);
                }
            }
            text(
                m,
                0.,
                -d * 0.22,
                0.036,
                &format!("R {:02}", b.style % 99),
                r * 0.43,
                M::new(WHITE),
            );
        }
        1 => {
            for s in [-1., 1.] {
                safety_stripe(m, 0., s * d * 0.29, 0.026, w * 0.67, 0.31, color);
            }
            text(
                m,
                0.,
                0.,
                0.038,
                &format!("K-{:03}", b.style % 999),
                r * 0.82,
                trim,
            );
        }
        2 => {
            ring(m, v(0., 0., 0.024), r, 0.10, 24, color);
            star(m, v(0., 0., 0.026), r * 0.82, 8, M::new(p.trim));
            star(m, v(0., 0., 0.035), r * 0.62, 8, base);
        }
        3 => {
            ring(m, v(0., 0., 0.026), r, 0.16, 28, base);
            if b.style.is_multiple_of(3) {
                text(m, 0., 0., 0.034, "H", r * 1.44, base);
            } else {
                cross(m, 0., 0., 0.034, r * 1.16, M::new(0xce2137));
            }
        }
        4 => {
            for s in [-1., 1.] {
                let x = s * w * 0.30;
                rect(m, x, 0., 0.02, 1.57, d * 0.66, NIGHT);
                for i in -8..=8 {
                    rect(
                        m,
                        x,
                        i as f32 * d * 0.036,
                        0.03,
                        1.32,
                        d * 0.021,
                        if i % 4 == 0 { color } else { trim },
                    );
                }
            }
            text(m, 0., 0., 0.036, "HOT", r * 0.48, color);
        }
        _ => {
            ring(m, v(0., 0., 0.03), r, 0.074, 24, M::lit(p.light, 1.36));
            star(m, v(0., 0., 0.032), r * 0.86, 5, color);
            star(m, v(0., 0., 0.04), r * 0.67, 5, base);
        }
    }
    roof_trace(m, b, id);
    m.pop();
}

// Details behind the window bars sit between the glass and the mullions, so
// the silhouettes break up naturally when seen from street level.
fn window_detail(m: &mut Mesh, x: f32, y: f32, w: f32, h: f32, occupied: bool, seed: u32) {
    let side = if seed & 0x10 == 0 { -1. } else { 1. };
    let p = v(x + side * w * 0.226, y, 0.051);
    let shade = M::new(0x0e0b1b);
    if occupied && seed.is_multiple_of(13) {
        // Uneven shoulders, a tipped head, and one hand held up against the pane.
        let shoulder = p - Vec3::Y * (h * 0.055);
        let neck = shoulder + v(-side * 0.024, 0.092, 0.);
        let head = neck + v(-side * 0.044, 0.141, 0.);
        let waist = p - Vec3::Y * (h * 0.50);
        m.quad(
            waist - v(0.154, 0., 0.),
            waist + v(0.185, 0., 0.),
            shoulder + v(0.21, 0., 0.),
            shoulder - v(0.223, 0.066, 0.),
            shade,
        );
        m.quad(
            shoulder - v(0.223, 0.066, 0.),
            shoulder + v(0.21, 0., 0.),
            neck + v(0.065, 0.02, 0.),
            neck - v(0.077, 0., 0.),
            shade,
        );
        let point = |i: i32| {
            let (s, c) = (TAU * i as f32 / 9.).sin_cos();
            head + v(c * 0.122 - s * side * 0.039, s * 0.165, 0.)
        };
        for i in 0..9 {
            m.tri(head, point(i), point(i + 1), shade);
        }
        let elbow = shoulder + v(side * 0.297, -0.145, 0.);
        let palm = elbow + v(side * 0.037, 0.314, 0.);
        stripe(m, shoulder, elbow, 0.132, shade);
        stripe(m, elbow, palm, 0.077, shade);
        for k in -2..=2 {
            let j = k as f32;
            stripe(
                m,
                palm + Vec3::X * (j * 0.012),
                palm + v(0.039 * j, 0.139 - j * j * 0.011, 0.),
                0.017,
                shade,
            );
        }
        if seed & 4 == 0 {
            for s in [-1., 1.] {
                rect(
                    m,
                    head.x + s * 0.042,
                    head.y - s * side * 0.013,
                    0.054,
                    0.021,
                    0.016,
                    M::lit(RED, 3.2),
                );
            }
        }
    } else if seed.is_multiple_of(21) {
        let frost = M::lit(0x93c6d1, 0.42);
        let mut random = Pcg32::new(seed as u64, 19);
        let target = p + Vec3::Y * (h * 0.076);
        let mut previous = target + Vec3::X * 0.13;
        for j in 1..=9 {
            let (s, c) = (TAU * j as f32 / 9.).sin_cos();
            let radial = v(c, s, 0.);
            let a = target
                + radial
                    * if j == 9 {
                        0.13
                    } else {
                        0.062 + random.unit_f32() * 0.14
                    };
            let b = target + radial * 0.283;
            let end = target + radial * (0.289 + random.unit_f32() * 0.154) + v(-s, c, 0.) * 0.046;
            m.tri(target, previous, a, shade);
            stripe(m, a, b, 0.018, frost);
            stripe(m, b, end, 0.009, frost);
            if j % 2 == 0 {
                stripe(m, previous, a, 0.023, frost);
            }
            previous = a;
        }
    } else if seed.is_multiple_of(5) {
        let quiet = if occupied {
            M::lit(0x748995, 0.40)
        } else {
            M::new(0x364557)
        };
        let a = v(x - w * 0.28, y - h * 0.5, 0.052);
        let b = v(x + w * 0.10, y + h * 0.5, 0.052);
        let d = Vec3::X * (w * 0.13);
        m.quad(a, b, b + d, a + d, quiet);
        stripe(m, a + d * 1.47, b + d * 1.47, 0.039, quiet);
    }
}

// Continuous bays above street level. Vary the lights by tenancy and pull a
// different number of blinds across the occupied rooms.
fn upper(m: &mut Mesh, rng: &mut Pcg32, w: f32, h: f32, id: u8, p: Scheme, tower: bool) {
    let count = ((h - 3.6) / 2.86).round() as i32;
    if count < 1 {
        return;
    }
    let dh = (h - 3.75) / count as f32;
    let bays = ((w - 0.8) / if tower { 3.24 } else { 2.52 })
        .round()
        .max(2.) as i32;
    let dx = (w - 0.8) / bays as f32;
    let sash = M::new(p.base);
    let color = if id == 2 || id == 4 {
        p.light
    } else if rng.below(4) == 0 {
        0xffd095
    } else {
        p.light
    };
    for row in 0..count {
        let y = 3.56 + dh * (row as f32 + 0.5);
        let glass = dh * if id == 3 { 0.64 } else { 0.5 };
        let band = matches!(id, 1 | 3);
        if band || tower {
            rect(m, 0., y, 0.021, w - 0.34, glass + 0.22, sash);
        } else {
            m.cuboid(v(0., y - dh * 0.5, 0.065), v(w - 0.24, 0.14, 0.18), sash);
        }
        for j in 0..bays {
            let x = (j as f32 + 0.5 - bays as f32 * 0.5) * dx;
            let occupied = rng.below(10) < if id == 4 { 6 } else { 4 };
            let pane = if occupied {
                M::lit(color, 0.21 + 0.65 * rng.unit_f32())
            } else {
                M::new(if id == 3 { 0x24465d } else { 0x122034 })
            };
            let width = dx * if band { 0.94 } else { 0.78 };
            if !band && !tower {
                rect(m, x, y, 0.027, width + 0.18, glass + 0.18, sash);
            }
            rect(m, x, y, 0.044, width, glass, pane);
            if !tower {
                let detail = rng.state()[0] as u32;
                window_detail(m, x, y, width, glass, occupied, detail);
                rect(m, x, y, 0.059, 0.055, glass, sash);
                rect(m, x, y + glass * 0.21, 0.059, width, 0.044, sash);
                if occupied && rng.below(2) == 0 {
                    for k in 0..3 {
                        rect(
                            m,
                            x,
                            y + glass * (0.42 - 0.095 * k as f32),
                            0.068,
                            width,
                            glass * 0.049,
                            sash,
                        );
                    }
                }
            }
        }
        if tower && row % 4 == 0 {
            rect(
                m,
                0.,
                y - dh * 0.4,
                0.05,
                w - 0.24,
                0.077,
                M::lit(color, 1.01),
            );
        }
        if id == 3 {
            rect(
                m,
                0.,
                y - glass * 0.5 - 0.174,
                0.07,
                w - 0.2,
                0.15,
                M::new(p.accent),
            );
        }
        if id == 2 && !tower {
            eave(m, w, y - dh * 0.5, p);
        }
    }
}

fn notice(m: &mut Mesh, x: f32, y: f32, z: f32, style: u32) {
    let warning = style.is_multiple_of(2);
    let paint = M::new(if warning { 0xca1234 } else { 0x1a6784 });
    rect(m, x, y, z, 0.74, 0.94, M::new(0xe5ddd1));
    rect(m, x, y + 0.31, z + 0.008, 0.69, 0.21, paint);
    text(
        m,
        x,
        y + 0.31,
        z + 0.016,
        if warning { "危険" } else { "避難所" },
        0.16,
        M::lit(WHITE, 0.9),
    );
    if warning {
        text(m, x, y + 0.055, z + 0.016, "立入禁止", 0.15, NIGHT);
    } else {
        text(
            m,
            x,
            y + 0.04,
            z + 0.018,
            if style % 4 == 1 { "←" } else { "→" },
            0.36,
            paint,
        );
    }
    for j in 0..4 {
        rect(
            m,
            x - 0.031 * (j % 3) as f32,
            y - 0.155 - j as f32 * 0.064,
            z + 0.016,
            0.6 - 0.062 * (j % 3) as f32,
            0.021,
            STEEL,
        );
    }
}

// Short projecting box sign with its own colour on the narrow approach face.
fn blade_dimensions(h: f32, s: &str) -> (f32, f32, f32, f32, f32) {
    let n = s.chars().count() as f32;
    let step = ((h - 2.84) / n).clamp(0.31, 1.15);
    let length = step * n + 0.124;
    let w = step * 1.2;
    let mid = (h - 0.38 - length * 0.5).min(4.81);
    (n, step, length, w, mid)
}

fn blade(m: &mut Mesh, x: f32, h: f32, s: &str, accent: u32, bright: bool) {
    let (n, step, length, w, mid) = blade_dimensions(h, s);
    let ink = M::lit(accent, 2.23);
    let (bg, fg) = if bright {
        (M::lit(accent, 1.23), NIGHT)
    } else {
        (NIGHT, ink)
    };
    for s in [-1., 1.] {
        m.cuboid(
            v(x, mid + s * length * 0.35, 0.265),
            v(0.11, 0.11, 0.58),
            STEEL,
        );
    }
    m.cuboid(v(x, mid, 0.35 + w / 2.), v(0.33, length, w), STEEL);
    rect(m, x, mid, 0.36 + w, 0.155, length - 0.08, ink);
    for side in [-1., 1.] {
        m.push(
            v(x + 0.174 * side, mid, 0.35 + w * 0.5),
            Quat::from_rotation_y(side * FRAC_PI_2),
            1.,
        );
        rect(m, 0., 0., 0., w - 0.055, length - 0.058, bg);
        for u in [-1., 1.] {
            rect(m, u * w * 0.46, 0., 0.008, 0.024, length - 0.12, fg);
        }
        for (i, c) in s.chars().enumerate() {
            let y = step * (n * 0.5 - 0.5 - i as f32);
            if c == 'ー' {
                rect(m, 0., y, 0.016, 0.082, step * 0.75, fg);
            } else {
                text(m, 0., y, 0.016, &c.to_string(), step * 0.92, fg);
            }
        }
        m.pop();
    }
}

fn shutter(m: &mut Mesh, x: f32, w: f32, p: Scheme, style: u32) {
    rect(m, x, 1.46, 0.026, w, 2.91, M::new(p.base));
    for row in 0..20 {
        rect(
            m,
            x,
            0.07 + row as f32 * 0.14,
            0.042,
            w - 0.18,
            0.109,
            M::new(p.trim),
        );
    }
    m.cuboid(v(x, 2.91, 0.067), v(w, 0.24, 0.236), STEEL);
    for s in [-1., 1.] {
        rect(m, x + s * (w * 0.5 - 0.175), 1.42, 0.06, 0.076, 2.82, NIGHT);
    }
    notice(m, x - w * 0.24, 1.49, 0.065, style);
    if style % 3 != 1 {
        for s in [-1., 1.] {
            stripe(
                m,
                v(x - w * 0.5, 1.22 + s * 0.69, 0.091),
                v(x + w * 0.5, 1.22 - s * 0.69, 0.091),
                0.123,
                M::new(0xffbe34),
            );
        }
    }
}

fn transit_name(style: u32) -> (&'static str, &'static str, u32) {
    [
        ("月白 ラーメン", "餃子", 0xff4832),
        ("LUNA MART   24", "営業中", 0x3fdcfa),
        ("喫茶 月光", "珈琲", 0xff9073),
        ("東京電気", "東京電気", 0x78caff),
        ("ホテル  夜行", "ホテル", 0xff295c),
        ("焼鳥  赤花", "居酒屋", 0xffb839),
        ("SOUTH TAXI", "南口", 0xffbf33),
        ("SHIRO  RECORDS", "本店", 0xf456b2),
    ][style as usize % 8]
}

fn transit(m: &mut Mesh, rng: &mut Pcg32, w: f32, h: f32, p: Scheme, style: u32, front: bool) {
    let (name, hanging, color) = transit_name(style);
    let sign = M::lit(color, 1.1);
    let warm = matches!(style % 8, 0 | 2 | 5);
    let header = M::lit(if warm { 0xffdc92 } else { color }, 1.32);
    let n = ((w - 0.6) / 1.76).round().max(4.) as i32;
    let dx = (w - 0.6) / n as f32;
    for j in 0..n {
        let x = dx * (j as f32 + 0.5 - n as f32 * 0.5);
        let center = x.abs() < dx * 0.95;
        let pane = if warm {
            M::lit(0xffbb63, 0.38 + rng.unit_f32() * 0.33)
        } else {
            M::lit(0x4a939f, if center { 0.29 } else { 0.67 })
        };
        rect(m, x, 1.39, 0.039, dx - 0.058, 2.64, pane);
        if center {
            rect(m, x, 1.065, 0.061, 0.044, 0.52, M::new(WHITE));
            rect(m, x, 1.65, 0.061, dx - 0.063, 0.095, sign);
        } else if warm {
            for i in -3..=3 {
                rect(m, x + dx * i as f32 * 0.142, 1.5, 0.066, 0.032, 2.3, NIGHT);
            }
            rect(m, x, 0.34, 0.069, dx, 0.68, M::new(0x572732));
            for y in [0.77, 1.48, 2.04] {
                rect(m, x, y, 0.07, dx, 0.055, NIGHT);
            }
        } else if style % 8 == 1 {
            rect(m, x, 1., 0.053, dx - 0.1, 1.73, STEEL);
            for k in 0..4 {
                let y = 0.28 + k as f32 * 0.4;
                for i in -2..=2 {
                    let c =
                        [0xffd598, 0xec6e28, 0x8abbea, 0xff5888, 0x88dcaf][rng.below(5) as usize];
                    rect(
                        m,
                        x + dx * 0.18 * i as f32,
                        y + 0.158,
                        0.062,
                        dx * 0.15,
                        0.28,
                        M::lit(c, 0.93),
                    );
                }
                rect(m, x, y, 0.074, dx, 0.052, M::lit(WHITE, 1.16));
            }
        } else {
            rect(m, x, 0.44, 0.06, dx - 0.06, 0.86, M::new(p.base));
            rect(m, x, 2.56, 0.06, dx - 0.18, 0.077, header);
            if j % 3 == 0 {
                notice(m, x, 1.66, 0.083, style.wrapping_add(j as u32));
            }
        }
        rect(m, x - dx / 2., 1.39, 0.085, 0.082, 2.73, STEEL);
    }
    let span = canopy(w);
    rect(m, 0., 3.16, 0.106, w - 0.28, 0.83, NIGHT);
    for s in [-1., 1.] {
        rect(m, 0., 3.16 + 0.30 * s, 0.115, w - 0.34, 0.063, sign);
    }
    m.cuboid(v(0., 3.16, 0.137), v(span, 0.81, 0.36), NIGHT);
    rect(m, 0., 3.16, 0.328, span - 0.08, 0.697, header);
    text(m, 0., 3.16, 0.343, name, 0.524, NIGHT);
    if warm {
        for s in [-1., 1.] {
            let x = s * (w / 2. - 0.81);
            m.tube(
                v(x, 1.9, 0.24),
                v(x, 2.55, 0.24),
                0.19,
                0.19,
                12,
                M::lit(color, 2.1),
            );
            stripe(m, v(x, 2.53, 0.253), v(x, 2.76, 0.253), 0.028, NIGHT);
            for y in [1.991, 2.069, 2.414, 2.49] {
                rect(m, x, y, 0.441, 0.287, 0.017, M::lit(0x88251c, 0.28));
            }
            for y in [1.92, 2.53, 2.72] {
                m.cuboid(v(x, y, 0.24), v(0.33, 0.051, 0.34), NIGHT);
            }
            text(m, x, 2.26, 0.451, "酒", 0.29, NIGHT);
        }
        let r = span * 0.5;
        m.quad(
            v(-r, 2.72, 0.13),
            v(-r, 2.52, 0.75),
            v(r, 2.52, 0.75),
            v(r, 2.72, 0.13),
            M::new(0xac233a),
        );
        rect(m, 0., 2.441, 0.75, span, 0.16, M::new(0x82162c));
    }
    if front && h > 5.2 {
        blade(m, 0.5 - w / 2., h, hanging, color, warm);
    }
    m.light(
        v(0., 2.55, 1.24),
        if warm { 0xff8e44 } else { color },
        3.81,
        7.4,
    );
}

fn industrial(m: &mut Mesh, w: f32, h: f32, p: Scheme, style: u32, foundry: bool, front: bool) {
    let door = (w * 0.54).min(7.2);
    let iron = M::new(p.base);
    let stripe_color = M::lit(p.accent, 0.66);
    let end = w * 0.5 - 0.28;
    // Set the large roll door off center with a smaller apron for the loading crew.
    let x = door * 0.5 - end + 0.21;
    let gap = w - door - 1.12;
    let j = end - gap * 0.5;
    if foundry {
        rect(m, x, 1.52, 0.035, door, 3., NIGHT);
        for i in 0..8 {
            let y = 0.28 + i as f32 * 0.329;
            let flame = M::lit(
                if i > 3 { p.accent } else { p.light },
                2.8 - i as f32 * 0.235,
            );
            rect(m, x, y, 0.052, door - 0.35, 0.201, flame);
        }
        for i in -2..=2 {
            rect(
                m,
                x + i as f32 * door * 0.168,
                1.45,
                0.076,
                0.16,
                2.93,
                STEEL,
            );
        }
        safety_stripe(m, x, 2.96, 0.093, door, 0.225, PATH);
        for i in 0..2 {
            let a = v(end - 0.28 - i as f32 * 0.39, 0., 0.143);
            m.tube(a, a + Vec3::Y * (h - 0.36), 0.151, 0.151, 6, M::new(p.trim));
            for y in [0.74, 2.37, h - 0.72] {
                m.cuboid(a + Vec3::Y * y, v(0.34, 0.118, 0.34), iron);
            }
        }
    } else {
        shutter(m, x, door, p, style);
        for i in -3..=3 {
            let a = j + i as f32 * gap * 0.136;
            rect(m, a, 1.56, 0.039, 0.058, 2.92, iron);
        }
    }
    let hatch = j - if foundry { 0.32 } else { 0. };
    rect(m, hatch, 1.17, 0.054, 1.44, 2.34, iron);
    rect(m, hatch, 1.13, 0.073, 1.26, 2.26, M::new(p.trim));
    rect(m, hatch, 1.72, 0.086, 0.85, 0.39, NIGHT);
    rect(m, hatch + 0.39, 1., 0.097, 0.171, 0.064, NIGHT);
    let sign = if foundry { "危険" } else { "受付" };
    text(m, hatch, 1.72, 0.098, sign, 0.276, M::lit(p.light, 2.));
    if gap > 4.2 {
        notice(m, hatch - 1.25, 1.36, 0.10, style);
    }
    if front {
        let letters = if foundry { "KUROGANE" } else { "KASUMI" };
        let title = format!("{}   /   {:02}", letters, style % 98 + 1);
        rect(m, x, 3.31, 0.04, door, 0.52, iron);
        text(m, x, 3.30, 0.061, &title, 0.367, M::lit(WHITE, 1.04));
    }
    m.cuboid(v(0., 3.58, 0.11), v(w - 0.12, 0.18, 0.29), stripe_color);
    for s in [-1., 1.] {
        m.cuboid(
            v(x + s * door * 0.5, 1.51, 0.119),
            v(0.15, 3.02, 0.244),
            iron,
        );
    }
    m.cuboid(
        v(hatch, 2.49, 0.14),
        v(1.23, 0.15, 0.212),
        M::lit(p.light, 2.6),
    );
    m.light(
        v(if foundry { x } else { hatch }, 2.25, 1.38),
        p.light,
        4.2,
        8.4,
    );
}

fn eave(m: &mut Mesh, w: f32, y: f32, p: Scheme) {
    rect(m, 0., y, 0.149, w - 0.19, 0.33, M::new(p.base));
    rect(m, 0., y + 0.1, 0.159, w - 0.21, 0.031, M::lit(p.trim, 0.5));
    let r = canopy(w) * 0.5;
    let ends = [
        (-r, 0.29),
        (-r * 0.79, 0.044),
        (0., 0.),
        (r * 0.79, 0.044),
        (r, 0.29),
    ];
    for seg in ends.windows(2) {
        let (a, dy) = seg[0];
        let (b, ey) = seg[1];
        let start = v(a, y + dy, 0.38);
        let end = v(b, y + ey, 0.38);
        let slope = v(0., 0.29, -0.35);
        m.quad(start, end, end + slope, start + slope, M::new(p.base));
        m.quad(
            start,
            end,
            end - Vec3::Y * 0.19,
            start - Vec3::Y * 0.19,
            M::new(0x462038),
        );
        stripe(
            m,
            start + Vec3::Z * 0.015,
            end + Vec3::Z * 0.015,
            0.046,
            M::lit(p.trim, 0.71),
        );
    }
}

fn shrine(m: &mut Mesh, w: f32, h: f32, p: Scheme, style: u32, front: bool) {
    let n = ((w - 0.54) / 2.06).round().max(3.) as i32;
    let gap = (w - 0.5) / n as f32;
    let vermilion = M::lit(0xc5311e, 0.371);
    let wood = M::new(0x36182a);
    rect(m, 0., 1.7, 0.022, w - 0.22, 3.4, wood);
    for i in 0..n {
        let x = (i as f32 + 0.5 - n as f32 * 0.5) * gap;
        let intensity = if x.abs() < gap {
            0.23
        } else if (i as u32 + style % 5).is_multiple_of(4) {
            0.053
        } else {
            0.77
        };
        rect(
            m,
            x,
            1.46,
            0.035,
            gap - 0.22,
            2.19,
            M::lit(0xffbc6b, intensity),
        );
        for j in -2..=2 {
            rect(
                m,
                x + j as f32 * gap * 0.172,
                1.49,
                0.055,
                0.041,
                2.24,
                wood,
            );
        }
        for y in [0.68, 1.22, 1.76, 2.29] {
            rect(m, x, y, 0.059, gap - 0.16, 0.047, wood);
        }
        m.cuboid(
            v(x - gap * 0.5, 1.58, 0.129),
            v(0.16, 3.16, 0.215),
            vermilion,
        );
    }
    m.cuboid(
        v(w / 2. - 0.25, 1.58, 0.129),
        v(0.16, 3.16, 0.215),
        vermilion,
    );
    for y in [0.31, 2.61, 3.12] {
        m.cuboid(v(0., y, 0.135), v(w - 0.2, 0.125, 0.196), vermilion);
    }
    if front {
        let s = ["夜桜", "月光", "白花", "朝日", "赤月", "花灯"][style as usize % 6];
        rect(m, 0., 2.871, 0.238, 1.79, 0.55, M::new(p.trim));
        rect(m, 0., 2.871, 0.249, 1.70, 0.478, NIGHT);
        text(m, 0., 2.875, 0.262, s, 0.409, M::lit(p.trim, 1.98));
        // Twisted straw rope and folded white lightning streamers.
        let r = (w * 0.36).min(4.);
        let rope = |t: f32| v(t * r, 2.33 + t * t * 0.62, 0.241);
        for i in -5..5 {
            let a = rope(i as f32 / 5.);
            let b = rope((i + 1) as f32 / 5.);
            stripe(m, a, b, 0.084, M::new(0xd7a24c));
            if i % 2 == 0 {
                let q = a + Vec3::Z * 0.016;
                for k in 0..3 {
                    let start = q - v(0., k as f32 * 0.109, 0.);
                    stripe(
                        m,
                        start,
                        start - v(0.107, 0.117, 0.),
                        0.123,
                        M::lit(WHITE, 0.78),
                    );
                }
            }
        }
        for s in [-1., 1.] {
            let x = (w * 0.5 - 0.79) * s;
            let lit = M::lit(
                if style.is_multiple_of(2) {
                    0xff5c25
                } else {
                    0xffc569
                },
                2.12,
            );
            m.ball(v(x, 2.24, 0.39), v(0.24, 0.38, 0.21), 7, 4, lit);
            for y in [1.91, 2.57] {
                m.cuboid(v(x, y, 0.39), v(0.23, 0.071, 0.24), wood);
            }
            star(m, v(x, 2.23, 0.623), 0.16, 6, wood);
        }
        m.light(v(0., 2.5, 1.29), 0xff8832, 4., 8.);
    }
    if h <= 5.1 {
        eave(m, w, h - 0.85, p);
    }
}

fn infirmary(m: &mut Mesh, w: f32, p: Scheme, style: u32, front: bool) {
    let pane = M::lit(0x397188, 0.47);
    let white = M::lit(0xf8ffff, 0.56);
    let acrylic = M::lit(p.accent, 0.95);
    let bay = (w - 3.36) * 0.5;
    for s in [-1., 1.] {
        let x = s * (1.52 + bay * 0.5);
        rect(m, x, 1.53, 0.039, bay, 2.1, pane);
        for j in -2..=2 {
            rect(m, x + bay * 0.21 * j as f32, 1.55, 0.06, 0.039, 2.15, white);
        }
        rect(m, x, 1.22, 0.074, bay, 0.16, acrylic);
        if bay > 2.1 {
            notice(m, x + 0.25, 1.67, 0.096, style);
        }
        rect(m, s * 0.72, 1.31, 0.064, 1.4, 2.6, STEEL);
        rect(m, s * 0.72, 1.35, 0.077, 1.26, 2.34, pane);
        rect(m, s * 0.72, 1.22, 0.089, 1.26, 0.167, white);
        m.cuboid(v(s * 1.49, 1.36, 0.121), v(0.13, 2.72, 0.23), white);
        if !front {
            stripe(
                m,
                v(-1.46, 1.32 + s * 0.55, 0.11),
                v(1.46, 1.32 - s * 0.55, 0.11),
                0.17,
                M::lit(0xc61438, 0.55),
            );
        }
    }
    let span = canopy(w);
    rect(m, 0., 3.1, 0.128, w - 0.2, 0.91, white);
    rect(m, 0., 3.1, 0.142, w - 0.22, 0.19, acrylic);
    m.cuboid(v(0., 3.1, 0.129), v(span, 0.92, 0.284), white);
    rect(m, 0., 3.53, 0.28, span - 0.03, 0.094, acrylic);
    let sign = if front {
        ["救急受付", "入院棟", "救急口", "病院", "正面口", "別館"][style as usize % 6]
    } else {
        "閉鎖"
    };
    text(m, 0., 3.10, 0.29, sign, 0.484, NIGHT);
    for s in [-1., 1.] {
        cross(m, s * 1.75, 3.11, 0.291, 0.59, M::lit(0xe10b36, 1.53));
    }
    m.cuboid(
        v(0., 2.634, 0.29),
        v(3.72, 0.062, 0.36),
        M::lit(p.light, 2.45),
    );
    m.light(v(0., 2.4, 1.22), p.light, 3.42, 7.46);
}

fn theater_name(style: u32) -> (&'static str, &'static str, u32) {
    [
        ("STELLA", "星光", 0xff3586),
        ("NOVA  CINEMA", "星館", 0xb885ff),
        ("MIRROR CLUB", "星夜", 0x55deff),
        ("カラオケ", "カラオケ", 0xf21e65),
        ("MIDNIGHT", "夜行", 0xff91bb),
        ("STAR PARADE", "遊園", 0xff8d38),
    ][style as usize % 6]
}

fn theater(m: &mut Mesh, w: f32, h: f32, p: Scheme, style: u32, front: bool) {
    let (sign, vertical, light) = theater_name(style);
    let tube = M::lit(light, 2.4);
    let bulb = M::lit(0xffde8e, 2.8);
    let r = w * 0.5 - 0.32;
    let n = (w / 1.65).round().max(4.) as i32;
    let dx = r * 2. / n as f32;
    rect(m, 0., 1.37, 0.021, w - 0.32, 2.74, M::new(p.base));
    for i in 0..n {
        let x = dx * (i as f32 + 0.5 - n as f32 * 0.5);
        rect(m, x, 1.27, 0.042, dx - 0.14, 2.41, M::lit(light, 0.25));
        rect(m, x, 1.26, 0.056, dx - 0.21, 2.29, NIGHT);
        if x.abs() > dx && !front {
            let glyph = ["星", "月", "花", "夜"][(i as usize + style as usize) % 4];
            text(m, x, 1.36, 0.074, glyph, 0.84, tube);
            for y in [0.61, 2.08] {
                rect(m, x, y, 0.078, dx * 0.53, 0.051, bulb);
            }
        } else if x.abs() > dx {
            star(m, v(x, 1.52, 0.074), dx * 0.387, 5, tube);
            star(m, v(x, 1.52, 0.081), dx * 0.29, 5, M::new(p.base));
            for j in 0..3 {
                rect(
                    m,
                    x,
                    0.62 + j as f32 * 0.088,
                    0.074,
                    dx * (0.31 + 0.085 * j as f32),
                    0.022,
                    bulb,
                );
            }
        } else {
            rect(m, x, 1.05, 0.07, dx - 0.23, 0.13, tube);
            rect(m, x.signum() * 0.23, 1.1, 0.087, 0.042, 0.61, bulb);
        }
    }
    let fascia = M::lit(0x8c1457, 0.39);
    let span = canopy(w);
    rect(m, 0., 3.04, 0.119, w - 0.21, 1.09, fascia);
    rect(m, 0., 3.04, 0.127, w - 0.24, 0.81, NIGHT);
    for s in [-1., 1.] {
        rect(m, 0., 3.04 + s * 0.46, 0.139, w - 0.35, 0.041, tube);
        star(m, v(s * w * 0.354, 3.04, 0.143), 0.281, 5, bulb);
        rect(m, s * w * 0.354, 2.70, 0.148, w * 0.15, 0.03, tube);
    }
    m.cuboid(v(0., 3.04, 0.217), v(span, 1.12, 0.46), fascia);
    rect(m, 0., 3.04, 0.46, span - 0.08, 0.812, NIGHT);
    text(m, 0., 3.04, 0.483, sign, (span * 0.137).min(0.611), tube);
    let bulbs = if front {
        (span * 2.25).round() as i32
    } else {
        0
    };
    for s in [-1., 1.] {
        if !front {
            rect(m, 0., 3.04 + s * 0.472, 0.467, span - 0.12, 0.057, tube);
        }
        for i in 0..bulbs {
            let x = (i as f32 + 0.5 - bulbs as f32 * 0.5) * (span - 0.1) / bulbs as f32;
            rect(
                m,
                x,
                3.04 + s * 0.472,
                0.467,
                0.106,
                0.098,
                if i % 3 == 0 { tube } else { bulb },
            );
        }
        m.cuboid(v(r * s, 1.22, 0.137), v(0.13, 2.43, 0.206), tube);
    }
    if front && h > 5.46 {
        blade(m, 0.64 - w * 0.5, h, vertical, light, false);
    }
    m.light(v(0., 2.32, 1.45), light, 5.12, 8.27);
}

// Service alleys: banded conduits, maintenance hatches, rust and evacuation notices.
fn service(m: &mut Mesh, w: f32, h: f32, id: u8, p: Scheme, style: u32) {
    let sign = M::lit(p.light, 1.94);
    let metal = M::new(p.trim);
    let x = 0.263 * w;
    shutter(m, -x, w * 0.41, p, style);
    rect(m, 0., 3.29, 0.03, w - 0.34, 0.106, M::new(p.base));
    if id == 1 || id == 4 {
        for s in [-1., 1.] {
            let a = v(x + 0.147 * s, 0.02, 0.102);
            m.tube(a, a + Vec3::Y * (h - 0.34), 0.104, 0.104, 5, metal);
            for j in 0..3 {
                rect(
                    m,
                    x + 0.147 * s,
                    0.45 + 1.35 * j as f32,
                    0.214,
                    0.219,
                    0.096,
                    NIGHT,
                );
            }
        }
        safety_stripe(m, -x, 3.07, 0.141, w * 0.39, 0.14, M::lit(p.accent, 0.87));
    } else {
        m.cuboid(v(x, 1.92, 0.088), v(1.75, 1.07, 0.226), metal);
        rect(m, x, 1.92, 0.211, 1.53, 0.91, NIGHT);
        for j in -3..=3 {
            rect(m, x, 1.92 + j as f32 * 0.11, 0.222, 1.47, 0.054, metal);
        }
        rect(m, x - 0.66, 0.68, 0.067, 0.079, 1.36, metal);
        rect(m, x + 0.68, 0.68, 0.067, 0.079, 1.36, metal);
    }
    let label = match id {
        1 => "LOADING",
        3 => "ISOLATION",
        4 => "NO ENTRY",
        5 => "STAGE DOOR",
        _ => "SERVICE",
    };
    rect(m, -x, 3.26, 0.104, 2.3, 0.33, NIGHT);
    text(m, -x, 3.26, 0.12, label, 0.245, sign);
    m.cuboid(v(x, 2.88, 0.128), v(1.28, 0.11, 0.26), sign);
    if w > 9. {
        notice(m, 0.23, 1.5, 0.056, style);
    }
    let message = match (style >> 13) % 9 {
        0 => Some("NO ONE LEFT"),
        1 => Some("STAY HIGH"),
        2 if id == 3 => Some("NO BEDS"),
        3 if id == 1 => Some("LAST BOAT  02"),
        4 if id == 4 => Some("GATE 5 BURNED"),
        _ => None,
    };
    if let Some(line) = message {
        m.push(v(-x, 2.01, 0.132), Quat::from_rotation_z(0.09), 1.);
        text(m, 0., 0., 0., line, 0.32, M::lit(0x850b28, 0.52));
        stripe(
            m,
            v(-1., -0.205, 0.),
            v(0.9, -0.178, 0.),
            0.045,
            M::new(0x74091e),
        );
        m.pop();
    } else if (style >> 9) % 5 == 2 {
        // A small bloody palm and streaks show where someone tried to lift the shutter.
        let print = M::lit(0x9b0c24, 0.32);
        m.push(v(-x + 0.72, 1.41, 0.134), Quat::from_rotation_z(-0.23), 1.);
        rect(m, 0., 0., 0., 0.195, 0.145, print);
        for i in -2..=2 {
            let n = i as f32;
            stripe(
                m,
                v(n * 0.04, 0.053, 0.),
                v(n * 0.066, 0.233 - 0.031 * n * n, 0.),
                0.033,
                print,
            );
            stripe(
                m,
                v(n * 0.04, -0.054, 0.),
                v(n * 0.041, -0.22 - 0.088 * (n * 7.3).sin(), 0.),
                0.019,
                print,
            );
        }
        m.pop();
    }
}

fn high_dimensions(w: f32, h: f32, id: u8, p: Scheme, style: u32) -> (&'static str, u32, f32, f32) {
    let key = (style >> 10) as usize % 4;
    let (name, col) = match id {
        1 => (["霞港", "保守", "鉄道", "受付"][key], p.light),
        2 => (["彼岸神社", "月白", "桜花", "彼岸"][key], p.accent),
        3 => (
            ["総合病院", "救急", "入院棟", "銀星病院"][key],
            if key == 1 { RED } else { p.light },
        ),
        4 => (["黒鉄製鋼", "危険", "工場", "黒鉄"][key], p.accent),
        5 => (
            ["星海遊園", "カラオケ", "ホテル", "遊園地"][key],
            [p.accent, p.light, 0xffb646, 0x38e3ff][key],
        ),
        _ => (
            ["月白ホテル", "東京電気", "カラオケ", "新宿駅前"][key],
            [0xff2663, p.light, 0xff4c94, 0xffb650][key],
        ),
    };
    let step = ((h - 4.26) / name.chars().count() as f32)
        .min(2.36)
        .min(w * 0.216);
    // Keep the running line below both edge markers clear of the vertical sign.
    let x = if style & 8 == 0 {
        w * 0.103
    } else {
        -w * 0.103
    };
    (name, col, step, x)
}

fn high_sign(m: &mut Mesh, w: f32, h: f32, id: u8, p: Scheme, style: u32) {
    let (name, col, step, x) = high_dimensions(w, h, id, p, style);
    let lit = M::lit(col, 2.13);
    for (i, c) in name.chars().enumerate() {
        let y = h - 0.46 - step * (i as f32 + 0.5);
        m.cuboid(
            v(x, y, 0.211),
            v(step * 1.06, step * 0.974, 0.28),
            M::new(p.base),
        );
        rect(m, x, y, 0.361, step, step * 0.927, lit);
        rect(m, x, y, 0.375, step * 0.937, step * 0.889, NIGHT);
        if c == 'ー' {
            rect(m, x, y, 0.39, 0.11, step * 0.7, lit);
        } else {
            text(m, x, y, 0.39, &c.to_string(), step * 0.82, lit);
        }
    }
}

// The plaza-side shops rent the upper corner of the facade to night venues.
// Sign poles sit outside the playable lip so there is still room to mantle.
fn plaza_sign(m: &mut Mesh, w: f32, h: f32, west: bool) {
    let x = if west { w * 0.5 - 0.72 } else { 0.72 - w * 0.5 };
    let s = if west { "カラオケ" } else { "東京電気" };
    let tube = M::lit(if west { 0xff2581 } else { 0x34dfff }, 2.57);
    let y = (h - 2.2).max(5.38);
    for offset in [-0.64, 0.64] {
        let a = v(x, 3.05, 0.95 + offset);
        m.beam(a, a + v(0., y - 2.75, 0.), 0.146, 0.146, STEEL);
    }
    m.cuboid(v(x, 3.4, 0.81), v(0.22, 0.16, 1.74), STEEL);
    m.cuboid(v(x, y + 3.53, 1.04), v(0.47, 7.22, 1.76), STEEL);
    rect(m, x, y + 3.51, 1.932, 0.25, 7., tube);
    for side in [-1., 1.] {
        m.push(
            v(x + side * 0.252, y, 1.04),
            Quat::from_rotation_y(side * FRAC_PI_2),
            1.,
        );
        for (j, c) in s.chars().rev().enumerate() {
            let dy = 0.82 + j as f32 * 1.79;
            rect(m, 0., dy, 0., 1.71, 1.72, tube);
            rect(m, 0., dy, 0.02, 1.61, 1.62, NIGHT);
            text(m, 0., dy, 0.04, &c.to_string(), 1.48, tube);
        }
        m.pop();
    }
}

fn building(m: &mut Mesh, b: Block, id: u8, rng: &mut Pcg32) {
    let p = palette(id, b.style);
    let tower = b.kind == 4;
    m.cuboid(
        b.top() - Vec3::Y * (b.h * 0.5),
        v(b.w - 2. * REVEAL, b.h, b.d - 2. * REVEAL),
        M::new(p.wall),
    );
    roof(m, b, id, p);
    for wall in walls(b, id) {
        let Wall {
            origin,
            rotation,
            width: w,
            style,
            primary,
            public,
            plaza,
            high,
            side,
        } = wall;
        m.push(origin, rotation, 1.);
        upper(m, rng, w, b.h, id, p, tower);
        if !public && id != 2 {
            service(m, w, b.h, id, p, style);
            if id != 5 || style.is_multiple_of(2) {
                service_weather(m, w, b.h, id, p, style);
            }
        } else {
            match id {
                0 => transit(m, rng, w, b.h, p, style, primary && !plaza),
                1 | 4 => industrial(m, w, b.h, p, style, id == 4, primary),
                2 => shrine(m, w, b.h, p, style, public),
                3 => infirmary(m, w, p, style, primary),
                _ => theater(m, w, b.h, p, style, primary),
            }
        }
        for s in [-1., 1.] {
            let x = s * (w * 0.5 - 0.167);
            rect(m, x, b.h * 0.5, 0.151, 0.205, b.h - 0.05, M::new(p.base));
            for edge in [-0.103, 0.103] {
                let a = v(x + edge, 0., 0.);
                let d = Vec3::Z * 0.151;
                let y = Vec3::Y * b.h;
                m.quad(a, a + d, a + d + y, a + y, M::new(p.base));
            }
            if id == 5 || id == 3 {
                rect(
                    m,
                    x,
                    b.h * 0.5,
                    0.158,
                    0.046,
                    b.h - 0.42,
                    M::lit(p.light, 0.97),
                );
            }
        }
        if plaza {
            plaza_sign(m, w, b.h, b.x < 0.);
        } else if high {
            high_sign(m, w, b.h, id, p, style);
        }
        if tower && side % 2 == 0 {
            m.cuboid(
                v(w * 0.44, b.h + 0.152, 0.),
                v(0.23, 0.31, 0.23),
                M::lit(RED, 6.5),
            );
        }
        lip(m, w, b.h, p);
        m.pop();
    }
}

pub(crate) fn cover(m: &mut Mesh, b: Block, id: u8) {
    let p = palette(id, b.style);
    let color = match (id, b.style % 3) {
        (2, _) => 0x834529,
        (3, _) => 0xe5edf5,
        (_, 0) => p.wall,
        (_, 1) => p.accent,
        _ => p.base,
    };
    let plank = M::new(color);
    let iron = M::new(p.base);
    let trim = M::new(p.trim);
    let mark = if color == p.base || id == 4 {
        M::lit(WHITE, 0.56)
    } else {
        NIGHT
    };
    let name = ["月白", "KASUMI", "彼岸", "救急", "KURO", "HOSHI"][id as usize];
    let h = b.h;
    m.cuboid(b.top() - Vec3::Y * (h * 0.5), v(b.w, h, b.d), plank);
    m.push(b.top(), Quat::from_rotation_x(-FRAC_PI_2), 1.);
    for i in -2..=2 {
        rect(
            m,
            b.w * i as f32 * 0.162,
            0.,
            0.009,
            0.054,
            b.d - 0.12,
            iron,
        );
    }
    if id == 3 {
        cross(m, 0., 0., 0.022, b.w.min(b.d) * 0.52, M::lit(RED, 0.62));
    }
    m.pop();
    let double = b.kind == 3 && b.h > 2.65;
    for side in 0..4 {
        let (w, d) = if side % 2 == 0 {
            (b.w, b.d)
        } else {
            (b.d, b.w)
        };
        let rot = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        m.push(v(b.x, 0., b.z) + rot * v(0., 0., d / 2.), rot, 1.);
        rect(m, 0., h - 0.096, 0.013, w, 0.18, iron);
        rect(m, 0., 0.085, 0.014, w, 0.16, iron);
        for s in [-1., 1.] {
            rect(m, s * (w * 0.5 - 0.105), h * 0.5, 0.024, 0.129, h, iron);
            rect(m, w * s * 0.32, h - 0.078, 0.037, w * 0.21, 0.12, PATH);
            if id != 5 && id != 2 {
                for y in [0.105, h - 0.105] {
                    let x = s * (w * 0.5 - 0.119);
                    rect(m, x, y, 0.039, 0.212, 0.189, trim);
                    rect(m, x, y, 0.046, 0.132, 0.067, NIGHT);
                }
            }
        }
        match b.kind {
            1 => {
                if w > d {
                    let n = (w * 2.95).floor() as i32;
                    for j in 0..n {
                        let a = (j as f32 + 0.5 - n as f32 * 0.5) * (w - 0.33) / n as f32;
                        if matches!(id, 1 | 4) {
                            let u = v(a, 0.162, 0.);
                            let raised = Vec3::Z * 0.028;
                            for s in [-1., 1.] {
                                let edge = u + Vec3::X * (0.084 * s);
                                let ridge = u + raised + Vec3::X * (0.045 * s);
                                let y = Vec3::Y * (h - 0.324);
                                m.quad(
                                    edge,
                                    ridge,
                                    ridge + y,
                                    edge + y,
                                    if s > 0. { plank } else { iron },
                                );
                            }
                            rect(m, a, h * 0.5, 0.028, 0.091, h - 0.324, plank);
                        } else {
                            rect(m, a, h / 2., 0.011, 0.049, h - 0.32, iron);
                        }
                    }
                    rect(m, 0., h * 0.55, 0.03, w * 0.64, 0.86, plank);
                    text(m, 0., h * 0.55, 0.043, name, (w * 0.155).min(0.65), mark);
                    if w > 4. && matches!(id, 0 | 1 | 4) {
                        let x = w * 0.5 - 0.87;
                        rect(m, x, 0.518, 0.039, 1.038, 0.50, M::new(0xdad5c4));
                        for j in -6..=6 {
                            let width = if (b.style >> (j + 6)) & 1 == 0 {
                                0.052
                            } else {
                                0.026
                            };
                            rect(m, x + j as f32 * 0.067, 0.602, 0.047, width, 0.209, NIGHT);
                        }
                        text(
                            m,
                            x,
                            0.404,
                            0.047,
                            &format!("JPN {:05}", b.style % 100000),
                            0.138,
                            NIGHT,
                        );
                    }
                } else {
                    rect(m, 0., h / 2., 0.02, 0.086, h, iron);
                    for x in [-0.31, -0.10, 0.10, 0.31] {
                        rect(m, w * x, h / 2., 0.033, 0.065, h - 0.18, trim);
                        rect(m, w * x, 0.68, 0.042, 0.225, 0.085, trim);
                    }
                    text(
                        m,
                        0.55,
                        h - 0.42,
                        0.061,
                        &format!("{:04}", b.style % 10000),
                        0.17,
                        mark,
                    );
                }
            }
            2 => {
                if w > d {
                    safety_stripe(m, 0., h * 0.55, 0.029, w - 0.41, h * 0.42, PATH);
                } else {
                    rect(m, 0., h * 0.5, 0.027, 0.464, 0.094, M::lit(p.light, 1.32));
                }
            }
            _ => {
                if double {
                    rect(m, 0., h * 0.5, 0.028, w, 0.13, iron);
                }
                let nx = if w > 3.8 { 2 } else { 1 };
                let ny = if double { 2 } else { 1 };
                for j in 0..nx {
                    let dx = w / nx as f32;
                    let x = (j as f32 + 0.5 - nx as f32 * 0.5) * dx;
                    for i in 0..ny {
                        let dy = h / ny as f32;
                        let y = (i as f32 + 0.5) * dy;
                        let a = v(dx * 0.441, dy * 0.40, 0.);
                        let b = v(-a.x, a.y, 0.);
                        let c = v(x, y, 0.042);
                        stripe(m, c - a, c + a, 0.118, trim);
                        stripe(m, c - b, c + b, 0.118, trim);
                        if j == 0 && i == 0 {
                            rect(m, x, y, 0.055, 1.24, 0.42, iron);
                            text(m, x, y, 0.069, name, 0.278, M::lit(WHITE, 0.81));
                        }
                    }
                }
                if nx == 2 {
                    rect(m, 0., h * 0.5, 0.035, 0.18, h, iron);
                }
            }
        }
        m.pop();
    }
}

fn warning_light(m: &mut Mesh, p: Vec3) {
    m.cuboid(p, v(0.29, 0.39, 0.29), M::lit(0xff1236, 8.5));
}

// Pick a real roof nearest the intended sight line. The legs flare out at the
// corners of the block to leave a clear run beneath the first braces.
#[derive(Clone, Copy)]
struct Mast {
    foot: Vec3,
    radius: f32,
    height: f32,
}
fn mast(map: &District) -> Option<Mast> {
    if map.id != 0 {
        return None;
    }
    let distance = |b: &Block| (b.x - 22.).hypot(b.z + 68.);
    let b = map
        .blocks
        .iter()
        .filter(|b| b.kind == 0)
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
    let radius = (b.w.min(b.d) * 0.37).min(4.4);
    let clearance = (b.w * 0.5 - radius - 0.36).max(0.);
    let offset = (0.62 + 0.286 * (12.6 - b.z) - b.x).clamp(-clearance, clearance);
    let foot = b.top() + Vec3::X * offset;
    let height = ((12.6 - b.z) * 0.529 + 1.7 - b.h).max(19.);
    Some(Mast {
        foot,
        radius,
        height,
    })
}

fn antenna(m: &mut Mesh, tower: Mast) {
    let Mast {
        foot,
        radius: r,
        height,
    } = tower;
    let orange = M::lit(0xff5021, 2.7);
    let white = M::lit(0xffd6b3, 1.6);
    m.push(foot, Quat::IDENTITY, 1.);
    let levels = [
        (0., r),
        (0.19, r * 0.63),
        (0.33, 2.16),
        (0.46, 1.62),
        (0.56, 1.41),
        (0.635, 1.13),
        (0.69, 0.88),
        (0.755, 0.68),
        (0.805, 0.51),
        (0.85, 0.43),
    ];
    for face in 0..4 {
        m.push(
            Vec3::ZERO,
            Quat::from_rotation_y(face as f32 * FRAC_PI_2),
            1.,
        );
        for (i, pair) in levels.windows(2).enumerate() {
            let (f, low) = pair[0];
            let (g, high) = pair[1];
            let mat = if i == 2 || i == 5 || i == 8 {
                white
            } else {
                orange
            };
            let a = v(-low, f * height, low);
            let b = v(low, f * height, low);
            let c = v(high, g * height, high);
            let d = v(-high, g * height, high);
            let t = 0.084 + low * 0.041;
            m.beam(a, d, t, t, mat);
            m.beam(c, d, t, t, mat);
            if i > 0 {
                m.beam(a, c, t * 0.61, t * 0.61, mat);
                m.beam(b, d, t * 0.61, t * 0.61, mat);
            }
        }
        for (f, radius) in [(0.45, 2.78), (0.755, 1.27)] {
            warning_light(m, v(radius, height * f + 0.86, radius));
            for j in -6..=6 {
                rect(
                    m,
                    radius * j as f32 / 6.,
                    height * f,
                    radius + 0.026,
                    0.084,
                    1.19,
                    NIGHT,
                );
            }
        }
        m.pop();
    }
    for (f, radius) in [(0.45, 2.78), (0.755, 1.27)] {
        let y = height * f;
        m.cuboid(v(0., y, 0.), v(radius * 2., 1.4, radius * 2.), white);
        for s in [-1., 1.] {
            m.cuboid(
                v(0., y + 0.67 * s, 0.),
                v(radius * 2. + 0.31, 0.31, radius * 2. + 0.31),
                orange,
            );
        }
    }
    for j in 0..7 {
        let a = height * (0.85 + 0.15 * j as f32 / 7.);
        let b = a + height * 0.15 / 7.;
        let radius = 0.27 - 0.023 * j as f32;
        m.tube(
            Vec3::Y * a,
            Vec3::Y * b,
            radius,
            radius - 0.023,
            6,
            if j % 2 == 0 { orange } else { white },
        );
    }
    warning_light(m, Vec3::Y * height);
    m.pop();
}

// The skyline uses open faces and broad bands of light. No collision surfaces,
// marker colours or game objects extend past the playable boundary.
fn skyline_office(m: &mut Mesh, rng: &mut Pcg32, id: u8, h: f32, w: f32, p: Scheme) {
    let base = M::new(p.base);
    let glass = M::lit(p.light, 0.87);
    let body = if id == 3 { M::new(0x66859d) } else { base };
    m.cuboid(v(0., h * 0.49, 0.), v(w, h * 1.02, w * 0.84), body);
    m.cuboid(v(0., h + 1.26, 0.), v(w * 0.71, 2.63, w * 0.57), base);
    warning_light(m, v(w * 0.29, h + 2.69, 0.));
    if id == 3 {
        m.cuboid(
            v(0., h - 4.8, 0.),
            v(w + 0.33, 1.07, w * 0.84 + 0.33),
            glass,
        );
        cross(
            m,
            0.,
            h - 2.4,
            w * 0.42 + 0.04,
            3.76,
            M::lit(0xff2645, 2.85),
        );
    }
    for side in 0..4 {
        if side == 2 || (side != 0 && id == 5) {
            continue;
        }
        let rot = Quat::from_rotation_y(side as f32 * FRAC_PI_2);
        let depth = if side == 0 { w * 0.42 } else { w * 0.5 };
        let width = if side == 0 { w } else { w * 0.84 };
        m.push(rot * v(0., 0., depth), rot, 1.);
        let mut y = h - 6.91;
        let color = if rng.below(3) == 0 { p.accent } else { p.light };
        while y > 8. {
            let n = if id == 3 {
                3
            } else if id == 5 {
                4
            } else {
                7
            };
            for i in 0..n {
                if rng.below(10) < if id == 3 { 2 } else { 5 } {
                    continue;
                }
                let x = width * ((i as f32 + 0.5) / n as f32 - 0.5);
                rect(
                    m,
                    x,
                    y,
                    0.04,
                    width * 0.83 / n as f32,
                    1.49,
                    M::lit(color, 0.28 + rng.unit_f32() * 1.32),
                );
            }
            y -= 3.68;
        }
        m.pop();
    }
    if id == 5 {
        let neon = M::lit(if rng.below(2) == 0 { p.accent } else { p.light }, 2.3);
        for i in 0..3 {
            m.cuboid(
                v(0., h - 0.43 - i as f32 * 1.43, 0.),
                v(w + 0.35, 0.38, w * 0.84 + 0.35),
                neon,
            );
        }
        star(m, v(0., h + 4., w * 0.4), 4.16, 5, neon);
    }
}

fn crane(m: &mut Mesh, h: f32, p: Scheme) {
    let steel = M::new(0x4d5366);
    let safety = M::lit(p.accent, 0.92);
    let light = M::lit(p.light, 1.96);
    for s in [-1., 1.] {
        let foot = v(7. * s, 0., 0.);
        let top = v(1.7 * s, h, 0.);
        m.beam(foot, top, 1.34, 1.22, safety);
        m.beam(foot - Vec3::Z * 8., top, 1.1, 1.1, steel);
        for k in 0..9 {
            let a = foot.lerp(top, k as f32 / 9.);
            let b = foot.lerp(top, (k + 1) as f32 / 9.) * v(-1., 1., 1.);
            m.beam(a, b, 0.34, 0.34, steel);
        }
        warning_light(m, top + Vec3::Y * 0.29);
    }
    let y = h * 0.68;
    m.cuboid(v(4., y, 0.), v(35., 1.74, 2.17), safety);
    m.cuboid(v(-8., y + 2., 0.), v(5.4, 2.27, 3.), steel);
    m.cuboid(v(4., y - 2.1, 0.), v(4.3, 2.4, 2.67), steel);
    rect(m, 4., y - 2.1, 1.35, 3.9, 1.35, light);
    for x in [-12., 12., 21.] {
        m.beam(Vec3::Y * (h - 0.5), v(x, y, 0.), 0.194, 0.194, steel);
        m.cuboid(v(x, y - 0.87, 0.), v(1.28, 0.39, 1.53), light);
    }
    let drop = h * 0.35;
    for x in [13., 17.] {
        m.beam(v(x, y, 0.), v(x, drop, 0.), 0.16, 0.16, steel);
    }
    m.cuboid(v(15., drop - 1.45, 0.), v(7., 2.84, 3.), M::new(p.wall));
    rect(m, 15., drop - 1.45, 1.55, 5.61, 0.38, light);
}

fn pagoda(m: &mut Mesh, h: f32, p: Scheme) {
    let ink = M::new(0x251b35);
    let lacquer = M::lit(p.accent, 0.5);
    m.cuboid(v(0., h * 0.45, 0.), v(7., h * 0.93, 7.), ink);
    for i in 0..5 {
        let y = h * (0.34 + 0.135 * i as f32);
        let extent = 9.6 - i as f32 * 0.83;
        m.cuboid(
            v(0., y - 1.52, 0.),
            v(extent * 1.14, 2.9, extent * 1.14),
            lacquer,
        );
        for side in 0..4 {
            m.push(
                v(0., y, 0.),
                Quat::from_rotation_y(side as f32 * FRAC_PI_2),
                1.,
            );
            for j in -2..=2 {
                rect(
                    m,
                    extent * 0.213 * j as f32,
                    -1.28,
                    extent * 0.57 + 0.019,
                    extent * 0.145,
                    1.37,
                    M::lit(p.light, 1.43),
                );
            }
            for s in [-1., 1.] {
                let a = v(0., 0., extent);
                let b = v(s * extent * 0.69, 0.14, extent);
                let c = v(s * extent, 1.15, extent);
                let d = v(s * extent * 0.42, 2.12, extent * 0.42);
                m.quad(a, b, d, v(0., 2.12, extent * 0.42), ink);
                m.tri(b, c, d, ink);
                m.beam(a, b, 0.22, 0.20, lacquer);
                m.beam(b, c, 0.22, 0.20, lacquer);
            }
            m.pop();
        }
    }
    m.tube(
        v(0., h * 0.84, 0.),
        v(0., h + 4., 0.),
        0.54,
        0.094,
        6,
        M::lit(p.trim, 0.78),
    );
    for i in 0..5 {
        let y = h * 0.94 + i as f32;
        m.cuboid(v(0., y, 0.), v(1.71, 0.196, 1.71), M::lit(p.trim, 0.83));
    }
}

fn refinery(m: &mut Mesh, h: f32, p: Scheme) {
    let metal = M::new(p.base);
    let flame = M::lit(p.light, 3.06);
    let oxide = M::lit(p.accent, 0.48);
    m.cuboid(v(0., h * 0.20, 0.), v(18., h * 0.4, 14.), metal);
    for i in 0..4 {
        let y = h * (0.173 + i as f32 * 0.054);
        for j in -3..=3 {
            rect(m, 2.4 * j as f32, y, 7.036, 1.85, 1.13, flame);
        }
    }
    for j in -1..=1 {
        let x = j as f32 * 5.7;
        let height = h * (0.84 - 0.15 * j as f32);
        m.tube(
            v(x, 0., 0.),
            v(x, height, 0.),
            2.85,
            1.49,
            9,
            M::new(p.trim),
        );
        for k in 0..4 {
            let y = height * (0.83 + k as f32 * 0.045);
            m.tube(v(x, y, 0.), v(x, y + 0.89, 0.), 1.92, 1.92, 9, oxide);
        }
        m.tube(
            v(x, height, 0.),
            v(x, height + 0.51, 0.),
            1.6,
            1.6,
            9,
            flame,
        );
        warning_light(m, v(x + 1.4, height + 0.77, 0.));
    }
    for i in 0..5 {
        let y = h * 0.126 + i as f32 * 1.07;
        m.beam(v(-14., y, 5.), v(14., y, 5.), 0.81, 0.81, M::new(p.wall));
    }
}

fn midway(m: &mut Mesh, p: Scheme) {
    let iron = M::new(p.base);
    let tube = M::lit(p.accent, 2.8);
    let bulbs = M::lit(p.light, 2.);
    let curve = |i: i32| {
        let t = i as f32 * 0.215;
        v(
            i as f32 * 3.7,
            28. + t.sin() * 12. + (t * 2.35).cos() * 5.3,
            4. * (t * 1.35).sin(),
        )
    };
    for i in -31..31 {
        let a = curve(i);
        let b = curve(i + 1);
        let rail = Vec3::Y * 1.61;
        m.beam(a, b, 0.36, 0.41, tube);
        m.beam(a + rail, b + rail, 0.31, 0.32, bulbs);
        m.beam(a, b + rail, 0.25, 0.25, iron);
        if i % 2 == 0 {
            let foot = a * v(1., 0., 1.);
            m.beam(foot, a, 0.57, 0.57, iron);
            m.beam(foot, curve(i + 2), 0.46, 0.46, iron);
        }
    }
}

fn horizon(m: &mut Mesh, id: u8, rng: &mut Pcg32) {
    for side in 0..4 {
        let p = palette(id, side);
        m.push(
            Vec3::ZERO,
            Quat::from_rotation_y(side as f32 * FRAC_PI_2),
            1.,
        );
        if id == 5 {
            m.push(v(0., 0., -LIMIT - 14.), Quat::IDENTITY, 1.);
            midway(m, p);
            m.pop();
        }
        let count = match id {
            1 => 6,
            2 => 5,
            4 => 9,
            5 => 10,
            _ => 14,
        };
        for i in 0..count {
            let x = 2. * LIMIT * ((i as f32 + 0.5) / count as f32 - 0.5);
            let z = -(LIMIT + 21. + rng.unit_f32() * 25.);
            let mut h = 31. + rng.unit_f32() * 49.;
            if side == 0 && x.abs() < 65. {
                h *= 0.63;
            }
            if side == 0 && id == 0 && (66.0..116.).contains(&x.abs()) {
                h = 61. + rng.unit_f32() * 38.;
            }
            m.push(v(x, 0., z), Quat::IDENTITY, 1.);
            match id {
                1 => crane(m, h * 0.78, p),
                2 => {
                    let a = v(-47., -2., -15.);
                    let b = v(38., -2., -15.);
                    let top = v(-5., h * 0.65, -26.);
                    m.tri(a, b, top, M::new(0x25163e));
                    m.tri(a, v(-6., 0., -6.), top, M::new(0x321d45));
                    if i % 2 == 0 {
                        pagoda(m, h * 0.82, p);
                    }
                }
                4 => refinery(m, h, p),
                _ => {
                    let width = 13.8 + rng.below(5) as f32;
                    skyline_office(m, rng, id, h, width, p)
                }
            }
            m.pop();
        }
        m.pop();
    }
}

pub fn build(m: &mut Mesh, map: &District) {
    let mut rng = Pcg32::new(map.seed, 320 + map.id as u64);
    let tower = mast(map);
    for &b in &map.blocks {
        match b.kind {
            0 | 4 => {
                building(m, b, map.id, &mut rng);
                if let Some(unit) = roof_unit(b, map.id, tower) {
                    utility(m, unit, map.id, palette(map.id, b.style), b.style);
                }
            }
            1..=3 => cover(m, b, map.id),
            _ => {}
        }
    }
    if let Some(tower) = tower {
        antenna(m, tower);
    }
    horizon(m, map.id, &mut rng);
}

// The same rooftop layout drives both the detailed utility housings and the solid
// used by traversal. Leave at least a metre around every lip and a wide cross
// through the centre for jumps, objectives and pickups.
fn roof_unit(b: Block, id: u8, tower: Option<Mast>) -> Option<Solid> {
    if b.w.min(b.d) < 9.5
        || (b.style >> 7) % 5 >= 3
        || tower.is_some_and(|t| b.contains(t.foot, 0.))
    {
        return None;
    }
    let sx = if b.style & 8 == 0 { -1. } else { 1. };
    let sz = if b.style & 16 == 0 { -1. } else { 1. };
    let (w, d, h) = match id {
        2 => (1.26, 1.26, 1.64),
        4 => (2.02, 1.54, 1.36),
        _ => (1.92, 1.32, if b.kind == 4 { 1.56 } else { 1.03 }),
    };
    let x = b.x + sx * (b.w * 0.5 - 1.36 - w * 0.5);
    let z = b.z + sz * (b.d * 0.5 - 1.36 - d * 0.5);
    Some(Solid {
        x,
        z,
        w,
        d,
        h: b.h + h,
        bottom: b.h,
    })
}

fn wall_solids(out: &mut Vec<Solid>, b: Block, id: u8, wall: Wall) {
    let Wall {
        width: w,
        style,
        public,
        primary,
        plaza,
        high,
        side,
        ..
    } = wall;
    let h = b.h;
    let mut add = |x: f32, width: f32, back: f32, front: f32, bottom: f32, top: f32| {
        let rear = back.max(REVEAL);
        out.push(wall.bounds(
            v(x, (top + bottom) * 0.5, (front + rear) * 0.5),
            v(width, top - bottom, front - rear),
        ));
    };
    if public {
        match id {
            0 => {
                add(0., canopy(w), 0., 0.34, 2.755, 3.565);
                if matches!(style % 8, 0 | 2 | 5) {
                    add(0., canopy(w), 0., 0.75, 2.361, 2.72);
                    for s in [-1., 1.] {
                        add((w * 0.5 - 0.81) * s, 0.38, 0., 0.43, 1.89, 2.75);
                    }
                }
            }
            3 => {
                add(0., canopy(w), 0., 0.28, 2.64, 3.56);
                add(0., 3.72, 0., 0.47, 2.603, 2.665);
            }
            4 => {
                // Two vertical induction pipes, joined by short steel collars.
                add(w * 0.5 - 0.755, 0.73, 0., 0.313, 0., h - 0.36);
            }
            5 => add(0., canopy(w), 0., 0.467, 2.48, 3.6),
            _ => {}
        }
    }
    if id == 2 {
        let rows = ((h - 3.6) / 2.86).round() as i32;
        if rows == 0 {
            add(0., canopy(w), 0., 0.395, h - 1.04, h - 0.56);
        } else if b.kind != 4 {
            for row in 0..rows {
                let y = 3.56 + (h - 3.75) * row as f32 / rows as f32;
                add(0., canopy(w), 0., 0.395, y - 0.19, y + 0.29);
            }
        }
        if public {
            for s in [-1., 1.] {
                add((w * 0.5 - 0.79) * s, 0.48, 0., 0.60, 1.86, 2.62);
            }
        }
    }
    if primary && !plaza {
        let blade = match id {
            0 if h > 5.2 => Some((0.5 - w * 0.5, transit_name(style).1)),
            5 if h > 5.46 => Some((0.64 - w * 0.5, theater_name(style).1)),
            _ => None,
        };
        if let Some((x, name)) = blade {
            let (_, _, length, depth, mid) = blade_dimensions(h, name);
            add(
                x,
                0.38,
                0.,
                0.36 + depth,
                mid - length * 0.5,
                mid + length * 0.5,
            );
        }
    }
    if plaza {
        let x = if b.x < 0. {
            w * 0.5 - 0.72
        } else {
            0.72 - w * 0.5
        };
        let y = (h - 2.2).max(5.38);
        add(x, 0.58, 0., 1.93, y - 0.08, y + 7.14);
        add(x, 0.22, 0., 1.68, 3.32, 3.48);
        for z in [0.31, 1.59] {
            add(x, 0.146, z - 0.073, z + 0.073, 3.05, y);
        }
    } else if high {
        let (name, _, step, x) = high_dimensions(w, h, id, palette(id, b.style), style);
        add(
            x,
            step * 1.06,
            0.,
            0.39,
            h - 0.46 - step * name.chars().count() as f32,
            h - 0.46,
        );
    }
    if b.kind == 4 && side % 2 == 0 {
        out.push(wall.bounds(v(w * 0.44, h + 0.152, 0.), v(0.23, 0.31, 0.23)));
    }
}

fn mast_solids(out: &mut Vec<Solid>, tower: Mast) {
    let Mast {
        foot,
        radius: r,
        height,
    } = tower;
    // Preserve the arch at the base. Each inclined leg is split so the boxes
    // don't reach across the run underneath the tower.
    let spring = height * 0.19;
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            for i in 0..5 {
                let t = (i as f32 + 0.5) / 5.;
                let offset = r * (1. - 0.37 * t);
                let w = 0.12 + r * (0.041 + 0.37 / 5.);
                out.push(solid(
                    foot + v(sx * offset, t * spring, sz * offset),
                    v(w, spring / 5., w),
                ));
            }
        }
    }
    for (lo, hi, radius) in [
        (0.19, 0.33, r * 0.63 + 0.09),
        (0.33, 0.46, 2.21),
        (0.46, 0.56, 1.72),
        (0.56, 0.69, 1.46),
        (0.69, 0.755, 0.96),
        (0.755, 0.85, 0.76),
        (0.85, 1., 0.29),
    ] {
        out.push(solid(
            foot + Vec3::Y * (height * (lo + hi) * 0.5),
            v(radius * 2., height * (hi - lo), radius * 2.),
        ));
    }
    for (f, w) in [(0.45, 5.87), (0.755, 2.85)] {
        out.push(solid(foot + Vec3::Y * (height * f), v(w, 1.65, w)));
        let r = (w - 0.31) * 0.5;
        for sx in [-1., 1.] {
            for sz in [-1., 1.] {
                out.push(solid(
                    foot + v(sx * r, height * f + 0.86, sz * r),
                    v(0.29, 0.39, 0.29),
                ));
            }
        }
    }
    out.push(solid(foot + Vec3::Y * height, v(0.29, 0.39, 0.29)));
}

pub fn colliders(map: &District) -> Vec<Solid> {
    let mut boxes = Vec::with_capacity(map.blocks.len() * 3);
    let tower = mast(map);
    for &b in &map.blocks {
        if !matches!(b.kind, 0 | 4) {
            continue;
        }
        for wall in walls(b, map.id) {
            wall_solids(&mut boxes, b, map.id, wall);
        }
        if let Some(unit) = roof_unit(b, map.id, tower) {
            boxes.push(unit);
        }
    }
    if let Some(tower) = tower {
        mast_solids(&mut boxes, tower);
    }
    boxes
}

// Cabinets stand on a dark rubber curb. Door panels, grille and cap stop at the
// bounds of the same solid used for automatic vaults and bullet traces.
fn utility(m: &mut Mesh, unit: Solid, id: u8, p: Scheme, style: u32) {
    let (w, h, d) = (unit.w, unit.h - unit.bottom, unit.d);
    let (x, z) = (0.5 * w, 0.5 * d);
    let cast = M::new(0x1b1a2b);
    let body = M::new(if id == 3 { 0xa5b9c6 } else { p.trim });
    let trim = M::new(p.base);
    let lamp = M::lit(p.light, 1.83);
    m.push(v(unit.x, unit.bottom, unit.z), Quat::IDENTITY, 1.);
    m.push(Vec3::ZERO, Quat::from_rotation_x(-FRAC_PI_2), 1.);
    rect(m, 0.08, -0.08, 0.046, w + 0.38, d + 0.45, cast);
    m.pop();
    m.cuboid(v(0., 0.073, 0.), v(w - 0.105, 0.146, d - 0.105), cast);
    if id == 2 {
        // Black lacquered votive cabinet with a tiered cap and gold crest.
        let lacquer = M::new(0x4b1d2b);
        m.cuboid(
            v(0., h * 0.42, 0.),
            v(w - 0.355, h * 0.79, d - 0.355),
            lacquer,
        );
        for s in [-1., 1.] {
            m.push(
                Vec3::ZERO,
                Quat::from_rotation_y(if s < 0. { PI } else { 0. }),
                1.,
            );
            rect(m, 0., 0.785, z - 0.168, 0.72, 0.87, M::lit(0xff7325, 1.26));
            for a in -3..=3 {
                rect(m, a as f32 * 0.103, 0.784, z - 0.153, 0.03, 0.884, lacquer);
            }
            for level in [0.48, 0.805, 1.097] {
                rect(m, 0., level, z - 0.142, 0.77, 0.038, lacquer);
            }
            m.pop();
        }
        for a in [-1., 1.] {
            for b in [-1., 1.] {
                m.cuboid(
                    v(a * 0.423, 0.72, b * 0.423),
                    v(0.105, 1.18, 0.105),
                    M::new(0x941d23),
                );
            }
        }
        for (y, size, mat) in [
            (0.23, 1.02, trim),
            (1.26, 1.09, body),
            (1.343, w, trim),
            (1.43, 0.982, trim),
            (1.514, 0.68, trim),
        ] {
            m.cuboid(v(0., y, 0.), v(size, 0.105, size), mat);
        }
        m.cuboid(v(0., h - 0.045, 0.), v(0.26, 0.09, 0.26), body);
        m.light(v(0., 1.18, 0.84), 0xff6739, 2.4, 3.19);
    } else {
        m.cuboid(
            v(0., h * 0.5 + 0.01, 0.),
            v(w - 0.054, h - 0.16, d - 0.065),
            body,
        );
        m.cuboid(v(0., h - 0.06, 0.), v(w, 0.12, d), trim);
        for s in [-1., 1.] {
            m.push(
                Vec3::ZERO,
                Quat::from_rotation_y(if s < 0. { PI } else { 0. }),
                1.,
            );
            rect(m, -0.27, h * 0.5, z - 0.024, 1.11, h - 0.43, NIGHT);
            for i in -3..=3 {
                rect(
                    m,
                    -0.27,
                    h * 0.5 + i as f32 * (h - 0.44) * 0.134,
                    z - 0.015,
                    1.08,
                    (h - 0.44) * 0.053,
                    trim,
                );
            }
            rect(m, 0.54, h * 0.5, z - 0.023, 0.453, h - 0.45, trim);
            rect(m, 0.54, h * 0.5 + 0.13, z - 0.012, 0.17, 0.048, lamp);
            text(
                m,
                0.54,
                h * 0.5 - 0.032,
                z - 0.004,
                &format!("{:02}", style % 99),
                0.167,
                M::lit(WHITE, 0.61),
            );
            rect(m, x - 0.079, h * 0.5, z - 0.022, 0.018, h - 0.28, NIGHT);
            m.pop();
        }
        m.push(Vec3::Y * h, Quat::from_rotation_x(-FRAC_PI_2), 1.);
        let radius = d * 0.367;
        rect(m, -0.155, 0., 0.006, d * 0.86, d * 0.84, NIGHT);
        let center = v(-0.155, 0., 0.015);
        ring(m, center, radius, 0.036, 16, body);
        for j in 0..7 {
            let a = j as f32 * TAU / 7.;
            let dir = v(a.sin(), a.cos(), 0.);
            let tangent = v(dir.y, -dir.x, 0.);
            m.quad(
                center,
                center + dir * radius * 0.88,
                center + dir * radius * 0.81 + tangent * 0.126,
                center + tangent * 0.089,
                STEEL,
            );
        }
        for s in [-1., 1.] {
            let x = 0.618 + s * 0.098;
            rect(m, x, 0., 0.012, 0.038, d - 0.26, body);
        }
        m.pop();
    }
    m.pop();
}

// A broken, tapering trail of shoe marks leads away from a dried pool. Flat
// details use the roof local axes and stay below a boot sole.
fn roof_trace(m: &mut Mesh, b: Block, id: u8) {
    let mut rng = Pcg32::new(b.style as u64, 0x5443);
    let red = M::new(0x621029);
    let crust = M::new(0x381126);
    let across = if b.style & 64 == 0 { 1. } else { -1. };
    if (b.style >> 18).is_multiple_of(4) {
        let start = v(across * (b.w * 0.5 - 0.95), -b.d * 0.14, 0.055);
        for (z, r, mat) in [(0., 0.71, red), (0.006, 0.53, crust)] {
            let center = start + Vec3::Z * z;
            let mut prev = center + Vec3::X * r;
            for j in 1..=18 {
                let t = TAU * j as f32 / 18.;
                let point = center
                    + v(t.cos(), 1.61 * t.sin(), 0.)
                        * r
                        * if j == 18 {
                            1.
                        } else {
                            0.63 + rng.unit_f32() * 0.56
                        };
                m.tri(center, prev, point, mat);
                prev = point;
            }
        }
        for i in 0..8 {
            let t = i as f32;
            let s = if i % 2 == 0 { -1. } else { 1. };
            let a = start + v(-across * (0.58 + t * 0.46), s * 0.128 + t * 0.126, 0.013);
            let stride = v(-across, 0.22 + 0.19 * s, 0.);
            stripe(m, a, a + stride * 0.133, 0.114, red);
            stripe(m, a - stride * 0.078, a - stride * 0.14, 0.088, crust);
        }
        for j in 0..13 {
            let p = start
                + v(
                    (rng.unit_f32() - 0.5) * 1.56,
                    (rng.unit_f32() - 0.5) * 2.14,
                    0.009,
                );
            let r = 0.013 + rng.unit_f32() * 0.075;
            m.tri(
                p,
                p + v(r, 0., 0.),
                p + v(r * 0.36, r * 1.4, 0.),
                if j % 3 == 0 { crust } else { red },
            );
        }
    } else if id != 2 {
        // Tar repairs, frost on metal and nonuniform weather stains on the seams.
        let stain = M::new(match id {
            3 => 0xa4bfcd,
            4 => 0x421d23,
            _ => 0x273145,
        });
        for i in 0..5 {
            let x = (rng.unit_f32() - 0.5) * (b.w - 1.42);
            let len = 0.46 + rng.unit_f32() * 1.15;
            let y = (rng.unit_f32() - 0.5) * (b.d - 2.);
            let top = v(x + 0.018, y + len * 0.5, 0.023);
            let a = v(x, y - len * 0.5, 0.023);
            let off = Vec3::X * (0.046 + 0.026 * i as f32);
            m.quad(a - off, top - off * 0.5, top + off * 0.68, a + off, stain);
        }
    }
}

// Rusted cable trays, spalled paint and the red growth that follows damp seams.
// Kept shallow against the wall, away from the routes below the marked edges.
fn service_weather(m: &mut Mesh, w: f32, h: f32, id: u8, p: Scheme, style: u32) {
    let mut rng = Pcg32::new(style as u64, 0x560a);
    let channel = M::new(p.base);
    let worn = M::new(if id == 3 { 0x677385 } else { 0x392131 });
    let stain = M::new(if id == 3 { 0x9b6756 } else { 0x722a20 });
    if !matches!(id, 2 | 5) {
        let mut a = v(-w * 0.47, 3.48, 0.151);
        let drop = rng.unit_f32() * 0.65 + 0.17;
        for i in 1..=11 {
            let t = i as f32 / 11.;
            let b = v(
                w * 0.47 * (2. * t - 1.),
                3.48 - 4. * t * (1. - t) * drop,
                0.151,
            );
            stripe(m, a, b, 0.038, NIGHT);
            stripe(m, a + Vec3::Y * 0.113, b + Vec3::Y * 0.113, 0.027, channel);
            if i % 4 == 0 {
                rect(m, b.x, b.y + 0.046, 0.161, 0.043, 0.175, M::new(p.trim));
            }
            a = b;
        }
        let x = 0.442 * w;
        rect(m, x, h * 0.485, 0.081, 0.12, h * 0.97, channel);
        rect(
            m,
            x - 0.024,
            h * 0.485,
            0.088,
            0.025,
            h * 0.97,
            M::new(p.trim),
        );
        for j in 0..3 {
            let y = h * (0.15 + j as f32 * 0.35);
            rect(m, x, y, 0.095, 0.22, 0.084, STEEL);
            let pt = v(x - 0.08, y, 0.102);
            m.tri(
                pt,
                pt + Vec3::X * 0.081,
                pt - Vec3::Y * (rng.unit_f32() * 0.48 + 0.17),
                stain,
            );
        }
        for j in 0..9 {
            let x = (rng.unit_f32() - 0.5) * (w - 1.2);
            let y = rng.unit_f32() * 0.27 + 0.03;
            let z = 0.071 + 0.002 * j as f32;
            let long = rng.unit_f32() * 0.39 + 0.093;
            let point = v(x, y, z);
            m.tri(
                point,
                point + v(0.08, 0.019, 0.),
                point + v(long, 0.12, 0.),
                if j % 2 == 0 { worn } else { stain },
            );
        }
    }
    if !(style >> 16).is_multiple_of(6) {
        return;
    }
    let dark = M::lit(0xa40820, 0.31);
    let wet = M::lit(0xff1527, 1.71);
    let origin = v(-0.205 * w, 0.02, 0.144);
    for j in 0..5 {
        let scale = 0.47 + rng.unit_f32() * 0.81;
        let mut a = origin;
        let dir = (j as f32 - 2.) * 0.189;
        for i in 0..6 {
            let twist = rng.unit_f32() - 0.5;
            let mut b = a + v(dir + twist * 0.39, scale * 0.378, 0.001);
            b.x = b.x.clamp(-w * 0.5 + 0.53, w * 0.5 - 0.53);
            stripe(m, a, b, 0.107 - i as f32 * 0.011, dark);
            if i == 5 || i == 2 {
                let c = b + v(twist * 0.49, 0.123, 0.003);
                stripe(m, b, c, 0.027, dark);
                for k in -3..=3 {
                    let angle = k as f32 * 0.61 + j as f32 * 0.25;
                    let tip =
                        c + v(angle.sin(), angle.cos(), 0.) * (0.081 + rng.unit_f32() * 0.128);
                    m.tri(
                        c,
                        tip,
                        tip + v(0.032, -0.038, 0.),
                        if k % 3 == 0 { wet } else { dark },
                    );
                }
            }
            a = b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marked_wall_routes_clear_the_awnings() {
        for id in 0..6 {
            for seed in [0, 13, 48, 203] {
                let map = District::new(seed, id);
                for &b in map.blocks.iter().filter(|b| matches!(b.kind, 0 | 4)) {
                    for wall in walls(b, id) {
                        for s in [-1., 1.] {
                            let p = wall.origin
                                + wall.rotation * v(s * wall.width * 0.32, 0., REVEAL + 0.362);
                            assert!(
                                map.ceiling(p, 0.359) > b.h + 1.8,
                                "blocked grip in {id}, seed {seed}, at {p:?}"
                            );
                        }
                    }
                }
                for pos in map.sites.iter().chain(map.loot.iter()).filter(|p| p.y > 1.) {
                    assert!(map.near_extras(*pos).all(|s| s.bottom > pos.y + 1.94
                        || s.h <= pos.y + 0.03
                        || !s.contains(*pos, 1.)));
                }
            }
        }
    }

    #[test]
    fn protruding_surfaces_have_collision_and_roof_units_can_support_feet() {
        let mut mesh = Mesh::default();
        for id in 0..6 {
            let map = District::new(17, id);
            mesh.vertices.clear();
            mesh.lights.clear();
            build(&mut mesh, &map);
            for vertex in &mesh.vertices {
                let p = Vec3::from_array(vertex.pos);
                if p.x.abs().max(p.z.abs()) > LIMIT {
                    continue;
                }
                // Allow for bolts and thin trim, but not for an untracked awning.
                let tolerance = 0.101;
                assert!(
                    map.near(p)
                        .any(|b| b.contains(p, tolerance) && p.y <= b.h + tolerance)
                        || map.near_extras(p).any(|s| s.contains(p, tolerance)
                            && p.y <= s.h + tolerance
                            && p.y >= s.bottom - tolerance),
                    "unmatched detail in district {id} at {p:?}"
                );
            }
            let tower = mast(&map);
            for &b in map.blocks.iter().filter(|b| matches!(b.kind, 0 | 4)) {
                if let Some(unit) = roof_unit(b, map.id, tower) {
                    let p = v(unit.x, unit.h, unit.z);
                    assert!((map.floor(p, 0.35) - unit.h).abs() < 0.002);
                }
            }
        }
    }
}
