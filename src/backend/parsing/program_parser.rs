use crate::backend::simulation::simulation_results::SimulationResults;
use std::io::{Read, Write};
use crate::backend::parsing::parsing_error::ParsingError;
use crate::backend::structs::vector2::Vector2;

#[derive(Debug)]
pub struct ProgramParser {
    point_open_char  : char,
    point_close_char : char,
    point_delimiter  : char,
    coordinate_delimiter  : char,
}

impl Default for ProgramParser {
    fn default() -> Self {
        Self {
            point_open_char         : '[',
            point_close_char        : ']',
            point_delimiter         : ';',
            coordinate_delimiter    : ',',
        }
    }
}

impl ProgramParser {
    pub fn read_points(&self, mut reader: impl Read) -> Result<Box<[Vector2]>, ParsingError> {
        // Read contents of the buffer into a string
        // [x, y]; [x, y]
        let mut buffer = String::new();
        reader.read_to_string(&mut buffer)?;

        // Point storage
        let mut points = Vec::new();

        // [x, y]
        for raw in buffer.split(self.point_delimiter) {
            let raw = raw.trim();
            if raw.is_empty() {
                continue;
            }

            if let Some(str) = raw.strip_circumfix(self.point_open_char, self.point_close_char) {
                // x, y
                if let Some((x_str, y_str)) = str.split_once(self.coordinate_delimiter) {
                    let x : f64 = x_str.trim().parse().map_err(|_| ParsingError::CoordinateParsingError(0))?;
                    let y : f64 = y_str.trim().parse().map_err(|_| ParsingError::CoordinateParsingError(1))?;

                    // Append point
                    points.push(Vector2::new(x, y));
                } else {
                    return Err(ParsingError::InvalidCoordinateDelimiter);
                }

            } else {
                return Err(ParsingError::InvalidPointDelimiter);
            }

        }


        Ok(points.into_boxed_slice())
    }

    /// Write results to an io::Write buffer, which supports new lines.
    pub fn write_results(
        &self,
        mut writer: impl Write,
        results: &SimulationResults,
    ) -> Result<(), ParsingError> {
        // Write matrix
        writeln!(
            writer,
            "Alpha is always in degrees. Cm has quarter chord reference, positive pitching is nose-up."
        )?;
        writeln!(writer, "alpha, Cl, Cd, Cm")?;

        for i in 0..results.num_alphas() {
            let prop = &results.props[i];
            writeln!(
                writer,
                "{:.3}, {:.3}, {:.3}, {:.3}",
                results.alphas[i].to_degrees(),
                prop.cl,
                prop.cd,
                prop.cm
            )?;
        }

        writeln!(writer)?;

        // Collocation points
        writeln!(writer, "Collocation points:")?;
        for (j, point) in results.points.iter().enumerate() {
            if j > 0 {
                write!(writer, "{}", self.point_delimiter)?;
            }
            write!(writer, "{}{:.4}{} {:.4}{}", self.point_open_char, point.x,
                   self.coordinate_delimiter, point.y, self.point_close_char)?;
        }

        writeln!(writer)?;
        writeln!(writer)?;

        // Write circulations
        writeln!(writer, "Circulations of each node as a function of alpha")?;
        for (i, alpha) in results.alphas.iter().enumerate() {
            write!(writer, "({:.3}): ", alpha.to_degrees())?;

            for j in 0..results.num_points() {
                if j > 0 {
                    write!(writer, ", ")?;
                }
                write!(writer, "{:.3}", results.gamma(i, j))?;
            }
            writeln!(writer)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_parsing_test() {
        single_test(
            "[0, 0]; [3, 5]; [0.5, 13.78]",
            &[
                Vector2::new(0.0, 0.0),
                Vector2::new(3.0, 5.0),
                Vector2::new(0.5, 13.78),
            ]
        );

        single_test(
            "[8.1415926535897932384626433832795, 0]",
            &[
                Vector2::new(8.1415926535897932384626433832795, 0.0),
            ]
        );

        fn single_test(input : &'static str, expected : &[Vector2]) {
            let service = ProgramParser::default();
            let output = service.read_points(input.as_bytes()).unwrap();

            for i in 0..output.len() {
                let p1 = output[i];
                let p2 = expected[i];
                assert_eq!(p1.x, p2.x);
                assert_eq!(p1.y, p2.y);
            }

        }

    }
}