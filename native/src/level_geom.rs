//! Small, deterministic triangle queries used by imported level gameplay.
use crate::types::Triangle;

fn point_in_xz(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    let edge = |u: [f32; 2], v: [f32; 2], w: [f32; 2]| {
        (v[0] - u[0]) * (w[1] - u[1]) - (v[1] - u[1]) * (w[0] - u[0])
    };
    let d1 = edge(a, b, p);
    let d2 = edge(b, c, p);
    let d3 = edge(c, a, p);
    let negative = d1 < -1e-5 || d2 < -1e-5 || d3 < -1e-5;
    let positive = d1 > 1e-5 || d2 > 1e-5 || d3 > 1e-5;
    !(negative && positive)
}

/// Height of a triangle at x,z in its xz projection, or None outside it.
pub fn plane_height(triangle: &Triangle, x: f32, z: f32) -> Option<f32> {
    let [a, b, c] = triangle.points;
    let p = [x, z];
    let (a2, b2, c2) = ([a[0], a[2]], [b[0], b[2]], [c[0], c[2]]);
    if !point_in_xz(p, a2, b2, c2) {
        return None;
    }
    let denom = (b2[1] - c2[1]) * (a2[0] - c2[0]) + (c2[0] - b2[0]) * (a2[1] - c2[1]);
    if denom.abs() < 1e-8 {
        return None;
    }
    let wa = ((b2[1] - c2[1]) * (p[0] - c2[0]) + (c2[0] - b2[0]) * (p[1] - c2[1])) / denom;
    let wb = ((c2[1] - a2[1]) * (p[0] - c2[0]) + (a2[0] - c2[0]) * (p[1] - c2[1])) / denom;
    let wc = 1.0 - wa - wb;
    Some(wa * a[1] + wb * b[1] + wc * c[1])
}

/// Highest supporting surface not more than `step` above feet.
pub fn support_height(triangles: &[Triangle], x: f32, z: f32, feet: f32, step: f32) -> f32 {
    triangles
        .iter()
        .filter_map(|triangle| plane_height(triangle, x, z))
        .filter(|height| *height <= feet + step)
        .fold(0.0, f32::max)
}

fn distance_to_segment_xz(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = b[0] - a[0];
    let dz = b[1] - a[1];
    let len2 = dx * dx + dz * dz;
    if len2 < 1e-10 {
        return ((p[0] - a[0]).powi(2) + (p[1] - a[1]).powi(2)).sqrt();
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / len2).clamp(0.0, 1.0);
    let x = a[0] + t * dx;
    let z = a[1] + t * dz;
    ((p[0] - x).powi(2) + (p[1] - z).powi(2)).sqrt()
}

/// Whether a vertical-triangle wall overlaps the player's cylinder in xz and height.
pub fn blocked_by_triangles(
    triangles: &[Triangle],
    x: f32,
    z: f32,
    feet: f32,
    radius: f32,
    height: f32,
) -> bool {
    let p = [x, z];
    triangles.iter().any(|triangle| {
        let [a, b, c] = triangle.points;
        let min_y = a[1].min(b[1]).min(c[1]);
        let max_y = a[1].max(b[1]).max(c[1]);
        if max_y <= feet + 0.38 || min_y >= feet + height {
            return false;
        }
        if !is_wall(triangle) {
            return false;
        }
        for (u, v) in [
            ([a[0], a[2]], [b[0], b[2]]),
            ([b[0], b[2]], [c[0], c[2]]),
            ([c[0], c[2]], [a[0], a[2]]),
        ] {
            if distance_to_segment_xz(p, u, v) < radius {
                return true;
            }
        }
        false
    })
}

/// Shared wall classification for the player and inspector.
pub(crate) fn is_wall(triangle: &Triangle) -> bool {
    let [a, b, c] = triangle.points;
    // Sloped/horizontal faces (floors and ceilings) are supporting geometry, not walls.
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let normal = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    length >= 1e-6 && normal[1].abs() / length <= 0.5
}

/// Distance to a ray/triangle intersection using two-sided Möller–Trumbore.
pub fn ray_triangle(origin: [f32; 3], direction: [f32; 3], triangle: &Triangle) -> Option<f32> {
    let [a, b, c] = triangle.points;
    let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let p = [
        direction[1] * e2[2] - direction[2] * e2[1],
        direction[2] * e2[0] - direction[0] * e2[2],
        direction[0] * e2[1] - direction[1] * e2[0],
    ];
    let det = e1[0] * p[0] + e1[1] * p[1] + e1[2] * p[2];
    if det.abs() < 1e-7 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = [origin[0] - a[0], origin[1] - a[1], origin[2] - a[2]];
    let u = (tvec[0] * p[0] + tvec[1] * p[1] + tvec[2] * p[2]) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = [
        tvec[1] * e1[2] - tvec[2] * e1[1],
        tvec[2] * e1[0] - tvec[0] * e1[2],
        tvec[0] * e1[1] - tvec[1] * e1[0],
    ];
    let v = (direction[0] * q[0] + direction[1] * q[1] + direction[2] * q[2]) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = (e2[0] * q[0] + e2[1] * q[1] + e2[2] * q[2]) * inv;
    (t > 1e-4).then_some(t)
}

pub fn ray_distance(
    origin: [f32; 3],
    direction: [f32; 3],
    triangles: &[Triangle],
    max: f32,
) -> f32 {
    triangles
        .iter()
        .filter_map(|triangle| ray_triangle(origin, direction, triangle))
        .filter(|distance| *distance <= max)
        .fold(max, f32::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> Vec<Triangle> {
        vec![
            Triangle::new([[0., 0., 0.], [4., 0., 0.], [4., 0., 4.]], [50, 80, 90], 0.),
            Triangle::new([[0., 0., 0.], [4., 0., 4.], [0., 0., 4.]], [50, 80, 90], 0.),
            Triangle::new(
                [[0., 0., 0.], [0., 1., 0.], [4., 1., 0.]],
                [80, 100, 120],
                0.,
            ),
            Triangle::new(
                [[0., 0., 0.], [4., 1., 0.], [4., 0., 0.]],
                [80, 100, 120],
                0.,
            ),
        ]
    }
    #[test]
    fn supports_floors_blocks_walls_and_casts_rays() {
        let tris = quad();
        assert_eq!(support_height(&tris, 2.0, 2.0, 0.0, 0.34), 0.0);
        assert!(blocked_by_triangles(&tris, 0.1, 0.1, 0.0, 0.28, 1.7));
        assert!(!blocked_by_triangles(&tris, 2.0, 2.0, 0.0, 0.28, 1.7));
        let hit = ray_distance([2., 3., 2.], [0., -1., 0.], &tris, 10.0);
        assert!((hit - 3.0).abs() < 1e-4);
    }
}
