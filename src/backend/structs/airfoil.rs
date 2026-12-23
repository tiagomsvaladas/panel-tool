use crate::backend::simulation::panel::Panel;
use crate::backend::structs::vector2::Vector2;
use std::hint::cold_path;
use thiserror::Error;

/// TODO: have some form of cord length, for now, normalized airfoils are assumed
/// (maybe just support normalized airfoils, though invariants need be check)
/// Airfoil data object, holds the collocation/node points of its boundary.
/// Invariants:
/// The first and last nodes should be equal. (Closed trailing edge);
/// Winding order should be counter clockwise:
/// Trailing edge -> upper surface -> leading edge -> lower surface -> trailing edge;
/// Number of points > MIN_POINTS
#[derive(Debug)]
pub struct Airfoil {
    // Collocation points
    pts: Box<[Vector2]>,

    panels: Box<[Panel]>,

    chord_length: f64,
}

#[derive(Debug, Error)]
pub enum AirfoilError {
    #[error("Insufficient number of points provided.")]
    NotEnoughPoints,

    #[error("Airfoil's trailing edge doesn't close (different start and end points).")]
    UnclosedTrailingEdge,
}

impl Airfoil {
    pub const MIN_POINTS: usize = 3;

    /// Create an Airfoil, taking either already owned data or cloning it.
    pub fn new(pts: impl Into<Box<[Vector2]>> + AsRef<[Vector2]>) -> Result<Self, AirfoilError> {
        let pts_ref = pts.as_ref();

        // Empty array
        if pts_ref.len() < Self::MIN_POINTS {
            cold_path();
            return Err(AirfoilError::NotEnoughPoints);
        }

        // These unwraps are safe because of the length check
        let fst = pts_ref.first().unwrap();
        let lst = pts_ref.last().unwrap();

        if fst.squared_distance(*lst) > 1e-6 {
            return Err(AirfoilError::UnclosedTrailingEdge);
        }

        let panels = Self::generate_panels(pts_ref);

        Ok(Self {
            pts: pts.into(),
            panels,
            chord_length: 1.0,
        })
    }

    /// Auxiliary function to create the panel array with cached values for storing and reuse.
    #[must_use]
    fn generate_panels(pts: &[Vector2]) -> Box<[Panel]> {
        let num_panels = pts.len() - 1;
        let mut panels: Vec<Panel> = Vec::with_capacity(num_panels);

        let ptr = panels.as_mut_ptr();

        // Create panels
        (0..num_panels).for_each(|i| unsafe { *ptr.add(i) = Panel::new(pts[i], pts[i + 1]) });

        unsafe {
            panels.set_len(num_panels);
        }

        panels.into_boxed_slice()
    }

    /// Return the number of boundary points.
    pub fn num_points(&self) -> usize {
        self.pts.len()
    }

    /// Return immutable slice to the points.
    pub fn points(&self) -> &[Vector2] {
        &self.pts
    }

    pub fn panels(&self) -> &[Panel] {
        &self.panels
    }

    pub fn chord_length(&self) -> f64 {
        self.chord_length
    }
}
