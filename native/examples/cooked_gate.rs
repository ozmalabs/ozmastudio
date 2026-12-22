//! Export once per inspection point, never in the player's frame loop.
use ozma_native::{
    cooked::{export_cooked_view, load_cooked_view, mesh_digest},
    level_game::LevelGame,
    render::Renderer,
    types::PlayerInput,
};
use std::{fs, path::PathBuf};

fn main() {
    let output = PathBuf::from(std::env::args_os().nth(1).expect("output directory"));
    let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let relay = LevelGame::from_sector_wad(fixtures.join("relay_lock.pwad"), "MAP01", 41).unwrap();
    let atrium =
        LevelGame::from_bsp_pak(fixtures.join("parallax.pak"), "maps/parallax.bsp", 23).unwrap();
    for (id, mut game) in [("relay", relay), ("atrium", atrium)] {
        for (suffix, w, h) in [("spawn", 1280, 720), ("turn", 800, 800)] {
            if suffix == "turn" {
                for _ in 0..36 {
                    game.step(
                        PlayerInput {
                            move_z: 1.,
                            turn: 0.6,
                            look_dy: -1.,
                            ..Default::default()
                        },
                        1. / 60.,
                    );
                }
            }
            let frame = game.view();
            let name = format!("{id}-{suffix}");
            let folder = output.join(&name);
            fs::create_dir_all(&folder).unwrap();
            export_cooked_view(&folder, &frame.camera, &frame.triangles, w, h, &name).unwrap();
            let json = fs::read(folder.join("scene.json")).unwrap();
            let hash = mesh_digest(&json, &["perspective/v1", "flat-mesh/v1"]).unwrap();
            let bytes = fs::read(folder.join(format!("{hash}.bin"))).unwrap();
            let loaded =
                load_cooked_view(&json, &bytes, &["perspective/v1", "flat-mesh/v1"]).unwrap();
            assert_eq!(loaded.triangles, frame.triangles);
            assert_eq!((loaded.width, loaded.height), (w, h));
            let vp = Renderer::view_projection(&frame.camera, w as f32 / h as f32);
            assert_eq!(
                Renderer::view_projection(&loaded.camera, w as f32 / h as f32),
                vp
            );
            // Reference comes from the original player frame, not the export.
            let clips: Vec<_> = frame
                .triangles
                .iter()
                .map(|t| {
                    t.points.map(|[x, y, z]| {
                        std::array::from_fn::<_, 4, _>(|i| {
                            x * vp[0][i] + y * vp[1][i] + z * vp[2][i] + vp[3][i]
                        })
                    })
                })
                .collect();
            fs::write(
                output.join(format!("{name}.json")),
                serde_json::to_vec(&clips).unwrap(),
            )
            .unwrap();
        }
    }
}
