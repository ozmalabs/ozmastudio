use ozma_native::archive::{resolve_mounts, Archive, ArchiveKind};
use ozma_native::bsp::BspMap;
use ozma_native::doom_assets::DoomAssets;
use ozma_native::quake_assets::{BspTextures, QuakePalette};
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

#[test]
fn sector_fixture_contains_decodable_palette_textures_sprites_and_sound() {
    let archive = Archive::open(fixture("relay_lock.pwad")).unwrap();
    let assets = DoomAssets::from_archive(&archive).unwrap();
    assert_eq!(assets.palette(0).unwrap()[1], [38, 54, 69]);
    assert_eq!(assets.palette(13).unwrap()[1], [38, 54, 69]);
    assert_eq!(assets.patches(), &["OZAPAT1", "OZAPAT2"]);
    let wall = assets.texture("OZAWALL0").unwrap();
    assert_eq!((wall.width, wall.height), (4, 4));
    assert!(wall.pixels.iter().all(Option::is_some));
    assert_eq!(wall.pixels[0], Some([38, 54, 69]));
    assert!(assets.texture("ozadeck").is_some());
    let sprite = assets.sprite("OZMSA1").unwrap();
    assert_eq!((sprite.width, sprite.height), (4, 4));
    assert_eq!(sprite.pixels[0], Some([64, 222, 230]));
    let sound = assets.sound("DSOZMAT").unwrap();
    assert_eq!(sound.sample_rate, 11_025);
    assert_eq!(sound.samples.len(), 32);
    assert!(sound.samples.iter().all(|sample| *sample >= 120));
}

#[test]
fn bsp_fixture_loads_lightmaps_visibility_hulls_and_wad2_textures() {
    let map = BspMap::from_bytes(&std::fs::read(fixture("parallax.bsp")).unwrap()).unwrap();
    assert_eq!(map.planes.len(), 1);
    assert_eq!(map.nodes.len(), 1);
    assert_eq!(map.nodes[0].children, [-2, -1]);
    assert_eq!(map.nodes[0].face_count as usize, 19);
    assert_eq!(map.leaves.len(), 2);
    assert_eq!(map.clipnodes.len(), 3);
    assert!(map.clipnodes.iter().all(|node| node.children == [-1, -2]));
    assert_eq!(map.texinfos.len(), 5);
    assert_eq!(map.face_lightmaps.len(), 26);
    assert!(map.face_lightmaps.iter().all(Option::is_some));
    assert_eq!(map.face_lightmaps[0].as_ref().unwrap().average()[1], 160);
    assert_eq!(map.face_lightmaps[1].as_ref().unwrap().average()[1], 80);
    assert_eq!(map.visible_leaves(1).unwrap(), vec![1]);
    assert_eq!(map.visible_leaves(0).unwrap(), vec![1]); // no PVS row: all non-solid leaves
    assert_eq!(map.hull_contents(0, 0, [100.0, 100.0, 10.0]).unwrap(), 0);
    assert_eq!(map.hull_contents(0, 0, [-10.0, 100.0, 10.0]).unwrap(), -2);
    assert_eq!(map.hull_contents(0, 1, [100.0, 100.0, 10.0]).unwrap(), -1);
    assert_eq!(map.hull_contents(0, 1, [-10.0, 100.0, 10.0]).unwrap(), -2);
    assert_eq!(map.model_heads[0], [0, 0, 1, 2]);
    assert_eq!(map.model_heads[1], [-1; 4]);

    let pak = Archive::open(fixture("parallax.pak")).unwrap();
    let palette_entry = pak
        .list()
        .iter()
        .find(|entry| entry.path.as_deref() == Some("gfx/palette.lmp"))
        .unwrap();
    let palette =
        QuakePalette::from_lmp(pak.read_bounded(palette_entry.index, 768).unwrap()).unwrap();
    assert_eq!(palette.color(1), [38, 54, 69]);
    let packed_wad2 = pak
        .list()
        .iter()
        .find(|entry| entry.path.as_deref() == Some("textures/parallax.wad2"))
        .unwrap();
    assert_eq!(
        pak.read_bounded(packed_wad2.index, 4096).unwrap(),
        std::fs::read(fixture("parallax.wad2")).unwrap().as_slice()
    );
    let wad2 = Archive::open(fixture("parallax.wad2")).unwrap();
    let textures = BspTextures::from_archive(palette.clone(), &wad2).unwrap();
    let wall = textures.get("ozawall0").unwrap();
    assert_eq!((wall.width, wall.height), (16, 16));
    assert_eq!(wall.rgba.len(), 16 * 16 * 4);
    assert!(wall.average.iter().all(|channel| *channel > 0));
    let nested = BspTextures::from_pak_entry(palette, &pak, "textures/parallax.wad2").unwrap();
    assert_eq!(nested.get("OZAWALL0").unwrap().average, wall.average);
    assert_eq!(nested.get("OZAWALL0").unwrap().rgba, wall.rgba);
}
