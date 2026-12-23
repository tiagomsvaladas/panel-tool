use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParsingError {
    #[error("IO Error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Invalid point delimiter matching.")]
    InvalidPointDelimiter,

    #[error("Invalid coordinate matching.")]
    InvalidCoordinateDelimiter,

    #[error("Coordinate parsing error: {0}")]
    CoordinateParsingError(u8),
}