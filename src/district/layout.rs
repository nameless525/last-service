//! District-specific street plans. All dimensions are in world metres. Every
//! footprint passes through District::add so drawings, collision and the route
//! field see exactly the same gaps, including at the edge of the plaza.
use super::*;
use std::f32::consts::TAU;

const SIDES: [f32; 2] = [-1., 1.];
const TOWER: u32 = 4;

fn flip(r: &mut Pcg32) -> f32 {
    SIDES[r.below(2) as usize]
}

impl District {
    // Keep even the narrow ends of each facade wide enough for both grips,
    // projecting signs and the utility housing on the roof.
    fn building(&mut self, r: &mut Pcg32, x: f32, z: f32, w: f32, d: f32, level: u32) {
        if w < 9.6 || d < 9.6 {
            return;
        }
        let (kind, h) = if level == TOWER {
            (4, span(r, 18., 34.))
        } else {
            (0, 4.3 + level as f32 * 2.75)
        };
        self.add(r, kind, v(x, h, z), w, d);
    }

    pub(super) fn lay_out(&mut self, r: &mut Pcg32) {
        match self.id {
            0 => self.station(r),
            1 => self.docks(r),
            2 => self.shrine(r),
            3 => self.hospital(r),
            4 => self.works(r),
            _ => self.midway(r),
        }
    }

    // Split city blocks along their longer side. First cuts make boulevards,
    // later cuts make short back alleys ending at T junctions.
    fn shops(&mut self, r: &mut Pcg32, x: f32, z: f32, w: f32, d: f32) {
        let long = w.max(d);
        if long > span(r, 26., 33.) {
            let gap = span(r, 3.3, if long > 58. { 10. } else { 5.6 });
            let space = long - gap;
            let min = (space * 0.34).max(10.);
            let a = span(r, min, space - min);
            let b = space - a;
            if w > d {
                self.shops(r, x - (gap + b) * 0.5, z, a, d);
                self.shops(r, x + (gap + a) * 0.5, z, b, d);
            } else {
                self.shops(r, x, z - (gap + b) * 0.5, w, a);
                self.shops(r, x, z + (gap + a) * 0.5, w, b);
            }
            return;
        }
        let edge = x.abs() + w * 0.5 > 110. || z.abs() + d * 0.5 > 110.;
        let level = if edge && r.below(3) != 0 {
            TOWER
        } else {
            r.below(4)
        };
        if edge || r.below(10) != 0 {
            self.building(r, x, z, w, d, level);
        }
    }

    fn station(&mut self, r: &mut Pcg32) {
        // The viaduct crosses the full width of town. Leave the long sides
        // of its underpass open, with shopping entrances facing the piers.
        let crossing = span(r, -54., 54.);
        self.shops(r, (crossing - 121.) * 0.5, -76., crossing + 111., 80.);
        self.shops(r, (crossing + 121.) * 0.5, -76., 111. - crossing, 80.);
        for s in SIDES {
            self.shops(r, 69. * s, 4., 94., 38.);
        }
        let avenue = span(r, -65., 65.);
        self.shops(r, (avenue - 120.) * 0.5, 72., avenue + 112., 88.);
        self.shops(r, (avenue + 120.) * 0.5, 72., 112. - avenue, 88.);
    }

    fn docks(&mut self, r: &mut Pcg32) {
        // Two opposing wharves. Stacks step down from the long sheds into
        // a broad east-west apron. Vary both the pier count and their reach.
        let n = 8 + r.below(3);
        let pitch = 232. / n as f32;
        for s in SIDES {
            for i in 0..n {
                let x = (i as f32 + 0.5) * pitch - 116. + span(r, -1.8, 1.8);
                let w = pitch - span(r, 9., 13.);
                let back = span(r, 84., 101.);
                let tip = span(r, if x.abs() < 31. { 35. } else { 13. }, 52.);
                let level = if r.below(4) == 0 {
                    TOWER
                } else {
                    1 + r.below(2)
                };
                self.building(r, x, s * (116. + back) * 0.5, w, 116. - back, level);
                let front = (tip + 21.).min(back - 19.);
                let level = r.below(3);
                self.building(
                    r,
                    x,
                    s * (back - 4. + front) * 0.5,
                    w,
                    back - 4. - front,
                    level,
                );
                for a in SIDES {
                    for k in 0..2 {
                        if r.below(6) == 0 {
                            continue;
                        }
                        let h = if r.below(2) == 0 { 2.1 } else { 3.7 };
                        self.add(
                            r,
                            3,
                            v(x + a * 3.1, h, s * (front - 6. - k as f32 * 10.)),
                            3.8,
                            7.1,
                        );
                    }
                }
            }
        }
    }

    fn shrine(&mut self, r: &mut Pcg32) {
        // Three ascending precincts. Break each terrace at a different
        // processional gate; corner pavilions split off diagonal shortcuts.
        let radii = [span(r, 35., 39.), span(r, 64., 72.), span(r, 99., 106.)];
        for (tier, radius) in radii.into_iter().enumerate() {
            for s in SIDES {
                for t in SIDES {
                    let size = span(r, 13., 18.);
                    let level = if tier == 2 { TOWER } else { tier as u32 + 1 };
                    self.building(r, s * radius, t * radius, size, size, level);
                }
                for sideways in [false, true] {
                    let depth = span(r, 10., 14.);
                    let gate = span(r, -0.34, 0.34) * radius;
                    let half = span(r, 4., 9.);
                    for t in SIDES {
                        let start = t * gate + half;
                        let extent = radius - 13. - start;
                        let count = (extent / 31.).ceil().max(1.) as i32;
                        let step = (extent + 3.5) / count as f32;
                        for j in 0..count {
                            let p = t * (start + j as f32 * step + (step - 3.5) * 0.5);
                            let q = radius * s;
                            let (x, z, w, d) = if sideways {
                                (q, p, depth, step - 3.5)
                            } else {
                                (p, q, step - 3.5, depth)
                            };
                            self.building(r, x, z, w, d, tier as u32);
                        }
                    }
                }
            }
        }
    }

    fn hospital(&mut self, r: &mut Pcg32) {
        // Eight courtyards share ambulance lanes. Rotate each U around its
        // own yard so the entrance can open to a lane or into another ward.
        let size = span(r, 62., 69.);
        let pitch = 115. - size * 0.5;
        for i in -1..=1 {
            for j in -1..=1 {
                if i == 0 && j == 0 {
                    continue;
                }
                let x = i as f32 * pitch;
                let z = j as f32 * pitch;
                let orientation = r.below(4);
                let wing = span(r, 12., 19.);
                let gap = span(r, 4., 8.);
                let main = span(r, 14., 21.);
                let mut ward = |r: &mut Pcg32, a: f32, b: f32, w: f32, d: f32, level| {
                    let (a, b, w, d) = match orientation {
                        0 => (a, b, w, d),
                        1 => (-b, a, d, w),
                        2 => (-a, -b, w, d),
                        _ => (b, -a, d, w),
                    };
                    self.building(r, x + a, z + b, w, d, level);
                };
                let cut = span(r, 0.33, 0.67) * size;
                ward(r, (cut - size) * 0.5, (main - size) * 0.5, cut, main, 3);
                ward(
                    r,
                    (cut + gap) * 0.5,
                    (main - size) * 0.5,
                    size - cut - gap,
                    main,
                    2,
                );
                for s in SIDES {
                    let recess = span(r, 0., 11.);
                    let level = if i * j != 0 && r.below(2) == 0 {
                        TOWER
                    } else {
                        1 + r.below(3)
                    };
                    ward(
                        r,
                        s * (size - wing) * 0.5,
                        (main + gap - recess) * 0.5,
                        wing,
                        size - main - gap - recess,
                        level,
                    );
                }
                let atrium = size - 2. * (wing + gap);
                if atrium > 11. {
                    ward(r, 0., main * 0.5, atrium.min(18.), 12., 1);
                }
            }
        }
    }

    fn works(&mut self, r: &mut Pcg32) {
        // Alternating breaks through the production lines make a switchback.
        // Short perpendicular stacks protrude on the inside of each turn.
        let phase = flip(r);
        let mut stacks = Vec::new();
        for s in SIDES {
            for row in 0..4 {
                let z = s * (15. + row as f32 * 29. + span(r, -2., 2.));
                let turn = phase * s * if row % 2 == 0 { 1. } else { -1. };
                let gate = span(r, 46., 79.);
                let depth = span(r, 10., 14.);
                for side in SIDES {
                    let mut a = if side < 0. { -116. } else { gate + 10. };
                    let end = if side < 0. { gate - 10. } else { 116. };
                    while end - a >= 10. {
                        let w = if end - a > 45. {
                            span(r, 24., 32.)
                        } else {
                            end - a
                        };
                        let level = r.below(3);
                        self.building(r, turn * (a + w * 0.5), z, w, depth, level);
                        if row < 3 {
                            let x = turn * (a + w * 0.5);
                            let level = if x.abs() > 83. { TOWER } else { 3 };
                            stacks.push((x, z + s * 14.5, level));
                        }
                        a += w + span(r, 3., 5.);
                    }
                }
                for a in SIDES {
                    self.add(r, 1, v(turn * gate + a * 6., 2.65, z), 3., 10.);
                }
            }
        }
        // Main walls take precedence when two lines run close together.
        for (x, z, level) in stacks {
            self.building(r, x, z, 10., 10., level);
        }
    }

    fn midway(&mut self, r: &mut Pcg32) {
        // A carousel of islands. Expand a pair of arcades outwards on each
        // spoke, leaving radial avenues and an uninterrupted inner circuit.
        let spokes = 8 + r.below(3);
        let phase = span(r, 0., TAU / spokes as f32);
        for i in 0..spokes {
            let angle = phase + TAU * i as f32 / spokes as f32;
            let mut booth = |r: &mut Pcg32, radius: f32, offset: f32, size: f32, level| {
                let (sn, cs) = (angle + offset).sin_cos();
                self.building(r, cs * radius, sn * radius, size, size, level);
            };
            let size = span(r, 12., 17.);
            let level = 1 + r.below(2);
            booth(r, 39., 0., size, level);
            for s in SIDES {
                let base = span(r, 66., 71.);
                let size = span(r, 11., 15.);
                let level = r.below(3);
                booth(r, base, s * 0.163, size, level);
                let size = span(r, 15., 20.);
                let level = 1 + r.below(3);
                booth(r, 96., s * 0.177, size, level);
            }
        }
        for s in SIDES {
            for t in SIDES {
                self.building(r, 105. * s, 105. * t, 21., 21., TOWER);
                for a in [61., 83.] {
                    let level = 1 + r.below(3);
                    self.building(r, 107. * s, a * t, 16., 16., level);
                    self.building(r, a * s, 107. * t, 16., 16., level);
                }
            }
        }
    }

    // Stage the ground encounters in the district's characteristic spaces,
    // then put the rooftop objective across the main route from them.
    pub(super) fn route_anchors(&self, r: &mut Pcg32) -> [Vec3; 3] {
        let x = flip(r);
        let z = flip(r);
        let points = match self.id {
            0 => [(span(r, 48., 91.), -21.), (-63., -65.), (21., 78.)],
            1 => [
                (span(r, 53., 86.), 8. * z),
                (-73., 66. * z),
                (-17., -89. * z),
            ],
            2 => [
                (50., 50. * z),
                (-70., 24. * z),
                (span(r, -40., 40.), -85. * z),
            ],
            3 => [(78., 0.), (-71., 79. * z), (0., -75. * z)],
            4 => [
                (span(r, 50., 81.), 30. * z),
                (-56., 62. * z),
                (18., -85. * z),
            ],
            _ => {
                let a = span(r, 0.25, 1.18);
                let point =
                    |radius: f32, angle: f32| (radius * angle.cos(), z * radius * angle.sin());
                [
                    point(55., a),
                    point(78., a + TAU / 3.),
                    point(86., a - TAU / 3.),
                ]
            }
        };
        points.map(|(px, pz)| v(px * x, 0., pz))
    }
}
