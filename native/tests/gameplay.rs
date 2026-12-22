use ozma_native::audio::SoundEvent;
use ozma_native::game::Game;
use ozma_native::types::{FrameView, Phase, PlayerInput};
use std::f32::consts::PI;

const DT: f32 = 1.0 / 60.0;

fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(2.0 * PI) - PI
}

fn walk_to(g: &mut Game, x: f32, z: f32, min_height: Option<f32>, limit: usize) {
    for _ in 0..limit {
        let view = g.view();
        let camera = &view.camera;
        if (camera.position[0] - x).abs() < 0.22
            && (camera.position[2] - z).abs() < 0.22
            && min_height.map_or(true, |h| camera.position[1] >= h)
        {
            return;
        }
        let desired = (x - camera.position[0]).atan2(z - camera.position[2]);
        let diff = wrap(desired - camera.yaw);
        let input = PlayerInput {
            turn: (diff * 4.0).clamp(-1.0, 1.0),
            move_z: if diff.abs() < 0.45 { 1.0 } else { 0.0 },
            sprint: diff.abs() < 0.2,
            ..Default::default()
        };
        g.step(input, DT);
    }
    let camera = g.view().camera;
    panic!("waypoint ({x}, {z}) not reached: camera={camera:?}");
}

fn enemy_bodies(view: &FrameView) -> Vec<[f32; 3]> {
    view.cubes
        .iter()
        .filter(|c| c.half == [0.34, 0.72, 0.34])
        .map(|c| c.center)
        .collect()
}

/// Aim and shoot using only the public rendered state (no access to simulation privates).
fn eliminate_hostiles(g: &mut Game) {
    for _ in 0..1500 {
        let view = g.view();
        if view.enemies_remaining == 0 {
            return;
        }
        let camera = &view.camera;
        let target = enemy_bodies(&view)
            .into_iter()
            .min_by(|a, b| {
                let da = (a[0] - camera.position[0]).powi(2) + (a[2] - camera.position[2]).powi(2);
                let db = (b[0] - camera.position[0]).powi(2) + (b[2] - camera.position[2]).powi(2);
                da.total_cmp(&db)
            })
            .expect("living enemy has a rendered body");
        let dx = target[0] - camera.position[0];
        let dy = target[1] - camera.position[1];
        let dz = target[2] - camera.position[2];
        let yaw = dx.atan2(dz);
        let pitch = dy.atan2(dx.hypot(dz));
        let yaw_error = wrap(yaw - camera.yaw);
        let pitch_error = pitch - camera.pitch;
        let aligned = yaw_error.abs() < 0.02 && pitch_error.abs() < 0.025;
        let input = PlayerInput {
            turn: if yaw_error.abs() >= 0.02 {
                (yaw_error * 5.0).clamp(-1.0, 1.0)
            } else {
                0.0
            },
            look_dx: if yaw_error.abs() < 0.02 {
                (yaw_error / 0.003).clamp(-1.0, 1.0)
            } else {
                0.0
            },
            look_dy: if yaw_error.abs() < 0.02 {
                (-pitch_error / 0.003).clamp(-1.0, 1.0)
            } else {
                0.0
            },
            fire: aligned,
            ..Default::default()
        };
        g.step(input, DT);
    }
    panic!("hostile units remained alive: {:?}", g.stats());
}

#[test]
fn complete_original_level_from_public_state_and_collisions() {
    let mut g = Game::new(0x5253544154494f4e);
    eliminate_hostiles(&mut g);
    assert!(g.stats().kills >= 2 && g.stats().shots <= 24);

    // Gather the ground-floor cell, then walk under the bridge to the lift platform.
    walk_to(&mut g, -3.0, 4.0, Some(1.4), 600);
    assert_eq!(g.view().cells, 1);
    walk_to(&mut g, 0.0, 11.95, None, 900);
    assert!(
        g.view().camera.position[1] < 2.0,
        "ground atrium passes below the bridge"
    );
    // Power the lift while standing on it; it carries the player to the upper deck.
    g.step(
        PlayerInput {
            interact: true,
            ..Default::default()
        },
        DT,
    );
    assert!(g.view().lift_active);
    for _ in 0..600 {
        if g.view().camera.position[1] >= 4.55 {
            break;
        }
        g.step(PlayerInput::default(), DT);
    }
    assert!(
        g.view().camera.position[1] >= 4.55,
        "lift carries the standing player to y=3"
    );
    // Cross onto the east deck, collect the upper cell, then reach the upper extraction pad.
    walk_to(&mut g, 3.0, 14.2, Some(4.55), 700);
    assert_eq!(g.view().cells, 2);
    walk_to(&mut g, 0.0, 18.0, Some(4.55), 700);
    g.step(
        PlayerInput {
            interact: true,
            ..Default::default()
        },
        DT,
    );
    assert_eq!(g.phase(), Phase::Won);
    assert_eq!(g.stats().level_completions, 1);
    assert_eq!(g.stats().switches, 1);
    assert!(g.stats().pickups >= 2);
}

#[test]
fn walk_over_and_under_bridge_and_collide_with_walls() {
    let mut g = Game::new(41);
    eliminate_hostiles(&mut g);
    walk_to(&mut g, 0.0, 7.5, None, 500);
    let under = g.view().camera.position;
    assert!(
        under[2] > 6.5 && under[2] < 10.0 && under[1] < 2.0,
        "underpass is walkable: {under:?}"
    );

    // Return and take the east ramp to the upper bridge.
    walk_to(&mut g, 5.9, 5.5, None, 600);
    walk_to(&mut g, 6.0, 10.9, Some(4.5), 500);
    walk_to(&mut g, 3.8, 10.1, Some(4.5), 500);
    let over = g.view().camera.position;
    assert!(
        over[1] > 4.55 && over[2] < 10.5,
        "walkable bridge above atrium: {over:?}"
    );

    // Solid perimeter stops movement even with sustained input.
    walk_to(&mut g, 6.0, 2.0, None, 500);
    for _ in 0..300 {
        let camera = g.view().camera;
        let diff = wrap(1.57 - camera.yaw);
        g.step(
            PlayerInput {
                turn: (diff * 4.0).clamp(-1.0, 1.0),
                move_z: 1.0,
                sprint: true,
                ..Default::default()
            },
            DT,
        );
    }
    assert!(g.view().camera.position[0] <= 6.45);
    assert!(g.view().camera.position[2].abs() < 19.0);

    // Jump returns to supporting ground.
    walk_to(&mut g, 0.0, 1.5, None, 600);
    g.step(
        PlayerInput {
            jump: true,
            ..Default::default()
        },
        DT,
    );
    let mut highest = 0.0f32;
    for _ in 0..120 {
        g.step(PlayerInput::default(), DT);
        highest = highest.max(g.view().camera.position[1]);
    }
    assert!(highest > 2.1, "jump gains height");
    assert!(
        (g.view().camera.position[1] - 1.55).abs() < 0.01,
        "lands back on floor"
    );
}

#[test]
fn gameplay_emits_positioned_sound_cues() {
    let mut g = Game::new(17);
    let mut cues = Vec::new();
    for tick in 0..40 {
        g.step(
            PlayerInput {
                move_z: 1.0,
                fire: tick == 5,
                ..Default::default()
            },
            DT,
        );
        cues.extend(g.take_audio());
    }
    let shot = cues
        .iter()
        .find(|cue| cue.event == SoundEvent::Shot)
        .expect("weapon produces a shot cue");
    assert_eq!(shot.position[0], 0.0);
    assert!((shot.position[1] - 1.55).abs() < 0.01);
    let pickup = cues
        .iter()
        .find(|cue| cue.event == SoundEvent::Pickup)
        .expect("ammunition pickup produces a world-space cue");
    assert!((pickup.position[2] - 2.0).abs() < 0.01);
    assert_ne!(pickup.position[2], shot.position[2]);
    assert!(g.view().ammo >= 24);
}

#[test]
fn damage_death_restart_and_deterministic_replay() {
    let mut g = Game::new(7);
    for _ in 0..1500 {
        if g.phase() == Phase::Dead {
            break;
        }
        g.step(PlayerInput::default(), DT);
    }
    assert_eq!(g.phase(), Phase::Dead);
    assert_eq!(g.stats().deaths, 1);
    assert_eq!(g.view().health, 0);
    g.step(
        PlayerInput {
            interact: true,
            ..Default::default()
        },
        DT,
    );
    assert_eq!(g.phase(), Phase::Playing);
    assert_eq!(g.view().health, 100);

    let trace = [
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
            move_x: -1.0,
            jump: true,
            ..Default::default()
        },
    ];
    let mut a = Game::new(99);
    let mut b = Game::new(99);
    for input in trace {
        for _ in 0..35 {
            a.step(input, DT);
            b.step(input, DT);
            assert_eq!(a.stats().checkpoint_hash, b.stats().checkpoint_hash);
        }
    }
    let saved = g.stats().checkpoint_hash;
    g.reset(7);
    for _ in 0..10 {
        g.step(PlayerInput::default(), DT);
    }
    assert_ne!(saved, g.stats().checkpoint_hash);
}
