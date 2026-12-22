mod common;

use ozma_native::{
    sector_game::SectorGame,
    types::{FrameView, Phase, PlayerInput},
};
use std::f32::consts::PI;
use std::path::PathBuf;

const DT: f32 = 1.0 / 60.0;
fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/relay_lock.pwad")
}
fn trace(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/traces")
        .join(name)
}
fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(2.0 * PI) - PI
}
fn new_game(seed: u64) -> SectorGame {
    SectorGame::from_fixture_pwad(fixture(), "MAP01", seed).unwrap()
}

fn walk_to(game: &mut SectorGame, x: f32, z: f32, limit: usize) {
    for _ in 0..limit {
        let view = game.view();
        let (cx, cz) = (view.camera.position[0], view.camera.position[2]);
        if (cx - x).hypot(cz - z) < 0.16 {
            return;
        }
        let wanted = (x - cx).atan2(z - cz);
        let error = wrap(wanted - view.camera.yaw);
        game.step(
            PlayerInput {
                turn: if error.abs() > 0.025 {
                    (error * 5.0).clamp(-1.0, 1.0)
                } else {
                    0.0
                },
                look_dx: if error.abs() <= 0.025 {
                    (error / 0.003).clamp(-1.0, 1.0)
                } else {
                    0.0
                },
                move_z: if error.abs() < 0.35 { 1.0 } else { 0.0 },
                sprint: error.abs() < 0.15,
                ..Default::default()
            },
            DT,
        );
    }
    let view = game.view();
    panic!(
        "waypoint ({x},{z}) not reached: camera={:?}",
        view.camera.position
    );
}

fn push_toward(game: &mut SectorGame, x: f32, z: f32, ticks: usize) {
    for _ in 0..ticks {
        let view = game.view();
        let (cx, cz) = (view.camera.position[0], view.camera.position[2]);
        let wanted = (x - cx).atan2(z - cz);
        let error = wrap(wanted - view.camera.yaw);
        game.step(
            PlayerInput {
                turn: (error * 5.0).clamp(-1.0, 1.0),
                look_dx: if error.abs() < 0.03 {
                    (error / 0.003).clamp(-1.0, 1.0)
                } else {
                    0.0
                },
                move_z: 1.0,
                ..Default::default()
            },
            DT,
        );
    }
}

fn enemy_cubes(view: &FrameView) -> Vec<[f32; 3]> {
    view.cubes
        .iter()
        .filter(|cube| cube.half == [0.25, 0.38, 0.25])
        .map(|cube| cube.center)
        .collect()
}

/// Aim and fire using only public camera and actor cube state. Returns false if
/// the nearest enemy is farther than the hitscan range.
fn shoot_nearest(game: &mut SectorGame) -> bool {
    let initial_target = {
        let view = game.view();
        let camera = &view.camera;
        enemy_cubes(&view).into_iter().min_by(|a, b| {
            let da = (a[0] - camera.position[0]).powi(2) + (a[2] - camera.position[2]).powi(2);
            let db = (b[0] - camera.position[0]).powi(2) + (b[2] - camera.position[2]).powi(2);
            da.total_cmp(&db)
        })
    };
    let Some(target) = initial_target else {
        return true;
    };
    for _ in 0..240 {
        let view = game.view();
        let camera = &view.camera;
        let Some(target) = enemy_cubes(&view)
            .into_iter()
            .find(|cube| (cube[0] - target[0]).abs() < 0.05 && (cube[2] - target[2]).abs() < 0.05)
        else {
            return true;
        };
        let dx = target[0] - camera.position[0];
        let dy = target[1] - camera.position[1];
        let dz = target[2] - camera.position[2];
        let distance = dx.hypot(dz);
        if distance > 7.4 {
            return false;
        }
        let yaw = dx.atan2(dz);
        let pitch = dy.atan2(distance);
        let yaw_error = wrap(yaw - camera.yaw);
        let pitch_error = pitch - camera.pitch;
        let aligned = yaw_error.abs() < 0.035 && pitch_error.abs() < 0.04;
        game.step(
            PlayerInput {
                turn: if yaw_error.abs() > 0.035 {
                    (yaw_error * 5.0).clamp(-1.0, 1.0)
                } else {
                    0.0
                },
                look_dx: if yaw_error.abs() <= 0.035 {
                    (yaw_error / 0.003).clamp(-1.0, 1.0)
                } else {
                    0.0
                },
                look_dy: if yaw_error.abs() <= 0.035 {
                    (-pitch_error / 0.003).clamp(-1.0, 1.0)
                } else {
                    0.0
                },
                fire: aligned,
                ..Default::default()
            },
            DT,
        );
    }
    panic!("enemy did not die");
}

fn open_shutter_and_reach_bay(game: &mut SectorGame) {
    walk_to(game, 4.0, 3.0, 200);
    walk_to(game, 6.0, 3.0, 200);
    assert_eq!(game.view().health, 85);
    assert_eq!(game.view().ammo, 22);
    // Approach door without touching the credential at (13.5, 2).
    walk_to(game, 15.0, 3.5, 500);
    game.step(
        PlayerInput {
            interact: true,
            ..Default::default()
        },
        DT,
    );
    assert_eq!(game.view().cells, 0);
    push_toward(game, 17.0, 3.5, 150);
    assert!(
        game.view().camera.position[0] < 16.2,
        "locked shutter blocks passage"
    );
    walk_to(game, 13.5, 2.0, 300);
    assert_eq!(game.view().cells, 1, "credential collected");
    walk_to(game, 15.0, 3.5, 300);
    game.step(
        PlayerInput {
            interact: true,
            ..Default::default()
        },
        DT,
    );
    assert!(game.view().lift_active == false);
    // Wait for the vertical shutter geometry to reach the open ceiling.
    for _ in 0..150 {
        game.step(PlayerInput::default(), DT);
    }
    walk_to(game, 17.5, 3.5, 300);
    assert!(shoot_nearest(game));
    walk_to(game, 20.0, 3.0, 500);
}

#[test]
fn relay_fixture_loads_and_reset_is_deterministic() {
    let mut a = new_game(9);
    let mut b = new_game(9);
    assert_eq!(a.phase(), Phase::Playing);
    assert_eq!(a.view().health, 75);
    assert_eq!(a.view().ammo, 12);
    assert_eq!(a.stats().checkpoint_hash, b.stats().checkpoint_hash);
    a.step(PlayerInput::default(), DT);
    b.step(PlayerInput::default(), DT);
    assert_eq!(a.stats().checkpoint_hash, b.stats().checkpoint_hash);
    assert!(!a.view().triangles.is_empty());
}

#[test]
fn invalid_delta_does_not_advance() {
    let mut g = new_game(1);
    let hash = g.stats().checkpoint_hash;
    g.step(PlayerInput::default(), f32::NAN);
    assert_eq!(g.stats().checkpoint_hash, hash);
}

#[test]
fn recorded_relay_lock_trace_completes_route_and_replays_identically() {
    let trace = common::load_trace(&trace("relay_lock_route.trace"));
    let mut first = new_game(41);
    let mut second = new_game(41);
    // Replay a fixed spawn-to-exit input recording headlessly; no live view
    // feedback drives inputs. Both fresh sessions must stay hash-identical.
    for input in &trace.inputs {
        first.step(*input, trace.dt);
        second.step(*input, trace.dt);
        let a = first.stats();
        let b = second.stats();
        assert_eq!(a.sim_ticks, b.sim_ticks);
        assert_eq!(a.checkpoint_hash, b.checkpoint_hash);
    }
    let stats = first.stats();
    assert_eq!(first.phase(), Phase::Won);
    assert_eq!(stats.level_completions, 1);
    assert_eq!(stats.switches, 2, "door and lift triggers");
    assert_eq!(stats.pickups, 3, "mint, cells and credential");
    assert_eq!(stats.kills, 2, "both sentries cleared");
    assert!(first.view().health > 0);
    assert_eq!(stats.sim_ticks, trace.inputs.len() as u64);
    assert_eq!(stats.checkpoint_hash, second.stats().checkpoint_hash);
    assert_eq!(first.view().camera.position, second.view().camera.position);
    assert_eq!(first.view().health, second.view().health);
}

#[test]
fn missed_lift_cycle_can_be_recalled() {
    let mut g = new_game(7);
    open_shutter_and_reach_bay(&mut g);
    walk_to(&mut g, 21.0, 7.6, 500);
    assert!(g.view().lift_active);
    let mut returned = false;
    for _ in 0..800 {
        g.step(PlayerInput::default(), DT);
        if !g.view().lift_active {
            returned = true;
            break;
        }
    }
    assert!(returned, "empty lift completed lower/wait/raise cycle");
    // Leave and re-enter the trigger area to recall it.
    walk_to(&mut g, 21.0, 6.5, 300);
    walk_to(&mut g, 21.0, 7.6, 300);
    assert!(g.view().lift_active, "second crossing recalls lift");
}

#[test]
fn replay_identical_input_is_hash_identical() {
    let mut a = new_game(99);
    let mut b = new_game(99);
    let inputs = [
        PlayerInput {
            move_z: 1.0,
            ..Default::default()
        },
        PlayerInput {
            turn: 0.3,
            fire: true,
            ..Default::default()
        },
        PlayerInput {
            move_x: 0.5,
            move_z: 1.0,
            sprint: true,
            ..Default::default()
        },
    ];
    for input in inputs {
        for _ in 0..45 {
            a.step(input, DT);
            b.step(input, DT);
            assert_eq!(a.stats().checkpoint_hash, b.stats().checkpoint_hash);
        }
    }
    assert_eq!(a.view().camera.position, b.view().camera.position);
    assert!(a
        .view()
        .camera
        .position
        .iter()
        .all(|value| value.is_finite()));
}
