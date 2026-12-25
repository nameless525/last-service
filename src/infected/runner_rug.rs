//! Brocade. The embroidery and the eyes share the runner's moving warp.
//! The first loop of the weave folds all the way back into the throat.
use super::lure::cord;
use super::*;

const WINE: Mat = Mat::cloth(0x711b2c);
const SILK: Mat = Mat::cloth(0x9c3038);
const INDIGO: Mat = Mat::cloth(0x231a2c);
const GOLD: Mat = Mat::cloth(0xd4a665);
const FLAX: Mat = Mat::cloth(0xf0cf94);
const OCHRE: Mat = Mat::cloth(0x966443);
const HIDE: Mat = Mat::flesh(0xb7928c);
const KNUCKLE: Mat = Mat::flesh(0x916c70);
const NAIL: Mat = Mat::wet(0x201c29);
const LIP: Mat = Mat::flesh(0x7d283e);
const ROOT: Mat = Mat::flesh(0x46172a);
const PIT: Mat = Mat::cavity();
const LENGTH: f32 = 4.38;

struct Roll {
    near: bool,
    far: bool,
    t: f32,
    life: f32,
    wind: f32,
    bite: f32,
    clamp: f32,
    pace: f32,
    recoil: f32,
    attack: f32,
    stride: f32,
    head: Vec3,
    gape: f32,
    spread: f32,
    cant: f32,
}

fn pulse(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    ease((x - a) / (b - a)) * (1. - ease((x - c) / (d - c)))
}

impl Roll {
    fn new(p: &Pose) -> Self {
        let life = 1. - ease(p.dead);
        let t = super::afterlife::time(p) + (p.id % 71) as f32 * 0.938;
        let wind = pulse(p.attack, 0., 0.50, 0.52, 0.69) * life;
        let bite = pulse(p.attack, 0.49, 0.678, 0.73, 0.97) * life;
        let clamp = pulse(p.attack, 0.673, 0.759, 0.80, 1.) * life;
        let recoil = p.hurt * life;
        let pace = p.speed.clamp(0., 1.) * life;
        let sigh = (t * 2.86).sin() * life;
        let head = v(
            0.026 * (t * 1.74).sin() * life + 0.031 * pace * p.stride.cos() + 0.068 * recoil,
            0.54 + 0.021 * sigh + 0.032 * (p.stride * 2.).sin() * pace + 0.076 * wind + 0.07 * bite
                - 0.11 * clamp
                + 0.036 * recoil,
            -0.761 + 0.143 * wind - 0.226 * bite - 0.058 * clamp + 0.093 * recoil,
        );
        Self {
            near: p.distance <= 8.8,
            far: p.distance >= 19.,
            t,
            life,
            wind,
            bite,
            clamp,
            pace,
            recoil,
            attack: p.attack,
            stride: p.stride,
            head,
            gape: 0.99 + 0.06 * sigh + 0.18 * wind + 0.20 * bite
                - 0.65 * clamp
                - 0.17 * recoil
                - 0.51 * (1. - life),
            spread: 1. - 0.067 * wind + 0.16 * bite + 0.09 * clamp,
            cant: 0.062 * (t * 1.97).cos() * life + 0.055 * p.stride.sin() * pace - 0.15 * wind
                + 0.151 * bite
                - 0.16 * recoil,
        }
    }

    fn mouth(&self, a: f32, scale: f32, depth: f32) -> Vec3 {
        let (s, c) = a.sin_cos();
        let y = 0.345 * c + 0.09 * s * s - 0.048 * (-19. * s * s).exp()
            + 0.06 * (2. * a).sin().powi(2) * c.max(0.);
        self.head
            + rz(self.cant)
                * v(
                    0.508 * self.spread * s * (1. + 0.19 * c) * scale,
                    (y * self.gape + 0.007 * (a * 9. + 3. * self.t).sin() * self.life) * scale,
                    depth + 0.326 * s * s * scale.min(1.)
                        - 0.044
                        - 0.022 * (a * 2.).cos()
                        - c * (0.038 + 0.07 * self.wind - 0.08 * self.clamp),
                )
    }

    // From the cleft in the upper lip into three progressively flatter crests.
    // The wave travels tailwards on the draw, then returns to the teeth.
    fn section(&self, q: f32) -> Section {
        let neck = 1. - ease((q - 0.039) / 0.157);
        let hem = ease((q - 0.82) / 0.18);
        let phase = 20.2 * q - 2.3 * self.t;
        let crest = phase.cos() * (0.088 - 0.044 * hem)
            + self.pace * 0.061 * (q * 20.2 - self.stride * 2.).cos();
        let draw = pulse(self.attack - 0.27 * q, 0., 0.21, 0.34, 0.59);
        let surge = pulse(self.attack + q * 0.25, 0.42, 0.625, 0.65, 0.84);
        let arch = (0.11 * draw * (1. + (22. * q - 16. * self.attack).cos())
            + 0.135 * surge
            + 0.052 * self.recoil * (22. * q - 12. * self.t).sin())
            * self.life;
        let twitch = self.life
            * (0.029 * (phase * 0.54).sin() + 0.04 * self.pace * (q * 11. - self.stride).sin());
        let bulk = 0.58 + self.life * crest + arch - 0.25 * hem;
        let x = self.head.x * neck + (1. - neck) * twitch;
        let y = bulk + neck * (self.head.y + 0.419 * self.gape - bulk);
        let z = -0.77 + LENGTH * q + (self.head.z + 0.76) * (1. - q) - self.wind * q * 0.72
            + 0.054 * (phase.sin() * self.life) * (1. - neck)
            - 0.14 * surge * self.life * (1. - neck);
        Section {
            origin: v(x, y, z),
            width: 0.684 * (1. + (self.spread - 1.) * neck) + 0.012 * (q * 33.).cos() - 0.052 * hem,
            neck,
            cant: self.cant * neck + 0.044 * (phase + 0.35).sin() * self.life * (1. - neck),
            drape: 0.25 + 0.19 * arch - 0.091 * hem,
            gape: self.gape,
            q,
        }
    }
}

#[derive(Clone, Copy)]
struct Section {
    origin: Vec3,
    width: f32,
    neck: f32,
    cant: f32,
    drape: f32,
    gape: f32,
    q: f32,
}
impl Section {
    fn at(&self, u: f32) -> Vec3 {
        let a = u * u;
        let cleft = (0.117 * (u * 3.7).sin().powi(2) - 0.169 * a - 0.128 * a.powi(4)) * self.gape;
        let head = cleft - 0.263 * a.powi(3) * ease(self.q / 0.127);
        let drape = -self.drape * (0.63 * a + 0.37 * a.powi(3));
        let fold = 0.008 * (u * 17. + self.q * 28.).sin() + 0.005 * (self.q * 47. - u * 10.).cos();
        self.origin
            + v(
                u * self.width,
                head * self.neck + drape * (1. - self.neck) + fold + self.cant * u * self.width,
                self.neck * (0.264 * a - 0.142 + 0.116 * a * a)
                    + 0.011 * (u * 14. + self.q * 6.).sin(),
            )
    }
}

fn smooth(m: &mut Mesh, points: [Vec3; 4], normals: [Vec3; 4], mat: Mat) {
    let start = m.vertices.len();
    let [a, b, c, d] = points;
    m.quad(a, b, c, d, mat);
    for (pt, i) in m.vertices[start..].iter_mut().zip([0, 1, 2, 0, 2, 3]) {
        pt.normal = normals[i].to_array();
    }
}

const COLS: usize = 24;
const ROWS: usize = 56;
struct Weave {
    nx: usize,
    nz: usize,
    points: [[Vec3; COLS + 1]; ROWS + 1],
}
impl Weave {
    fn new(d: &Roll) -> Self {
        let (nx, nz) = if d.far {
            (8, 18)
        } else if d.near {
            (COLS, ROWS)
        } else {
            (14, 32)
        };
        let mut points = [[Vec3::ZERO; COLS + 1]; ROWS + 1];
        for (j, row) in points[..=nz].iter_mut().enumerate() {
            let s = d.section(j as f32 / nz as f32);
            for (i, pt) in row[..=nx].iter_mut().enumerate() {
                *pt = s.at(2. * i as f32 / nx as f32 - 1.);
            }
        }
        Self { nx, nz, points }
    }

    // Sample exactly the same triangle as the cloth below each stitch.
    fn at(&self, u: f32, q: f32) -> Vec3 {
        let x = (u * 0.5 + 0.5).clamp(0., 1.) * self.nx as f32;
        let z = q.clamp(0., 1.) * self.nz as f32;
        let i = (x as usize).min(self.nx - 1);
        let j = (z as usize).min(self.nz - 1);
        let a = x - i as f32;
        let b = z - j as f32;
        let p = &self.points;
        p[j][i] * (1. - a.max(b))
            + p[j + 1][i + 1] * a.min(b)
            + if a > b {
                p[j][i + 1] * (a - b)
            } else {
                p[j + 1][i] * (b - a)
            }
    }

    fn cloth(&self, m: &mut Mesh, d: &Roll) {
        let p = &self.points;
        let mut prev = [Vec3::Y; COLS + 1];
        for j in 0..=self.nz {
            let mut next = prev;
            for (i, pt) in next[..=self.nx].iter_mut().enumerate() {
                let x = p[j][(i + 1).min(self.nx)] - p[j][i.saturating_sub(1)];
                let z = p[(j + 1).min(self.nz)][i] - p[j.saturating_sub(1)][i];
                *pt = m.normal(z.cross(x));
            }
            if j > 0 {
                for i in 0..self.nx {
                    let mat = if j == 1 || j == self.nz || i == 0 || i == self.nx - 1 {
                        INDIGO
                    } else {
                        [
                            WINE,
                            Mat::cloth(0x5b1729),
                            Mat::cloth(0x641b31),
                            WINE,
                            Mat::cloth(0x4d182b),
                        ][(i * i + 7 * j + i * j) % 5]
                    };
                    smooth(
                        m,
                        [p[j - 1][i], p[j][i], p[j][i + 1], p[j - 1][i + 1]],
                        [prev[i], next[i], next[i + 1], prev[i + 1]],
                        mat,
                    );
                }
            }
            prev = next;
        }

        // The red lining continues behind the fall of loose warp threads.
        let n = if d.far { 4 } else { 8 };
        let mut old = [Vec3::ZERO; 9];
        for j in 0..=self.nz {
            let q = 0.066 + 0.934 * j as f32 / self.nz as f32;
            let a = self.at(-1., q);
            let b = self.at(1., q);
            let mut row = old;
            for (i, pt) in row[..=n].iter_mut().enumerate() {
                let u = i as f32 / n as f32;
                let arch = (TAU * 0.5 * u).sin().max(0.);
                let skin = a.lerp(b, u);
                let belly = 0.127 + 0.102 * (1. - ease((q - 0.066) / 0.056));
                *pt = skin + v(0., -arch.sqrt() * belly, 0.082 * arch) + Vec3::Y * 0.001;
                pt.y = pt.y.max(0.052);
            }
            if j > 0 {
                for i in 0..n {
                    m.quad(
                        old[i],
                        old[i + 1],
                        row[i + 1],
                        row[i],
                        if i == 0 || i == n - 1 {
                            ROOT
                        } else {
                            Mat::flesh(0x260f22)
                        },
                    );
                }
            }
            if j == self.nz {
                for i in 0..n {
                    let u = 2. * i as f32 / n as f32 - 1.;
                    let near = self.at(u, q);
                    let far = self.at(u + 2. / n as f32, q);
                    if i == 0 {
                        m.tri(near, row[i + 1], far, ROOT);
                    } else if i == n - 1 {
                        m.tri(near, row[i], far, ROOT);
                    } else {
                        m.quad(near, row[i], row[i + 1], far, ROOT);
                    }
                }
            }
            old = row;
        }
    }
}

fn eye(m: &mut Mesh, d: &Roll, rug: &Weave, u: f32, q: f32, seed: f32) {
    let large = u == 0.;
    let r = if large { 0.152 } else { 0.078 };
    let t = d.t * 1.66 + q * 1.21 + u * 0.41;
    let blink = ease((t.sin() - 0.979) * 49.) * (1. - d.wind);
    let lid = 0.064 + 0.936 * d.life * (1. - blink) * (1. - 0.59 * d.recoil);
    let glance = (0.21 * (t * 1.98 + seed).sin().tanh() + 0.065 * (t * 4.4).sin()) * d.life;
    let iris = (0.23 + 0.065 * d.wind - 0.042 * d.bite) * (0.73 + 0.27 * d.life);
    let n = if d.far {
        7
    } else if d.near && large {
        20
    } else if d.near {
        12
    } else {
        8
    };
    let x = rug.at(u + 0.019, q) - rug.at(u - 0.019, q);
    let z = rug.at(u, q + 0.005) - rug.at(u, q - 0.005);
    let normal = z.cross(x).normalize_or(Vec3::Y);
    let raise = normal * 0.48 + Vec3::Y * 0.52;
    let point = |a: f32, b: f32, h: f32| {
        rug.at(u + a * r / 0.68, q + b * r / LENGTH) + raise * (0.011 + r * h)
    };
    let center = point(glance, -0.025 * lid, 0.41);
    let mut prev = [(Vec3::ZERO, Vec3::Y); 20];
    // Radius, half height, loft, amount of iris motion, lid attachment.
    for (j, (w, h, y, g, cover)) in [
        (iris, iris, 0.394, 1., 1.),
        (0.372, 0.36, 0.355, 0.93, 1.),
        (0.415, 0.396, 0.337, 0.92, 1.),
        (0.89, 0.514, 0.192, 0., 1.),
        (0.97, 0.593, 0.238, 0., 0.86),
        (1.065, 0.665, 0.175, 0., 0.61),
        (1.15, 0.79, 0.053, 0., 0.),
        (1.255, 0.88, 0.017, 0., 0.),
    ]
    .into_iter()
    .enumerate()
    {
        if (d.far && !matches!(j, 0 | 3 | 7)) || (!d.near && matches!(j, 2 | 5)) {
            continue;
        }
        let mut next = prev;
        for (i, pt) in next[..n].iter_mut().enumerate() {
            let (s, c) = (i as f32 * TAU / n as f32).sin_cos();
            let cut = if j >= 3 { 0.58 + 0.42 * s.abs() } else { 1. };
            let a = w * c + glance * g;
            let b = h * s * cut * (1. - cover * (1. - lid)) - g * 0.025 * lid;
            let bulge = (s.abs() - 0.5) * if j >= 3 { 0.067 } else { 0. };
            let norm = normal + (x.normalize_or(Vec3::X) * a + z.normalize_or(Vec3::Z) * b) * 0.84;
            *pt = (point(a, b, y + bulge), m.normal(norm));
        }
        for i in 0..n {
            let k = (i + 1) % n;
            let mat = match j {
                0 => Mat::wet(0x090916),
                1 => Mat::eye(
                    [0x638492, 0x446270, 0x869d9e, 0x92684c][i % 4],
                    0.15 * d.life,
                ),
                2 => Mat::skin(0x28212f),
                3 => Mat::eye(if i % 6 == 0 { 0xd09286 } else { 0xf0ccc0 }, 0.21 * d.life),
                4 => Mat::flesh(0x642336),
                5 => Mat::flesh(0x99535b),
                6 => INDIGO,
                _ => {
                    if i % 3 == 1 {
                        OCHRE
                    } else {
                        GOLD
                    }
                }
            };
            if j == 0 {
                m.tri(center, next[k].0, next[i].0, mat);
            } else {
                smooth(
                    m,
                    [prev[i].0, prev[k].0, next[k].0, next[i].0],
                    [prev[i].1, prev[k].1, next[k].1, next[i].1],
                    mat,
                );
            }
        }
        prev = next;
    }
    if !d.far {
        let glint = point(glance - 0.128, -0.108 * lid, 0.431);
        let aperture = 0.067 * r * lid.max(0.24);
        m.ball(
            glint,
            Vec3::splat(aperture),
            5,
            3,
            Mat::eye(0xeafbff, 1.71 * d.life),
        );
    }
}

fn pattern(m: &mut Mesh, d: &Roll, rug: &Weave) {
    // Mirrored leaves, split down the midrib so the warp catches the light.
    let leaf = |m: &mut Mesh, x: f32, z: f32, dx: f32, dz: f32, width: f32, a: Mat, b: Mat| {
        let height = if width < 0.10 { 0.018 } else { 0.012 };
        let at = |u: f32, q: f32| rug.at(u, q) + Vec3::Y * height;
        let p = at(x, z);
        let r = at(x + dx, z + dz);
        let h = x + dx * 0.48;
        let k = z + dz * 0.48;
        let off = dz * (LENGTH / 0.68) * width;
        let lift = dx * (0.68 / LENGTH) * width;
        m.tri(p, at(h - off, k + lift), r, a);
        m.tri(p, r, at(h + off, k - lift), b);
    };
    for j in 0..8 {
        let q = 0.079 + j as f32 * 0.121;
        eye(m, d, rug, 0., q, j as f32);
        if d.far {
            continue;
        }
        for s in [-1., 1.] {
            eye(m, d, rug, s * 0.625, q + 0.012, j as f32 + s);
            for k in [-1., 1.] {
                for i in 0..5 {
                    let a = i as f32 * 0.27;
                    let (sn, cs) = a.sin_cos();
                    let x = 0.269 * sn * s;
                    let z = q + 0.031 * cs * k;
                    let (a, b) = if i % 2 == 0 {
                        (GOLD, OCHRE)
                    } else {
                        (SILK, FLAX)
                    };
                    if i > 0 || s > 0. {
                        leaf(m, x, z, 0.088 * sn * s, 0.024 * cs * k, 0.215, a, b);
                    }
                    if d.near {
                        leaf(
                            m,
                            x + 0.008 * s,
                            z + 0.001 * k,
                            0.054 * sn * s,
                            0.016 * cs * k,
                            0.065,
                            INDIGO,
                            WINE,
                        );
                    }
                }
                // Rosettes centered between the almond medallions.
                let h = 0.442 * s;
                let z = q + k * 0.028;
                for i in 0..if d.near { 8 } else { 4 } {
                    let (sn, cs) = (TAU * i as f32 / if d.near { 8. } else { 4. }).sin_cos();
                    let (a, b) = if i % 2 == 0 {
                        (GOLD, OCHRE)
                    } else {
                        (SILK, INDIGO)
                    };
                    leaf(m, h, z, 0.096 * cs, 0.014 * sn, 0.24, a, b);
                }
                if d.near {
                    for i in 0..4 {
                        let x = (0.501 + i as f32 * 0.079) * s;
                        let v = q + 0.012 + k * 0.017;
                        leaf(m, x, v, 0.046 * s, 0.012 * k, 0.22, GOLD, OCHRE);
                        leaf(
                            m,
                            x + 0.052 * s,
                            v + 0.017 * k,
                            0.046 * s,
                            -0.009 * k,
                            0.20,
                            SILK,
                            INDIGO,
                        );
                    }
                }
            }
            leaf(m, 0.308 * s, q, 0.141 * s, 0., 0.35, GOLD, FLAX);
            leaf(m, 0.335 * s, q, 0.084 * s, 0., 0.28, WINE, INDIGO);
            if j != 7 {
                eye(m, d, rug, s * 0.694, q + 0.071, 2.7 + s + j as f32);
                leaf(m, 0.225 * s, q + 0.061, 0.185 * s, 0., 0.32, INDIGO, SILK);
                leaf(m, 0.418 * s, q + 0.06, 0.092 * s, 0.011, 0.26, OCHRE, GOLD);
                leaf(m, 0.418 * s, q + 0.06, 0.092 * s, -0.011, 0.26, GOLD, FLAX);
            }
        }
    }
}

fn binding(m: &mut Mesh, d: &Roll, rug: &Weave) {
    for edge in 0..4 {
        let side = if edge % 2 == 0 { -1. } else { 1. };
        let long = edge < 2;
        let front = edge == 2;
        let at = |u: f32, h: f32| {
            if long {
                rug.at(side * (1. - h / 0.68), u) + v(side * 0.006, 0.009, 0.)
            } else {
                rug.at(
                    2. * u - 1.,
                    (if front { 0. } else { 1. }) - side * h / LENGTH,
                ) + v(0., 0.012, side * 0.005)
            }
        };
        let n = if long { rug.nz } else { rug.nx };
        for j in 0..n {
            let a = j as f32 / n as f32;
            let b = (j + 1) as f32 / n as f32;
            for (k, (lo, hi, mat)) in [
                (0., 0.019, GOLD),
                (0.019, 0.032, OCHRE),
                (0.032, 0.068, INDIGO),
                (0.068, 0.076, FLAX),
            ]
            .into_iter()
            .enumerate()
            {
                if d.far && k > 0 {
                    break;
                }
                m.quad(at(a, lo), at(b, lo), at(b, hi), at(a, hi), mat);
            }
            if !d.far {
                let h = Vec3::Y * 0.008;
                let u = (a + b) * 0.5;
                m.tri(at(a, 0.05) + h, at(u, 0.032) + h, at(b, 0.05) + h, GOLD);
                m.tri(at(a, 0.05) + h, at(b, 0.05) + h, at(u, 0.068) + h, SILK);
                m.tri(at(a, 0.) + h, at(u, 0.) + h, at(b, 0.017) + h, FLAX);
            }
        }
        let count = if d.near {
            if long { 155 } else { 123 }
        } else if d.far {
            if long { 22 } else { 12 }
        } else if long {
            62
        } else {
            33
        };
        for i in 0..count {
            let u = (i as f32 + 0.5) / count as f32;
            let base = at(u, 0.);
            let seed = (i * 13 + edge * 57) as f32;
            let r = (seed * 1.327).sin();
            let wind = (d.t * 4.5 + u * 19. + seed * 0.05).sin() * d.life;
            let len = if front {
                0.065 + 0.024 * r + 0.122 * (2. * u - 1.).powi(6)
            } else if long {
                0.155 + 0.061 * r
            } else {
                0.28 + 0.054 * r
            };
            let dir = if long { Vec3::Z } else { Vec3::X };
            let out = if long { Vec3::X * side } else { Vec3::Z * side };
            let fly = d.near && i % 13 == 7 && (front || (long && u < 0.35));
            let mat = if fly {
                FLAX
            } else if long {
                [WINE, ROOT, OCHRE, INDIGO, SILK, GOLD, ROOT][i % 7]
            } else {
                [OCHRE, GOLD, FLAX, Mat::cloth(0x9c7856)][i % 4]
            };
            let steps = if fly {
                8
            } else if d.near {
                4
            } else if d.far {
                1
            } else {
                2
            };
            let width = if fly {
                0.0031
            } else if d.far {
                0.037
            } else if d.near {
                0.009
            } else {
                0.018
            };
            let mut a = base - dir * width;
            let mut b = base + dir * width;
            for j in 1..=steps {
                let f = j as f32 / steps as f32;
                let tip = if fly {
                    base + out * (0.165 * f)
                        + dir * (r * 0.104 * f + 0.014 * (12. * f).sin())
                        + Vec3::Y * f * (0.087 + 0.073 * (6. * f + wind).sin())
                } else {
                    base + out * f * (0.025 + 0.017 * wind + if edge == 3 { 0.131 * f } else { 0. })
                        + dir * f * (0.022 * r + 0.013 * (seed + 9. * f + wind).cos())
                        - Vec3::Y * (len * f).min(base.y * 0.94)
                        + Vec3::Z * (d.pace * 0.051 * f + 0.014 * wind * f)
                };
                let w = width * (1. - 0.79 * f);
                m.quad(a, b, tip + dir * w, tip - dir * w, mat);
                a = tip - dir * w;
                b = tip + dir * w;
            }
        }
    }
}

fn throat(m: &mut Mesh, d: &Roll, rug: &Weave) {
    let n = if d.far {
        22
    } else if d.near {
        72
    } else {
        42
    };
    let mut prev = [(Vec3::ZERO, Vec3::ZERO); 72];
    // From the blind end of the gullet over both ridges of gum to the
    // sleeve of flesh joining the mouth to the cut end of the runner.
    let rings = [
        (0.33, 0.467, PIT),
        (0.52, 0.308, PIT),
        (0.59, 0.251, Mat::flesh(0x2f1121)),
        (0.65, 0.23, ROOT),
        (0.731, 0.22, Mat::flesh(0x340c19)),
        (0.716, 0.148, ROOT),
        (0.776, 0.107, LIP),
        (0.84, 0.127, ROOT),
        (0.87, 0.051, Mat::flesh(0x431322)),
        (0.91, 0.005, LIP),
        (0.976, -0.044, Mat::flesh(0x972e43)),
        (1.025, -0.037, Mat::flesh(0xaf5056)),
        (1.067, 0.008, LIP),
        (1.096, 0.066, ROOT),
        (1.135, 0.092, WINE),
        (1.14, 0.133, INDIGO),
        (1.18, 0.173, ROOT),
    ];
    for (j, (radius, depth, mat)) in rings.into_iter().enumerate() {
        if d.far && !matches!(j, 0 | 4 | 9 | 11 | 13 | 16) {
            continue;
        }
        let mut next = prev;
        for (i, pt) in next[..n].iter_mut().enumerate() {
            let a = i as f32 * TAU / n as f32;
            let (s, c) = a.sin_cos();
            let scallop =
                0.014 * (17. * a + 2.2 * depth).cos() + 0.009 * (7. * a + 3. * depth).sin();
            let mut at = d.mouth(a, radius + scallop, depth + 0.5 * scallop);
            if j > 12 && c > 0. {
                // Roll the backing down behind the upper gum so the throat
                // does not poke through the brocade as the jaw pitches.
                at.y -= (j - 12) as f32 * 0.021 * c;
            }
            if j == 16 {
                let u = 0.97 * s;
                at = if c >= 0. {
                    rug.at(u, 0.066) - Vec3::Y * 0.012
                } else {
                    rug.at(-1., 0.066).lerp(rug.at(1., 0.066), 0.5 + 0.5 * u)
                        + v(0., -0.229 * c.abs().sqrt(), 0.08 * c.abs())
                };
            }
            let (left, back, _) = rings[j.saturating_sub(1)];
            let (right, front, _) = rings[(j + 1).min(rings.len() - 1)];
            let along = d.mouth(a + 0.014, 1., 0.) - d.mouth(a - 0.014, 1., 0.);
            let across = d.mouth(a, right, front) - d.mouth(a, left, back);
            *pt = (at, m.normal(across.cross(along).normalize_or(Vec3::NEG_Z)));
        }
        for i in 0..n {
            let k = (i + 1) % n;
            if j == 0 {
                m.tri(d.head + Vec3::Z * 0.53, next[i].0, next[k].0, PIT);
            } else {
                let colour = if j == 10 && i % 5 == 2 { LIP } else { mat };
                smooth(
                    m,
                    [prev[i].0, next[i].0, next[k].0, prev[k].0],
                    [prev[i].1, next[i].1, next[k].1, prev[k].1],
                    colour,
                );
            }
        }
        prev = next;
    }
    for (row, (radius, z, n)) in [(0.969, -0.028, 51), (0.771, 0.131, 41), (0.608, 0.246, 32)]
        .into_iter()
        .enumerate()
    {
        if (d.far && row > 0) || (!d.near && row > 1) {
            break;
        }
        let n = if d.far { 32 } else { n };
        for i in 0..n {
            let a = TAU * (i as f32 + 0.49 * row as f32) / n as f32;
            let (s, c) = a.sin_cos();
            let seed = (i + 13 * row) as f32;
            let noise = (seed * 4.93).sin();
            let anchor = d.mouth(a, radius + 0.009 * noise, z);
            let inward = rz(d.cant) * v(-0.81 * s, -c, 0.).normalize_or(Vec3::Y);
            let lean = v(c, -s, 0.) * 0.009 * (seed * 1.98).cos();
            let fang = (1. - ((s.abs() - 0.647) * 9.).abs()).max(0.) * c.max(0.);
            let len =
                (0.081 + 0.017 * noise + 0.058 * fang - 0.011 * row as f32) * (1. - 0.31 * d.clamp);
            let w = if d.far {
                0.037
            } else {
                0.026 + 0.004 * (seed * 7.1).cos() + 0.003 * c.abs()
            };
            let tip = anchor + inward * len + lean + Vec3::Z * (0.013 + 0.012 * noise);
            let enamel = if row == 0 {
                Mat::eye(
                    [0xdbc398, 0xeddbb9, 0xe7d1b2, 0xf2e6c8][i % 4],
                    0.10 * d.life,
                )
            } else if row == 1 {
                Mat::wet(0xa27e68)
            } else {
                Mat::skin(0x74504c)
            };
            if d.far {
                taper(m, anchor, tip, w, 0., enamel);
            } else if d.near && row == 0 {
                cord(
                    m,
                    &[
                        (anchor - inward * 0.021 + Vec3::Z * 0.012, w * 0.97),
                        (anchor - Vec3::Z * 0.006, w * 1.12),
                        (anchor + inward * 0.012 - Vec3::Z * 0.009, w),
                        (anchor.lerp(tip, 0.49) - Vec3::Z * 0.014, w * 0.91),
                        (anchor.lerp(tip, 0.86) - Vec3::Z * 0.007, w * 0.56),
                        (tip, 0.),
                    ],
                    8,
                    |j, _| match j {
                        1 => Mat::flesh(0xa14c50),
                        2 => Mat::skin(0xae8165),
                        _ => enamel,
                    },
                );
            } else {
                cord(
                    m,
                    &[
                        (anchor - inward * 0.014, w * 0.7),
                        (anchor, w),
                        (anchor.lerp(tip, 0.55) - Vec3::Z * 0.009, w * 0.71),
                        (tip, 0.),
                    ],
                    if d.near { 6 } else { 4 },
                    |j, _| if j == 1 { ROOT } else { enamel },
                );
            }
        }
    }
    if d.far {
        return;
    }
    if d.near {
        // Coagulated wet fringe underneath the lower hem.
        for i in 0..62 {
            let a = 1.64 + i as f32 * 0.049;
            let twist = (i as f32 * 3.927).sin();
            let p = d.mouth(a, 1.103, 0.072);
            let l = (0.09 + 0.04 * twist).min((p.y - 0.02).max(0.024));
            let end = p + v(
                0.017 * twist,
                -l,
                0.026 * (a * 7. + d.t * 4.).sin() * d.life,
            );
            let mid = p.lerp(end, 0.56) - Vec3::Z * 0.009;
            let r = v(0.006, 0., 0.006 * a.sin());
            let mat = [ROOT, WINE, OCHRE, INDIGO, Mat::flesh(0x682330)][i % 5];
            m.quad(p - r, p + r, mid + r * 0.56, mid - r * 0.56, mat);
            m.tri(mid - r * 0.56, mid + r * 0.56, end, mat);
        }
    }
    let spit = Mat::eye(0xb8cdd1, 0.19 * d.life);
    for (i, a) in [
        0.82, 1.176, 1.95, 2.34, 2.91, 3.20, 3.61, 3.87, 4.389, 5.29, 5.705,
    ]
    .into_iter()
    .enumerate()
    {
        let t = d.t * 3.8 + i as f32 * 1.878;
        let at = d.mouth(a, if a.cos() > 0. { 0.832 } else { 1.016 }, -0.051);
        let length = (0.141 + 0.067 * t.sin() + 0.045 * (2.2 * t).sin()) * d.life + 0.047;
        let end = at
            + v(
                0.014 * t.cos(),
                -length.min((at.y - 0.018).max(0.01)),
                0.021 * (t * 1.14).sin() + 0.041 * d.pace + 0.084 * d.bite,
            );
        let mid = at.lerp(end, 0.44) + v(0.002, 0., -0.011);
        cord(
            m,
            &[(at, 0.0055), (mid, 0.0017), (end, 0.0035)],
            4,
            |_, _| spit,
        );
        m.ball(end, v(0.006, 0.011, 0.006), 6, 4, spit);
        if d.near && i % 2 == 0 {
            let b = d.mouth(a + 0.103, 0.95, -0.048);
            cord(
                m,
                &[
                    (at, 0.0035),
                    (at.lerp(b, 0.52) - Vec3::Y * 0.043, 0.0016),
                    (b, 0.004),
                ],
                4,
                |_, _| spit,
            );
        }
    }
}

// Something swallowed is still trying to find a purchase on the outside.
fn hand(m: &mut Mesh, d: &Roll) {
    let t = d.t * 3.66;
    let retreat = d.bite * 0.21 + d.clamp * 0.08 + 0.19 * (1. - d.life) + 0.13 * d.recoil;
    let root = d.head
        + v(
            0.023 * t.sin() * d.life,
            0.017 * (t * 0.79).cos() * d.life,
            0.026 + 0.041 * t.cos() * d.life - 0.069 * d.wind + retreat,
        );
    let tilt = rz(-0.652 + 0.157 * (t * 0.47).sin() * d.life + d.cant) * rx(0.45 - 0.42 * d.clamp);
    let wrist = root + tilt * v(-0.016, -0.046, 0.047);
    let elbow = d.head + v(-0.035, -0.063, 0.493);
    let flesh = Mat::flesh(0xca9182);
    cord(
        m,
        &[
            (elbow, 0.083),
            (wrist.lerp(elbow, 0.71), 0.071),
            (wrist.lerp(elbow, 0.29), 0.049),
            (wrist, 0.045),
            (root, 0.057),
        ],
        if d.far { 4 } else { 10 },
        |j, _| if j < 2 { ROOT } else { KNUCKLE },
    );
    m.push(root, tilt, 1. - 0.38 * d.clamp);
    m.ball(
        Vec3::ZERO,
        v(0.078, 0.064, 0.042),
        if d.far { 6 } else { 14 },
        if d.far { 3 } else { 7 },
        HIDE,
    );
    if d.near {
        m.ball(
            v(0.038, -0.011, -0.024),
            v(0.035, 0.042, 0.018),
            10,
            5,
            flesh,
        );
        for i in 0..3 {
            let a = v(-0.043, 0.018 - i as f32 * 0.012, -0.036);
            let b = a + v(0.041, -0.019, -0.007);
            let c = b + v(0.032, 0.013, 0.006);
            cord(m, &[(a, 0.0018), (b, 0.0027), (c, 0.)], 4, |_, _| KNUCKLE);
        }
    }
    for (i, (x, y, ang, len)) in [
        (-0.065, 0.006, -1.41, 0.096),
        (-0.047, 0.038, -0.77, 0.115),
        (-0.009, 0.05, -0.15, 0.147),
        (0.032, 0.047, 0.43, 0.126),
        (0.061, -0.009, 1.43, 0.103),
    ]
    .into_iter()
    .enumerate()
    {
        let a = v(x, y, -0.006);
        let f = t * 1.37 - i as f32 * 0.84;
        let curl = 0.68 + 0.48 * f.sin() * d.life + 0.44 * d.wind + 0.62 * d.bite;
        let yaw = rz(-ang - 0.11 * (f * 0.67).cos() * d.life);
        let joint = |theta: f32, dist: f32| yaw * rx(-theta) * Vec3::Y * (len * dist);
        let b = a + joint(0.23 + curl * 0.31, 0.46);
        let c = b + joint(0.57 + curl * 0.57, 0.32);
        let tip = c + joint(0.73 + curl * 0.94, 0.29);
        if d.far {
            taper(m, a, tip, 0.023, 0.009, HIDE);
            continue;
        }
        let r = if i == 4 { 0.023 } else { 0.018 };
        cord(
            m,
            &[
                (a, r * 1.18),
                (a.lerp(b, 0.66), r * 0.88),
                (b, r),
                (b.lerp(c, 0.47), r * 0.81),
                (c, r * 0.91),
                (tip, r * 0.78),
                (tip + (tip - c) * 0.29, 0.),
            ],
            if d.near { 8 } else { 5 },
            |j, _| if j == 3 || j == 5 { KNUCKLE } else { flesh },
        );
        if d.near {
            m.oval(
                tip.lerp(c, 0.18) + yaw * rx(-0.73 - curl * 0.94) * Vec3::Z * r * 0.71,
                v(r * 0.65, r * 0.81, 0.004),
                yaw * rx(-0.73 - curl * 0.94),
                7,
                4,
                Mat::wet(0xd9b3a2),
            );
        }
    }
    m.pop();
}

// Five pairs take short alternating steps. The travelling wave passes the
// shoulders one after another while claws already on the ground stay put.
fn scuttle(m: &mut Mesh, p: &Pose, d: &Roll, rug: &Weave, s: f32, j: usize) {
    let q = [0.144, 0.325, 0.514, 0.707, 0.893][j];
    let phase = 2. * d.stride - j as f32 * 1.69;
    let step = crate::gait::step(phase, s, p.span.max(1.32) * 0.5);
    let travel = p.travel.with_y(0.).normalize_or(Vec3::NEG_Z);
    let socket = rug.at(s * 0.844, q) - Vec3::Y * 0.144;
    let front = (1. - q).powi(2);
    let brace = pulse(d.attack - 0.18 * q, 0.03, 0.31, 0.43, 0.76) * d.life;
    let off = step.along * d.pace;
    let up = step.lift * d.pace * 0.68 + 0.096 * d.bite * front + 0.083 * p.motion.air * d.life;
    let heel = v(
        s * (0.894 + 0.037 * (s + q * 16.).cos() + 0.076 * brace + 0.158 * (1. - d.life)),
        0.073 + up,
        -0.77 + q * LENGTH - 0.224 * front - 0.47 * q * brace - 0.121 * d.bite * front,
    ) + travel * off;
    let elbow = socket.lerp(heel, 0.49)
        + v(
            s * (0.099 + 0.084 * up),
            0.077 + 0.028 * brace,
            0.103 + 0.056 * front + 0.087 * brace + 0.035 * d.recoil,
        );
    let radius = 0.069 + front * 0.019;
    let n = if d.far {
        4
    } else if d.near {
        10
    } else {
        6
    };
    if d.far {
        cord(
            m,
            &[(socket, radius), (elbow, 0.059), (heel, 0.037)],
            n,
            |_, _| HIDE,
        );
    } else {
        let ulna = elbow.lerp(heel, 0.32) + v(s * 0.019, 0.001, -0.017);
        let wrist = heel.lerp(elbow, 0.16) - Vec3::X * s * 0.009;
        cord(
            m,
            &[
                (socket, radius),
                (socket.lerp(elbow, 0.34), radius * 0.93),
                (socket.lerp(elbow, 0.68), radius * 0.78),
                (socket.lerp(elbow, 0.91), radius * 0.81),
                (elbow, radius * 0.85),
                (elbow.lerp(ulna, 0.25), radius * 0.82),
                (ulna, radius * 0.79),
                (ulna.lerp(wrist, 0.63), 0.044),
                (wrist, 0.036),
                (wrist.lerp(heel, 0.45), 0.042),
                (heel, 0.037),
            ],
            n,
            |j, i| match j {
                1 => ROOT,
                2 => KNUCKLE,
                4 | 9 => Mat::flesh(0xa7807d),
                _ if i == 1 => Mat::flesh(0xc8a599),
                _ => HIDE,
            },
        );
        if d.near {
            for i in [-1., 1.] {
                let r = Vec3::X * s;
                cord(
                    m,
                    &[
                        (ulna + r * 0.048, 0.006),
                        (
                            ulna.lerp(wrist, 0.54) + r * 0.044 + Vec3::Z * 0.012 * i,
                            0.004,
                        ),
                        (wrist + r * 0.033 + Vec3::Z * 0.007 * i, 0.0025),
                        (heel + r * 0.03, 0.),
                    ],
                    4,
                    |_, _| KNUCKLE,
                );
            }
        }
    }
    let roll = ry(-s * (0.57 + q * 0.51)) * rx(step.pitch * d.pace * 0.53 + 0.53 * d.bite * front);
    let palm = heel + roll * v(0., -0.015, -0.031);
    if !d.far {
        m.oval(
            palm,
            v(0.081, 0.038, 0.071),
            roll,
            n,
            if d.near { 6 } else { 4 },
            HIDE,
        );
    }
    for i in 0..4 {
        let u = i as f32 / 1.5 - 1.;
        let len = 0.102 - 0.033 * u.abs();
        let curl = 0.035 * (step.pitch * d.pace).abs() + 0.011 * d.recoil;
        let a = palm + roll * v(0.062 * u, 0., -0.012);
        let b = palm + roll * v(0.083 * u, -0.004, -len * 0.71);
        let nail = palm + roll * v(0.097 * u, -0.015 + curl, -len);
        let tip = palm + roll * v(0.125 * u, -0.055, -len - 0.065 + curl);
        if d.near {
            let knuckle = b + roll * Vec3::Y * 0.008;
            cord(
                m,
                &[
                    (a, 0.025),
                    (a.lerp(knuckle, 0.64), 0.019),
                    (knuckle, 0.023),
                    (knuckle.lerp(nail, 0.6), 0.018),
                    (nail, 0.016),
                ],
                6,
                |j, _| if j == 2 { KNUCKLE } else { HIDE },
            );
            cord(
                m,
                &[
                    (nail, 0.016),
                    (nail.lerp(tip, 0.45) + Vec3::Y * 0.013, 0.013),
                    (nail.lerp(tip, 0.77) + Vec3::Y * 0.01, 0.007),
                    (tip, 0.),
                ],
                6,
                |_, _| NAIL,
            );
        } else {
            taper(m, if d.far { heel } else { a }, nail, 0.025, 0.015, HIDE);
            taper(m, nail, tip, 0.015, 0., NAIL);
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let base = m.vertices.len();
    let d = Roll::new(p);
    let rug = Weave::new(&d);
    m.push(p.pos, ry(-p.yaw), 1.);
    rug.cloth(m, &d);
    pattern(m, &d, &rug);
    binding(m, &d, &rug);
    for j in 0..5 {
        for s in [-1., 1.] {
            scuttle(m, p, &d, &rug, s, j);
        }
    }
    throat(m, &d, &rug);
    hand(m, &d);
    m.pop();

    // The arches buckle in order. Smooth the last centimetres of a claw
    // strike into the plane of the floor without flattening its triangles.
    let back = ry(-p.yaw) * Vec3::Z;
    for pt in &mut m.vertices[base..] {
        let mut at = Vec3::from_array(pt.pos) - p.pos;
        if p.dead > 0. {
            let q = ((at.dot(back) + 0.77) / LENGTH).clamp(0., 1.);
            let flat = ease((p.dead - q * 0.41) / 0.57);
            let height = 1. - 0.84 * flat;
            at.y *= height;
            at += back * (0.081 * flat * (1. - q));
            let mut n = Vec3::from_array(pt.normal);
            n.y /= height;
            pt.normal = n.normalize_or(Vec3::Y).to_array();
        }
        if at.y < 0.02 {
            at.y = 0.0004 / (0.04 - at.y);
        }
        pt.pos = (p.pos + at).to_array();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn brocade_stays_grounded_and_recovers() {
        let mut mesh = Mesh::default();
        for (dist, max) in [(3., 47000), (12., 20000), (26., 4000)] {
            let mut rest = vec![];
            for (attack, dead) in [
                (0., 0.),
                (0.51, 0.),
                (0.701, 0.),
                (0.786, 0.),
                (1., 0.),
                (0., 1.),
            ] {
                mesh.vertices.clear();
                draw(
                    &mut mesh,
                    &Pose {
                        distance: dist,
                        attack,
                        dead,
                        time: 1.15,
                        speed: 0.81,
                        stride: 0.81,
                        span: 2.27,
                        ..Pose::default()
                    },
                );
                assert!(
                    mesh.vertices.len() / 3 < max,
                    "{} triangles at {dist}",
                    mesh.vertices.len() / 3
                );
                for pt in &mesh.vertices {
                    assert!(Vec3::from_array(pt.normal).is_normalized());
                    assert!(Vec3::from_array(pt.pos).is_finite() && pt.pos[1] >= 0.);
                    if dead == 1. {
                        assert!(pt.pos[1] < 0.32);
                    }
                }
                if attack == 0. && dead == 0. {
                    rest = mesh.vertices.iter().map(|pt| pt.pos).collect();
                } else if attack == 1. {
                    assert!(
                        mesh.vertices
                            .iter()
                            .map(|pt| pt.pos)
                            .eq(rest.iter().copied())
                    );
                }
            }
        }
    }
}
