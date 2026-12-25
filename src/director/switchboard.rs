//! The same call moves from the station clock to a rotary dial and back.
//! Positions relative to the visitor, photographed from the platform (+Z).
use super::*;

pub(super) fn casting(i: usize) -> Option<(u8, u8)> {
    Some(match i {
        47 | 48 | 59 | 60 => (54, 5),
        49 | 50 => (55, 0),
        51 => (47, 0),
        52 => (48, 1),
        53 => (49, 2),
        54 => (50, 4),
        55 => (51, 3),
        56 => (52, 1),
        57 => (53, 3),
        58 => (56, 4),
        _ => return None,
    })
}
pub(super) fn perform(g: &mut Game, i: usize, u: f32) {
    let e = &mut g.enemies[0];
    let turn = smooth(u);
    e.yaw = PI
        + match i {
            49 | 50 => 0.04 - 0.12 * turn,
            51 => -0.28 + 0.32 * turn,
            52 => 0.15 - 0.27 * turn,
            55 => 0.56 * (1. - smooth(u * 1.49)),
            58 => -0.52 * (1. - turn),
            59 => 0.4 * (1. - turn),
            _ => 0.,
        };
    e.attack = match i {
        47 => 0.32 * turn,
        48 => 0.32 + 0.26 * turn,
        49 => 0.31 * turn,
        50 => 0.31 + 0.115 * turn,
        51 => 0.55 * turn,
        52 => 0.61 * turn,
        53 => 0.23 + 0.49 * u,
        54 => 0.69 * turn,
        55 => 0.62 * turn,
        56 => 0.62 * turn,
        57 => 0.39 + 0.40 * u,
        58 => 0.18 + 0.54 * u,
        59 => 0.18 + 0.42 * turn,
        _ => 0.61 + 0.13 * smooth((u - 0.05) * 2.1),
    };
    e.target = e.pos + v(0., 1.66, 2.65);
    if matches!(i, 52 | 53 | 56) {
        let old = e.pos;
        e.pos.z += game::DT * (0.65 + 2.94 * turn);
        crate::gait::Locomotion::advance(e, old, game::DT);
        e.gait.motion.attack = None;
    }
}
pub(super) fn lens(g: &Game, i: usize, u: f32, aspect: f32) -> Shot {
    let base = g.enemies[0].pos;
    let face = g.enemies[0].head_center() - base;
    let q = 0.42 * u + 0.58 * smooth(u);
    let (eye, at, fov, bank) = match i {
        47 => (
            v(-0.21 + 0.22 * q, 1.73 + 0.015 * q, 1.37 - 0.22 * q),
            v(0., 1.745, 0.26),
            23.,
            0.048 - 0.084 * q,
        ),
        48 => (
            v(0.11 - 0.23 * q, 1.61, 6.63 - 0.96 * q),
            v(0., 1.32 + 0.09 * q, 0.12),
            26.,
            -0.008,
        ),
        49 => (
            v(1.21 - 1.04 * q, 1.06 + 0.19 * q, 6.26 - 1.02 * q),
            v(0.04, 1.24 + 0.03 * q, 0.25),
            27.,
            0.025,
        ),
        50 => {
            let p = smooth((u - 0.04) * 1.59);
            (
                v(0.67 - 0.34 * p, 1.67, 2.72 - 1.32 * p),
                face + v(0.03, 0., 0.14),
                25. - 6. * p,
                0.052 - 0.18 * p,
            )
        }
        51 => (
            v(-0.74 + q * 0.9, 1.21 + q * 0.63, 4.91 - 1.39 * q),
            v(0., 1.57 + 0.36 * q, 0.57),
            30.,
            0.01 + 0.035 * q,
        ),
        52 => (
            v(-0.96 + 0.86 * q, 0.29 + 0.15 * q, 4.92 - 2.04 * q),
            v(0., 0.82 + 0.05 * q, 0.46),
            31.,
            0.04 - 0.11 * q,
        ),
        53 => (
            v(0.63 - 0.76 * q, 0.19 + 0.17 * q, 3.68 - 1.39 * q),
            v(0., 0.59, 0.93),
            34.,
            -0.087 + 0.08 * q,
        ),
        54 => (
            v(-0.65 + 0.67 * q, 1.74 - 0.2 * q, 2.73 - 1.08 * q),
            face + v(0., 0., 0.23),
            31. - 10. * q,
            0.054,
        ),
        55 => (
            v(0.71 - 0.82 * q, 1.61, 3.81 - q * 1.34),
            face + v(0., -0.09 + 0.11 * q, 0.13),
            26.,
            0.024 - 0.053 * q,
        ),
        56 => (
            v(-0.87 + 1.02 * q, 0.38 + 0.39 * q, 3.94 - 1.69 * q),
            face + v(0., -0.05, 0.17),
            33.,
            -0.07,
        ),
        57 => (
            v(-0.85 + 0.6 * q, 0.67 + 0.75 * q, 4.32 - 1.44 * q),
            face + v(0., 0.03, 0.06),
            32.,
            0.04,
        ),
        58 => (
            v(0.46 - q * 0.78, 1.19 - 0.53 * q, 4.9 - 1.74 * q),
            v(0., 1.22 - 0.16 * q, 0.48),
            33.,
            0.023,
        ),
        59 => (
            v(-0.61 + q * 0.85, 1.42 + q * 0.35, 3.79 - 1.66 * q),
            v(-0.05, 1.72 + q * 0.32, 0.22),
            29.,
            -0.065 + 0.044 * q,
        ),
        _ => {
            let snap = smooth((u - 0.17) * 2.81);
            (
                v(0.11 - 0.12 * snap, 2.12, 2.28 - 1.31 * snap),
                face + v(0., 0.02, 0.155),
                24. - 3. * snap,
                0.13 - 0.29 * snap,
            )
        }
    };
    let focus = eye.distance(at);
    Shot {
        cam: CameraData::look_at(
            base + eye,
            base + at,
            v(bank, 1., 0.).normalize(),
            f32::to_radians(fov),
            aspect,
            0.045,
        ),
        hud: false,
        black: 0.,
        focus,
    }
}
