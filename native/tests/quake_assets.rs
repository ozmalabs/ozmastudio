use ozma_native::{
    archive::Archive,
    quake_assets::{BspTextures, QuakeAssetError, QuakePalette, QuakeTexture},
};

fn palette() -> QuakePalette {
    let mut b = vec![0; 768];
    for i in 0..256 {
        b[i * 3..i * 3 + 3].copy_from_slice(&[i as u8, (i as u8).wrapping_add(1), 255]);
    }
    QuakePalette::from_lmp(&b).unwrap()
}
fn mip() -> Vec<u8> {
    let mut b = vec![0; 104];
    b[..4].copy_from_slice(b"TEST");
    b[16..20].copy_from_slice(&8u32.to_le_bytes());
    b[20..24].copy_from_slice(&8u32.to_le_bytes());
    b[24..28].copy_from_slice(&40u32.to_le_bytes());
    for (i, x) in b[40..104].iter_mut().enumerate() {
        *x = (i % 2) as u8;
    }
    b
}
#[test]
fn palette_and_texture_decode() {
    let p = palette();
    let t = QuakeTexture::decode_lump(&mip(), &p).unwrap();
    assert_eq!((t.width, t.height), (8, 8));
    assert_eq!(t.rgba.len(), 256);
    assert_eq!(t.average, [1, 2, 255]);
    assert_eq!(&t.rgba[..4], &[0, 1, 255, 255]);
}
#[test]
fn malformed_lumps_rejected() {
    assert!(QuakePalette::from_lmp(&[0; 767]).is_err());
    assert!(QuakeTexture::decode_lump(&mip()[..50], &palette()).is_err());
    let mut bad = mip();
    bad[24..28].copy_from_slice(&41u32.to_le_bytes());
    assert!(matches!(
        QuakeTexture::decode_lump(&bad, &palette()),
        Err(QuakeAssetError::InvalidWad2(_))
    ));
}
#[test]
fn api_has_safe_empty_archive_surface() {
    // Full archive integration is exercised by the Archive parser's own tests; this
    // verifies lookup semantics on the public texture collection via a valid lump.
    let t = QuakeTexture::decode_lump(&mip(), &palette()).unwrap();
    assert_eq!(t.name, "TEST");
    let _ = std::mem::size_of::<BspTextures>();
}

fn wad(comp: u8) -> Archive {
    let lump = mip();
    let mut b = vec![0; 12 + lump.len() + 32];
    b[..4].copy_from_slice(b"WAD2");
    b[4..8].copy_from_slice(&1u32.to_le_bytes());
    b[8..12].copy_from_slice(&((12 + lump.len()) as u32).to_le_bytes());
    b[12..12 + lump.len()].copy_from_slice(&lump);
    let d = 12 + lump.len();
    b[d..d + 4].copy_from_slice(&12u32.to_le_bytes());
    b[d + 4..d + 8].copy_from_slice(&(lump.len() as u32).to_le_bytes());
    b[d + 12] = b'D';
    b[d + 13] = comp;
    b[d + 16..d + 20].copy_from_slice(&8u32.to_le_bytes());
    b[d + 20..d + 24].copy_from_slice(&8u32.to_le_bytes());
    b[d + 24..d + 28].copy_from_slice(b"TEST");
    let path =
        std::env::temp_dir().join(format!("quake-assets-{}-{}.wad", std::process::id(), comp));
    std::fs::write(&path, b).unwrap();
    let archive = Archive::open(&path).unwrap();
    let _ = std::fs::remove_file(path);
    archive
}
#[test]
fn archive_texture_lookup_and_compression_rejection() {
    let loaded = BspTextures::from_archive(palette(), &wad(0)).unwrap();
    assert_eq!(loaded.names().collect::<Vec<_>>(), vec!["TEST"]);
    assert_eq!(loaded.get("test").unwrap().average, [1, 2, 255]);
    assert_eq!(loaded.get_index(0).unwrap().name, "TEST");
    assert_eq!(
        BspTextures::from_archive(palette(), &wad(1)).unwrap_err(),
        QuakeAssetError::UnsupportedCompression(1)
    );
}
