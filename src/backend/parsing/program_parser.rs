use crate::backend::parsing::parsing_error::ParsingError;
use crate::backend::simulation::simulation_results::SimulationResults;
use crate::backend::structs::vector2::Vector2;
use std::io::{BufRead, BufReader, Read, Write};

#[derive(Debug)]
pub struct ProgramParser {
    point_open_char: char,
    point_close_char: char,
    point_delimiter: char,
    coordinate_delimiter: char,
}

impl Default for ProgramParser {
    fn default() -> Self {
        Self {
            point_open_char: '[',
            point_close_char: ']',
            point_delimiter: ';',
            coordinate_delimiter: ',',
        }
    }
}

impl ProgramParser {
    /// Reads a buffer to a vector of points, in Selig or Lednicer format
    pub fn read_points(&self, reader: impl Read) -> Result<Box<[Vector2]>, ParsingError> {
        let mut reader = BufReader::new(reader);

        // Skip header
        let mut header = String::new();
        reader.read_line(&mut header)?;

        // Point storage
        let mut points = Vec::new();

        let mut is_first_num_value = true;

        let mut line = String::new();
        while reader.read_line(&mut line)? > 0 {
            if line.trim().is_empty() {
                line.clear();
                continue;
            }

            let mut parts = line.split_whitespace();

            // Assign X value
            let x = if let Some(part) = parts.next() {
                part.parse::<f64>()
                    .map_err(|_| ParsingError::CoordinateParsingError(0))?
            } else {
                return Err(ParsingError::CoordinateParsingError(0));
            };

            // Assign Y value
            let y = if let Some(part) = parts.next() {
                part.parse::<f64>()
                    .map_err(|_| ParsingError::CoordinateParsingError(1))?
            } else {
                return Err(ParsingError::CoordinateParsingError(1));
            };

            // Check for Lednicer metadata
            if is_first_num_value {
                is_first_num_value = false;

                // If the first point coordinates are both numbers bigger than 1
                // this is Lednicer metadata, so skip
                if x > 1.0 && y > 1.0 {
                    line.clear();
                    continue;
                }
            }

            points.push(Vector2::new(x, y));
            line.clear();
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

        for (alpha, prop) in results {
            writeln!(
                writer,
                "{:.3}, {:.3}, {:.3}, {:.3}",
                alpha.to_degrees(),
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
            write!(
                writer,
                "{}{:.4}{} {:.4}{}",
                self.point_open_char,
                point.x,
                self.coordinate_delimiter,
                point.y,
                self.point_close_char
            )?;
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
            "TEST\n0 0\n3 5\n0.5 13.78",
            &[
                Vector2::new(0.0, 0.0),
                Vector2::new(3.0, 5.0),
                Vector2::new(0.5, 13.78),
            ],
        );

        single_test(
            "TEST\n\n0.1415926535897932384626433832795 0\n",
            &[Vector2::new(0.1415926535897932384626433832795, 0.0)],
        );

        single_test(
            "TEST\n16.0 16.0\n\n0.1415926535897932384626433832795 0\n\n\n2.0 4.0",
            &[
                Vector2::new(0.1415926535897932384626433832795, 0.0),
                Vector2::new(2.0, 4.0),
            ],
        );

        fn single_test(input: &'static str, expected: &[Vector2]) {
            let service = ProgramParser::default();
            let output = service.read_points(input.as_bytes()).unwrap();

            assert_eq!(output.len(), expected.len());
            for i in 0..output.len() {
                let p1 = output[i];
                let p2 = expected[i];
                assert_eq!(p1.x, p2.x);
                assert_eq!(p1.y, p2.y);
            }
        }
    }
}
