//! Non-indexed triangles in world space. All dimensions are local to the current transform.
use sapphire_math::{Mat3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

pub const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub const fn rgba(c: u32, a: f32) -> [u8; 4] {
    [
        (c >> 16) as u8,
        (c >> 8) as u8,
        c as u8,
        (a * 255.0 + 0.5) as u8,
    ]
}

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub rgba: [u8; 4],
    pub data: [f32; 4],
}

#[derive(Clone, Copy)]
pub struct Mat {
    color: [u8; 4],
    emission: f32,
    kind: f32,
}
impl Mat {
    pub const fn cavity() -> Self {
        Self {
            kind: 9.,
            ..Self::new(0x060410)
        }
    }
    pub const fn new(c: u32) -> Self {
        Self::lit(c, 0.)
    }
    pub const fn lit(c: u32, emission: f32) -> Self {
        Self {
            color: rgba(c, 1.),
            emission,
            kind: 0.,
        }
    }
    // Light from a living eye stays visible even during a district outage.
    pub const fn eye(c: u32, power: f32) -> Self {
        Self {
            kind: 2.,
            ..Self::lit(c, power)
        }
    }
    pub const fn skin(c: u32) -> Self {
        Self {
            kind: 2.,
            ..Self::new(c)
        }
    }
    pub const fn flesh(c: u32) -> Self {
        Self {
            kind: 5.,
            ..Self::new(c)
        }
    }
    pub const fn metal(c: u32) -> Self {
        Self {
            kind: 6.,
            ..Self::new(c)
        }
    }
    pub const fn cloth(c: u32) -> Self {
        Self {
            kind: 7.,
            ..Self::new(c)
        }
    }
    pub const fn wet(c: u32) -> Self {
        Self {
            kind: 1.,
            ..Self::new(c)
        }
    }
    pub const fn alpha(mut self, a: f32) -> Self {
        self.color[3] = (a * 255. + 0.5) as u8;
        self
    }

    #[inline]
    fn at(self, p: Vec3, n: Vec3) -> Vertex {
        Vertex {
            pos: p.to_array(),
            normal: n.to_array(),
            rgba: self.color,
            data: [self.emission, self.kind, 0., 0.],
        }
    }
}

#[derive(Clone, Copy)]
struct Frame {
    pos: Vec3,
    axes: Mat3,
    scale: f32,
}
impl Default for Frame {
    fn default() -> Self {
        Self {
            pos: Vec3::ZERO,
            axes: Mat3::IDENTITY,
            scale: 1.,
        }
    }
}
impl Frame {
    #[inline]
    fn point(self, p: Vec3) -> Vec3 {
        self.pos + self.axes * (p * self.scale)
    }
}

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub trans: Vec<Vertex>,
    pub foreground: Vec<Vertex>,
    pub lights: Vec<([f32; 4], [f32; 4])>,
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    frame: Frame,
    stack: Vec<Frame>,
    ring: Vec<(f32, f32, Vertex)>,
}

#[inline]
fn target<'a>(
    opaque: &'a mut Vec<Vertex>,
    trans: &'a mut Vec<Vertex>,
    m: Mat,
) -> &'a mut Vec<Vertex> {
    if m.color[3] < 255 || m.kind == 4. {
        trans
    } else {
        opaque
    }
}

impl Vertex {
    #[inline]
    fn uv(mut self, u: f32, v: f32) -> Self {
        self.data[2] = u;
        self.data[3] = v;
        self
    }
}

// U in [2,3] tags a box face. The shader rounds these edges with tangent
// normals without tessellating every window, girder and armor plate.
#[inline]
fn face<const BOX: bool>(
    out: &mut Vec<Vertex>,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    d: Vec3,
    n: Vec3,
    m: Mat,
) {
    let u = if BOX { 2. } else { 0. };
    let a = m.at(a, n).uv(u, 0.);
    let c = m.at(c, n).uv(u + 1., 1.);
    out.extend_from_slice(&[a, m.at(b, n).uv(u + 1., 0.), c, a, c, m.at(d, n).uv(u, 1.)]);
}

// Keep the depth axis close to local Z for vertical beams and beams in the XY plane.
fn basis(y: Vec3) -> Mat3 {
    let x = if y.z.abs() < 0.999 {
        y.cross(Vec3::Z)
    } else {
        Vec3::X - y * y.x
    }
    .normalize();
    Mat3::from_cols(x, y, x.cross(y))
}

impl Mesh {
    pub fn clear(&mut self, eye: Vec3, right: Vec3, up: Vec3) {
        self.vertices.clear();
        self.trans.clear();
        self.foreground.clear();
        self.lights.clear();
        self.stack.clear();
        self.frame = Frame::default();
        self.eye = eye;
        self.right = right;
        self.up = up;
    }

    pub fn push(&mut self, pos: Vec3, rot: Quat, scale: f32) {
        let parent = self.frame;
        self.stack.push(parent);
        self.frame = Frame {
            pos: parent.point(pos),
            axes: parent.axes * Mat3::from_quat(rot),
            scale: parent.scale * scale,
        };
    }

    pub fn close_to_origin(&self) -> bool {
        self.eye.distance_squared(self.frame.pos) < 6.5 * 6.5
    }

    // Bind surface coordinates to the skull. Use one continuous field across
    // the underlying shape, eyelids and jaw, leaving glass and lit inlays alone.
    pub fn head_surface(&mut self, start: usize) {
        let f = self.frame;
        let inv = f.axes.transpose() * (1. / f.scale);
        for pt in &mut self.vertices[start..] {
            if pt.data[0] != 0. || !matches!(pt.data[1], 2.0 | 5.0 | 6.0 | 7.0) {
                continue;
            }
            let local = inv * (Vec3::from_array(pt.pos) - f.pos);
            pt.data[2] = -16. + local.x + 0.385 * local.z;
            pt.data[3] = local.y - 0.209 * local.z;
        }
    }

    pub fn normal(&self, n: Vec3) -> Vec3 {
        self.frame.axes * n.normalize_or_zero()
    }
    pub fn pop(&mut self) {
        self.frame = self.stack.pop().expect("unbalanced Mesh::pop");
    }

    #[inline]
    fn output(&mut self, m: Mat) -> &mut Vec<Vertex> {
        target(&mut self.vertices, &mut self.trans, m)
    }

    pub fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, m: Mat) {
        let f = self.frame;
        let n = f.axes * (b - a).cross(c - a).normalize_or_zero();
        self.output(m).extend_from_slice(&[
            m.at(f.point(a), n),
            m.at(f.point(b), n),
            m.at(f.point(c), n),
        ]);
    }

    pub fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, m: Mat) {
        let f = self.frame;
        let n = f.axes
            * (b - a)
                .cross(c - a)
                .try_normalize()
                .unwrap_or_else(|| (c - a).cross(d - a).normalize_or_zero());
        face::<false>(
            self.output(m),
            f.point(a),
            f.point(b),
            f.point(c),
            f.point(d),
            n,
            m,
        );
    }
    pub fn ribbon(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3, m: Mat) {
        self.quad(a, b, c, d, m);
    }

    pub fn cuboid(&mut self, center: Vec3, size: Vec3, m: Mat) {
        self.box_axes(center, size, self.frame.axes, m);
    }
    pub fn obox(&mut self, center: Vec3, size: Vec3, rotation: Quat, m: Mat) {
        self.box_axes(center, size, self.frame.axes * Mat3::from_quat(rotation), m);
    }
    pub fn beam(&mut self, a: Vec3, b: Vec3, width: f32, depth: f32, m: Mat) {
        let len = (b - a).length();
        if len > 0. {
            self.box_axes(
                (a + b) * 0.5,
                v(width, len, depth),
                self.frame.axes * basis((b - a) / len),
                m,
            );
        }
    }
    fn box_axes(&mut self, center: Vec3, size: Vec3, axes: Mat3, m: Mat) {
        let p = self.frame.point(center);
        let half = size.abs() * (self.frame.scale.abs() * 0.5);
        let (nx, ny, nz) = (axes.x_axis, axes.y_axis, axes.z_axis);
        let (x, y, z) = (nx * half.x, ny * half.y, nz * half.z);
        let (a, b, c, d) = (p - x - y, p + x - y, p + x + y, p - x + y);
        let out = self.output(m);
        out.reserve(36);
        face::<true>(out, a + z, b + z, c + z, d + z, nz, m);
        face::<true>(out, b - z, a - z, d - z, c - z, -nz, m);
        face::<true>(out, b + z, b - z, c - z, c + z, nx, m);
        face::<true>(out, a - z, a + z, d + z, d - z, -nx, m);
        face::<true>(out, d + z, c + z, c - z, d - z, ny, m);
        face::<true>(out, a - z, b - z, b + z, a + z, -ny, m);
    }

    pub fn tube(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: usize, m: Mat) {
        let axis = b - a;
        let len = axis.length();
        if len <= 0. {
            return;
        }
        let f = self.frame;
        let axes = f.axes * basis(axis / len);
        let y = axes.y_axis;
        let (a, b) = (f.point(a), f.point(b));
        let sides = sides.max(3);
        let out = self.output(m);
        out.reserve(12 * sides);
        let slope = y * (ra - rb);
        let edge = |radial: Vec3, u: f32| {
            let n = (radial * len + slope).normalize_or_zero();
            let pa = a + radial * (ra * f.scale);
            let pb = b + radial * (rb * f.scale);
            let round = if m.kind == 2. || m.kind >= 5. {
                0.18
            } else {
                0.
            };
            (
                m.at(pa, n - y * round).uv(u, 0.),
                m.at(pb, n + y * round).uv(u, 1.),
                m.at(pa, -y + n * round).uv(u, 0.),
                m.at(pb, y + n * round).uv(u, 1.),
            )
        };
        let mut prev = edge(axes.x_axis, 0.);
        for i in 1..=sides {
            let next = if i == sides {
                edge(axes.x_axis, 1.)
            } else {
                let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
                edge(axes.x_axis * c + axes.z_axis * s, i as f32 / sides as f32)
            };
            if rb != 0. {
                out.extend_from_slice(&[prev.0, prev.1, next.1, m.at(b, y), next.3, prev.3]);
            }
            if ra != 0. {
                out.extend_from_slice(&[prev.0, next.1, next.0, m.at(a, -y), prev.2, next.2]);
            }
            prev = next;
        }
    }

    pub fn ball(&mut self, center: Vec3, radii: Vec3, segments: usize, rings: usize, m: Mat) {
        self.oval(center, radii, Quat::IDENTITY, segments, rings, m);
    }

    pub fn oval(
        &mut self,
        center: Vec3,
        radii: Vec3,
        rotation: Quat,
        segments: usize,
        rings: usize,
        m: Mat,
    ) {
        let f = self.frame;
        let p = f.point(center);
        let axes = f.axes * Mat3::from_quat(rotation);
        let r = radii.abs() * f.scale.abs();
        let inv = r.max(Vec3::splat(1e-10)).recip();
        let (segments, rings) = (segments.max(3), rings.max(2));
        let out = target(&mut self.vertices, &mut self.trans, m);
        out.reserve(6 * segments * (rings - 1));
        let south = m.at(p - axes.y_axis * r.y, -axes.y_axis).uv(0.5, 0.);
        let north = m.at(p + axes.y_axis * r.y, axes.y_axis).uv(0.5, 1.);

        // Reuse the preceding latitude and the longitude sin/cos pairs for all bands.
        let ring = &mut self.ring;
        ring.clear();
        ring.reserve(segments);
        for i in 0..segments {
            let (s, c) = (TAU * i as f32 / segments as f32).sin_cos();
            ring.push((c, s, south));
        }
        for j in 1..=rings {
            let (w, h) = (PI * j as f32 / rings as f32).sin_cos();
            let sample = |x: f32, z: f32| {
                if j == rings {
                    return north;
                }
                let unit = v(x * w, -h, z * w);
                m.at(
                    p + axes * (unit * r),
                    axes * (unit * inv).normalize_or_zero(),
                )
                .uv(0.5 + unit.x * 0.4 + unit.z * 0.16, 0.5 + unit.y * 0.5)
            };
            let (x, z, mut lo) = ring[segments - 1];
            let mut hi = sample(x, z);
            for (x, z, prev) in ring.iter_mut() {
                let new = sample(*x, *z);
                if j < rings {
                    out.extend_from_slice(&[lo, hi, new]);
                }
                if j > 1 {
                    out.extend_from_slice(&[lo, new, *prev]);
                }
                lo = *prev;
                hi = new;
                *prev = new;
            }
        }
    }

    pub fn light(&mut self, pos: Vec3, color: u32, power: f32, radius: f32) {
        let [r, g, b, _] = rgba(color, 1.);
        self.lights.push((
            self.frame
                .point(pos)
                .extend(radius * self.frame.scale.abs())
                .to_array(),
            [r as f32 / 255., g as f32 / 255., b as f32 / 255., power],
        ));
    }

    // Positions and half-axes are world space. UVs run from top left to bottom right.
    fn sprite(&mut self, p: Vec3, x: Vec3, y: Vec3, uv: [f32; 4], m: Mat) {
        let n = x.cross(y).normalize_or_zero();
        let corner = |p, u, t| {
            let mut vertex = m.at(p, n);
            vertex.data[2] = u;
            vertex.data[3] = t;
            vertex
        };
        let [u0, v0, u1, v1] = uv;
        let a = corner(p - x - y, u0, v1);
        let b = corner(p + x - y, u1, v1);
        let c = corner(p + x + y, u1, v0);
        let d = corner(p - x + y, u0, v0);
        self.output(m).extend_from_slice(&[a, b, c, a, c, d]);
    }

    pub fn glow(&mut self, p: Vec3, r: f32, c: u32, power: f32) {
        let radius = r * self.frame.scale.abs();
        self.sprite(
            self.frame.point(p),
            self.right * radius,
            self.up * radius,
            [-1., -1., 1., 1.],
            Mat {
                kind: 4.,
                ..Mat::lit(c, power)
            },
        );
    }

    pub fn text(&mut self, center: Vec3, right: Vec3, up: Vec3, text: &str, height: f32, m: Mat) {
        let width = |ch: char| if ch.is_ascii() { 0.57 } else { 1. };
        let f = self.frame;
        let x = f.axes * right * (height * f.scale);
        let y = f.axes * up * (height * f.scale * 0.5);
        let mut p = f.point(center) - x * (text.chars().map(width).sum::<f32>() * 0.5);
        let m = Mat { kind: 3., ..m };
        for ch in text.chars() {
            let advance = x * width(ch);
            if !ch.is_whitespace() {
                let (u, v) = crate::font::glyph(ch, 0);
                self.sprite(
                    p + advance * 0.5,
                    advance * 0.5,
                    y,
                    [u / 32., v / 16., (u + 1.) / 32., (v + 1.) / 16.],
                    m,
                );
            }
            p += advance;
        }
    }
}

#[cfg(test)]
mod material_tests {
    use super::*;

    #[test]
    fn only_box_faces_use_the_bevel_coordinate_range() {
        let mut mesh = Mesh::default();
        mesh.cuboid(Vec3::ZERO, Vec3::ONE, Mat::metal(0x123456));
        assert_eq!(mesh.vertices.len(), 36);
        for face in mesh.vertices.as_chunks::<6>().0 {
            assert!(
                face.iter()
                    .all(|v| v.data[1] == 6. && (2. ..=3.).contains(&v.data[2]))
            );
            assert_eq!(face[0].data[2..], [2., 0.]);
            assert_eq!(face[2].data[2..], [3., 1.]);
        }
        mesh.vertices.clear();
        mesh.tube(Vec3::ZERO, Vec3::Y, 0.1, 0.07, 8, Mat::cloth(0xffffff));
        mesh.ball(Vec3::ZERO, Vec3::ONE, 10, 6, Mat::flesh(0xffffff));
        for v in &mesh.vertices {
            assert!((0. ..=1.).contains(&v.data[2]));
            assert!((0. ..=1.).contains(&v.data[3]));
            assert!(Vec3::from_array(v.normal).length() > 0.5);
        }
    }
}
