use ozma_native::archive::Archive;
use ozma_native::sector::{SectorError, SectorMap};
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name)
}

#[test]
fn relay_lock_imports_geometry_sectors_and_things() {
    let archive = Archive::open(fixture("relay_lock.pwad")).unwrap();
    let map = SectorMap::from_archive(&archive, "MAP01").unwrap();
    assert_eq!(map.map_name, "MAP01");
    assert_eq!(map.sectors.len(), 8);
    assert_eq!(map.things.len(), 6);
    assert_eq!(map.spawn(), Some([64.0, 0.0, 96.0]));
    assert_eq!(map.bounds(), Some(([0.0, 0.0, 0.0], [800.0, 256.0, 576.0])));
    assert_eq!(map.point_sector(100.0, 100.0), Some(0));
    assert_eq!(map.point_sector(280.0, 96.0), Some(1));
    assert_eq!(map.point_sector(528.0, 96.0), Some(4));
    assert_eq!(map.point_sector(700.0, 150.0), Some(5));
    assert_eq!(map.point_sector(650.0, 300.0), Some(6));
    assert_eq!(map.point_sector(700.0, 500.0), Some(7));

    let triangles = map.to_triangles();
    assert!(
        triangles.len() > 60,
        "floors, ceilings and both-sided walls"
    );
    assert!(triangles.iter().all(|triangle| triangle
        .points
        .iter()
        .all(|point| point.iter().all(|value| value.is_finite()))));
    // Each one-sided wall has two triangles; the closed shutter is full height.
    let shutter = triangles.iter().any(|triangle| {
        triangle.points.iter().all(|point| point[0] == 512.0)
            && triangle.points.iter().any(|point| point[1] == 48.0)
            && triangle.points.iter().any(|point| point[1] == 160.0)
    });
    assert!(shutter, "closed shutter emits a blocking face");
    // Key-locked door and internal walk trigger retain source specials.
    assert!(map.linedefs.iter().any(|line| line.special == 32));
    assert!(map
        .linedefs
        .iter()
        .any(|line| line.special == 88 && line.tag == 7));
    assert!(map.linedefs.iter().any(|line| line.special == 11));
}

#[test]
fn moving_shutter_updates_render_geometry() {
    let archive = Archive::open(fixture("relay_lock.pwad")).unwrap();
    let mut map = SectorMap::from_archive(&archive, "MAP01").unwrap();
    assert!(map.update_sector_height(4, None, Some(156)));
    assert!(!map.update_sector_height(99, None, Some(100)));
    let triangles = map.to_triangles();
    // The blue shutter now leaves a clear 48..156 opening and only a 4-unit lintel remains.
    let opening_clear = !triangles.iter().any(|triangle| {
        triangle.points.iter().all(|point| point[0] == 512.0)
            && triangle.points.iter().any(|point| point[1] <= 100.0)
    });
    assert!(opening_clear);
    assert!(triangles.iter().any(|triangle| {
        triangle.points.iter().all(|point| point[0] == 512.0)
            && triangle.points.iter().any(|point| point[1] == 156.0)
            && triangle.points.iter().any(|point| point[1] == 160.0)
    }));
}

#[test]
fn parse_errors_and_catalogue_seed_are_bounded() {
    let archive = Archive::open(fixture("relay_lock.pwad")).unwrap();
    assert!(matches!(
        SectorMap::from_archive(&archive, "NOPE"),
        Err(SectorError::MissingMap(_))
    ));
    let seed = Archive::open(fixture("original_room_catalogue.pwad")).unwrap();
    let map = SectorMap::from_archive(&seed, "MAP01").unwrap();
    assert_eq!(map.sectors.len(), 1);
    assert!(!map.to_triangles().is_empty());
}
