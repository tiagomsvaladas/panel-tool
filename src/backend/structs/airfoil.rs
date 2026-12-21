use crate::backend::structs::airfoil::AirfoilError::{DifferentLengthArrays, UnclosedLoop, ZeroSizedArrays};
use std::hint::cold_path;
use thiserror::Error;

/// TODO: have some form of cord length, for now, normalized airfoils are assumed
/// (maybe just support normalized airfoils, though invariants need be check)

/// Airfoil data object, holds the collocation/node points of its boundary.
/// Invariants:
/// xs and ys should have the same length.
/// The first and last nodes should be equal. (Closed trailing edge)
#[derive(Debug)]
pub struct Airfoil {
    // Collocation points
    xs: Box<[f64]>,
    ys: Box<[f64]>,
}

#[derive(Debug, Error)]
pub enum AirfoilError {
    #[error("Zero sized arrays.")]
    ZeroSizedArrays,

    #[error("Different length arrays.")]
    DifferentLengthArrays,

    #[error("Airfoil doesn't close (different start and end points).")]
    UnclosedLoop,
}

impl Airfoil {
    /// Create an Airfoil, taking either already owned data or cloning it.
    pub fn new(
        xs: impl Into<Box<[f64]>> + AsRef<[f64]>,
        ys: impl Into<Box<[f64]>> + AsRef<[f64]>,
    ) -> Result<Self, AirfoilError> {

        let x_ref = xs.as_ref();
        let y_ref = ys.as_ref();

        // As ref allows for checking the length
        if x_ref.len() != y_ref.len() {
            cold_path();
            return Err(DifferentLengthArrays);
        }

        // Empty array
        if x_ref.is_empty() {
            cold_path();
            return Err(ZeroSizedArrays);
        }

        if (x_ref.first().unwrap() - x_ref.last().unwrap()).abs() > 1e-4 ||
            (y_ref.first().unwrap() - y_ref.last().unwrap()).abs() > 1e-4 {
            return Err(UnclosedLoop);
        }

        Ok(Self {
            xs: xs.into(),
            ys: ys.into(),
        })
    }

    pub fn num_points(&self) -> usize {
        self.xs.len()
    }
}