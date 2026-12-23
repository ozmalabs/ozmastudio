mod common;

use ozma_native::app::{LevelRequest, Options, Player};
use ozma_native::render::Renderer;
use ozma_native::types::{Phase, PlayerInput};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
// WGPU's software/headless backend can hang when multiple NVIDIA renderers
// start concurrently in this test binary.
static GPU_LOCK: Mutex<()> = Mutex::new(());

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

fn trace(name: &str) -> common::InputTrace {
    common::load_trace(&fixture(&format!("traces/{name}")))
}

fn temp_dir() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "ozma-persistence-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    path
}

fn options(level: Option<LevelRequest>, seed: u64) -> Options {
    Options {
        level,
        seed,
        ..Options::default()
    }
}

fn assert_same(a: &Player, b: &Player) {
    assert_eq!(a.state_digest(), b.state_digest());
    assert_eq!(a.view().camera.position, b.view().camera.position);
    assert_eq!(a.view().phase, b.view().phase);
    let x = a.stats();
    let y = b.stats();
    assert_eq!(x.sim_ticks, y.sim_ticks);
    assert_eq!(x.shots, y.shots);
    assert_eq!(x.hits, y.hits);
    assert_eq!(x.kills, y.kills);
    assert_eq!(x.damage_taken, y.damage_taken);
    assert_eq!(x.pickups, y.pickups);
    assert_eq!(x.switches, y.switches);
    assert_eq!(x.deaths, y.deaths);
    assert_eq!(x.level_completions, y.level_completions);
    assert_eq!(x.checkpoint_hash, y.checkpoint_hash);
}

fn pixels(player: &Player) -> Vec<u8> {
    let _gpu = GPU_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut renderer = Renderer::new_headless().expect("headless renderer");
    renderer
        .render_offscreen(&player.view())
        .expect("offscreen frame")
}

fn checkpoint_resume(level: Option<LevelRequest>, seed: u64, inputs: &[PlayerInput]) {
    let dir = temp_dir();
    let save = dir.join("checkpoint.ozma");
    let original = inputs.to_vec();
    let mut player = Player::new(&options(level.clone(), seed)).unwrap();
    let split = (inputs.len() / 2).max(1);
    for input in &inputs[..split] {
        player.tick(*input);
    }
    player.save(&save).unwrap();
    let expected_pixels = pixels(&player);
    let expected_position = player.view().camera.position;
    let expected_digest = player.state_digest();
    let expected_stats = player.stats();
    drop(player);

    let mut restored = Player::new(&options(level.clone(), seed.wrapping_add(1))).unwrap();
    restored.load(&save).unwrap();
    assert_eq!(restored.state_digest(), expected_digest);
    assert_eq!(
        restored.stats().checkpoint_hash,
        expected_stats.checkpoint_hash
    );
    assert_eq!(restored.view().camera.position, expected_position);
    assert!(
        pixels(&restored) == expected_pixels,
        "resumed frame diverged after renderer restart"
    );

    let mut uninterrupted = Player::new(&options(level.clone(), seed)).unwrap();
    for input in &inputs[..split] {
        uninterrupted.tick(*input);
    }
    assert_same(&uninterrupted, &restored);
    for input in &inputs[split..] {
        uninterrupted.tick(*input);
        restored.tick(*input);
        assert_same(&uninterrupted, &restored);
    }
    assert_eq!(inputs, original.as_slice());
    if level.is_some() {
        assert_eq!(restored.phase(), Phase::Won);
        assert_eq!(restored.stats().level_completions, 1);
        // F9 can run in a finished session, not only on a fresh launch.
        restored.load(&save).unwrap();
        assert_eq!(restored.state_digest(), expected_digest);
        for input in &inputs[split..] {
            restored.tick(*input);
        }
        assert_same(&uninterrupted, &restored);
        restored.save(&save).unwrap();
        let completed = Player::new(&Options {
            resume: Some(save.clone()),
            ..options(level, seed)
        })
        .unwrap();
        assert_same(&restored, &completed);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn n11_checkpoint_resume_and_recorded_full_replays() {
    let relay = fixture("relay_lock.pwad");
    let parallax = fixture("parallax.pak");
    let cases = [
        (
            LevelRequest::SectorWad {
                path: relay.to_string_lossy().into_owned(),
                map: "MAP01".into(),
            },
            "relay_lock_route.trace",
        ),
        (
            LevelRequest::BspPak {
                path: parallax.to_string_lossy().into_owned(),
                entry: "maps/parallax.bsp".into(),
            },
            "parallax_route.trace",
        ),
    ];
    for (level, trace_name) in cases {
        let recording = trace(trace_name);
        assert_eq!(recording.dt, ozma_native::app::TICK);
        checkpoint_resume(Some(level.clone()), 0x5311, &recording.inputs);

        let mut a = Player::new(&options(Some(level.clone()), 0x5311)).unwrap();
        let mut b = Player::new(&options(Some(level), 0x5311)).unwrap();
        for input in &recording.inputs {
            a.tick(*input);
            b.tick(*input);
            assert_same(&a, &b);
        }
        assert_eq!(a.phase(), Phase::Won, "{trace_name} reaches exit");
        assert_eq!(a.stats().level_completions, 1);
        let completions = a.stats().level_completions;
        a.tick(PlayerInput::default());
        assert_eq!(
            a.stats().level_completions,
            completions,
            "Won is counted once"
        );
    }

    // Also exercise loading a loose BSP directly (rather than via the PAK
    // archive), using the same recorded route and persistence assertions.
    let loose_bsp = LevelRequest::BspFile {
        path: fixture("parallax.bsp").to_string_lossy().into_owned(),
    };
    let recording = trace("parallax_route.trace");
    checkpoint_resume(Some(loose_bsp.clone()), 0x5311, &recording.inputs);
    let mut player = Player::new(&options(Some(loose_bsp), 0x5311)).unwrap();
    for input in recording.inputs {
        player.tick(input);
    }
    assert_eq!(player.phase(), Phase::Won, "loose BSP route reaches exit");
    assert_eq!(player.stats().level_completions, 1);
}

#[test]
fn changed_bytes_rejected_even_when_same_bsp_still_imports() {
    let dir = temp_dir();
    let source = dir.join("map.bsp");
    let slot = dir.join("slot");
    let mut bytes = std::fs::read(fixture("parallax.bsp")).unwrap();
    std::fs::write(&source, &bytes).unwrap();
    let config = options(
        Some(LevelRequest::BspFile {
            path: source.to_string_lossy().into_owned(),
        }),
        11,
    );
    let player = Player::new(&config).unwrap();
    bytes.extend_from_slice(b"trailing bytes");
    std::fs::write(&source, &bytes).unwrap();
    player.save(&slot).unwrap();
    let mut other = Player::new(&config).unwrap();
    assert!(other.load(&slot).unwrap_err().contains("content mismatch"));
    assert!(other.save(&slot).is_err());
    assert!(other.save(&source).is_err());
    assert_eq!(std::fs::read(&source).unwrap(), bytes);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rift_station_short_replay_and_failed_loads_are_nonmutating() {
    let inputs = (0..90)
        .map(|tick| PlayerInput {
            move_z: if tick < 60 { 1.0 } else { 0.0 },
            turn: if tick % 20 < 10 { 0.15 } else { -0.15 },
            fire: tick % 17 == 0,
            ..Default::default()
        })
        .collect::<Vec<_>>();
    checkpoint_resume(None, 0x5253_5441_5449_4f4e, &inputs);

    let dir = temp_dir();
    let checkpoint = dir.join("checkpoint.ozma");
    let corrupt = dir.join("corrupt.ozma");
    let mismatch = dir.join("mismatch.ozma");
    let mut source = Player::new(&options(None, 8)).unwrap();
    for input in &inputs[..35] {
        source.tick(*input);
    }
    source.save(&checkpoint).unwrap();
    let other = LevelRequest::BspFile {
        path: fixture("parallax.bsp").to_string_lossy().into_owned(),
    };
    Player::new(&options(Some(other), 9))
        .unwrap()
        .save(&mismatch)
        .unwrap();
    let mut target = Player::new(&options(None, 7)).unwrap();
    target.tick(PlayerInput {
        move_z: 1.0,
        ..Default::default()
    });
    let before = target.state_digest();
    std::fs::write(&corrupt, b"not a checkpoint").unwrap();
    assert!(target.load(&corrupt).is_err());
    assert_eq!(target.state_digest(), before);
    assert!(target.load(&mismatch).is_err());
    assert_eq!(target.state_digest(), before);
    // Even a checksum-valid file must be rejected if replay diverges.
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&checkpoint).unwrap()).unwrap();
    let mut bad = ozma_native::save::Checkpoint::read(
        &checkpoint,
        saved["content"].as_str().unwrap(),
        saved["rules"].as_str().unwrap(),
    )
    .unwrap();
    bad.inputs[0].jump = true;
    bad.inputs[0].move_z = -1.;
    bad.write(&checkpoint).unwrap();
    assert!(target
        .load(&checkpoint)
        .unwrap_err()
        .contains("state mismatch"));
    assert_eq!(target.state_digest(), before);
    bad.rules = "a".repeat(64);
    let wrong_rules = dir.join("rules.ozma");
    bad.write(&wrong_rules).unwrap();
    assert!(target
        .load(&wrong_rules)
        .unwrap_err()
        .contains("rules mismatch"));
    assert_eq!(target.state_digest(), before);
    std::fs::remove_dir_all(dir).unwrap();
}
