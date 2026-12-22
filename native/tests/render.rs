use ozma_native::render::Renderer;
use ozma_native::types::{Camera, CubeInstance, FrameView, Phase, Triangle};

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
        triangles: Vec::new(),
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

#[test]
fn triangles_render_move_with_camera_and_depth_test_against_cubes() {
    let mut r = Renderer::new_headless().expect("GPU adapter for renderer test");
    let mut frame = FrameView {
        camera: Camera {
            position: [0., 0., 0.],
            yaw: 0.,
            pitch: 0.,
            fov_y_deg: 75.,
        },
        cubes: Vec::new(),
        triangles: vec![Triangle::new(
            [[-2., -1.5, 6.], [2., -1.5, 6.], [0., 2., 6.]],
            [255, 30, 20],
            0.5,
        )],
        health: 80,
        ammo: 24,
        cells: 2,
        phase: Phase::Playing,
        objective: "".into(),
        message: "".into(),
        player_hurt: 0.,
        hit_marker: 0.,
        lift_active: false,
        enemies_remaining: 0,
    };
    let triangle_only = r.render_offscreen(&frame).unwrap();
    let background = [6_u8, 11_u8, 19_u8, 255_u8];
    assert!(triangle_only.chunks_exact(4).any(|px| px != background));

    let mut moved = frame.clone();
    moved.camera.yaw = 0.25;
    assert_ne!(triangle_only, r.render_offscreen(&moved).unwrap());

    frame.cubes.push(CubeInstance::new(
        [0., 0., 4.],
        [0.5, 0.5, 0.3],
        [20, 30, 240],
        0.,
    ));
    let foreground_cube = r.render_offscreen(&frame).unwrap();
    let center = (180 * 640 + 320) * 4;
    assert!(
        foreground_cube[center + 2] > foreground_cube[center],
        "near cube must win depth test over triangle"
    );
    frame.triangles.clear();
    let cube_baseline = r.render_offscreen(&frame).unwrap();
    assert!(
        foreground_cube
            .chunks_exact(4)
            .zip(cube_baseline.chunks_exact(4))
            .any(|(with_triangles, without)| with_triangles != without),
        "triangle geometry should alter pixels outside the nearer cube"
    );
}
