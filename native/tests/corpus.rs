mod common;

use ozma_native::app::{LevelRequest, Options, Player};
use ozma_native::compat::inspect;
use ozma_native::types::Phase;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

fn fixtures() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn digest(path: &Path) -> String {
    format!("{:x}", Sha256::digest(std::fs::read(path).unwrap()))
}

fn source_paths() -> Vec<PathBuf> {
    let root = fixtures();
    [
        "original_room_catalogue.pwad",
        "original_resource_catalogue.pak",
        "relay_lock.pwad",
        "parallax.bsp",
        "parallax.pak",
        "parallax.wad2",
        "corpus/unsupported.pwad",
        "corpus/unsupported.bsp",
        "corpus/missing.pwad",
    ]
    .into_iter()
    .map(|name| root.join(name))
    .collect()
}

#[test]
fn committed_corpus_is_catalogued_read_only_and_playable_routes_win_once() {
    let paths = source_paths();
    let before: Vec<_> = paths
        .iter()
        .map(|path| (path.clone(), std::fs::read(path).unwrap()))
        .collect();
    let rows_by_path: Vec<_> = paths
        .iter()
        .map(|path| {
            let rows = inspect(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            (path.clone(), rows)
        })
        .collect();

    let playable: Vec<_> = rows_by_path
        .iter()
        .flat_map(|(path, rows)| {
            rows.iter()
                .filter(|row| row.status == "playable")
                .map(move |row| (path, row))
        })
        .collect();
    assert_eq!(
        playable.len(),
        3,
        "exactly the relay and two Parallax forms play"
    );

    for (path, row) in &playable {
        let expected = digest(path);
        assert_eq!(row.sha256, expected, "source digest for {}", path.display());
        let (request, trace_name) = if path.ends_with("relay_lock.pwad") {
            (
                LevelRequest::SectorWad {
                    path: path.to_string_lossy().into_owned(),
                    map: "MAP01".into(),
                },
                "relay_lock_route.trace",
            )
        } else if path.ends_with("parallax.bsp") {
            (
                LevelRequest::BspFile {
                    path: path.to_string_lossy().into_owned(),
                },
                "parallax_route.trace",
            )
        } else {
            (
                LevelRequest::BspPak {
                    path: path.to_string_lossy().into_owned(),
                    entry: "maps/parallax.bsp".into(),
                },
                "parallax_route.trace",
            )
        };
        let trace = common::load_trace(&fixtures().join(format!("traces/{trace_name}")));
        assert_eq!(trace.dt, ozma_native::app::TICK);
        let mut player = Player::new(&Options {
            level: Some(request),
            seed: 19,
            ..Options::default()
        })
        .unwrap();
        assert_eq!(row.trace.as_deref(), Some(trace_name));
        let ticks = trace.inputs.len() as u64;
        for input in trace.inputs {
            player.tick(input);
        }
        println!(
            "{trace_name}: Won at {} of {ticks}",
            player.stats().sim_ticks
        );
        let expected = if trace_name == "relay_lock_route.trace" {
            (1422, 1422)
        } else {
            (843, 853)
        };
        assert_eq!((player.stats().sim_ticks, ticks), expected);
        assert_eq!(player.phase(), Phase::Won, "{}", path.display());
        assert_eq!(player.stats().level_completions, 1, "{}", path.display());
        player.tick(Default::default());
        assert_eq!(
            player.stats().level_completions,
            1,
            "terminal completion counted once"
        );
    }

    for (path, rows) in &rows_by_path {
        assert!(!rows.is_empty(), "{} has catalogue rows", path.display());
        for row in rows {
            assert_eq!(
                row.sha256,
                digest(path),
                "row digest for {}",
                path.display()
            );
            assert!(matches!(
                row.status.as_str(),
                "catalogued" | "viewable" | "playable"
            ));
        }
        if path.ends_with("unsupported.pwad")
            || path.ends_with("unsupported.bsp")
            || path.ends_with("missing.pwad")
        {
            assert!(rows
                .iter()
                .all(|row| row.status == "viewable" && row.triangles > 0 && row.trace.is_none()));
        }
    }
    let unsupported = &rows_by_path
        .iter()
        .find(|(p, _)| p.ends_with("unsupported.bsp"))
        .unwrap()
        .1;
    assert!(unsupported.iter().any(|row| row
        .unsupported
        .iter()
        .any(|v| v.contains("trigger_unsupported"))));
    let missing = &rows_by_path
        .iter()
        .find(|(p, _)| p.ends_with("missing.pwad"))
        .unwrap()
        .1;
    assert!(missing.iter().any(|row| row
        .missing
        .iter()
        .any(|v| v.to_ascii_uppercase().contains("PNAMES"))));
    let wad2 = &rows_by_path
        .iter()
        .find(|(p, _)| p.ends_with("parallax.wad2"))
        .unwrap()
        .1;
    assert_eq!(wad2.len(), 1, "WAD2 is one resource catalogue row");
    assert_ne!(wad2[0].status, "playable");
    let loose = &rows_by_path
        .iter()
        .find(|(p, _)| p.ends_with("parallax.bsp"))
        .unwrap()
        .1;
    assert!(loose.iter().any(|row| row.entry.is_empty()));
    assert!(rows_by_path
        .iter()
        .find(|(p, _)| p.ends_with("relay_lock.pwad"))
        .unwrap()
        .1
        .iter()
        .any(|row| row.entry == "MAP01"));
    assert!(rows_by_path
        .iter()
        .find(|(p, _)| p.ends_with("parallax.pak"))
        .unwrap()
        .1
        .iter()
        .any(|row| row.entry == "maps/parallax.bsp"));
    assert!(rows_by_path
        .iter()
        .any(|(path, rows)| path.ends_with("unsupported.pwad")
            && rows
                .iter()
                .any(|row| row.unsupported.iter().any(|s| s == "line 999"))));

    for (path, bytes) in before {
        assert_eq!(
            std::fs::read(&path).unwrap(),
            bytes,
            "inspection mutated {}",
            path.display()
        );
    }
}
