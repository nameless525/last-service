//! Father's railway watch. Rebuild the embedded mesh with tools/relic.py.
use crate::geo::{Mesh, Vertex, v};
use sapphire_math::Vec3;
use std::sync::OnceLock;

static WATCH: OnceLock<Vec<Vertex>> = OnceLock::new();

// The exported palette stores sRGB, shader material and glint strength.
// Each indexed corner is three i16 positions, three i8 normals and a swatch.
fn decode() -> Vec<Vertex> {
    let bytes = include_bytes!("../assets/relic.bin");
    let u16_at = |p: &[u8]| u16::from_le_bytes([p[0], p[1]]) as usize;
    let (palette, geometry) = bytes[3..].split_at(5 * bytes[0] as usize);
    let (corners, indices) = geometry.split_at(10 * u16_at(&bytes[1..]));
    let vertices: Vec<_> = corners
        .as_chunks::<10>()
        .0
        .iter()
        .map(|p| {
            let pos = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]) as f32 / 40_000.;
            let normal = |i: usize| p[i] as i8 as f32 / 127.;
            let mat = &palette[p[9] as usize * 5..];
            Vertex {
                pos: [pos(0), pos(2), pos(4)],
                normal: [normal(6), normal(7), normal(8)],
                rgba: [mat[0], mat[1], mat[2], 255],
                data: [mat[4] as f32 / 255., mat[3] as f32, pos(0), pos(4)],
            }
        })
        .collect();
    indices
        .as_chunks::<2>()
        .0
        .iter()
        .map(|i| vertices[u16_at(i)])
        .collect()
}

/// World space. The case rests on pos.y, with twelve o'clock toward -Z.
pub fn draw(m: &mut Mesh, pos: Vec3, scale: f32) {
    let watch = WATCH.get_or_init(decode);
    m.vertices.extend(watch.iter().map(|vertex| {
        let [x, y, z] = vertex.pos;
        Vertex {
            pos: (pos + v(x, y, z) * scale).to_array(),
            ..*vertex
        }
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watch_sits_on_ground() {
        let mut mesh = Mesh::default();
        draw(&mut mesh, v(1., 2., 3.), 0.5);
        assert!(!mesh.vertices.is_empty());
        assert_eq!(mesh.vertices.len() % 3, 0);
        for vertex in mesh.vertices {
            assert!((2.0..2.05).contains(&vertex.pos[1]));
            assert!((0.98..1.02).contains(&Vec3::from_array(vertex.normal).length()));
        }
    }
}
