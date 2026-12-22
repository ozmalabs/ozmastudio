use ozma_native::{archive::Archive, doom_assets::DoomAssets};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static ID: AtomicUsize = AtomicUsize::new(0);
fn wad(lumps: Vec<(&str, Vec<u8>)>) -> Archive {
    let mut b = vec![0; 12];
    b[..4].copy_from_slice(b"PWAD");
    let mut entries = Vec::new();
    for (n, d) in lumps {
        let off = b.len() as u32;
        b.extend(&d);
        entries.push((off, d.len() as u32, n));
    }
    let dir = b.len() as u32;
    let count = entries.len() as u32;
    for (off, len, n) in entries {
        b.extend(off.to_le_bytes());
        b.extend(len.to_le_bytes());
        let mut x = [0; 8];
        x[..n.len().min(8)].copy_from_slice(&n.as_bytes()[..n.len().min(8)]);
        b.extend(x);
    }
    b[4..8].copy_from_slice(&count.to_le_bytes());
    b[8..12].copy_from_slice(&dir.to_le_bytes());
    let p = std::env::temp_dir().join(format!(
        "ozma-doom-assets-{}-{}.wad",
        std::process::id(),
        ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::write(&p, b).unwrap();
    let a = Archive::open(&p).unwrap();
    let _ = fs::remove_file(&p);
    a
}
fn patch() -> Vec<u8> {
    let mut b = vec![2, 0, 2, 0, 0, 0, 0, 0];
    for o in [16u32, 23] {
        b.extend(o.to_le_bytes())
    }
    b.extend([0, 2, 0, 1, 1, 0, 255, 0, 2, 0, 2, 1, 0, 255]);
    b
}
fn fixture() -> Archive {
    let mut pal = vec![0; 14 * 768];
    pal[3..6].copy_from_slice(&[10, 20, 30]);
    pal[6..9].copy_from_slice(&[40, 50, 60]);
    let mut pn = 1u32.to_le_bytes().to_vec();
    let mut nm = [0; 8];
    nm[..5].copy_from_slice(b"PATCH");
    pn.extend(nm);
    let mut tx = 1u32.to_le_bytes().to_vec();
    tx.extend(8u32.to_le_bytes());
    let mut d = vec![0; 22];
    d[..8].copy_from_slice(b"TEX\0\0\0\0\0");
    d[12..14].copy_from_slice(&4u16.to_le_bytes());
    d[14..16].copy_from_slice(&4u16.to_le_bytes());
    d[20..22].copy_from_slice(&1u16.to_le_bytes());
    d.extend([0, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
    tx.extend(d);
    let mut s = 3u16.to_le_bytes().to_vec();
    s.extend(11025u16.to_le_bytes());
    s.extend(3u32.to_le_bytes());
    s.extend([128, 129, 130]);
    wad(vec![
        ("PLAYPAL", pal),
        ("PNAMES", pn),
        ("PATCH", patch()),
        ("TEXTURE1", tx),
        ("S_START", vec![]),
        ("TROOA1", patch()),
        ("S_END", vec![]),
        ("DSBEEP", s),
    ])
}
#[test]
fn decodes_synthetic_assets() {
    let a = fixture();
    let x = DoomAssets::from_archive(&a).unwrap();
    assert_eq!(x.palette(0).unwrap()[1], [10, 20, 30]);
    let t = x.texture("TEX").expect("synthetic texture");
    assert_eq!((t.width, t.height), (4, 4));
    assert_eq!(t.pixels[1], Some([40, 50, 60]));
    assert_eq!(t.pixels[0], Some([10, 20, 30]));
    assert_eq!(t.pixels[2], None);
    assert!(x.sprite("TROOA1").is_some());
    let snd = x.sound("DSBEEP").unwrap();
    assert_eq!(snd.sample_rate, 11025);
    assert_eq!(snd.samples, [128, 129, 130]);
}
#[test]
fn rejects_truncated_and_unbounded_assets() {
    let a = wad(vec![("PLAYPAL", vec![0; 767]), ("PNAMES", vec![0; 4])]);
    assert!(DoomAssets::from_archive(&a).is_err());
    let a = wad(vec![
        ("PLAYPAL", vec![0; 14 * 768]),
        ("PNAMES", u32::MAX.to_le_bytes().to_vec()),
    ]);
    assert!(DoomAssets::from_archive(&a).is_err());
}
#[test]
fn loads_relay_lock_asset_contract() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/relay_lock.pwad");
    let a = Archive::open(path).unwrap();
    let x = DoomAssets::from_archive(&a).unwrap();
    assert_eq!(x.palette(0).unwrap().len(), 256);
    let tex = x.texture("OZAWALL0").unwrap();
    assert_eq!((tex.width, tex.height), (4, 4));
    assert!(tex.pixels.iter().any(Option::is_some));
    assert!(x.sprite("OZMSA1").is_some());
    let snd = x.sound("DSOZMAT").unwrap();
    assert_eq!(snd.sample_rate, 11025);
    assert_eq!(snd.samples.len(), 32);
}
