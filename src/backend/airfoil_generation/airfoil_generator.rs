use crate::backend::airfoil_generation::airfoil_generator::AirfoilGenerationError::InvalidNACACode;
use crate::backend::structs::airfoil::{Airfoil, AirfoilError};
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

    #[error("Failed to meet airfoil invariants: {0}.")]
    FailedInvariants(#[from] AirfoilError),
}

#[derive(Default, Debug)]
pub struct AirfoilGenerator;

impl AirfoilGenerator {
    /// Generates a normalized airfoil from the normalized maximum camber, normalized position of the
    /// maximum camber, and the normalized thickness.
    pub fn generate_from_mpt(&self,
                             m: f64,
                             p: f64,
                             t: f64,
                             num_points: usize,
    ) -> Result<Airfoil, AirfoilGenerationError> {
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
        if num_points < Airfoil::MIN_POINTS {
            return Err(AirfoilGenerationError::FailedInvariants(
                AirfoilError::NotEnoughPoints,
            ));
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

        Ok(Airfoil::new(pts.into_boxed_slice())?)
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
    pub fn generate_from_naca(&self, code: u16, num_points: usize) -> Result<Airfoil, AirfoilGenerationError> {
        if code > 9999 {
            return Err(InvalidNACACode(code));
        }

        let (m, p, t) = self.naca_to_mpt(code);

        self.generate_from_mpt(m, p, t, num_points)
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
        assert!(service.generate_from_naca(4412, 3).is_ok());

        assert!(service.generate_from_naca(0012, 4).is_ok());
        assert!(service.generate_from_naca(0012, 3).is_ok());

        // Must fail because position of max camber is outside valid range
        assert!(service.generate_from_naca(1012, 4).is_err());
        assert!(service.generate_from_naca(1012, 3).is_err());
    }
}
