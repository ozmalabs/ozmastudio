use ozma_native::render::Renderer;
use ozma_native::types::{Camera, CubeInstance, FrameView, Phase};

#[test]
fn offscreen_draws_nonblank_scene_and_camera_changes_it() {
    let mut r = Renderer::new_headless().expect("GPU adapter for renderer test");
    let base = FrameView {
        camera: Camera {
            position: [0., 0., 0.],
            yaw: 0.,
            pitch: 0.,
            fov_y_deg: 75.,
        },
        cubes: vec![CubeInstance::new(
            [0., 0., 7.],
            [1.5, 1.5, 1.5],
            [50, 180, 240],
            0.,
        )],
        health: 80,
        ammo: 24,
        cells: 2,
        phase: Phase::Playing,
        objective: "FIND EXIT".into(),
        message: "READY".into(),
        player_hurt: 0.,
        hit_marker: 0.,
        lift_active: false,
        enemies_remaining: 1,
    };
    let a = r.render_offscreen(&base).unwrap();
    let background = [6_u8, 11_u8, 19_u8, 255_u8];
    assert!(
        a.chunks_exact(4).any(|px| px != background),
        "expected non-background rendered pixels"
    );
    let mut no_geometry = base.clone();
    no_geometry.cubes.clear();
    let empty_scene = r.render_offscreen(&no_geometry).unwrap();
    assert_ne!(
        a, empty_scene,
        "3D cube should change actual offscreen pixels"
    );
    let mut changed = base.clone();
    changed.camera.yaw = 0.35;
    changed.ammo = 3;
    let b = r.render_offscreen(&changed).unwrap();
    assert_ne!(empty_scene, b, "camera/HUD changes should affect output");
}
