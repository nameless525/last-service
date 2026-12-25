use crate::geo::{Vertex, rgba};
#[derive(Default)]
pub struct Ui {
    pub vertices: Vec<Vertex>,
}
#[allow(clippy::too_many_arguments)]
impl Ui {
    fn vertex(x: f32, y: f32, c: u32, a: f32, u: f32, v: f32) -> Vertex {
        Vertex {
            pos: [x / 960. - 1., 1. - y / 540., 0.],
            normal: [0.; 3],
            rgba: rgba(c, a),
            data: [0., 0., u, v],
        }
    }
    pub fn tri(&mut self, x: f32, y: f32, u: f32, v: f32, s: f32, t: f32, c: u32, a: f32) {
        self.vertices.extend_from_slice(
            &[(x, y), (u, v), (s, t)].map(|(x, y)| Self::vertex(x, y, c, a, -1., 0.)),
        );
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) {
        self.tri(x, y, x + w, y, x + w, y + h, c, a);
        self.tri(x + w, y + h, x, y + h, x, y, c, a)
    }
    pub fn line(&mut self, x: f32, y: f32, u: f32, v: f32, w: f32, c: u32, a: f32) {
        let r = w * 0.5 / (x - u).hypot(y - v).max(0.001);
        let (i, j) = ((y - v) * r, (u - x) * r);
        self.tri(x + i, y + j, x - i, y - j, u - i, v - j, c, a);
        self.tri(u - i, v - j, u + i, v + j, x + i, y + j, c, a)
    }
    pub fn text(
        &mut self,
        x: f32,
        y: f32,
        h: f32,
        label: &str,
        style: usize,
        c: u32,
        a: f32,
        align: f32,
    ) {
        self.spaced(x, y, h, label, style, c, a, align, 0.)
    }
    pub fn spaced(
        &mut self,
        x: f32,
        y: f32,
        h: f32,
        label: &str,
        style: usize,
        c: u32,
        a: f32,
        align: f32,
        spacing: f32,
    ) {
        let proportional = style == 1 && label.is_ascii();
        let h = if proportional { h * 1.28 } else { h };
        let y = if proportional { y + 0.073 * h } else { y };
        let width = |ch: char| {
            if proportional {
                let i = (ch as usize).saturating_sub(32).min(94);
                let advance = include_bytes!("../assets/fonts/advance.bin")[i];
                return h * (advance as f32 + 2.0) / 112.;
            }
            if ch.is_ascii() {
                h * [0.49, 0.61, 0.67][style]
            } else {
                h
            }
        };
        let mut px =
            x - align * (label.chars().map(|ch| width(ch) + spacing).sum::<f32>() - spacing);
        for ch in label.chars() {
            let w = width(ch);
            if ch != ' ' {
                let (u, v) = crate::font::glyph(ch, style);
                let [p, q, r, s] = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)].map(|(i, j)| {
                    Self::vertex(
                        px + w * 0.5 + (i - 0.5) * if proportional { h } else { w },
                        y + (j - 0.5) * h,
                        c,
                        a,
                        (u + i) / 32.,
                        (v + j) / 16.,
                    )
                });
                self.vertices.extend_from_slice(&[p, q, r, r, s, p]);
            }
            px += w + spacing;
        }
    }
}
