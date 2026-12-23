mod common;
use ozma_native::{
    editor::Editor,
    types::{Phase, PlayerInput},
};
use std::{fs, path::PathBuf};
use winit::keyboard::KeyCode::*;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

#[test]
fn gpu_viewport_shows_edits_and_returns_from_play() {
    let mut renderer = ozma_native::render::Renderer::new_headless().unwrap();
    renderer.resize(800, 480);
    for (file, entry) in [("parallax.bsp", None), ("relay_lock.pwad", Some("MAP01"))] {
        let mut e = Editor::open(&fixture(file), entry, 7, None).unwrap();
        let mut render = |editor: &Editor| {
            let (view, panel) = editor.frame();
            renderer.set_inspector(panel);
            let pixels = renderer.render_offscreen(&view).unwrap();
            // Compare only the perspective viewport, not changed HUD labels.
            pixels
                .chunks_exact(800 * 4)
                .flat_map(|row| row[400 * 4..].iter().copied())
                .collect::<Vec<_>>()
        };
        let base = render(&e);
        for key in [KeyC, KeyV] {
            e.command(key);
            assert!(base != render(&e), "{file} {key:?} overlay is invisible");
            e.command(key);
        }
        e.command(Digit3);
        for _ in 0..10 {
            e.command(Enter);
            if base != render(&e) {
                break;
            }
            e.command(ArrowDown);
        }
        let edited = render(&e);
        assert!(edited != base, "material replacement invisible");
        e.command(F5);
        assert!(edited != render(&e));
        e.command(F5);
        assert!(edited == render(&e));
    }
}

#[test]
fn inspect_edit_play_stop_and_reopen() {
    let root = std::env::temp_dir().join(format!("ozma-studio-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    for (name, entry, trace, exit) in [
        (
            "relay_lock.pwad",
            Some("MAP01"),
            "relay_lock_route.trace",
            "special 11",
        ),
        (
            "parallax.bsp",
            None,
            "parallax_route.trace",
            "trigger_changelevel",
        ),
        (
            "parallax.pak",
            Some("maps/parallax.bsp"),
            "parallax_route.trace",
            "trigger_changelevel",
        ),
    ] {
        let path = root.join(name);
        let original = fs::read(fixture(name)).unwrap();
        fs::write(&path, &original).unwrap();
        let overlay = root.join(format!("{name}.json"));
        let open = || Editor::open(&path, entry, 19, Some(overlay.clone()));
        let mut e = open().unwrap();
        assert!(e.frame().1.unwrap()[2].contains("READ ONLY"));
        e.command(Digit2);
        assert!(e.frame().1.unwrap()[3].starts_with("    "));
        let source = e.frame().0;
        for key in [KeyC, KeyV] {
            e.command(key);
            assert_ne!(e.frame().0.triangles, source.triangles);
            e.command(key);
        }
        e.command(Digit3);
        e.command(Enter);
        let edited = e.frame().0.triangles;
        assert_ne!(edited, source.triangles);
        e.command(Digit4);
        let index = e
            .game()
            .triggers()
            .iter()
            .position(|l| l.contains(exit))
            .unwrap();
        for _ in 0..index {
            e.command(ArrowDown);
        }
        for _ in 0..8 {
            e.command(BracketRight);
        }
        e.command(Enter);
        assert!(e.frame().1.unwrap()[2 + index].contains("disabled"));
        e.step(
            PlayerInput {
                move_z: 1.,
                turn: 1.,
                ..Default::default()
            },
            0.2,
        );
        let editor_eye = e.frame().0.camera.position;
        assert_ne!(editor_eye, source.camera.position);
        assert_eq!(e.game().stats().sim_ticks, 0);
        e.save().unwrap();
        let saved = fs::read(&overlay).unwrap();
        let recording = common::load_trace(&fixture(&format!("traces/{trace}")));
        // Removing the input file must not break preview, reset, or Stop.
        let moved = root.join("unmounted");
        fs::rename(&path, &moved).unwrap();
        e.command(F5);
        assert!(e.frame().1.is_none());
        assert_eq!(e.frame().0.camera.position, source.camera.position);
        assert_eq!(e.frame().0.triangles, edited);
        assert!(e.save().is_err());
        e.command(Enter); // editor controls are disarmed while playing
        for &input in &recording.inputs {
            e.step(input, recording.dt);
        }
        assert_eq!(e.game().phase(), Phase::Playing);
        assert!(e.game().stats().pickups >= 2);
        e.command(F5);
        assert_eq!(e.frame().0.camera.position, editor_eye);
        assert_eq!(e.frame().0.triangles, edited);
        assert_eq!(e.game().stats().pickups, 0);
        assert!(e.frame().1.unwrap()[2 + index].contains("disabled"));
        fs::rename(moved, &path).unwrap();
        let mut restored = open().unwrap();
        assert_eq!(restored.frame().0.triangles, edited);
        assert!(restored.game().triggers()[index].contains("disabled"));
        restored.command(Digit4);
        for _ in 0..index {
            restored.command(ArrowDown);
        }
        restored.command(Enter);
        assert!(restored.game().triggers()[index].contains("+128"));
        restored.command(F5);
        for &input in &recording.inputs {
            restored.step(input, recording.dt);
        }
        assert_eq!(
            restored.game().phase(),
            Phase::Playing,
            "shifted exit must miss original route"
        );
        restored.command(F5);
        for _ in 0..8 {
            restored.command(BracketLeft);
        }
        restored.command(F5);
        for &input in &recording.inputs {
            restored.step(input, recording.dt);
        }
        assert_eq!(restored.game().phase(), Phase::Won);
        restored.command(F5);
        assert_eq!(restored.game().phase(), Phase::Playing);
        assert_eq!(fs::read(&overlay).unwrap(), saved);
        assert_eq!(fs::read(&path).unwrap(), original);
        assert!(Editor::open(&path, entry, 19, Some(path.clone())).is_err());
        fs::write(&overlay, b"external edit").unwrap();
        assert!(restored.save().is_err());
        assert_eq!(fs::read(&overlay).unwrap(), b"external edit");
        fs::write(&overlay, saved).unwrap();
        let mut changed = original;
        changed.push(0);
        fs::write(&path, changed).unwrap();
        assert!(open().err().unwrap().contains("mismatch"));
    }
    fs::remove_dir_all(root).unwrap();
}
