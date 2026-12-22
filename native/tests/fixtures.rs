use ozma_native::archive::{resolve_mounts, Archive, ArchiveKind};
use ozma_native::bsp::BspMap;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

#[test]
fn original_pwad_fixture_is_catalogue_only_and_not_a_complete_map() {
    let archive = Archive::open(fixture("original_room_catalogue.pwad")).unwrap();
    assert_eq!(archive.kind(), ArchiveKind::Wad);
    assert_eq!(archive.list().len(), 6);
    assert_eq!(archive.list()[0].name, "MAP01");
    assert_eq!(archive.list()[1].map_group.as_deref(), Some("MAP01"));
    assert!(!archive.summary().map_lumps_complete);
    assert_eq!(archive.read_bounded(0, 0).unwrap(), b"");
    let things = archive.read_bounded(1, 10).unwrap();
    assert_eq!(things.len(), 10);
    assert!(archive.read_bounded(1, 9).is_err());
}

#[test]
fn original_pak_fixture_preserves_sorted_paths_and_header_seed() {
    let archive = Archive::open(fixture("original_resource_catalogue.pak")).unwrap();
    assert_eq!(archive.kind(), ArchiveKind::Pak);
    assert!(!archive.summary().map_lumps_complete);
    let paths: Vec<_> = archive
        .list()
        .iter()
        .map(|entry| entry.path.as_deref().unwrap())
        .collect();
    assert_eq!(
        paths,
        [
            "README.txt",
            "gfx/original.meta",
            "maps/original_atrium.bsp",
            "palette/original.pal"
        ]
    );
    let bsp = archive
        .list()
        .iter()
        .find(|entry| entry.path.as_deref() == Some("maps/original_atrium.bsp"))
        .unwrap();
    let header = archive.read_bounded(bsp.index, 124).unwrap();
    assert_eq!(&header[..4], &29i32.to_le_bytes());
    assert_eq!(header.len(), 124);
    assert_eq!(
        archive
            .read_bounded(
                archive
                    .list()
                    .iter()
                    .find(|entry| entry.name == "original.pal")
                    .unwrap()
                    .index,
                768
            )
            .unwrap()
            .len(),
        768
    );
    let mounts = resolve_mounts(&[archive]);
    assert_eq!(mounts.len(), 4);
}

#[test]
fn original_bsp_fixture_loads_loose_and_from_pak_identically() {
    let loose_bytes = std::fs::read(fixture("parallax.bsp")).unwrap();
    let loose = BspMap::from_bytes(&loose_bytes).unwrap();
    let pak = Archive::open(fixture("parallax.pak")).unwrap();
    let packed = BspMap::from_pak(&pak, "maps/parallax.bsp").unwrap();
    assert_eq!(loose.triangles, packed.triangles);
    assert_eq!(loose.models, vec![(0, 19), (19, 7)]);
    assert_eq!(loose.triangles_for_model(0).unwrap().len(), 36);
    assert_eq!(loose.triangles_for_model(1).unwrap().len(), 14);
    assert_eq!(loose.bounds.unwrap().min, [0., 0., 0.]);
    assert_eq!(loose.bounds.unwrap().max, [768., 640., 384.]);
    let spawn = loose.spawn().unwrap();
    assert_eq!(spawn.0, [96., 48., 24.]);
    assert!(loose
        .entities
        .iter()
        .any(|entity| entity.get("classname") == Some("func_door")
            && entity.get("targetname") == Some("rise")));
    assert!(loose
        .entities
        .iter()
        .any(|entity| entity.get("classname") == Some("trigger_changelevel")));
    assert!(BspMap::from_pak(&pak, "maps/missing.bsp").is_err());
}
