//! Record the fixed, headless input traces used as N07/N08 playthrough evidence.
//!
//! The route-following helpers below observe only the public `FrameView` while
//! authoring a trace. The emitted trace files are then replayed by the tests
//! with no feedback from live game state.
use ozma_native::{
    bsp_game::BspGame,
    sector_game::SectorGame,
    types::{FrameView, Phase, PlayerInput},
};
use std::{
    f32::consts::PI,
    fs,
    path::{Path, PathBuf},
};

const DT: f32 = 1.0 / 60.0;

fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(2.0 * PI) - PI
}

trait GameView {
    fn view(&self) -> FrameView;
    fn step(&mut self, input: PlayerInput, dt: f32);
}

impl GameView for SectorGame {
    fn view(&self) -> FrameView {
        SectorGame::view(self)
    }
    fn step(&mut self, input: PlayerInput, dt: f32) {
        SectorGame::step(self, input, dt)
    }
}

impl GameView for BspGame {
    fn view(&self) -> FrameView {
        BspGame::view(self)
    }
    fn step(&mut self, input: PlayerInput, dt: f32) {
        BspGame::step(self, input, dt)
    }
}

struct Recorder<G: GameView> {
    game: G,
    inputs: Vec<PlayerInput>,
}

impl<G: GameView> Recorder<G> {
    fn new(game: G) -> Self {
        Self {
            game,
            inputs: Vec::new(),
        }
    }
    fn view(&self) -> FrameView {
        self.game.view()
    }
    fn step(&mut self, input: PlayerInput) {
        self.inputs.push(input);
        self.game.step(input, DT);
    }
}

fn walk_sector(game: &mut Recorder<SectorGame>, x: f32, z: f32, limit: usize) {
    for _ in 0..limit {
        let view = game.view();
        let (cx, cz) = (view.camera.position[0], view.camera.position[2]);
        if (cx - x).hypot(cz - z) < 0.16 {
            return;
        }
        let wanted = (x - cx).atan2(z - cz);
        let error = wrap(wanted - view.camera.yaw);
        game.step(PlayerInput {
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
        });
    }
    panic!("sector waypoint ({x},{z}) not reached");
}

fn push_sector(game: &mut Recorder<SectorGame>, x: f32, z: f32, ticks: usize) {
    for _ in 0..ticks {
        let view = game.view();
        let (cx, cz) = (view.camera.position[0], view.camera.position[2]);
        let wanted = (x - cx).atan2(z - cz);
        let error = wrap(wanted - view.camera.yaw);
        game.step(PlayerInput {
            turn: (error * 5.0).clamp(-1.0, 1.0),
            look_dx: if error.abs() < 0.03 {
                (error / 0.003).clamp(-1.0, 1.0)
            } else {
                0.0
            },
            move_z: 1.0,
            ..Default::default()
        });
    }
}

fn shoot_sector(game: &mut Recorder<SectorGame>) {
    let initial_target = {
        let view = game.view();
        let camera = &view.camera;
        view.cubes
            .iter()
            .filter(|cube| cube.half == [0.25, 0.38, 0.25])
            .map(|cube| cube.center)
            .min_by(|a, b| {
                let da = (a[0] - camera.position[0]).powi(2) + (a[2] - camera.position[2]).powi(2);
                let db = (b[0] - camera.position[0]).powi(2) + (b[2] - camera.position[2]).powi(2);
                da.total_cmp(&db)
            })
    };
    let Some(target) = initial_target else {
        return;
    };
    for _ in 0..240 {
        let view = game.view();
        let camera = &view.camera;
        let Some(target) = view
            .cubes
            .iter()
            .filter(|cube| cube.half == [0.25, 0.38, 0.25])
            .map(|cube| cube.center)
            .find(|cube| (cube[0] - target[0]).abs() < 0.05 && (cube[2] - target[2]).abs() < 0.05)
        else {
            return;
        };
        let dx = target[0] - camera.position[0];
        let dy = target[1] - camera.position[1];
        let dz = target[2] - camera.position[2];
        let distance = dx.hypot(dz);
        if distance > 7.4 {
            panic!("sector target out of range");
        }
        let yaw = dx.atan2(dz);
        let pitch = dy.atan2(distance);
        let yaw_error = wrap(yaw - camera.yaw);
        let pitch_error = pitch - camera.pitch;
        let aligned = yaw_error.abs() < 0.035 && pitch_error.abs() < 0.04;
        game.step(PlayerInput {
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
        });
    }
    panic!("sector enemy did not die");
}

fn record_relay_lock(fixture: &Path) -> Vec<PlayerInput> {
    let game = SectorGame::from_fixture_pwad(fixture, "MAP01", 41).unwrap();
    let mut game = Recorder::new(game);
    walk_sector(&mut game, 4.0, 3.0, 200);
    walk_sector(&mut game, 6.0, 3.0, 200);
    // Approach the shutter before collecting the credential and try to use it.
    walk_sector(&mut game, 15.0, 3.5, 500);
    game.step(PlayerInput {
        interact: true,
        ..Default::default()
    });
    push_sector(&mut game, 17.0, 3.5, 150);
    // Collect the credential and reopen the shutter.
    walk_sector(&mut game, 13.5, 2.0, 300);
    walk_sector(&mut game, 15.0, 3.5, 300);
    game.step(PlayerInput {
        interact: true,
        ..Default::default()
    });
    for _ in 0..150 {
        game.step(PlayerInput::default());
    }
    walk_sector(&mut game, 17.5, 3.5, 300);
    shoot_sector(&mut game);
    walk_sector(&mut game, 20.0, 3.0, 500);
    // Cross the special-88 trigger line, board the lowered lift and ride it.
    walk_sector(&mut game, 21.0, 7.6, 500);
    for _ in 0..70 {
        game.step(PlayerInput::default());
    }
    walk_sector(&mut game, 21.0, 10.0, 400);
    let mut reached = false;
    for _ in 0..450 {
        game.step(PlayerInput::default());
        if game.view().camera.position[1] >= 5.90 {
            reached = true;
            break;
        }
    }
    assert!(reached, "lift carried rider to dispatch deck");
    shoot_sector(&mut game);
    walk_sector(&mut game, 21.0, 16.5, 700);
    game.step(PlayerInput {
        interact: true,
        ..Default::default()
    });
    assert_eq!(game.game.phase(), Phase::Won);
    let stats = game.game.stats();
    assert_eq!(stats.level_completions, 1);
    assert_eq!(stats.switches, 2);
    eprintln!(
        "relay_lock_route: {} ticks, stats={stats:?}",
        game.inputs.len()
    );
    game.inputs
}

fn walk_bsp(game: &mut Recorder<BspGame>, x: f32, z: f32, limit: usize) {
    for _ in 0..limit {
        let view = game.view();
        let (cx, cz) = (view.camera.position[0], view.camera.position[2]);
        if (cx - x).hypot(cz - z) < 0.12 {
            return;
        }
        let wanted = (x - cx).atan2(z - cz);
        let error = wrap(wanted - view.camera.yaw);
        game.step(PlayerInput {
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
        });
    }
    panic!("BSP waypoint ({x},{z}) not reached");
}

fn record_parallax(fixture: &Path) -> Vec<PlayerInput> {
    let game = BspGame::from_file(fixture, 23).unwrap();
    let mut game = Recorder::new(game);
    // Climb the ramp to the gallery and collect both pickups.
    walk_bsp(&mut game, 3.0, 3.0, 200);
    walk_bsp(&mut game, 3.0, 16.0, 600);
    walk_bsp(&mut game, 8.0, 18.0, 400);
    // Enter the trigger_multiple volume and ride the shuttle upward.
    walk_bsp(&mut game, 19.0, 18.0, 500);
    let mut top = false;
    for _ in 0..420 {
        game.step(PlayerInput::default());
        if game.view().camera.position[1] >= 9.45 {
            top = true;
            break;
        }
    }
    assert!(top, "shuttle reached top at 8m");
    // Cross the return deck into the change-level trigger.
    walk_bsp(&mut game, 19.0, 7.2, 900);
    assert_eq!(game.game.phase(), Phase::Won);
    let stats = game.game.stats();
    assert_eq!(stats.level_completions, 1);
    eprintln!(
        "parallax_route: {} ticks, stats={stats:?}",
        game.inputs.len()
    );
    game.inputs
}

fn write_trace(path: &Path, inputs: &[PlayerInput]) {
    let mut text = String::new();
    text.push_str(
        "# Ozma Native fixed input trace v1\n# fields: move_x move_z turn look_dx look_dy fire jump interact sprint\n",
    );
    text.push_str(&format!("OZMA-TRACE 1 60 {}\n", inputs.len()));
    for input in inputs {
        text.push_str(&format!(
            "{} {} {} {} {} {} {} {} {}\n",
            input.move_x,
            input.move_z,
            input.turn,
            input.look_dx,
            input.look_dy,
            input.fire as u8,
            input.jump as u8,
            input.interact as u8,
            input.sprint as u8
        ));
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("fixtures/traces"));
    let relay = record_relay_lock(&root.join("fixtures/relay_lock.pwad"));
    write_trace(&output.join("relay_lock_route.trace"), &relay);
    let parallax = record_parallax(&root.join("fixtures/parallax.bsp"));
    write_trace(&output.join("parallax_route.trace"), &parallax);
}
