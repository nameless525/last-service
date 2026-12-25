//! Offline snapshots of the actual highest-detail rigs for Blender inspection.
//! Run with cargo test --offline export_rigs -- --ignored
use super::*;
#[test]
#[ignore = "art review export"]
fn export_rigs() {
    let dir = std::path::Path::new("target/sculpt");
    std::fs::create_dir_all(dir).unwrap();
    // Keep the existing sheet IDs for Seraph, Maw, Procession, Hound and Rin.
    // Share the portrait axes with the casebook, including off-centre faces.
    let mut portraits = String::new();
    for (i, (pivot, span)) in archive::PORTRAITS.iter().enumerate() {
        portraits.push_str(&format!(
            "{} {} {} {} {span}\n",
            i + 37,
            pivot.x,
            pivot.y,
            pivot.z
        ));
    }
    std::fs::write(dir.join("portraits.txt"), portraits).unwrap();
    for i in 0..37 + archive::PORTRAITS.len() {
        let mut m = Mesh::default();
        m.clear(v(0., 1.45, -3.), -Vec3::X, Vec3::Y);
        if i == 29 {
            hero::draw(
                &mut m,
                &hero::Pose {
                    pos: Vec3::ZERO,
                    yaw: 0.,
                    pitch: 0.,
                    time: 0.6,
                    stride: 0.,
                    speed: 0.,
                    span: gait::length(0.),
                    travel: Vec3::NEG_Z,
                    draw: 0.,
                    vault: 0.,
                    dash: 0.,
                    recoil: 0.,
                    reload: 0.,
                    pistol: false,
                    weapon: 0,
                    aim: 0.,
                    air: 0.,
                    vy: 0.,
                    climb: 0.,
                    land: 0.,
                },
            );
        } else {
            let case = match i {
                0..=24 => i,
                25..=27 => i + 1,
                28 => 25,
                _ => i - 1,
            };
            infected::draw(&mut m, &archive::Archive::study(case));
        }
        // Radial glow cards are shaded in screen space in Sapphire. A material
        // render of the physical sculpture should omit those quads.
        m.trans.retain(|v| v.data[1] != 4.);
        m.vertices.retain(|v| v.data[1] != 4.);
        m.vertices.append(&mut m.trans);
        assert!(!m.vertices.is_empty() && m.vertices.len().is_multiple_of(3));
        std::fs::write(
            dir.join(format!("{i:02}.mesh")),
            bytemuck::cast_slice(&m.vertices),
        )
        .unwrap();
    }
}
