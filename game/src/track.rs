//! A circuit drawn as a closed spline: the centreline, the surfaces under any point (asphalt, kerb, grass) for the
//! physics, and the meshes for the renderer.

use glam::{DVec2, DVec3};
use monzaire_physics::{Ground, GroundHit};
use std::collections::HashMap;

/// Asphalt half-width (m)
pub const HALF_WIDTH: f64 = 6.5;
/// Kerb width past the asphalt edge (m)
pub const KERB_WIDTH: f64 = 1.4;
/// Barrier distance from the centreline (m)
pub const WALL_OFFSET: f64 = 22.0;
const SAMPLE_SPACING: f64 = 2.0;
const CELL: f64 = 25.0;

pub struct Track {
    pub name: &'static str,
    /// Centreline samples, `SAMPLE_SPACING` apart, closed (the last joins the first)
    pub points: Vec<DVec2>,
    /// Unit tangent at each sample
    pub tangents: Vec<DVec2>,
    /// Curvature at each sample (1/m, + = left)
    pub curvature: Vec<f64>,
    pub length: f64,
    grid: HashMap<(i32, i32), Vec<usize>>,
}

/// Where a point is relative to the track
#[derive(Clone, Copy, Debug)]
pub struct TrackPos {
    /// Distance along the centreline from the start line (m)
    pub s: f64,
    /// Signed distance from the centreline, + = left (m)
    pub lateral: f64,
    pub index: usize,
}

fn catmull_rom(p0: DVec2, p1: DVec2, p2: DVec2, p3: DVec2, t: f64) -> DVec2 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((2.0 * p1) + (-p0 + p2) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2 + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
}

impl Track {
    /// Monzaire Park: an original 4.3 km circuit with a long main straight, a hairpin, fast esses and a stadium section
    pub fn monzaire_park() -> Self {
        let ctrl: Vec<DVec2> = [
            (0.0, -80.0), (0.0, 250.0), (0.0, 520.0), (25.0, 610.0), (110.0, 650.0), (210.0, 620.0), (250.0, 540.0),
            (300.0, 470.0), (390.0, 470.0), (450.0, 540.0), (520.0, 620.0), (640.0, 640.0), (730.0, 570.0), (740.0, 440.0),
            (680.0, 330.0), (690.0, 210.0), (760.0, 120.0), (760.0, 0.0), (680.0, -90.0), (560.0, -110.0), (470.0, -60.0),
            (400.0, -130.0), (300.0, -250.0), (170.0, -290.0), (60.0, -260.0), (10.0, -190.0),
        ]
        .iter()
        .map(|&(x, z)| DVec2::new(x, z))
        .collect();
        Self::from_control_points("Monzaire Park", &ctrl)
    }

    pub fn from_control_points(name: &'static str, ctrl: &[DVec2]) -> Self {
        let n = ctrl.len();
        // Dense spline, then resampled by arc length
        let mut dense = Vec::new();
        for i in 0..n {
            let (p0, p1, p2, p3) = (ctrl[(i + n - 1) % n], ctrl[i], ctrl[(i + 1) % n], ctrl[(i + 2) % n]);
            for k in 0..200 {
                dense.push(catmull_rom(p0, p1, p2, p3, k as f64 / 200.0));
            }
        }
        let mut cum = vec![0.0];
        for i in 1..=dense.len() {
            let d = dense[i % dense.len()].distance(dense[i - 1]);
            cum.push(cum[i - 1] + d);
        }
        let length = *cum.last().unwrap();
        let count = (length / SAMPLE_SPACING).round() as usize;
        let step = length / count as f64;
        let mut points = Vec::with_capacity(count);
        let mut j = 0;
        for k in 0..count {
            let s = k as f64 * step;
            while cum[j + 1] < s {
                j += 1;
            }
            let t = (s - cum[j]) / (cum[j + 1] - cum[j]).max(1e-9);
            points.push(dense[j].lerp(dense[(j + 1) % dense.len()], t));
        }
        let m = points.len();
        let tangents: Vec<DVec2> = (0..m).map(|i| (points[(i + 1) % m] - points[(i + m - 1) % m]).normalize()).collect();
        let curvature: Vec<f64> = (0..m)
            .map(|i| {
                let (a, b) = (tangents[(i + m - 1) % m], tangents[(i + 1) % m]);
                // + = turning left (towards +X when heading +Z)
                -a.perp_dot(b) / (2.0 * step)
            })
            .collect();
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, p) in points.iter().enumerate() {
            let c = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
            grid.entry(c).or_default().push(i);
        }
        Self { name, points, tangents, curvature, length: count as f64 * step, grid }
    }

    pub fn spacing(&self) -> f64 {
        self.length / self.points.len() as f64
    }

    /// Left normal at a sample (the track's +lateral direction)
    pub fn left(&self, i: usize) -> DVec2 {
        let t = self.tangents[i];
        // Heading +Z (0, 1): left is +X (1, 0)
        DVec2::new(t.y, -t.x)
    }

    /// The nearest centreline point to (x, z)
    pub fn locate(&self, x: f64, z: f64) -> TrackPos {
        let p = DVec2::new(x, z);
        let (cx, cz) = ((x / CELL).floor() as i32, (z / CELL).floor() as i32);
        let mut best = (f64::INFINITY, 0usize);
        for r in 1..=4 {
            for dx in -r..=r {
                for dz in -r..=r {
                    if let Some(list) = self.grid.get(&(cx + dx, cz + dz)) {
                        for &i in list {
                            let d = self.points[i].distance_squared(p);
                            if d < best.0 {
                                best = (d, i);
                            }
                        }
                    }
                }
            }
            if best.0.is_finite() {
                break;
            }
        }
        if !best.0.is_finite() {
            for (i, q) in self.points.iter().enumerate() {
                let d = q.distance_squared(p);
                if d < best.0 {
                    best = (d, i);
                }
            }
        }
        let i = best.1;
        let rel = p - self.points[i];
        let along = rel.dot(self.tangents[i]);
        let s = (i as f64 * self.spacing() + along).rem_euclid(self.length);
        TrackPos { s, lateral: rel.dot(self.left(i)), index: i }
    }

    /// World position and heading (yaw about +Y, 0 = +Z) at distance `s` on the centreline
    pub fn pose_at(&self, s: f64, lateral: f64) -> (DVec3, f64) {
        let i = ((s.rem_euclid(self.length)) / self.spacing()) as usize % self.points.len();
        let p = self.points[i] + self.left(i) * lateral;
        let t = self.tangents[i];
        (DVec3::new(p.x, 0.0, p.y), t.x.atan2(t.y))
    }
}

impl Ground for Track {
    fn query(&self, x: f64, z: f64) -> GroundHit {
        let d = self.locate(x, z).lateral.abs();
        // Asphalt, painted kerb, grass (LibreCorsa's surface table: kerbs go slick in the wet)
        let (grip, drag, wet_friction) = if d <= HALF_WIDTH {
            (1.0, 0.0, 1.0)
        } else if d <= HALF_WIDTH + KERB_WIDTH {
            (0.96, 0.0, 0.72)
        } else {
            (0.6, 0.04, 0.55)
        };
        GroundHit { height: 0.0, normal: DVec3::Y, grip, drag, wet_friction }
    }
}
