//! Close-range attachments exported by tools/anatomy.py.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub(super) enum Part {
    Orbit,
    Nail,
    Incisor,
    Canine,
    Brow,
}

struct Sample {
    point: Vec3,
    normal: Vec3,
    rgba: [u8; 4],
}

struct Relief {
    samples: Vec<Sample>,
    triangles: Vec<[usize; 3]>,
}

fn load() -> [Relief; 5] {
    let mut bytes = include_bytes!("../../assets/anatomy.bin").as_slice();
    let mut take = |n| {
        let (head, tail) = bytes.split_at(n);
        bytes = tail;
        head
    };
    let read = |p: &[u8]| u16::from_le_bytes([p[0], p[1]]) as usize;
    std::array::from_fn(|_| {
        let points = read(take(2));
        let faces = read(take(2));
        let samples = (0..points)
            .map(|_| {
                let p = take(12);
                let coord = |i: usize| read(&p[i..]) as i16 as f32 / 30000.;
                let n = |i: usize| p[i] as i8 as f32;
                Sample {
                    point: v(coord(0), coord(2), coord(4)),
                    normal: v(n(6), n(7), n(8)),
                    rgba: [p[9], p[10], p[11], 255],
                }
            })
            .collect();
        let triangles = (0..faces)
            .map(|_| std::array::from_fn(|_| read(take(2))))
            .collect();
        Relief { samples, triangles }
    })
}

impl Part {
    pub(super) fn draw(self, m: &mut Mesh, at: Vec3, size: Vec3) {
        static CACHE: OnceLock<[Relief; 5]> = OnceLock::new();
        let relief = &CACHE.get_or_init(load)[self as usize];
        let normal_scale = size.recip();
        let mat = match self {
            Self::Incisor | Self::Canine => Mat::eye(0xffffff, 0.11),
            Self::Brow => Mat::flesh(0xffffff),
            _ => Mat::skin(0xffffff),
        };
        for indices in &relief.triangles {
            let samples = indices.map(|i| &relief.samples[i]);
            let [a, b, c] = samples.map(|p| at + p.point * size);
            let normals = samples.map(|p| m.normal(p.normal * normal_scale));
            let start = m.vertices.len();
            m.tri(a, b, c, mat);
            for ((vertex, p), n) in m.vertices[start..].iter_mut().zip(samples).zip(normals) {
                vertex.rgba = p.rgba;
                vertex.normal = n.to_array();
                if matches!(self, Self::Brow) {
                    vertex.data[2] = p.point.x * size.x * 3.6 + 0.5;
                    vertex.data[3] = p.point.y * 5.8;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_reliefs_have_valid_indices_and_normals() {
        for part in load() {
            assert!(!part.triangles.is_empty());
            for [a, b, c] in part.triangles {
                let [a, b, c] = [a, b, c].map(|i| &part.samples[i]);
                assert!((b.point - a.point).cross(c.point - a.point).length() > 1e-9);
            }
            assert!(
                part.samples
                    .iter()
                    .all(|p| (125.5..128.5).contains(&p.normal.length()))
            );
        }
    }
}
