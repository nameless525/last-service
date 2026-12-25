//! Floor-hugging ray. A taut membrane runs from the elbows into the spine.
//! The fingers plant independently, then trail behind during a rush.
use super::pall::{Face, Visage, limb, surface};
use super::*;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const HIDE: Mat = Mat::flesh(0xbd9182);
const TENDON: Mat = Mat::flesh(0xe5b8a4);
const LOCK: Mat = Mat::cloth(0x120e1a);

struct Ray {
    face: Face,
    stroke: f32,
    hands: [Vec3; 2],
    skid: f32,
    gait: f32,
    recoil: f32,
}

impl Ray {
    fn elbow(&self, s: f32) -> Vec3 {
        let d = &self.face;
        let load = self.hands[usize::from(s > 0.)];
        v(
            s * (0.968 + 0.105 * d.open - 0.053 * d.wind),
            0.599 + 0.51 * load.y + 0.114 * d.wind - 0.233 * d.open + 0.066 * s - 0.092 * self.skid,
            -0.18 - 0.162 * d.wind + 0.21 * d.open,
        ) + 0.42 * load.with_y(0.)
    }
    fn arm(&self, m: &mut Mesh, s: f32) {
        let d = &self.face;
        let step = self.hands[usize::from(s > 0.)];
        let elbow = self.elbow(s);
        let wrist = v(
            s * (1.011 + 0.052 * d.open),
            0.121 + 0.11 * d.open,
            -0.724 - 0.106 * d.wind + 0.706 * d.open - 0.088 * self.skid,
        ) + step;
        let palm = wrist + v(s * 0.021, -0.048, -0.111);
        let mid = elbow.lerp(wrist, 0.322);
        let n = if d.far { 6 } else { 12 };
        let shoulder = v(s * 0.484, 0.282, 0.116);
        limb(
            m,
            &[
                (shoulder, 0.109),
                (elbow.lerp(shoulder, 0.22), 0.072),
                (elbow, 0.071),
                (elbow.lerp(mid, 0.344), 0.074),
                (mid, 0.082),
                (mid.lerp(wrist, 0.69), 0.056),
                (wrist, 0.064),
                (palm, 0.072),
            ],
            n,
            HIDE,
        );
        m.ball(elbow, v(0.078, 0.079, 0.087), n, 6, HIDE);
        m.oval(palm, v(0.129, 0.062, 0.137), rx(-0.12), n, 6, HIDE);
        if !d.far {
            for i in -1..=1 {
                let off = X * (0.032 * i as f32);
                sweep(
                    m,
                    &[
                        (elbow + off - Z * 0.049, 0.012),
                        (mid + off - Z * 0.07, 0.018),
                        (wrist + off + Y * 0.051, 0.009),
                        (palm + off + Y * 0.057, 0.),
                    ],
                    if i == 0 { TENDON } else { Mat::flesh(0x966561) },
                );
            }
        }
        for i in 0..5 {
            let f = i as f32 - 2.;
            let thumb = i == 0;
            let len = if thumb {
                0.099
            } else {
                0.237 - 0.027 * f.abs()
            };
            let root = palm + v(s * f * 0.051, 0., if thumb { 0.004 } else { -0.067 });
            // Peel from the thumb out, then hook the nails back under the
            // moving wrist. The knuckles stay high until the palm lands.
            let peel = step.y * (0.48 + f * 0.12) + 0.063 * d.open;
            let tip = root
                + v(
                    s * f * (0.064 + 0.019 * d.wind),
                    -0.053 - peel + 0.031 * d.wind * (1. + (f * 1.27 + d.t * 9.).cos()),
                    -len + peel * 0.49,
                );
            let knuckle = root.lerp(tip, 0.453) + Y * (0.014 + 0.041 * d.wind + 0.39 * peel);
            let nail = tip.lerp(knuckle, 0.281) + Y * 0.011;
            if d.far {
                taper(m, root, tip, 0.034, 0.016, HIDE);
                continue;
            }
            limb(
                m,
                &[
                    (root, 0.037),
                    (knuckle, 0.029),
                    (nail, 0.024),
                    (tip, 0.017),
                    (tip - Z * 0.019, 0.002),
                ],
                6,
                HIDE,
            );
            m.ball(knuckle, v(0.032, 0.03, 0.034), n, 4, HIDE);
            let a = nail + Y * 0.019;
            let b = tip + Y * 0.017 - Z * 0.017;
            taper(m, a, b, 0.017, 0.01, Mat::skin(0xe5c6af));
            taper(m, palm + Y * 0.055, root + Y * 0.029, 0.012, 0.007, TENDON);
            if d.near {
                let p = knuckle + Y * 0.029;
                taper(
                    m,
                    p - X * 0.017,
                    p + X * 0.017,
                    0.004,
                    0.003,
                    Mat::flesh(0x6a3b43),
                );
            }
        }
    }

    // Longitudinal profile of the tapering body. The wingtip follows the
    // crook of the arm, with the trailing edge flexing under load.
    fn membrane(&self, x: f32, u: f32) -> Vec3 {
        let d = &self.face;
        let s = x.signum();
        let r = x.abs();
        let q = 1. - u;
        let e = self.elbow(s);
        let wave = (d.t * 5.1 - u * 9.).sin() * d.life;
        let join = ease(u * 4.3);
        // Both edges terminate on opposite sides of the tail root.
        // A shared center point would cancel the crosswise tangent.
        let edge =
            e.lerp(v(s * 0.018, 0.051, 1.032), u) * join + v(0.722 * s, 0.247, -0.52) * (1. - join);
        let spine = v(
            0.047 * u * wave + 0.065 * u * (self.stroke * 2. - u * 4.).sin() * self.gait,
            0.062
                + q * q * (0.597 - 0.088 * d.wind + 0.064 * self.recoil)
                + (0.021 + d.open * 0.119) * wave * u * q,
            -0.637 + 1.69 * u,
        );
        let mut p = spine.lerp(edge, r);
        p.y -= 0.162 * r * (1. - r) * q;
        p.y += 0.023 * r * (u * 37. + x * 7.).sin() * q;
        p.x += s * r * 0.157 * (u * std::f32::consts::PI).sin() * q;
        p
    }
    fn body(&self, m: &mut Mesh) {
        let d = &self.face;
        let n = if d.near {
            26
        } else if d.far {
            9
        } else {
            18
        };
        surface(m, n * 2, n, HIDE, |u, w| {
            let x = u * 2. - 1.;
            let p = self.membrane(x, w);
            (
                p,
                0.91 - 0.18 * x.abs() + 0.071 * (w * 43. + x.abs() * 7.).sin(),
            )
        });
        for s in [-1., 1.] {
            surface(m, n / 2, n, Mat::flesh(0x715064), |u, w| {
                let edge = self.membrane(u * s, w);
                let p = v(edge.x, 0.051 + (edge.y - 0.051) * u.powi(6), edge.z);
                (p, 0.71 + 0.15 * u)
            });
            self.arm(m, s);
        }
        let tail = self.membrane(0., 0.976);
        let end = tail + v(0.115 * (d.t * 3.9).sin() * d.life, 0.014, 0.235);
        sweep(
            m,
            &[(self.membrane(0., 0.811), 0.056), (tail, 0.033), (end, 0.)],
            HIDE,
        );
        if d.far {
            return;
        }
        for i in 0..14 {
            let u = 0.142 + i as f32 * 0.059;
            let a = self.membrane(0., u);
            let b = self.membrane(0., u + 0.054);
            let r = 0.063 * (1. - 0.76 * u);
            sweep(
                m,
                &[
                    (a, 0.86 * r),
                    (a.lerp(b, 0.58) + Y * 0.011, r),
                    (b, 0.64 * r),
                ],
                TENDON,
            );
            for s in [-1., 1.] {
                let k = a + Y * r * 0.58;
                let joint = self.membrane(s * 0.164, u + 0.032);
                let tip = self.membrane(s * 0.497, u + 0.062);
                sweep(
                    m,
                    &[(k, 0.54 * r), (joint, 0.32 * r), (tip, 0.)],
                    if i % 2 == 0 { TENDON } else { HIDE },
                );
            }
        }
    }
    fn hair(&self, m: &mut Mesh, s: f32) {
        let d = &self.face;
        let n = if d.near {
            86
        } else if d.far {
            9
        } else {
            33
        };
        let count = if d.near {
            12
        } else if d.far {
            4
        } else {
            8
        };
        for i in 0..n {
            let f = i as f32 * 2.396 + s;
            let part = i as f32 / n as f32;
            let lock = if i % 6 == 1 {
                Mat::cloth(0x2f2430)
            } else {
                LOCK
            };
            let mut p = Vec3::ZERO;
            let mut w = Vec3::ZERO;
            for j in 0..=count {
                let u = j as f32 / count as f32;
                let jitter = 0.021 * (u * 16. + f).sin() + 0.026 * (u * 8. + f * 4.).sin();
                let motion = (d.t * 4.1 - u * 7. + f * 0.37).sin() * d.life;
                let x = -0.061 + 0.977 * (1. - (1. - u).powi(3));
                let front = v(
                    s * (x * 0.935 + jitter),
                    0.662 - 0.598 * u.powf(1.4) + jitter + 0.057 * d.open * u,
                    -0.706 - 0.28 * (u * 4.07).sin() + 0.069 * f.sin() + u * 0.245,
                );
                let back = self.membrane(s * x, part * 0.742 + 0.281 * u)
                    + v(
                        s * (0.254 * u + jitter),
                        0.019 + jitter - 0.292 * u * u,
                        0.113 * u,
                    );
                let blend = ease((part - 0.18) * 3.67);
                let q = front.lerp(back, blend)
                    + v(
                        s * 0.043 * u * motion,
                        0.,
                        u * u * (0.301 * f.cos() + 0.431 * d.open),
                    );
                let wide = if i % 5 == 0 { 0.022 } else { 0.004 };
                let b = v(0.95 * u, 0.28 + 0.66 * (1. - u), 0.36) * wide * (1. - u * 0.94);
                if j > 0 {
                    m.quad(p - w, p + w, q + b, q - b, lock)
                }
                p = q;
                w = b;
            }
        }
    }
}

pub(super) fn draw(m: &mut Mesh, p: &Pose) {
    let (attack, tension) = super::brood::action(p);
    let start = m.vertices.len();
    let dead = ease(p.dead);
    let life = 1. - dead;
    let t = p.time + (p.id % 19) as f32 * 1.312;
    let wind = ease(attack / 0.482) * (1. - ease((attack - 0.632) / 0.081)) * tension;
    let open = ease((attack - 0.632) / 0.081) * (1. - ease((attack - 0.878) / 0.122)) * tension;
    let skid = ease((attack - 0.895) / 0.054) * (1. - ease((attack - 0.949) / 0.051)) * tension;
    let gait = p.speed.min(1.) * (tension - wind - open).max(0.);
    let rig = Ray {
        face: Face {
            kind: Visage::Ray,
            t,
            life,
            near: p.distance < 10. && dead < 0.93,
            far: p.distance > 23. || dead > 0.95,
            wind,
            open,
        },
        stroke: p.stride,
        gait,
        skid,
        hands: [-1., 1.].map(|s| super::brood::scuttle(p, 2, s * 0.25, 0.54, 0.132) * gait),
        recoil: p.hurt * life,
    };
    m.push(p.pos, ry(-p.yaw), 1.);
    rig.body(m);
    let neck = v(
        0.,
        0.351 - 0.049 * skid - 0.058 * wind + 0.029 * open + 0.012 * (t * 4.).sin() * life,
        -0.663 + 0.049 * wind - 0.081 * open + 0.06 * rig.recoil,
    );
    m.push(
        neck,
        rx(0.129 - 0.092 * wind + 0.128 * open + 0.114 * rig.recoil)
            * rz(0.041 * rig.gait * (p.stride * 2.).sin() + 0.057 * skid),
        1.,
    );
    rig.face.draw(m);
    if rig.face.near {
        // Loose hairs cling to the brow while long locks trail the body.
        for s in [-1., 1.] {
            for i in 0..31 {
                let f = i as f32 * 2.4 + s * 0.6;
                let a = v(s * (0.111 + 0.145 * f.cos()), 0.268, -0.074);
                let b = v(
                    s * (0.134 + 0.257 * f.cos()),
                    0.319 + 0.031 * f.sin(),
                    -0.288,
                );
                let tip = v(
                    s * (0.353 + 0.273 * f.cos()),
                    0.156 + 0.081 * f.sin(),
                    -0.359 - 0.038 * f.sin() + 0.132 * open - 0.054 * skid,
                );
                let mut prev = a;
                for j in 1..=11 {
                    let u = j as f32 / 11.;
                    let point = a.lerp(b, u).lerp(b.lerp(tip, u), u)
                        + v(0.011 * (f + u * 9.).cos(), 0.018 * (f + u * 11.).sin(), 0.);
                    let w = X * (0.0033 + 0.0031 * f.cos());
                    m.quad(
                        prev - w,
                        prev + w,
                        point + w,
                        point - w,
                        if i % 6 == 0 {
                            Mat::cloth(0x422d31)
                        } else {
                            LOCK
                        },
                    );
                    prev = point;
                }
            }
        }
    }
    m.pop();
    for s in [-1., 1.] {
        rig.hair(m, s)
    }
    m.pop();
    // Let the leading edge hit the floor before the trailing membrane.
    let (sin, cos) = p.yaw.sin_cos();
    for pt in &mut m.vertices[start..] {
        let mut h = (pt.pos[1] - p.pos.y).max(0.);
        if dead > 0. {
            let delay = ease((pt.pos[2] - p.pos.z) * cos - (pt.pos[0] - p.pos.x) * sin) * 0.32;
            h *= 1. - ease((p.dead - delay) / (1. - delay)) * 0.855;
        }
        pt.pos[1] = p.pos.y + 0.004 + h;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skim_braces_then_sweeps_hands_back_for_rush() {
        let mut mesh = Mesh::default();
        for (distance, budget) in [(4., 73_000), (14., 39_000), (27., 10_000)] {
            let mut extension = [0.; 5];
            for (i, attack) in [0., 0.60, 0.76, 0.95, 1.].into_iter().enumerate() {
                mesh.clear(Vec3::ZERO, X, Y);
                draw(
                    &mut mesh,
                    &Pose {
                        kind: 44,
                        attack,
                        distance,
                        time: 0.36,
                        speed: 1.,
                        stride: attack * TAU,
                        dead: if i == 4 { 1. } else { 0. },
                        ..Pose::default()
                    },
                );
                assert!((1..budget).contains(&mesh.vertices.len()));
                for tri in mesh.vertices.as_chunks::<3>().0 {
                    let [a, b, c] = [0, 1, 2].map(|k| Vec3::from_array(tri[k].pos));
                    assert!(
                        (b - a).cross(c - a).length_squared() > 0.,
                        "collapsed triangle at {a:?} {b:?} {c:?}"
                    );
                }
                let mut low = f32::INFINITY;
                let mut high = 0f32;
                let mut paw = f32::INFINITY;
                let mut eye = Vec3::ZERO;
                let mut count = 0;
                for pt in &mesh.vertices {
                    let p = Vec3::from_array(pt.pos);
                    assert!(p.is_finite() && Vec3::from_array(pt.normal).is_normalized());
                    low = low.min(p.y);
                    high = high.max(p.y);
                    if p.x.abs() > 0.885 {
                        paw = paw.min(p.z);
                    }
                    if pt.rgba == [255, 236, 163, 255] {
                        eye += p;
                        count += 1;
                    }
                }
                assert!(paw.is_finite() && (0.0..0.036).contains(&low));
                extension[i] = paw;
                if i < 4 {
                    assert!(count > 0);
                    eye /= count as f32;
                    assert!(eye.x.abs() < 0.091 && (eye.y - 0.34).abs() < 0.235 && eye.z < -0.8);
                    assert!(high < 0.95);
                } else {
                    assert!(high < 0.151 && count == 0);
                }
            }
            assert!(extension[2] > extension[1] + 0.38);
        }
    }
}
