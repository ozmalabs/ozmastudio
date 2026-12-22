#[allow(dead_code)]
#[path = "../src/archive.rs"]
mod archive;

use archive::{Archive, ArchiveError};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

fn temp(bytes: &[u8]) -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "ozma-archive-{}-{}.wad",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::write(&p, bytes).unwrap();
    p
}
fn put32(b: &mut [u8], p: usize, v: u32) {
    b[p..p + 4].copy_from_slice(&v.to_le_bytes());
}

#[test]
fn reads_wad_directory_keeps_duplicates_and_map_groups() {
    let mut b = vec![0u8; 12 + 3 * 16 + 4];
    b[..4].copy_from_slice(b"PWAD");
    put32(&mut b, 4, 3);
    put32(&mut b, 8, 12);
    b[12 + 16 + 8..12 + 16 + 16].copy_from_slice(b"MAP01\0\0\0");
    b[12 + 32 + 8..12 + 32 + 16].copy_from_slice(b"THINGS\0\0");
    put32(&mut b, 12 + 16, 44);
    put32(&mut b, 12 + 16 + 4, 0);
    put32(&mut b, 12 + 32, 44);
    put32(&mut b, 12 + 32 + 4, 0);
    let p = temp(&b);
    let a = Archive::open(&p).unwrap();
    assert_eq!(a.list().len(), 3);
    assert_eq!(a.list()[2].map_group.as_deref(), Some("MAP01"));
    assert_eq!(a.read_bounded(1, 1).unwrap(), b"");
    fs::remove_file(p).unwrap();
}
#[test]
fn rejects_truncation_and_bad_directory() {
    let p = temp(b"WAD2\0");
    assert!(matches!(Archive::open(&p), Err(ArchiveError::Truncated(_))));
    fs::remove_file(p).unwrap();
    let mut b = vec![0; 12];
    b[..4].copy_from_slice(b"IWAD");
    put32(&mut b, 4, 1);
    put32(&mut b, 8, u32::MAX);
    let p = temp(&b);
    assert!(matches!(
        Archive::open(&p),
        Err(ArchiveError::InvalidDirectory(_))
    ));
    fs::remove_file(p).unwrap();
}
#[test]
fn pak_sorts_paths_and_rejects_traversal() {
    let mut b = vec![0u8; 12 + 64];
    b[..4].copy_from_slice(b"PACK");
    put32(&mut b, 4, 12);
    put32(&mut b, 8, 64);
    b[12..20].copy_from_slice(b"../bad\0\0");
    put32(&mut b, 12 + 56, 12);
    let p = temp(&b);
    assert!(matches!(
        Archive::open(&p),
        Err(ArchiveError::InvalidDirectory(_))
    ));
    fs::remove_file(p).unwrap();
}
