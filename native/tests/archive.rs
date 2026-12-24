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
fn wad2_is_resource_archive_not_playable_level() {
    let mut b = vec![0u8; 12 + 32 + 4];
    b[..4].copy_from_slice(b"WAD2");
    put32(&mut b, 4, 1);
    put32(&mut b, 8, 12);
    let dir = 12;
    put32(&mut b, dir, 44);
    put32(&mut b, dir + 4, 4);
    b[dir + 8..dir + 10].copy_from_slice(&2u16.to_le_bytes());
    b[dir + 10..dir + 12].copy_from_slice(&2u16.to_le_bytes());
    b[dir + 12] = b'B';
    b[dir + 13] = 0;
    b[dir + 16..dir + 20].copy_from_slice(b"TEX1");
    b[44..48].copy_from_slice(b"TEST");
    let p = temp(&b);
    let a = Archive::open(&p).unwrap();
    assert_eq!(a.kind(), archive::ArchiveKind::Wad2);
    assert!(!a.summary().map_lumps_complete);
    assert_eq!(a.info(0).unwrap().width, Some(2));
    assert_eq!(a.read_bounded(0, 4).unwrap(), b"TEST");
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

fn wad(signature: &[u8; 4], lumps: &[(&str, &[u8])]) -> Vec<u8> {
    let directory = 12;
    let mut data_offset = directory + 16 * lumps.len();
    let mut bytes = vec![0u8; data_offset];
    bytes[..4].copy_from_slice(signature);
    put32(&mut bytes, 4, lumps.len() as u32);
    put32(&mut bytes, 8, directory as u32);
    for (index, (name, data)) in lumps.iter().enumerate() {
        let p = directory + 16 * index;
        put32(&mut bytes, p, data_offset as u32);
        put32(&mut bytes, p + 4, data.len() as u32);
        let mut encoded = [0u8; 8];
        let count = name.len().min(8);
        encoded[..count].copy_from_slice(&name.as_bytes()[..count]);
        bytes[p + 8..p + 16].copy_from_slice(&encoded);
        bytes.extend_from_slice(data);
        data_offset += data.len();
    }
    bytes
}

#[test]
fn corpus_preserves_duplicate_markers_without_merging_or_inventing_maps() {
    let path = temp(&wad(
        b"PWAD",
        &[
            ("MAPAA", b""),
            ("MAP01", b""),
            ("E1MX", b""),
            ("MAP01", b""),
        ],
    ));
    let rows = ozma_native::compat::inspect(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].index, rows[1].index), (Some(1), Some(3)));
    assert!(rows
        .iter()
        .all(|r| r.entry == "MAP01" && r.status == "catalogued" && r.reason.contains("ambiguous")));
}

#[test]
fn wad_stack_requires_one_base_and_overlays_shadow_in_order() {
    let base = temp(&wad(b"IWAD", &[("MAP01", &[1]), ("TEX", &[2])]));
    let overlay = temp(&wad(b"PWAD", &[("MAP01", &[3]), ("OTHER", &[4])]));
    let later = temp(&wad(b"PWAD", &[("MAP01", &[5])]));
    let base_archive = Archive::open(&base).unwrap();
    let overlay_archive = Archive::open(&overlay).unwrap();
    let later_archive = Archive::open(&later).unwrap();
    assert!(matches!(
        archive::resolve_wad_stack(&[overlay_archive.clone()]),
        Err(ArchiveError::MissingBase)
    ));
    assert!(matches!(
        archive::resolve_wad_stack(&[base_archive.clone(), base_archive.clone()]),
        Err(ArchiveError::MultipleBases)
    ));
    assert!(matches!(
        archive::resolve_wad_stack(&[base_archive.clone(), overlay_archive.clone()]),
        Ok(_)
    ));
    let stack =
        archive::resolve_wad_stack(&[overlay_archive, base_archive, later_archive]).unwrap();
    assert_eq!(stack.base, 1);
    assert_eq!(stack.overlays, vec![0, 2]);
    let map = stack
        .mounts
        .iter()
        .find(|mount| mount.name == "map01")
        .unwrap();
    assert_eq!(map.winner, 2);
    assert_eq!(map.shadowed, vec![1, 0]);
    assert!(map.precedence.contains("later mounted archive wins"));
    for p in [base, overlay, later] {
        fs::remove_file(p).unwrap();
    }
}

#[test]
fn policy_limits_reject_oversized_archives_lumps_and_entries() {
    let mut header = vec![0u8; 12];
    header[..4].copy_from_slice(b"PWAD");
    put32(&mut header, 4, archive::MAX_LUMPS + 1);
    put32(&mut header, 8, 12);
    let p = temp(&header);
    assert!(matches!(
        Archive::open(&p),
        Err(ArchiveError::Limit("lump count"))
    ));
    assert!(matches!(
        Archive::open_bounded(&p, 8),
        Err(ArchiveError::TooLarge(_))
    ));
    fs::remove_file(p).unwrap();

    let archive_bytes = wad(b"PWAD", &[("DATA", b"12345678")]);
    let p = temp(&archive_bytes);
    let a = Archive::open(&p).unwrap();
    assert!(matches!(
        a.read_bounded(0, 4),
        Err(ArchiveError::EntryTooLarge(8))
    ));
    assert_eq!(a.read_bounded(0, 8).unwrap(), b"12345678");
    assert!(matches!(
        a.read_bounded(4, 1),
        Err(ArchiveError::EntryNotFound(_))
    ));
    fs::remove_file(p).unwrap();

    let mut w = vec![0u8; 12 + 32 + 4];
    w[..4].copy_from_slice(b"WAD2");
    put32(&mut w, 4, 1);
    put32(&mut w, 8, 12);
    put32(&mut w, 12, 44);
    put32(&mut w, 16, 4);
    w[12 + 13] = 1;
    w[12 + 16..12 + 20].copy_from_slice(b"PACK");
    w[44..48].copy_from_slice(b"DATA");
    let p = temp(&w);
    let a = Archive::open(&p).unwrap();
    assert!(matches!(
        a.read_bounded(0, 4),
        Err(ArchiveError::UnsupportedCompression(1))
    ));
    fs::remove_file(p).unwrap();
}
