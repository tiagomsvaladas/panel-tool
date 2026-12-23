use crate::backend::airfoil_generation::airfoil_generator::AirfoilGenerationError::InvalidNACACode;
use crate::backend::structs::airfoil::NormalizedAirfoil;
use crate::backend::structs::vector2::Vector2;
use std::f64::consts::PI;
use std::hint::cold_path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AirfoilGenerationError {
    #[error("Invalid maximum camber position (must be 0 < p < 1 if m is not 0): {0}.")]
    InvalidMaxCamberPos(f64),

    #[error("Invalid maximum camber (must be be m >= 0): {0}.")]
    InvalidMaxCamber(f64),

    #[error("Invalid maximum thickness (must be t > 0): {0}.")]
    InvalidThickness(f64),

    #[error("Invalid NACA code: {0}.")]
    InvalidNACACode(u16),

    #[error("Insufficient number of points provided.")]
    NotEnoughPoints,

    #[error("Not a number coordinate.")]
    NotFiniteValue,

    #[error("All points are closed in/coincident")]
    DegenerateGeometry,

    #[error("Airfoil's trailing edge doesn't close (different start and end points).")]
    UnclosedTrailingEdge,
}

#[derive(Default, Debug)]
pub struct AirfoilGenerator;

impl AirfoilGenerator {
    /// Generates a normalized airfoil from the normalized maximum camber, normalized position of the
    /// maximum camber, and the normalized thickness.
    pub fn generate_from_mpt(
        &self,
        m: f64,
        p: f64,
        t: f64,
        num_points: usize,
    ) -> Result<NormalizedAirfoil, AirfoilGenerationError> {
        // Invalid generation parameters
        if m < 0.0 || !m.is_finite() {
            return Err(AirfoilGenerationError::InvalidMaxCamber(m));
        }
        if t <= 0.0 || !t.is_finite() {
            return Err(AirfoilGenerationError::InvalidThickness(t));
        }
        if m > 0.0 && (p == 0.0 || p == 1.0) || !p.is_finite() {
            return Err(AirfoilGenerationError::InvalidMaxCamberPos(p));
        }
        if num_points < NormalizedAirfoil::MIN_POINTS {
            return Err(AirfoilGenerationError::NotEnoughPoints);
        }

        // Final points
        let mut pts: Vec<Vector2> = Vec::with_capacity(num_points);

        // It is cheaper to write directly to the pointers since the whole vector will be occupied
        // and every value will be set.
        let ptr: *mut Vector2 = pts.as_mut_ptr();

        // Pre-calculate shared constants
        let c1 = if p != 0.0 {
            m / (p * p)
        } else {
            cold_path();
            0.0
        };
        let c2 = if p != 1.0 {
            m / ((1.0 - p) * (1.0 - p))
        } else {
            cold_path();
            0.0
        };

        // beta difference
        let step = 2.0 * PI / (num_points - 1) as f64;

        for i in 0..num_points {
            // Angle beta, which is uniformly distributed
            let beta = i as f64 * step;

            // Cosine spaced x
            let xc = 0.5 * (1.0 + beta.cos());

            // Camber y value and corresponding derivative,
            // which depend on if the value is before or after the maximum camber
            let yc = if xc < p {
                c1 * (2.0 * p * xc - xc * xc)
            } else {
                c2 * (1.0 - 2.0 * p + 2.0 * p * xc - xc * xc)
            };
            let ycd = if xc < p {
                2.0 * c1 * (p - xc)
            } else {
                2.0 * c2 * (p - xc)
            };

            // Thickness distribution, lower and upper surfaces have flipped thickness
            let yt = (if beta <= PI { 1.0 } else { -1.0 })
                * t
                * (1.4845 * xc.sqrt() + xc * (-0.63 + xc * (-1.758 + xc * (1.4215 - 0.518 * xc))));

            // Instead of using ycd.atan() and computing sines and cosines,
            // do it manually which is faster.
            // cos(atan(x)) = 1/sqrt(1 + x*x)
            // sin(atan(x)) = x/sqrt(1 + x*x)
            let den = 1.0 / (1.0 + ycd * ycd).sqrt();
            let sin_t = ycd * den;
            let cos_t = den;

            // Override the uninitialized memory
            unsafe {
                *ptr.add(i) = Vector2::new(xc - yt * sin_t, yc + yt * cos_t);
            }
        }

        // After the values are initialized, set the length
        unsafe {
            pts.set_len(num_points);
        }

        Ok(NormalizedAirfoil::new(pts.into_boxed_slice()))
    }

    fn naca_to_mpt(&self, code: u16) -> (f64, f64, f64) {
        // Divide by power of ten to move the wanted digit to the ones position
        // Modulo 10 to isolate the digit
        // Convert to float and apply the factor to convert digit to value
        let m = ((code / 1000) % 10) as f64 / 100.0;
        let p = ((code / 100) % 10) as f64 / 10.0;
        let t = (code % 100) as f64 / 100.0;

        (m, p, t)
    }

    /// Generates a normalized airfoil from the respective NACA code.
    pub fn generate_from_naca(
        &self,
        code: u16,
        num_points: usize,
    ) -> Result<NormalizedAirfoil, AirfoilGenerationError> {
        if code > 9999 {
            return Err(InvalidNACACode(code));
        }

        let (m, p, t) = self.naca_to_mpt(code);

        self.generate_from_mpt(m, p, t, num_points)
    }

    /// Create an Airfoil, taking points passed and normalizing the airfoil and forcing
    /// its invariants.
    pub fn generate_from_points(&self, pts: &[Vector2]) -> Result<NormalizedAirfoil, AirfoilGenerationError> {
        // Check minimum points (trailing edge will be repeated in the end so - 1)
        if pts.len() < NormalizedAirfoil::MIN_POINTS - 1 {
            cold_path();
            return Err(AirfoilGenerationError::NotEnoughPoints);
        }

        // Check for not finite values
        if pts.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
            cold_path();
            return Err(AirfoilGenerationError::NotFiniteValue);
        }

        // Allocates the points
        let mut polygon = pts.to_vec();
        let (mut p1_idx, mut p2_idx, squared_chord) = Self::find_diameter(&polygon);

        // Since the distance is squared, the epsilon is also ready small
        if squared_chord <= 1e-12 {
            cold_path();
            return Err(AirfoilGenerationError::DegenerateGeometry);
        }

        let first_point = polygon.first().unwrap();
        let last_point = polygon.last().unwrap();

        // Check if the polygon is already closed in by having repeated first and last point
        if first_point.squared_distance(*last_point) <= 1e-6 * squared_chord {
            // Remove the repeated point, as the trailing edge will close the loop after
            let idx = polygon.len() - 1;

            // Not enough unique points then, so return early
            if idx < NormalizedAirfoil::MIN_POINTS - 1 {
                cold_path();
                return Err(AirfoilGenerationError::NotEnoughPoints);
            }

            polygon.pop();

            // If the furthest points were removed, they were one of the repeated points
            // so just set them to last
            if p1_idx == idx { p1_idx = 0; }
            if p2_idx == idx { p2_idx = 0; }
        }

        // To distinguish p1 and p2 from the leading edge and trailing edge, the bluntness is checked
        // The leading edge is blunt while the trailing edge is sharp
        let cos1 = Self::corner_cosine(&polygon, p1_idx);
        let cos2 = Self::corner_cosine(&polygon, p2_idx);

        // First, if the angles are not the same (check the cosines)
        let (te_idx, le_idx) = if (cos1 - cos2).abs() > 1e-6 {
            // The point with the largest cosine is the trailing edge
            // As a larger (positive cosine) means the edges are making a small angle
            if cos1 > cos2 { (p1_idx, p2_idx) } else { (p2_idx, p1_idx) }
        // If the angles are similar, just assume the point with largest x is the trailing edge
        } else if polygon[p1_idx].x >= polygon[p2_idx].x {
            (p1_idx, p2_idx)
        } else { (p2_idx, p1_idx) };


        // Put the trailing edge at index 0, as wanted by the invariants
        let trailing_edge = polygon[te_idx];
        let leading_edge = polygon[le_idx];
        polygon.rotate_left(te_idx);

        // Normalize the points
        let inv_chord = 1.0 / trailing_edge.distance(leading_edge);

        // Local airfoil axis
        let chord_dir = (trailing_edge - leading_edge) * inv_chord;

        for p in &mut polygon {
            // Translation centered at the leading angle
            let px0 = p.x - leading_edge.x;
            let py0 = p.y - leading_edge.y;

            // Rotation using the basis vector
            let px1 = px0 * chord_dir.x + py0 * chord_dir.y;
            let py1 = py0 * chord_dir.x - px0 * chord_dir.y;

            // Scale and write new point
            *p = Vector2::new(
                px1 * inv_chord,
                py1 * inv_chord,
            );
        }

        // Push the copy of the trailing edge for the Kutta condition
        polygon.push(polygon[0]);

        // Check winding with the signed area from the cross product
        let signed_area: f64 = polygon
            .windows(2)
            .map(|w| w[0].x * w[1].y - w[1].x * w[0].y)
            .sum();

        // Same check for a polygon collapsed into a point
        if signed_area.abs() <= 1e-12 {
            cold_path();
            return Err(AirfoilGenerationError::DegenerateGeometry);
        }

        // The points are in CW order, reverse
        if signed_area < 0.0 { polygon.reverse(); }

        // Finally, construct the normalized airfoil
        Ok(NormalizedAirfoil::new(polygon))
    }

    /// Returns the indices of the two furthest points, and the squared distance between them.
    fn find_diameter(pts: &[Vector2]) -> (usize, usize, f64) {
        let mut furthest = (0, 0, 0.0);

        // O(n^2) loop to find the farthest points based on squared distance
        for i in 0..pts.len() {
            for j in (i + 1)..pts.len() {
                let squared_dist = pts[i].squared_distance(pts[j]);

                // Writes the new indices and the resulting squared distance
                if squared_dist > furthest.2 {
                    furthest = (i, j, squared_dist);
                }
            }
        }

        furthest
    }

    /// Computes the cosine of the interior angle of a point in a closed polygon.
    fn corner_cosine(polygon: &[Vector2], idx: usize) -> f64 {
        let n = polygon.len();

        // idx + n - 1 instead of idx - 1 because the idx is unsigned
        let prev = polygon[(idx + n - 1) % n];
        let curr = polygon[idx];
        let next = polygon[(idx + 1) % n];

        // Vectors from curr to prev/next
        let a = prev - curr;
        let b = next - curr;

        // Use normalized dot product for the cosine, instead of expensive trig functions
        let denom = a.norm() * b.norm();
        if denom <= 1e-15 {
            return -1.0;
        }
        a.dot(b) / denom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parameter_test() {
        let service = AirfoilGenerator::default();

        assert_eq!(service.naca_to_mpt(4412), (0.04, 0.4, 0.12));
        assert_eq!(service.naca_to_mpt(0012), (0.0, 0.0, 0.12));
        assert_eq!(service.naca_to_mpt(1234), (0.01, 0.2, 0.34));
    }

    #[test]
    fn generator_test() {
        let service = AirfoilGenerator::default();

        // Test generation of airfoils
        assert!(service.generate_from_naca(4412, 4).is_ok());
        assert!(service.generate_from_naca(4412, 5).is_ok());

        assert!(service.generate_from_naca(0012, 4).is_ok());
        assert!(service.generate_from_naca(0012, 5).is_ok());

        // Must fail because position of max camber is outside valid range
        assert!(service.generate_from_naca(1012, 4).is_err());
        assert!(service.generate_from_naca(1012, 5).is_err());
    }

    #[test]
    fn importer_test() {
        // Test combinations of input points and expected output
        single_test(
            &[
                Vector2::new(1.0, 0.0),
                Vector2::new(0.5, 0.5),
                Vector2::new(0.0, 0.0),
                Vector2::new(0.5, -0.5),
                Vector2::new(1.0, 0.0),
            ],
            &[
                Vector2::new(1.0, 0.0),
                Vector2::new(0.5, 0.5),
                Vector2::new(0.0, 0.0),
                Vector2::new(0.5, -0.5),
                Vector2::new(1.0, 0.0),
            ],
        );

        single_test(
            &[
                Vector2::new(0.0, 0.0),
                Vector2::new(1.0, 1.0),
                Vector2::new(2.0, 0.0),
                Vector2::new(1.0, -1.0),
            ],
            &[
                Vector2::new(1.0, 0.0),
                Vector2::new(0.5, 0.5),
                Vector2::new(0.0, 0.0),
                Vector2::new(0.5, -0.5),
                Vector2::new(1.0, 0.0),
            ],
        );

        fn single_test(input : &[Vector2], expected : &[Vector2]) {
            let service = AirfoilGenerator::default();
            let airfoil = service.generate_from_points(input).unwrap();

            for i in 0..airfoil.num_points() {
                let p1 = airfoil.points()[i];
                let p2 = expected[i];
                assert_eq!(p1.x, p2.x);
                assert_eq!(p1.y, p2.y);
            }
        }
    }
}
