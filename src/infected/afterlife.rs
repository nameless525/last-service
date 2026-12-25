//! Local time for secondary motion. Gait stops on the killing frame, but
//! hanging tissue and fabric should continue to swing briefly under gravity.
use super::*;

/// Integrate a smooth deceleration to rest over the first 80% of the fall.
/// The horde advances the collapse by 0.95 units per second.
pub(super) fn time(p: &Pose) -> f32 {
    let u = (p.dead / 0.8).clamp(0., 1.);
    let coast = 0.8 * u * (1. - u * u * (1. - 0.5 * u));
    p.time - (p.dead - coast) / 0.95
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secondary_motion_coasts_to_rest() {
        let sample = |dead| {
            time(&Pose {
                time: 3. + dead / 0.95,
                dead,
                ..Default::default()
            })
        };
        let mut v = 0.01 / 0.95;
        for i in 1..=100 {
            let t = i as f32 * 0.01;
            let dv = sample(t) - sample(t - 0.01);
            assert!((-1e-6..=v + 1e-6).contains(&dv));
            v = dv;
        }
        assert!(v.abs() < 1e-6);
        assert!((sample(0.01) - sample(0.) - 0.01 / 0.95).abs() < 3e-6);
    }

    #[test]
    fn attack_recovery_and_stride_wrap_meet_the_next_frame() {
        let mut mesh = Mesh::default();
        for kind in 25..=34 {
            let mut render = |attack, stride, reach| {
                mesh.clear(v(0., 1.6, -6.), Vec3::X, Vec3::Y);
                draw(
                    &mut mesh,
                    &Pose {
                        kind,
                        id: 3,
                        time: 1.75,
                        speed: 1.,
                        span: 2.75,
                        travel: v(0.6, 0., -0.8),
                        distance: 12.,
                        attack,
                        stride,
                        reach,
                        ..Default::default()
                    },
                );
                mesh.vertices
                    .iter()
                    .chain(&mesh.trans)
                    .map(|pt| Vec3::from_array(pt.pos))
                    .collect::<Vec<_>>()
            };
            let idle = render(0., 0., Vec3::ZERO);
            for frame in [render(1., 0., v(2., 1., -3.)), render(0., TAU, Vec3::ZERO)] {
                assert_eq!(idle.len(), frame.len(), "kind {kind}");
                let delta = idle
                    .iter()
                    .zip(&frame)
                    .map(|(a, b)| a.distance(*b))
                    .fold(0.0f32, f32::max);
                assert!(delta < 0.0005, "kind {kind} jumps {delta} m");
            }
        }
    }

    #[test]
    fn mid_strike_falls_stay_finite_and_clear_the_ground() {
        let mut mesh = Mesh::default();
        for kind in 25..=34 {
            for i in 1..=25 {
                let dead = i as f32 * 0.04;
                let pose = Pose {
                    kind,
                    id: 7,
                    pos: v(1., 0.62, -1.),
                    time: 2. + dead / 0.95,
                    dead,
                    speed: 0.86,
                    stride: 1.1,
                    span: 2.56,
                    yaw: 0.34,
                    travel: v(0.6, 0., -0.8),
                    hurt: 0.48,
                    distance: 14.,
                    attack: 0.716,
                    reach: v(-1., 1.45, -5.),
                    ..Default::default()
                };
                mesh.clear(v(0., 1.7, -6.), Vec3::X, Vec3::Y);
                draw(&mut mesh, &pose);
                let mut low = f32::INFINITY;
                for pt in mesh.vertices.iter().chain(&mesh.trans) {
                    assert!(
                        Vec3::from_array(pt.pos).is_finite()
                            && Vec3::from_array(pt.normal).is_finite(),
                        "kind {kind} at {dead}"
                    );
                    // Camera-facing light sprites extend beyond the physical model.
                    if pt.data[1] != 4. {
                        low = low.min(pt.pos[1] - pose.pos.y);
                    }
                }
                assert!(low > -0.04, "kind {kind} at {dead} reached {low}");
                if i == 25 {
                    assert!(low < 0.04, "kind {kind} landed at {low}");
                }
            }
        }
    }
}
