mod common;

use ozma_native::bsp_game::BspGame;
use ozma_native::types::{Phase, PlayerInput};
use std::path::PathBuf;

const DT: f32 = 1.0 / 60.0;
fn fixtures(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}
fn trace(name: &str) -> PathBuf {
    fixtures("traces").join(name)
}
fn wrap(angle: f32) -> f32 {
    let pi = std::f32::consts::PI;
    (angle + pi).rem_euclid(2.0 * pi) - pi
}
fn walk_to(game: &mut BspGame, x: f32, z: f32, limit: usize) {
    for _ in 0..limit {
        let view = game.view();
        let (cx, cz) = (view.camera.position[0], view.camera.position[2]);
        if (cx - x).hypot(cz - z) < 0.12 {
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
                move_z: if error.abs() < 0.4 { 1.0 } else { 0.0 },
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
fn reach_gallery(game: &mut BspGame) {
    walk_to(game, 3.0, 3.0, 200);
    assert!(game.stats().pickups >= 1, "mint kit collected");
    walk_to(game, 3.0, 16.0, 600);
    let view = game.view();
    assert!(
        view.camera.position[1] > 5.2,
        "ramp reaches gallery height 4m: {:?}",
        view.camera.position
    );
    walk_to(game, 8.0, 18.0, 400);
    assert!(game.stats().pickups >= 2, "amber pack collected");
}

#[test]
fn loose_and_pak_checkpoints_match_during_play() {
    let mut loose = BspGame::from_file(fixtures("parallax.bsp"), 41).unwrap();
    let mut packed = BspGame::from_pak(fixtures("parallax.pak"), "maps/parallax.bsp", 41).unwrap();
    assert_eq!(
        loose.stats().checkpoint_hash,
        packed.stats().checkpoint_hash
    );
    assert_eq!(loose.view().camera.position, packed.view().camera.position);
    assert!(!loose.view().triangles.is_empty());
    let trace = [
        PlayerInput {
            move_z: 1.0,
            ..Default::default()
        },
        PlayerInput {
            turn: 0.4,
            ..Default::default()
        },
        PlayerInput {
            move_x: 0.4,
            move_z: 1.0,
            ..Default::default()
        },
    ];
    for input in trace {
        for _ in 0..45 {
            loose.step(input, DT);
            packed.step(input, DT);
            assert_eq!(
                loose.stats().checkpoint_hash,
                packed.stats().checkpoint_hash
            );
            assert_eq!(loose.view().camera.position, packed.view().camera.position);
        }
    }
    assert_eq!(loose.phase(), Phase::Playing);
}

#[test]
fn reset_restores_identical_checkpoint() {
    let mut game = BspGame::from_file(fixtures("parallax.bsp"), 9).unwrap();
    let initial = game.stats().checkpoint_hash;
    game.step(
        PlayerInput {
            move_z: 1.0,
            ..Default::default()
        },
        0.5,
    );
    assert!(game.stats().sim_ticks > 0);
    game.reset(9);
    assert_eq!(game.stats().checkpoint_hash, initial);
}

#[test]
fn recorded_parallax_trace_completes_route_and_replays_identically() {
    let trace = common::load_trace(&trace("parallax_route.trace"));
    let mut first = BspGame::from_file(fixtures("parallax.bsp"), 23).unwrap();
    let mut second = BspGame::from_file(fixtures("parallax.bsp"), 23).unwrap();
    // Replay a fixed spawn-to-exit input recording headlessly; inputs never
    // observe live view state. Both fresh sessions must stay hash-identical.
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
    assert_eq!(stats.switches, 1, "shuttle trigger");
    assert_eq!(stats.pickups, 2, "mint and amber pickups");
    assert_eq!(stats.sim_ticks, trace.inputs.len() as u64);
    assert_eq!(stats.checkpoint_hash, second.stats().checkpoint_hash);
    assert_eq!(first.view().camera.position, second.view().camera.position);
    // Post-exit steps are inert and do not repeat the transition.
    first.step(PlayerInput::default(), DT);
    assert_eq!(first.stats().level_completions, 1);
}

#[test]
fn missed_shuttle_cycle_can_be_recalled() {
    let mut game = BspGame::from_file(fixtures("parallax.bsp"), 31).unwrap();
    reach_gallery(&mut game);
    walk_to(&mut game, 19.0, 18.0, 500);
    assert!(game.view().lift_active);
    let mut returned = false;
    for _ in 0..650 {
        game.step(PlayerInput::default(), DT);
        if !game.view().lift_active {
            returned = true;
            break;
        }
    }
    assert!(returned, "shuttle completed rise/wait/return cycle");
    walk_to(&mut game, 19.0, 16.8, 250);
    walk_to(&mut game, 19.0, 18.0, 250);
    assert!(
        game.view().lift_active,
        "re-entering trigger recalls shuttle"
    );
}

fn patched_fixture(name: &str, replacements: &[(&[u8], &[u8])]) -> PathBuf {
    let mut bytes = std::fs::read(fixtures("parallax.bsp")).unwrap();
    for (from, to) in replacements {
        assert_eq!(from.len(), to.len(), "same-length entity patch");
        let matches: Vec<usize> = bytes
            .windows(from.len())
            .enumerate()
            .filter_map(|(index, window)| (window == *from).then_some(index))
            .collect();
        assert_eq!(matches.len(), 1, "unique entity property patch");
        bytes[matches[0]..matches[0] + from.len()].copy_from_slice(to);
    }
    let path =
        std::env::temp_dir().join(format!("ozma-parallax-{}-{}.bsp", std::process::id(), name));
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn imported_door_properties_and_trigger_target_drive_shuttle() {
    // Patch entity properties in place: speed 64 -> 96, wait 3 -> 1.
    let faster = patched_fixture(
        "faster",
        &[
            (b"\"speed\" \"64\"", b"\"speed\" \"96\""),
            (b"\"wait\" \"3\"", b"\"wait\" \"1\""),
        ],
    );
    let mut game = BspGame::from_file(&faster, 43).unwrap();
    reach_gallery(&mut game);
    walk_to(&mut game, 19.0, 18.0, 500);
    assert!(game.view().lift_active);
    let mut ticks = 0;
    for _ in 0..500 {
        game.step(PlayerInput::default(), DT);
        ticks += 1;
        if !game.view().lift_active {
            break;
        }
    }
    assert!(!game.view().lift_active, "modified shuttle cycle completes");
    // Default fixture cycle takes ~7 s; 96 u/s + 1 s wait takes ~3.7 s.
    assert!(ticks < 300, "imported speed/wait shortened cycle: {ticks}");
    let _ = std::fs::remove_file(faster);

    // A trigger targeting another door must not start this shuttle.
    let mismatch = patched_fixture(
        "mismatch",
        &[(b"\"target\" \"rise\"", b"\"target\" \"zzzz\"")],
    );
    let mut game = BspGame::from_file(&mismatch, 43).unwrap();
    reach_gallery(&mut game);
    walk_to(&mut game, 19.0, 18.0, 500);
    assert!(!game.view().lift_active, "unmatched trigger target ignored");
    assert_eq!(game.stats().switches, 0);
    let _ = std::fs::remove_file(mismatch);
}

#[test]
fn passing_below_exit_does_nothing_and_hazard_damages_once_per_contact() {
    let mut below = BspGame::from_file(fixtures("parallax.bsp"), 37).unwrap();
    walk_to(&mut below, 19.0, 1.5, 600);
    walk_to(&mut below, 19.0, 7.2, 400);
    assert_eq!(
        below.phase(),
        Phase::Playing,
        "upper exit trigger ignores player below"
    );
    assert_eq!(below.view().camera.position[1], 1.5);

    let mut hazard = BspGame::from_file(fixtures("parallax.bsp"), 37).unwrap();
    walk_to(&mut hazard, 10.0, 1.5, 500);
    walk_to(&mut hazard, 10.0, 6.75, 300);
    assert_eq!(hazard.view().health, 100);
    let mut damaged = false;
    for _ in 0..12 {
        let view = hazard.view();
        let error = wrap(0.0 - view.camera.yaw);
        hazard.step(
            PlayerInput {
                turn: (error * 5.0).clamp(-1.0, 1.0),
                look_dx: if error.abs() < 0.03 {
                    (error / 0.003).clamp(-1.0, 1.0)
                } else {
                    0.0
                },
                move_z: if error.abs() < 0.3 { 1.0 } else { 0.0 },
                ..Default::default()
            },
            DT,
        );
        if hazard.view().health < 100 {
            damaged = true;
            break;
        }
    }
    assert!(damaged);
    assert_eq!(hazard.view().health, 95, "first hazard contact costs 5 HP");
    assert_eq!(hazard.stats().damage_taken, 5);
}
