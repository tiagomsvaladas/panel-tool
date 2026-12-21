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
    /// Create an Airfoil, taking either already owned data or cloning it.
    pub fn new(
        pts: impl Into<Box<[Point]>> + AsRef<[Point]>,
    ) -> Result<Self, AirfoilError> {
        let pts_ref = pts.as_ref();

        // Empty array
        if pts_ref.len() < 2 {
            cold_path();
            return Err(AirfoilError::NotEnoughPoints);
        }
        
        if pts_ref.first().unwrap().squared_distance(pts_ref.last().unwrap()) > 1e-6 {
            return Err(AirfoilError::UnclosedTrailingEdge)
        }

        Ok(Self { pts: pts.into() })
    }

    pub fn num_points(&self) -> usize {
        self.pts.len()
    }
}