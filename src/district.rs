//! The same solids drive scenery, gunfire, traversal and a shared reverse route field.
mod layout;
use crate::geo::v;
use sapphire_math::{Pcg32, Vec3};
pub const LIMIT: f32 = 120.;
pub const NAMES: [&str; 6] = [
    "TSUKISHIRO",
    "KASUMI DOCKS",
    "HIGAN SHRINE",
    "SHIROGANE",
    "KUROGANE WORKS",
    "HOSHIMI",
];
pub const COLORS: [u32; 6] = [0xffc76a, 0x62eaf6, 0xff8067, 0x73f1cd, 0xff9940, 0xff84cd];
const SIDE: usize = 240;
const CELLS: usize = SIDE * SIDE;
const INF: u16 = u16::MAX;
const BIN: usize = 20;
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub h: f32,
    pub kind: u8,
    pub style: u32,
}
impl Block {
    pub fn top(&self) -> Vec3 {
        v(self.x, self.h, self.z)
    }
    pub fn contains(&self, p: Vec3, margin: f32) -> bool {
        (p.x - self.x).abs() < self.w * 0.5 + margin && (p.z - self.z).abs() < self.d * 0.5 + margin
    }
    fn crosses(&self, b: &Self, g: f32) -> bool {
        (b.x - self.x).abs() < (b.w + self.w) * 0.5 + g
            && (b.z - self.z).abs() < (b.d + self.d) * 0.5 + g
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub bottom: f32,
    pub h: f32,
}
impl Solid {
    pub fn contains(&self, p: Vec3, margin: f32) -> bool {
        (p.x - self.x).abs() < self.w * 0.5 + margin && (p.z - self.z).abs() < self.d * 0.5 + margin
    }
}
#[derive(Clone, Debug)]
pub struct District {
    pub id: u8,
    pub seed: u64,
    pub blocks: Vec<Block>,
    pub extras: Vec<Solid>,
    detail_bins: Vec<Vec<usize>>,
    pub sites: [Vec3; 3],
    pub loot: Vec<Vec3>,
    pub pads: Vec<Vec3>,
    pub traps: Vec<Vec3>,
    pub drums: Vec<Vec3>,
    bins: Vec<Vec<usize>>,
    blocked: Vec<bool>,
    field: Vec<u16>,
    queue: Vec<usize>,
    goal: usize,
}
fn bin(x: f32) -> usize {
    (((x + LIMIT) / 12.) as usize).min(BIN - 1)
}
fn cell(p: Vec3) -> usize {
    ((p.x + LIMIT) as usize).min(SIDE - 1) + ((p.z + LIMIT) as usize).min(SIDE - 1) * SIDE
}
fn center(k: usize) -> Vec3 {
    v(
        (k % SIDE) as f32 + 0.5 - LIMIT,
        0.,
        (k / SIDE) as f32 + 0.5 - LIMIT,
    )
}
fn span(rng: &mut Pcg32, l: f32, h: f32) -> f32 {
    l + rng.unit_f32() * (h - l)
}
impl District {
    pub fn new(seed: u64, id: u8) -> Self {
        let id = id % 6;
        let mut m = Self {
            id,
            seed,
            blocks: Vec::new(),
            extras: vec![],
            detail_bins: vec![vec![]; BIN * BIN],
            sites: [Vec3::ZERO; 3],
            loot: vec![],
            pads: vec![],
            traps: vec![],
            drums: vec![],
            bins: vec![vec![]; BIN * BIN],
            blocked: vec![false; CELLS],
            field: vec![INF; CELLS],
            queue: Vec::with_capacity(CELLS),
            goal: usize::MAX,
        };
        let mut r = Pcg32::new(seed, 1009 + u64::from(id));
        for (x, z, w, d, h) in [
            (-7., 5., 2.4, 5., 1.5),
            (7., -5., 2.4, 5., 1.5),
            (-9., -9., 5., 2.4, 2.15),
            (10., 10., 5., 2.4, 1.5),
            (-15., -2., 2., 4., 2.25),
            (15., 2., 2., 4., 1.05),
        ] {
            m.add(&mut r, 7, v(x, h, z), w, d);
        }
        m.add(&mut r, 6, v(0., 15., -24.5), 38., 12.);
        m.lay_out(&mut r);
        for sign in [-1., 1.] {
            m.add(&mut r, 3, v(sign * 23., 2.5, 1.), 4., 7.);
        }
        for i in 0..240 {
            if i >= 42 && m.blocks.len() >= 175 {
                break;
            }
            let (kind, w, d, h) = if i < 15 {
                (5, 2.4, 5., if i % 4 == 0 { 2.1 } else { 1.5 })
            } else if i % 3 == 0 {
                (1, 2.9, span(&mut r, 5., 8.5), 2.65)
            } else if i % 3 == 1 {
                (2, 1.3, span(&mut r, 2.2, 5.8), span(&mut r, 0.86, 1.37))
            } else {
                (3, 3.1, 4.5, span(&mut r, 2., 3.7))
            };
            for _ in 0..38 {
                let (w, d) = if r.below(2) == 0 { (w, d) } else { (d, w) };
                let p = v(span(&mut r, -115., 115.), h, span(&mut r, -115., 115.));
                if p.x.abs().max(p.z.abs()) > 26. && m.add(&mut r, kind, p, w, d) {
                    break;
                }
            }
        }
        let station = if id == 0 {
            crate::station::colliders()
        } else {
            crate::landmarks::colliders(id)
        };
        for s in station
            .into_iter()
            .chain(crate::terrain::colliders(id))
            .chain(crate::street::colliders(id))
            .chain(crate::districts::colliders(&m))
        {
            m.add_extra(s);
        }
        m.navigate(v(0., 0., 10.));
        let [first, high, last] = m.route_anchors(&mut r);
        let a = m.ground_site(&mut r, first, 11.);
        let c = m.ground_site(&mut r, last, 12.);
        let (roof, pad) = m
            .blocks
            .iter()
            .filter(|b| {
                b.kind == 0
                    && b.h < 11.
                    && b.top().length() > 32.
                    && b.top().distance(a) > 22.
                    && b.top().distance(c) > 22.
                    && m.roof_clear(b.top())
            })
            .filter_map(|b| {
                // A launch pad must sit on connected ground next to the wall.
                let dx = Vec3::X * (b.w * 0.5 + 2.);
                let dz = Vec3::Z * (b.d * 0.5 + 2.);
                let p = b.top().with_y(0.);
                [p + dz, p - dz, p + dx, p - dx]
                    .into_iter()
                    .find(|&q| {
                        m.free(q, 1.45)
                            && m.field[cell(q)] != INF
                            && m.ceiling(q, 0.6) > 13.
                            && q.distance(a) > 5.
                            && q.distance(c) > 5.
                    })
                    .map(|q| (b.top(), q))
            })
            .min_by_key(|(p, _)| p.distance_squared(high) as i32)
            .expect("district has an accessible terminal roof");
        m.sites = [a, roof, c];
        for x in [-1., 1.] {
            m.pads.push(v(x * 13., 0., 7.5));
            m.drums.push(v(x * 5.2, 0., -7.5));
        }
        m.pads.push(pad);
        for b in &m.blocks {
            if b.kind == 0 && b.top() != roof && m.roof_clear(b.top()) && r.below(4) == 0 {
                m.loot.push(b.top());
            }
        }
        for j in 0..103 {
            for _ in 0..64 {
                let p = v(span(&mut r, -115., 115.), 0., span(&mut r, -115., 115.));
                let sep = if j < 20 { 1.52 } else { 0.83 };
                if (j < 20 && m.ceiling(p, 0.6) < 13.)
                    || p.length() < 23.
                    || !m.free(p, sep)
                    || m.pads
                        .iter()
                        .chain(&m.sites)
                        .chain(&m.traps)
                        .chain(&m.loot)
                        .chain(&m.drums)
                        .any(|q| q.distance_squared(p) < (if j < 20 { 441. } else { 16. }))
                {
                    continue;
                }
                match j {
                    0..=19 => m.pads.push(p),
                    20..=49 => m.drums.push(p),
                    50..=74 => m.traps.push(p),
                    _ => m.loot.push(p),
                }
                break;
            }
        }
        m.loot.extend([
            v(-3., 0., 4.),
            v(11., 0., 0.),
            v(-12., 0., -5.),
            v(1., 0., -10.),
        ]);
        m
    }
    fn roof_clear(&self, p: Vec3) -> bool {
        self.near_extras(p)
            .all(|s| s.bottom > p.y + 2. || s.h <= p.y + 0.01 || !s.contains(p, 1.1))
    }
    fn ground_site(&self, r: &mut Pcg32, p: Vec3, range: f32) -> Vec3 {
        for i in 0..250 {
            let k = if i > 140 { range * 1.9 } else { range };
            let q = p + v(span(r, -k, k), 0., span(r, -k, k));
            if q.length() > 32. && self.field[cell(q)] != INF && self.free(q, 1.92) {
                return q;
            }
        }
        (0..CELLS)
            .map(center)
            .filter(|&q| q.length() > 32. && self.field[cell(q)] != INF && self.free(q, 1.8))
            .min_by_key(|&q| (q.distance_squared(p) * 10.) as i32)
            .unwrap()
    }
    fn add(&mut self, r: &mut Pcg32, kind: u8, top: Vec3, w: f32, d: f32) -> bool {
        let b = Block {
            x: top.x,
            z: top.z,
            w,
            d,
            h: top.y,
            kind,
            style: r.next_u32(),
        };
        if kind < 6
            && (b.x.abs() + w * 0.5 > LIMIT - 3.
                || b.z.abs() + d * 0.5 > LIMIT - 3.
                || (b.x.abs() < 19. + w * 0.5 && b.z.abs() < 19. + d * 0.5)
                || (self.id == 0 && (b.z + 21.8).abs() < 4.5 + d * 0.5)
                || self
                    .blocks
                    .iter()
                    .any(|old| b.crosses(old, if kind == 0 || kind == 4 { 2.4 } else { 1.88 })))
        {
            return false;
        }
        let idx = self.blocks.len();
        self.blocks.push(b);
        for iz in bin(b.z - d * 0.5 - 3.5)..=bin(b.z + d * 0.5 + 3.5) {
            for ix in bin(b.x - w * 0.5 - 3.5)..=bin(b.x + w * 0.5 + 3.5) {
                self.bins[iz * BIN + ix].push(idx)
            }
        }
        for j in ((b.z + LIMIT - d * 0.5 - 1.).max(0.) as usize)
            ..((b.z + LIMIT + d * 0.5 + 1.5) as usize).min(SIDE)
        {
            for i in ((b.x + LIMIT - w * 0.5 - 1.).max(0.) as usize)
                ..((b.x + LIMIT + w * 0.5 + 1.5) as usize).min(SIDE)
            {
                if b.contains(center(j * SIDE + i), 0.43) {
                    self.blocked[j * SIDE + i] = true
                }
            }
        }
        true
    }
    pub(crate) fn add_extra(&mut self, s: Solid) {
        assert!(
            s.h > s.bottom && s.w > 0. && s.d > 0.,
            "Invalid collision body {s:?}"
        );
        let k = self.extras.len();
        self.extras.push(s);
        let (x, z) = (s.x, s.z);
        let (w, d) = (s.w * 0.5, s.d * 0.5);
        for iz in bin(z - d - 3.5)..=bin(z + d + 3.5) {
            for ix in bin(x - w - 3.5)..=bin(x + w + 3.5) {
                self.detail_bins[iz * BIN + ix].push(k);
            }
        }
        if s.bottom < 1.8 && s.h > 0.02 {
            for j in (z + LIMIT - d - 1.) as usize..((z + LIMIT + d + 2.) as usize).min(SIDE) {
                for i in (x + LIMIT - w - 1.) as usize..((x + LIMIT + w + 2.) as usize).min(SIDE) {
                    if s.contains(center(j * SIDE + i), 0.42) {
                        self.blocked[j * SIDE + i] = true;
                    }
                }
            }
            self.goal = usize::MAX;
        }
    }
    pub fn near_extras(&self, p: Vec3) -> impl Iterator<Item = &Solid> {
        self.detail_bins[bin(p.z) * BIN + bin(p.x)]
            .iter()
            .map(|&i| &self.extras[i])
    }
    pub fn ceiling(&self, p: Vec3, r: f32) -> f32 {
        self.near_extras(p)
            .filter(|s| s.bottom > p.y + 0.001 && s.contains(p, r))
            .fold(f32::INFINITY, |low, s| s.bottom.min(low))
    }
    pub fn near(&self, p: Vec3) -> impl Iterator<Item = &Block> {
        self.bins[bin(p.z) * BIN + bin(p.x)]
            .iter()
            .map(|&i| &self.blocks[i])
    }
    pub fn free(&self, p: Vec3, r: f32) -> bool {
        if p.x.abs().max(p.z.abs()) + r >= LIMIT {
            return false;
        }
        let clear = |s: &Solid| s.bottom >= p.y + 1.8 || s.h <= p.y + 0.001 || !s.contains(p, r);
        if r > 3.4 && !self.extras.iter().all(clear) || !self.near_extras(p).all(clear) {
            return false;
        }
        if r > 3.4 {
            self.blocks.iter().all(|b| !b.contains(p, r))
        } else {
            self.near(p).all(|b| !b.contains(p, r))
        }
    }
    pub fn floor(&self, p: Vec3, r: f32) -> f32 {
        let ground = self
            .near_extras(p)
            .filter(|s| s.h <= p.y + 0.02 && s.contains(p, r))
            .fold(0_f32, |v, s| v.max(s.h));
        self.near(p)
            .filter(|b| b.h <= p.y + 0.02 && b.contains(p, r))
            .fold(ground, |v, b| v.max(b.h))
    }
    pub fn resolve(&self, p: Vec3, r: f32) -> Vec3 {
        self.resolve_tall(p, r, 1.8)
    }
    pub fn resolve_tall(&self, mut p: Vec3, r: f32, height: f32) -> Vec3 {
        for _ in 0..5 {
            let limit = LIMIT - r;
            p.x = p.x.clamp(-limit, limit);
            p.z = p.z.clamp(-limit, limit);
            let origin = p;
            for b in self
                .near(origin)
                .map(|b| Solid {
                    x: b.x,
                    z: b.z,
                    w: b.w,
                    d: b.d,
                    h: b.h,
                    bottom: 0.,
                })
                .chain(
                    self.near_extras(origin)
                        .copied()
                        .filter(|b| b.bottom + 0.0005 < origin.y + height),
                )
            {
                if p.y + 0.02 >= b.h {
                    continue;
                }
                let x = p.x - b.x;
                let z = p.z - b.z;
                let dx = b.w * 0.5 + r - x.abs();
                let dz = b.d * 0.5 + r - z.abs();
                if dx > 0. && dz > 0. {
                    if dx < dz {
                        p.x += x.signum() * (dx + 0.0001)
                    } else {
                        p.z += z.signum() * (dz + 0.0001)
                    }
                }
            }
            if origin == p {
                break;
            }
        }
        p
    }
    pub fn trace(&self, p: Vec3, d: Vec3, pad: f32) -> f32 {
        if d.length_squared() < 1e-10 {
            return 300.;
        }
        let mut reach = 300_f32;
        for (a, f) in [(p.x, d.x), (p.z, d.z)] {
            if f.abs() > 1e-6 {
                reach = reach.min(((LIMIT - pad) * f.signum() - a) / f)
            }
        }
        if d.y < -1e-6 {
            reach = reach.min((pad - p.y) / d.y)
        }
        let inv = d.abs().max(Vec3::splat(1e-8)).recip() * d.signum();
        let hit = |x, z, w, d, h, bottom| {
            let c = v(x, (h + bottom) * 0.5, z);
            let half = v(w, h - bottom, d) * 0.5 + Vec3::splat(pad);
            let q = (c - p) * inv;
            let t = inv.abs() * half;
            let near = (q - t).max_element().max(0.);
            if near <= (q + t).min_element() {
                near
            } else {
                f32::INFINITY
            }
        };
        // Traverse the spatial index in ray order, including padded camera sweeps.
        let (mut x, mut z) = (bin(p.x) as i32, bin(p.z) as i32);
        let mut t = 0.;
        while t <= reach && (0..BIN as i32).contains(&x) && (0..BIN as i32).contains(&z) {
            let cell = z as usize * BIN + x as usize;
            for &k in &self.bins[cell] {
                let b = self.blocks[k];
                reach = reach.min(hit(b.x, b.z, b.w, b.d, b.h, 0.));
            }
            for &k in &self.detail_bins[cell] {
                let b = self.extras[k];
                reach = reach.min(hit(b.x, b.z, b.w, b.d, b.h, b.bottom));
            }
            let edge = |i: i32, a: f32, f: f32| {
                if f.abs() < 1e-7 {
                    f32::INFINITY
                } else {
                    ((i + i32::from(f > 0.)) as f32 * 12. - LIMIT - a) / f
                }
            };
            let tx = edge(x, p.x, d.x);
            let tz = edge(z, p.z, d.z);
            t = tx.min(tz);
            if tx <= tz {
                x += d.x.signum() as i32;
            }
            if tz <= tx {
                z += d.z.signum() as i32;
            }
        }
        reach.max(0.)
    }
    pub fn clear(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        self.trace(a, d.normalize_or_zero(), 0.) + 0.005 >= d.length()
    }
    pub fn navigate(&mut self, to: Vec3) {
        let mut k = cell(to);
        if self.blocked[k] {
            let mut best = f32::MAX;
            let t = to.with_y(0.);
            let x = k % SIDE;
            let y = k / SIDE;
            for j in y.saturating_sub(22)..=(y + 22).min(SIDE - 1) {
                for i in x.saturating_sub(22)..=(x + 22).min(SIDE - 1) {
                    let n = j * SIDE + i;
                    if !self.blocked[n] {
                        let s = t.distance_squared(center(n));
                        if s < best {
                            best = s;
                            k = n
                        }
                    }
                }
            }
        }
        if self.goal == k {
            return;
        }
        self.goal = k;
        self.field.fill(INF);
        self.field[k] = 0;
        self.queue.clear();
        self.queue.push(k);
        let mut i = 0;
        while i < self.queue.len() {
            let pos = self.queue[i];
            i += 1;
            let cost = self.field[pos] + 1;
            let x = pos % SIDE;
            let mut visit = |n: usize| {
                if self.field[n] == INF && !self.blocked[n] {
                    self.field[n] = cost;
                    self.queue.push(n);
                }
            };
            if x > 0 {
                visit(pos - 1)
            }
            if x + 1 < SIDE {
                visit(pos + 1)
            }
            if pos >= SIDE {
                visit(pos - SIDE)
            }
            if pos + SIDE < CELLS {
                visit(pos + SIDE)
            }
        }
    }
    pub fn route(&self, from: Vec3, to: Vec3, r: f32) -> Vec3 {
        let delta = (to - from).with_y(0.);
        let direction = delta.normalize_or_zero();
        if self.trace(from + Vec3::Y * 0.85, direction, r - 0.01) > delta.length() {
            return direction;
        }
        let k = cell(from);
        let mut best = f32::MAX;
        let mut result = direction;
        let x = k % SIDE;
        let z = k / SIDE;
        for j in z.saturating_sub(3)..=(z + 3).min(SIDE - 1) {
            for i in x.saturating_sub(3)..=(x + 3).min(SIDE - 1) {
                let n = j * SIDE + i;
                if self.field[n] == INF || n == k {
                    continue;
                }
                let p = center(n);
                let diff = p - from.with_y(0.);
                let score = self.field[n] as f32
                    + diff.length() * 0.35
                    + (to - p).with_y(0.).length() * 0.04;
                if score >= best {
                    continue;
                }
                if (1..=6).all(|a| self.free(from + diff * (a as f32 / 6.), r - 0.015)) {
                    best = score;
                    result = diff.normalize_or_zero();
                }
            }
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_regions_have_clear_routes_and_perches() {
        for id in 0..6 {
            for seed in 0..64 {
                let mut map = District::new(seed, id);
                assert!(map.blocks.len() >= 155);
                assert!(map.pads.len() >= 15);
                assert!(map.free(v(0., 0., 10.), 1.));
                assert!(map.free(v(0., 0., -17.), 0.75));
                // Connected ground beside the terminal matters even when the
                // reverse field snaps the roof to a different street.
                for &p in &map.pads {
                    assert_ne!(map.field[cell(p)], INF, "pad {id} / {seed} at {p}");
                    assert!(map.ceiling(p, 0.45) > 13.);
                }
                for (i, b) in map.blocks.iter().enumerate().skip(7) {
                    assert!(
                        b.x.abs() + b.w * 0.5 <= LIMIT - 3. && b.z.abs() + b.d * 0.5 <= LIMIT - 3.
                    );
                    assert!(!b.contains(Vec3::ZERO, 19.));
                    assert!(map.blocks[..i].iter().all(|other| !b.crosses(other, 1.87)));
                }
                for p in map.sites {
                    assert!(p.length() > 26.);
                    assert!((map.floor(p, 0.) - p.y).abs() < 0.01);
                    if p.y == 0. {
                        assert!(map.free(p, 1.75));
                    }
                    map.navigate(p);
                    assert_ne!(map.field[cell(v(0., 0., 10.))], INF);
                }
                assert!((4.0..11.).contains(&map.sites[1].y));
                assert!(map.roof_clear(map.sites[1]));
                assert_eq!(map.sites, District::new(seed, id).sites);
            }
        }
    }
    #[test]
    fn collision_and_sight_agree_at_roof() {
        let map = District::new(42, 1);
        let p = v(-7., 0., 5.);
        assert_eq!(map.floor(p + Vec3::Y * 2., 0.2), 1.5);
        assert!(!map.clear(p + v(3., 1., 0.), p + v(-3., 1., 0.)));
        assert!(map.clear(p + v(3., 2., 0.), p + v(-3., 2., 0.)));
        assert_eq!(map.resolve(p + v(0., 1.5, 0.), 0.3).y, 1.5);
    }
}
