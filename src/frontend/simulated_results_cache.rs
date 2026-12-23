use crate::backend::simulation::simulation_results::SimulationResults;

#[derive(Debug, Default)]
pub struct Row {
    pub alpha: String,
    pub cl: String,
    pub cm: String,
    pub cd: String,
}

#[derive(Debug, Default)]
pub struct SimulationResultsCache {
    pub rows: Vec<Row>,
}

impl SimulationResultsCache {
    /// Cache the rows of the table, even if the results are cheap to iterate through,
    /// the string allocations hurt more.
    pub fn from_results(results: &SimulationResults) -> Self {
        let mut rows = Vec::with_capacity(results.num_alphas());

        // Iterate through the airfoil properties to cache the table rows
        for (alpha, prop) in results {
            rows.push(Row {
                alpha: format!("{:.3}", alpha.to_degrees()),
                cl: format!("{:.3}", prop.cl),
                cm: format!("{:.3}", prop.cm),
                cd: format!("{:.3}", prop.cd),
            });
        }

        Self { rows }
    }
}
