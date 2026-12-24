use ozma_native::bsp::BspMap;

fn put32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend(value.to_le_bytes());
}

/// Original minimal BSP29: one floor quad, one model, two entities.
pub fn minimal_bsp() -> Vec<u8> {
    let mut lumps: Vec<Vec<u8>> = (0..15).map(|_| Vec::new()).collect();
    lumps[0] = b"{\n\"classname\" \"worldspawn\"\n}\n{\n\"classname\" \"info_player_start\"\n\"origin\" \"1 2 3\"\n\"angle\" \"90\"\n}".to_vec();
    for value in [0f32, 0., 1., 0.] {
        put32(&mut lumps[1], value.to_bits());
    }
    put32(&mut lumps[1], 0); // dplane_t type
    for vertex in [[0f32, 0., 0.], [10., 0., 0.], [10., 0., 10.], [0., 0., 10.]] {
        for value in vertex {
            put32(&mut lumps[3], value.to_bits());
        }
    }
    for edge in [[0u16, 1], [1, 2], [2, 3], [3, 0]] {
        for value in edge {
            lumps[12].extend(value.to_le_bytes());
        }
    }
    for index in 0..4 {
        put32(&mut lumps[13], index);
    }
    lumps[6].resize(40, 0); // texinfo: miptex 0
    lumps[7].resize(20, 0);
    // BSP29 dface_t: planenum i16, side i16, firstedge i32, numedges i16,
    // texinfo i16, styles[4], lightofs i32.
    lumps[7][8..10].copy_from_slice(&4i16.to_le_bytes()); // numedges
    lumps[7][12..16].copy_from_slice(&[0, 255, 255, 255]); // style 0, no extra styles
    lumps[7][16..20].copy_from_slice(&(-1i32).to_le_bytes()); // no lightmap
    lumps[14].resize(64, 0);
    lumps[14][56..60].copy_from_slice(&0i32.to_le_bytes()); // firstface
    lumps[14][60..64].copy_from_slice(&1i32.to_le_bytes()); // numfaces
    let mut bytes = vec![0; 124];
    bytes[..4].copy_from_slice(&29i32.to_le_bytes());
    for (index, lump) in lumps.iter().enumerate() {
        let offset = bytes.len() as u32;
        bytes.extend(lump);
        let position = 4 + index * 8;
        bytes[position..position + 4].copy_from_slice(&offset.to_le_bytes());
        bytes[position + 4..position + 8].copy_from_slice(&(lump.len() as u32).to_le_bytes());
    }
    bytes
}

#[test]
fn parses_faces_entities_and_spawn() {
    let map = BspMap::from_bytes(&minimal_bsp()).unwrap();
    assert_eq!(map.to_triangles().len(), 2);
    assert_eq!(map.triangles_for_model(0).unwrap().len(), 2);
    assert_eq!(map.spawn().unwrap().0, [1., 2., 3.]);
    assert!((map.spawn().unwrap().1 - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    assert_eq!(map.bounds.unwrap().max, [10., 0., 10.]);
    assert_eq!(map.find_model(0), Some((0, 1)));
}

#[test]
fn accepts_one_terminator_and_mono_light_samples_only_in_range() {
    let mut bytes = minimal_bsp();
    let off = |b: &[u8], i: usize| {
        u32::from_le_bytes(b[4 + i * 8..8 + i * 8].try_into().unwrap()) as usize
    };
    let start = off(&bytes, 0);
    let end = off(&bytes, 1);
    let mut entities = bytes[start..end].to_vec();
    entities.push(0);
    let new = bytes.len() as u32;
    bytes[4..8].copy_from_slice(&new.to_le_bytes());
    bytes[8..12].copy_from_slice(&(entities.len() as u32).to_le_bytes());
    bytes.extend(entities);
    let face = off(&bytes, 7);
    bytes[face + 16..face + 20].copy_from_slice(&0i32.to_le_bytes());
    let light = bytes.len() as u32;
    bytes[68..72].copy_from_slice(&light.to_le_bytes());
    bytes[72..76].copy_from_slice(&1u32.to_le_bytes());
    assert!(BspMap::from_bytes(&bytes).is_err());
    bytes.push(97);
    assert_eq!(
        BspMap::from_bytes(&bytes).unwrap().face_lightmaps[0]
            .as_ref()
            .unwrap()
            .average(),
        [97; 3]
    );
    bytes[new as usize + 2] = 0;
    assert!(BspMap::from_bytes(&bytes).is_err());
}

#[test]
fn rejects_bad_input() {
    let mut bytes = minimal_bsp();
    bytes.truncate(12);
    assert!(BspMap::from_bytes(&bytes).is_err());
    let mut bytes = minimal_bsp();
    bytes[..4].copy_from_slice(&30i32.to_le_bytes());
    assert!(BspMap::from_bytes(&bytes).is_err());
    let mut bytes = minimal_bsp();
    bytes[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
    assert!(BspMap::from_bytes(&bytes).is_err());
    let mut bytes = minimal_bsp();
    let faces_offset =
        u32::from_le_bytes(bytes[4 + 7 * 8..4 + 7 * 8 + 4].try_into().unwrap()) as usize;
    bytes[faces_offset + 16..faces_offset + 20].copy_from_slice(&5i32.to_le_bytes());
    assert!(BspMap::from_bytes(&bytes).is_err());
    let mut bytes = minimal_bsp();
    let entities_offset = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    bytes[entities_offset] = b'x';
    assert!(BspMap::from_bytes(&bytes).is_err());
}
