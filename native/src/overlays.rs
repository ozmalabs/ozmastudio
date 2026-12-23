//! Source-derived collision and visibility diagnostics for native editor views.
use crate::{
    bsp::BspMap,
    sector::SectorMap,
    types::{FrameView, Triangle},
};

// Imported BSP source [x,y,z] and Doom [x,y] are each 32 units per renderer metre.
fn bsp_view(p: [f32; 3]) -> [f32; 3] {
    [p[0] / 32.0, p[2] / 32.0, p[1] / 32.0]
}
fn sector_view(x: f32, y: f32, z: f32) -> [f32; 3] {
    [x / 32.0, y / 32.0, z / 32.0]
}
fn tint(frame: &mut FrameView, points: [[f32; 3]; 3], color: [u8; 3]) {
    // A tiny normal-directed lift avoids z-fighting against source faces.
    let a = points[0];
    let b = points[1];
    let c = points[2];
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-6);
    let len = len.copysign(
        (0..3)
            .map(|i| (frame.camera.position[i] - a[i]) * n[i])
            .sum::<f32>(),
    );
    let p = points.map(|p| {
        [
            p[0] + n[0] / len * 0.002,
            p[1] + n[1] / len * 0.002,
            p[2] + n[2] / len * 0.002,
        ]
    });
    frame.triangles.push(Triangle::new(p, color, 0.4));
}
fn bsp_leaf(map: &BspMap, point: [f32; 3]) -> Option<usize> {
    let mut id = *map.model_heads.first()?.first()?;
    for _ in 0..=map.nodes.len() {
        if id < 0 {
            return Some((!id) as usize);
        }
        let node = map.nodes.get(id as usize)?;
        let plane = map.planes.get(node.plane as usize)?;
        let d = (0..3).map(|i| plane.normal[i] * point[i]).sum::<f32>() - plane.dist;
        id = node.children[if d >= 0.0 { 0 } else { 1 }] as i32;
    }
    None
}

/// Append collision/visibility geometry and return short HUD diagnostics.
pub fn draw(
    frame: &mut FrameView,
    sector: Option<&SectorMap>,
    bsp: Option<&BspMap>,
    collision: bool,
    visibility: bool,
) -> String {
    let mut diagnostics = Vec::new();
    let base_len = frame.triangles.len();
    if let Some(map) = bsp {
        if visibility {
            if let Some(leaf) = bsp_leaf(
                map,
                [
                    frame.camera.position[0] * 32.0,
                    frame.camera.position[2] * 32.0,
                    frame.camera.position[1] * 32.0,
                ],
            ) {
                if let Ok(set) = map.visible_leaves(leaf) {
                    let mut faces = vec![None; map.face_triangles.len()];
                    for (i, l) in map.leaves.iter().enumerate() {
                        let visible = set.binary_search(&i).is_ok();
                        for face in map
                            .marksurfaces
                            .iter()
                            .skip(l.first_mark_surface as usize)
                            .take(l.mark_surfaces as usize)
                        {
                            faces[*face] = Some(visible || faces[*face].unwrap_or(false));
                        }
                    }
                    for (face, seen) in map.face_triangles.iter().zip(faces) {
                        let Some(seen) = seen else { continue };
                        for tri in face {
                            let points = tri.points.map(bsp_view);
                            if collision && crate::level_geom::is_wall(&Triangle { points, ..*tri })
                            {
                                continue;
                            }
                            tint(
                                frame,
                                points,
                                if seen { [40, 220, 110] } else { [230, 55, 45] },
                            );
                        }
                    }
                    diagnostics.push(format!(
                        "BSP PVS {}/{} leaves",
                        set.len(),
                        map.leaves.len().saturating_sub(1)
                    ));
                } else {
                    diagnostics.push("Invalid BSP visibility".into());
                }
            } else {
                diagnostics.push("No BSP camera leaf".into());
            }
        }
        if collision {
            let mut walls = 0;
            for tri in &mut frame.triangles[..base_len] {
                if crate::level_geom::is_wall(tri) {
                    *tri = Triangle::new(tri.points, [255, 70, 45], 0.6);
                    walls += 1;
                }
            }
            let [x, y, z] = frame.camera.position;
            let content = match map.hull_contents(0, 1, [x * 32., z * 32., y * 32.]) {
                Ok(-2) => "solid",
                Ok(-1) => "empty",
                Ok(_) => "other",
                Err(_) => "unknown",
            };
            diagnostics.push(format!("{walls} wall tris / hull 1 {content}"));
        }
    }
    if let Some(map) = sector {
        let camera_sector = map.point_sector(
            frame.camera.position[0] * 32.0,
            frame.camera.position[2] * 32.0,
        );
        if visibility {
            if let Some(current) = camera_sector {
                let mut visible = vec![false; map.sectors.len()];
                visible[current] = true;
                for l in &map.linedefs {
                    if let (Some(a), Some(b)) = (l.right, l.left) {
                        let (a, b) = (map.sidedefs[a].sector, map.sidedefs[b].sector);
                        let (sa, sb) = (&map.sectors[a], &map.sectors[b]);
                        if sa.floor_height.max(sb.floor_height)
                            >= sa.ceiling_height.min(sb.ceiling_height)
                        {
                            continue;
                        }
                        if a == current {
                            visible[b] = true
                        }
                        if b == current {
                            visible[a] = true
                        }
                    }
                }
                for (i, s) in map.sectors.iter().enumerate() {
                    for l in &map.linedefs {
                        if [l.right, l.left]
                            .into_iter()
                            .flatten()
                            .any(|sd| map.sidedefs[sd].sector == i)
                        {
                            let a = map.vertices[l.start];
                            let b = map.vertices[l.end];
                            let y = s.floor_height as f32 + 1.0;
                            let (a, b) = (
                                sector_view(a.x as f32, y, a.y as f32),
                                sector_view(b.x as f32, y, b.y as f32),
                            );
                            tint(
                                frame,
                                [a, b, [b[0], b[1] + 0.25, b[2]]],
                                if visible[i] {
                                    [40, 220, 110]
                                } else {
                                    [230, 55, 45]
                                },
                            );
                        }
                    }
                }
                diagnostics.push(format!(
                    "Sector visibility: {} incl. current",
                    visible.iter().filter(|x| **x).count()
                ));
            } else {
                diagnostics.push("Sector visibility: outside map".into());
            }
        }
        if collision {
            let mut walls = 0;
            for l in &map.linedefs {
                let r = l.right.map(|s| map.sidedefs[s].sector);
                let q = l.left.map(|s| map.sidedefs[s].sector);
                if let (Some(a), Some(b)) = (r, q) {
                    let (a, b) = (&map.sectors[a], &map.sectors[b]);
                    if l.flags & 1 == 0
                        && a.floor_height.max(b.floor_height)
                            < a.ceiling_height.min(b.ceiling_height)
                    {
                        continue;
                    }
                }
                let Some(s) = [r, q]
                    .into_iter()
                    .flatten()
                    .map(|i| &map.sectors[i])
                    .max_by_key(|s| i32::from(s.ceiling_height) - i32::from(s.floor_height))
                else {
                    continue;
                };
                let a = map.vertices[l.start];
                let b = map.vertices[l.end];
                let (a, b) = (
                    sector_view(a.x as f32, s.floor_height as f32, a.y as f32),
                    sector_view(b.x as f32, s.floor_height as f32, b.y as f32),
                );
                let top = (s.ceiling_height as f32 + 1.0) / 32.0;
                let high_a = [a[0], top, a[2]];
                let high_b = [b[0], top, b[2]];
                tint(frame, [a, b, high_b], [255, 70, 45]);
                tint(frame, [a, high_b, high_a], [255, 70, 45]);
                walls += 1;
            }
            diagnostics.push(format!("Sector collision: {walls} blocking lines"));
        }
    }
    diagnostics.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{archive::Archive, bsp::BspMap, sector::SectorMap};
    fn fixture(name: &str) -> String {
        format!("{}/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
    }
    fn frame(pos: [f32; 3]) -> FrameView {
        FrameView {
            camera: crate::types::Camera {
                position: pos,
                yaw: 0.0,
                pitch: 0.0,
                fov_y_deg: 70.0,
            },
            cubes: vec![],
            triangles: vec![],
            health: 0,
            ammo: 0,
            cells: 0,
            phase: crate::types::Phase::Playing,
            objective: String::new(),
            message: String::new(),
            player_hurt: 0.0,
            hit_marker: 0.0,
            lift_active: false,
            enemies_remaining: 0,
        }
    }
    #[test]
    fn real_bsp_fixture_overlays_are_metres_and_have_hull_walls() {
        let map = BspMap::from_bytes(&std::fs::read(fixture("parallax.bsp")).unwrap()).unwrap();
        let mut f = frame([8.0, 8.0, 6.0]);
        f.triangles = map
            .triangles
            .iter()
            .map(|t| Triangle {
                points: t.points.map(bsp_view),
                ..*t
            })
            .collect();
        let d = draw(&mut f, None, Some(&map), true, true);
        assert!(d.contains("PVS"));
        assert!(d.contains("hull 1 empty"));
        assert!(f.triangles.iter().any(|t| t.emissive == 0.6));
        assert!(!f.triangles.is_empty());
        assert!(f
            .triangles
            .iter()
            .all(|t| t.points.iter().flatten().all(|v| v.abs() < 100.0)));
    }
    #[test]
    fn real_sector_fixture_overlays_are_metres() {
        let archive = Archive::open(fixture("relay_lock.pwad")).unwrap();
        let map = SectorMap::from_archive(&archive, "MAP01").unwrap();
        let mut f = frame([2.0, 1.0, 3.0]);
        let d = draw(&mut f, Some(&map), None, true, true);
        assert!(d.contains("Sector collision"));
        assert!(d.contains("Sector visibility"));
        assert!(!f.triangles.is_empty());
        assert!(f
            .triangles
            .iter()
            .all(|t| t.points.iter().flatten().all(|v| v.abs() < 100.0)));
    }
}
