mod common;
use ozma_native::{
    author::Document,
    types::{Phase, PlayerInput},
};
use std::path::{Path, PathBuf};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}
fn replay(doc: &Document, inputs: &[PlayerInput]) -> Phase {
    let mut game = doc.play();
    for input in inputs {
        game.step(*input, 1.0 / 60.0);
    }
    game.phase()
}
fn check(path: &Path, entry: Option<&str>, trace_name: &str, exit_label: &str) {
    let before = std::fs::read(path).unwrap();
    let mut doc = Document::open(path, entry).unwrap();
    let inputs = common::load_trace(&fixture(&format!("traces/{trace_name}")));
    assert_eq!(
        replay(&doc, &inputs.inputs),
        Phase::Won,
        "fixture baseline should complete recorded route"
    );
    let index = doc
        .triggers()
        .iter()
        .position(|label| label.contains(exit_label))
        .expect("displayed exit trigger");
    doc.toggle(index);
    assert!(
        doc.triggers()[index].contains("disabled"),
        "toggle follows the displayed trigger index"
    );
    assert_eq!(
        replay(&doc, &inputs.inputs),
        Phase::Playing,
        "disabled exit must block recorded completion"
    );
    let mut runtime = doc.play();
    runtime.reset(1);
    // Reset must preserve the authoring change in a newly cloned runtime.
    for input in inputs.inputs {
        runtime.step(input, inputs.dt);
    }
    assert_eq!(runtime.phase(), Phase::Playing);
    assert_eq!(
        std::fs::read(path).unwrap(),
        before,
        "opening and replaying never modifies the source"
    );
}
#[test]
fn pinned_sector_document_replays_and_edits_exit_trigger() {
    check(
        &fixture("relay_lock.pwad"),
        Some("MAP01"),
        "relay_lock_route.trace",
        "special 11",
    );
}
#[test]
fn pinned_bsp_document_replays_and_edits_exit_trigger() {
    check(
        &fixture("parallax.pak"),
        Some("maps/parallax.bsp"),
        "parallax_route.trace",
        "trigger_changelevel",
    );
}
