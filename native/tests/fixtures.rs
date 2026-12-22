use ozma_native::archive::{resolve_mounts, Archive, ArchiveKind};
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
