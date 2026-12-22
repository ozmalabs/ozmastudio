use ozma_native::{
    cooked::{export_cooked_view, load_cooked_view, mesh_digest},
    types::{Camera, Triangle},
};
use sha2::Digest;

#[test]
fn shared_manifest_vectors() {
    for v in serde_json::from_str::<Vec<serde_json::Value>>(include_str!(
        "vectors/cooked-view-v1-positive.json"
    ))
    .unwrap()
    {
        let raw = serde_json::to_vec(&v).unwrap();
        assert_eq!(
            mesh_digest(&raw, &["flat-mesh/v1", "perspective/v1"]).unwrap(),
            v["mesh"]["sha256"]
        );
    }
    for v in serde_json::from_str::<Vec<serde_json::Value>>(include_str!(
        "vectors/cooked-view-v1-negative.json"
    ))
    .unwrap()
    {
        let envelope = &v["envelope"];
        assert!(
            mesh_digest(
                &serde_json::to_vec(envelope).unwrap(),
                &["flat-mesh/v1", "perspective/v1"]
            )
            .is_err(),
            "{}",
            v["case"]
        );
    }
}

#[test]
fn export_roundtrip_and_malformed_binary() {
    let folder = std::env::temp_dir().join(format!("cooked-test-{}", std::process::id()));
    let camera = Camera {
        position: [0.; 3],
        yaw: 0.,
        pitch: 0.,
        fov_y_deg: 76.,
    };
    let tri = Triangle {
        points: [[0., 0., 1.], [1., 0., 1.], [0., 1., 1.]],
        color: [1., 0., 0.],
        emissive: 0.,
    };
    export_cooked_view(&folder, &camera, &[tri], 640, 480, "test-room").unwrap();
    let scene = std::fs::read(folder.join("scene.json")).unwrap();
    let path = std::fs::read_dir(&folder)
        .unwrap()
        .filter_map(Result::ok)
        .find(|e| e.path().extension().is_some_and(|x| x == "bin"))
        .unwrap()
        .path();
    let bin = std::fs::read(path).unwrap();
    let result = load_cooked_view(&scene, &bin, &["flat-mesh/v1", "perspective/v1"]).unwrap();
    assert_eq!(
        (result.width, result.height, result.triangles.len()),
        (640, 480, 1)
    );
    assert!(load_cooked_view(
        &scene,
        &bin[..bin.len() - 1],
        &["flat-mesh/v1", "perspective/v1"]
    )
    .is_err());
    assert!(load_cooked_view(&scene, &bin, &["flat-mesh/v1"]).is_err());
    let mut malformed = bin.clone();
    malformed[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
    assert!(load_cooked_view(&scene, &malformed, &["flat-mesh/v1", "perspective/v1"]).is_err());
    let digest = format!("{:x}", sha2::Sha256::digest(&malformed));
    let manifest: serde_json::Value = serde_json::from_slice(&scene).unwrap();
    let mut manifest = manifest;
    manifest["mesh"]["sha256"] = digest.into();
    assert!(load_cooked_view(
        &serde_json::to_vec(&manifest).unwrap(),
        &malformed,
        &["flat-mesh/v1", "perspective/v1"]
    )
    .is_err());
    let _ = std::fs::remove_dir_all(folder);
}
