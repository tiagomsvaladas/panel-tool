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
