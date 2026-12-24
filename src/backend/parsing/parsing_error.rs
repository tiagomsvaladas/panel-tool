use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParsingError {
    #[error("IO Error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Coordinate parsing error: {0}")]
    CoordinateParsingError(u8),
}
