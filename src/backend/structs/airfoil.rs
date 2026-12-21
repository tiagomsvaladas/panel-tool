use std::hint::cold_path;
use thiserror::Error;
use crate::backend::structs::point::Point;

/// TODO: have some form of cord length, for now, normalized airfoils are assumed
/// (maybe just support normalized airfoils, though invariants need be check)
/// Airfoil data object, holds the collocation/node points of its boundary.
/// Invariants:
/// The first and last nodes should be equal. (Closed trailing edge)
#[derive(Debug)]
pub struct Airfoil {
    // Collocation points
    pts: Box<[Point]>,
}

#[derive(Debug, Error)]
pub enum AirfoilError {
    #[error("Insufficient number of points provided.")]
    NotEnoughPoints,

    #[error("Airfoil's trailing edge doesn't close (different start and end points).")]
    UnclosedTrailingEdge,
}

impl Airfoil {
    pub const MIN_POINTS : usize = 3;
    
    /// Create an Airfoil, taking either already owned data or cloning it.
    pub fn new(
        pts: impl Into<Box<[Point]>> + AsRef<[Point]>,
    ) -> Result<Self, AirfoilError> {
        let pts_ref = pts.as_ref();

        // Empty array
        if pts_ref.len() < Self::MIN_POINTS {
            cold_path();
            return Err(AirfoilError::NotEnoughPoints);
        }

        // These unwraps are safe because of the length check
        let fst = pts_ref.first().unwrap();
        let lst = pts_ref.last().unwrap();

        if fst.squared_distance(lst) > 1e-6 {
            return Err(AirfoilError::UnclosedTrailingEdge)
        }

        Ok(Self { pts: pts.into() })
    }

    /// Return the number of boundary points.
    pub fn num_points(&self) -> usize {
        self.pts.len()
    }

    /// Return immutable slice to the points.
    pub fn points(&self) -> &[Point] { &self.pts }
}