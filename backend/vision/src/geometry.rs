//! A projective transform for a plane, applied to points only. No warp-sized allocation.
use crate::{Corners, Line, Point, VisionError};

pub(crate) trait Vec2 {
    fn plus(self, rhs: Point) -> Point;
    fn minus(self, rhs: Point) -> Point;
    fn times(self, factor: f64) -> Point;
    fn dot(self, rhs: Point) -> f64;
    fn cross(self, rhs: Point) -> f64;
    fn length(self) -> f64;
    fn normal(self) -> Point;
    fn unit(self) -> Point;
}

impl Vec2 for Point {
    fn plus(self, rhs: Point) -> Point {
        [self[0] + rhs[0], self[1] + rhs[1]]
    }
    fn minus(self, rhs: Point) -> Point {
        [self[0] - rhs[0], self[1] - rhs[1]]
    }
    fn times(self, factor: f64) -> Point {
        [self[0] * factor, self[1] * factor]
    }
    fn dot(self, rhs: Point) -> f64 {
        self[0] * rhs[0] + self[1] * rhs[1]
    }
    fn cross(self, rhs: Point) -> f64 {
        self[0] * rhs[1] - self[1] * rhs[0]
    }
    fn length(self) -> f64 {
        self[0].hypot(self[1])
    }
    fn normal(self) -> Point {
        [-self[1], self[0]]
    }
    fn unit(self) -> Point {
        self.times(1.0 / self.length())
    }
}

pub(crate) fn inside(p: Point, frame: Point, margin: f64) -> bool {
    (margin..frame[0] - margin).contains(&p[0]) && (margin..frame[1] - margin).contains(&p[1])
}

pub(crate) fn edges(corners: Corners) -> [Point; 4] {
    std::array::from_fn(|i| corners[(i + 1) % 4].minus(corners[i]))
}

pub(crate) fn ratio(corners: Corners) -> f64 {
    let [a, b, c, d] = edges(corners).map(Vec2::length);
    (a + c) / (b + d)
}

/// Decompose a quadrilateral into a linear basis and a perspective correction.
/// In the (b-a, d-a) basis, three corners map to (0,0), (1,0), (0,1).
/// The fourth corner (u,v) fixes the remaining two projective coefficients.
#[derive(Clone, Copy)]
struct Homography {
    origin: Point,
    row_x: Point,
    row_y: Point,
    vanishing: Point,
    scale: Point,
}

impl Homography {
    fn new([a, b, c, d]: Corners, size: Point) -> Self {
        let (x, y) = (b.minus(a), d.minus(a));
        let det = x.cross(y);
        let row_x = y.normal().times(-1.0 / det);
        let row_y = x.normal().times(1.0 / det);
        let u = row_x.dot(c.minus(a));
        let v = row_y.dot(c.minus(a));
        let vanishing = row_x.times((1.0 - v) / u).plus(row_y.times((1.0 - u) / v));
        let scale = [size[0] * (u + v - 1.0) / u, size[1] * (u + v - 1.0) / v];
        Self {
            origin: a,
            row_x,
            row_y,
            vanishing,
            scale,
        }
    }

    fn denominator(&self, p: Point) -> f64 {
        1.0 - self.vanishing.dot(p.minus(self.origin))
    }

    fn map(&self, p: Point) -> Point {
        let delta = p.minus(self.origin);
        [
            self.row_x.dot(delta) * self.scale[0],
            self.row_y.dot(delta) * self.scale[1],
        ]
        .times(1.0 / self.denominator(p))
    }

    fn distance(&self, [a, b]: Line) -> f64 {
        self.map(a).minus(self.map(b)).length()
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Plane {
    pub corners: Corners,
    pub px_per_cm: f64,
    pub perspective: f64,
    pub skew: f64,
    pub size: Point,
    pub stabilization_px: Option<f64>,
    transform: Homography,
}

impl Plane {
    pub fn metric(&self, pixel: Point) -> Point {
        self.transform.map(pixel)
    }

    /// Consistency check, not a recovered camera calibration. At the optical
    /// centre of an ideal square-pixel pinhole camera, moving perpendicular to
    /// the depth gradient stays at constant depth. Moving along it adds a depth
    /// component, so these two metric vectors are orthogonal and the latter
    /// cannot be shorter. Four noisy corners can violate both constraints even
    /// with zero corner reprojection error. A crop shifts the assumed centre.
    pub fn axis_mismatch(&self, centre: Point) -> f64 {
        let gradient = self.transform.vanishing;
        if gradient.length() < 1e-10 {
            return 0.0;
        }
        let delta = |axis: Point| {
            let half = axis.times(0.5);
            self.metric(centre.plus(half))
                .minus(self.metric(centre.minus(half)))
        };
        let along = delta(gradient.unit());
        let across = delta(gradient.unit().normal());
        let shear = along.unit().dot(across.unit());
        let shrinkage = (1.0 - along.length() / across.length()).max(0.0);
        shear.hypot(shrinkage)
    }

    /// The perimeter may wind either way, but the first edge must be a long side.
    pub fn calibrate(corners: Corners, size: Point, frame: Point) -> Result<Self, VisionError> {
        if !corners.iter().all(|p| inside(*p, frame, 1.0)) {
            return Err(VisionError(
                "Keep the entire reference in frame with space around it.",
            ));
        }
        let e = edges(corners);
        let turns = [0, 1, 2, 3].map(|i| e[i].cross(e[(i + 1) % 4]));
        if !turns.iter().all(|t| t * turns[0] > 0.0) {
            return Err(VisionError(
                "Mark each corner in order around the rectangle.",
            ));
        }
        let area = (turns[0] + turns[2]).abs() * 0.5;
        let lengths = e.map(Vec2::length);
        if lengths.iter().any(|&side| side < 22.0) || area > 0.40 * frame[0] * frame[1] {
            return Err(VisionError(
                "Check the reference size. Use a larger, clearly visible rectangle.",
            ));
        }
        // A4 and ID-1 differ in aspect by about 12% but in scale by 3.5×.
        // Reject larger tilts rather than quietly accepting the wrong reference.
        if !(0.92..=1.08).contains(&(ratio(corners) * size[1] / size[0])) {
            return Err(VisionError(
                "Check the selected reference and start with its longer edge.",
            ));
        }
        let unit = e.map(Vec2::unit);
        let skew = (0..4)
            .map(|i| unit[i].dot(unit[(i + 1) % 4]).abs())
            .fold(0.0, f64::max);
        if skew > 0.50 || (0..4).any(|i| lengths[i] / lengths[(i + 2) % 4] > 1.45) {
            return Err(VisionError(
                "Flatten the reference and aim the camera straight down.",
            ));
        }
        let transform = Homography::new(corners, size);
        // Bound extrapolation everywhere in the image. The denominator is affine,
        // so it is enough to check the extrema at the four image corners.
        let limits =
            [[0.0, 0.0], [frame[0], 0.0], frame, [0.0, frame[1]]].map(|p| transform.denominator(p));
        let lo = limits.into_iter().fold(f64::INFINITY, f64::min);
        let hi = limits.into_iter().fold(f64::NEG_INFINITY, f64::max);
        if lo <= 0.0 || !hi.is_finite() || hi / lo > 2.2 {
            return Err(VisionError(
                "Scale changes too much across the photo. Check all four corners.",
            ));
        }
        Ok(Self {
            corners,
            size,
            transform,
            skew,
            px_per_cm: (area / (size[0] * size[1])).sqrt(),
            perspective: hi / lo,
            stabilization_px: None,
        })
    }

    /// When all four detected corners agree with a level camera within pixel
    /// quantization, an unconstrained projective fit can turn a tiny rounding
    /// difference into centimetres of drift far from the target. Fit the nearest
    /// rotated, uniformly scaled rectangle by least squares in that case. Always
    /// keep a full projective fit for measurable perspective or user corrections.
    pub fn stabilize(self, frame: Point, tilt: Option<f64>) -> Self {
        if tilt.is_some_and(|angle| angle > 6.0) {
            return self;
        }
        let [a, b, c, d] = self.corners;
        let [width, height] = self.size;
        let centre = a.plus(b).plus(c).plus(d).times(0.25);
        let along = b.minus(a).plus(c.minus(d)).times(width);
        let down = d.minus(a).plus(c.minus(b)).times(height);
        let right = along
            .minus(down.normal())
            .times(0.5 / self.size.dot(self.size));
        let fitted = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].map(|[x, y]| {
            centre
                .plus(right.times(x * width))
                .plus(right.normal().times(y * height))
        });
        let rms = (0.25
            * self
                .corners
                .iter()
                .zip(fitted)
                .map(|(a, b)| a.minus(b).length().powi(2))
                .sum::<f64>())
        .sqrt();
        // Half a pixel per axis, also capped relative to short side length.
        if rms > std::f64::consts::FRAC_1_SQRT_2 || rms > 0.012 * height * self.px_per_cm {
            return self;
        }
        let Ok(mut plane) = Self::calibrate(fitted, self.size, frame) else {
            return self;
        };
        plane.stabilization_px = Some(rms);
        plane
    }

    pub fn near(&self, other: &Plane) -> bool {
        let threshold = (self.px_per_cm * self.size[1] * 0.05).clamp(2.0, 8.0);
        self.corners.iter().all(|a| {
            other
                .corners
                .iter()
                .any(|b| a.minus(*b).length() <= threshold)
        })
    }

    /// Length in cm and first-order sensitivity in cm per pixel of corner error.
    ///
    /// Reprojecting four calibration points always gives a perfect residual. Instead,
    /// perturb each coordinate and measure the effect at the garment. The Jacobian
    /// norm describes sensitivity. It is not a statistical confidence interval.
    pub fn measure(&self, line: Line) -> (f64, f64) {
        let mut squared = 0.0;
        for i in 0..8 {
            let mut corners = self.corners;
            corners[i / 2][i % 2] += 0.5;
            let plus = Homography::new(corners, self.size).distance(line);
            corners[i / 2][i % 2] -= 1.0;
            let minus = Homography::new(corners, self.size).distance(line);
            squared += (plus - minus).powi(2);
        }
        (self.transform.distance(line), squared.sqrt())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transformed_lengths_recover_known_plane_for_rotations_and_tilts() {
        // Forward camera formula is independent of the inverse implementation.
        for (angle, scale, tilt) in [
            (0.0_f64, 8.0, 0.0),
            (0.26, 12.0, 0.0015),
            (-0.41, 9.5, -0.001),
        ] {
            let photo = |[x, y]: Point| {
                let f = scale / (1.0 + tilt * x - tilt * 0.8 * y);
                [
                    700.0 + f * (angle.cos() * x - angle.sin() * y),
                    600.0 + f * (angle.sin() * x + angle.cos() * y),
                ]
            };
            for size in [[8.56, 5.398], [15.0, 10.0], [29.7, 21.0]] {
                let [w, h] = size;
                let q = [
                    [10.0, 2.0],
                    [10.0 + w, 2.0],
                    [10.0 + w, 2.0 + h],
                    [10.0, 2.0 + h],
                ]
                .map(photo);
                for corners in [q, [q[1], q[0], q[3], q[2]]] {
                    let plane = Plane::calibrate(corners, size, [1400.0, 1200.0]).unwrap();
                    for (line, truth) in [
                        ([[-21.0, -13.0], [24.0, -13.0]], 45.0),
                        ([[-20.0, -27.0], [-20.0, 36.0]], 63.0),
                        ([[12.0, 10.0], [24.0, 26.0]], 20.0),
                    ] {
                        let (cm, sensitivity) = plane.measure(line.map(photo));
                        assert!((cm - truth).abs() < 1e-8, "{cm} vs {truth}");
                        assert!(sensitivity.is_finite() && sensitivity > 0.0);
                    }
                }
            }
        }
    }

    #[test]
    fn centre_axes_flag_inconsistent_perspective_but_allow_real_camera_tilt() {
        let centre = [600.0, 450.0];
        let angle = 0.22_f64;
        let photo = |[x, y]: Point| {
            let scale = 900.0 / (150.0 + x * angle.sin());
            centre.plus([x * angle.cos() * scale, y * scale])
        };
        let projected = [[-40., -10.], [-10., -10.], [-10., 11.], [-40., 11.]].map(photo);
        let plane = |quad| Plane::calibrate(quad, [30., 21.], [1200., 900.]).unwrap();
        assert!(plane(projected).axis_mismatch(centre) < 1e-6);
        let sheared = projected.map(|[x, y]| [x + 0.06 * y, y]);
        assert!(plane(sheared).axis_mismatch(centre) > 0.04);
    }

    #[test]
    fn extrapolation_amplifies_corner_error() {
        let q = [[180.0, 80.0], [330.0, 80.0], [330.0, 180.0], [180.0, 180.0]];
        let plane = Plane::calibrate(q, [15.0, 10.0], [1200.0, 800.0]).unwrap();
        let (_, near) = plane.measure([[200.0, 100.0], [300.0, 100.0]]);
        let (_, far) = plane.measure([[900.0, 700.0], [1000.0, 700.0]]);
        assert!(far > 6.0 * near);
    }

    #[test]
    fn invalid_order_clipping_and_unstable_projection_are_rejected() {
        let [a, b, c, d] = [[130.0, 90.0], [280.0, 90.0], [280.0, 190.0], [130.0, 190.0]];
        for q in [
            [a, c, b, d],
            [a, b, c, c],
            [a, d, c, b],
            [a, b, [145.0, 110.0], d],
            [a, b, [f64::NAN, 120.0], d],
            [a, b, [f64::INFINITY, 120.0], d],
            [[0.0, 90.0], b, c, d],
            [[-1.0, 90.0], b, c, d],
            [a, b, [275.0, 190.0], [135.0, 190.0]],
            [[5.0, 5.0], [29.0, 5.0], [29.0, 21.0], [5.0, 21.0]],
        ] {
            assert!(
                Plane::calibrate(q, [15.0, 10.0], [1400.0, 1600.0]).is_err(),
                "{q:?}"
            );
        }
    }
}
