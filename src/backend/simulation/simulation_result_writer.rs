use crate::backend::simulation::simulation_results::SimulationResults;
use std::io::Write;

#[derive(Default, Debug)]
pub struct SimulationResultsWriter;

impl SimulationResultsWriter {
    /// Write results to an io::Write buffer, which supports new lines.
    pub fn write_results(
        &self,
        mut writer: impl Write,
        results: &SimulationResults,
    ) -> std::io::Result<()> {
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
                write!(writer, "; ")?;
            }
            write!(writer, "[{:.4}, {:.4}]", point.x, point.y)?;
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
