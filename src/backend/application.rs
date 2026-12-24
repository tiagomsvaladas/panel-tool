use crate::backend::airfoil_generation::airfoil_generator::AirfoilGenerator;
use crate::backend::parsing::program_parser::ProgramParser;
use crate::backend::simulation::panel_method_solver::PanelMethodSolver;
use crate::backend::simulation::simulation_field::SimulationField;
use crate::backend::simulation::simulation_result_analyzer::SimulationResultAnalyzer;
use crate::backend::simulation::simulation_results::SimulationResults;
use crate::backend::state::State;
use crate::backend::structs::vector2::Vector2;

#[derive(Debug, Default)]
pub struct Application {
    state: State,

    program_parser: ProgramParser,
    airfoil_generator: AirfoilGenerator,
    panel_method_solver: PanelMethodSolver,
    simulation_analyzer: SimulationResultAnalyzer,
}

impl Application {
    /// Calls the generator service to generate an airfoil with the desired parameters
    /// and, if successful, stores it in state, else, propagate error.
    pub fn airfoil_from_naca_code(&mut self, code: u16, num_points: usize) -> anyhow::Result<()> {
        let airfoil = self
            .airfoil_generator
            .generate_from_naca(code, num_points)?;

        self.state.set_curr_airfoil(Some(airfoil));
        self.state.set_simulation_results(None);

        Ok(())
    }

    pub fn airfoil_from_file(&mut self, buffer: &[u8]) -> anyhow::Result<()> {
        let points = self.program_parser.read_points(buffer)?;

        let airfoil = self
            .airfoil_generator
            .generate_from_points(points.as_ref())?;

        self.state.set_curr_airfoil(Some(airfoil));
        self.state.set_simulation_results(None);

        Ok(())
    }

    /// Resets state.
    pub fn reset(&mut self) {
        self.state.set_curr_airfoil(None);
        self.state.set_simulation_results(None);
    }

    /// Returns an option containing a mutable slice for the current airfoil.
    pub fn get_airfoil_points(&self) -> Option<&[Vector2]> {
        self.state.curr_airfoil().map(|airfoil| airfoil.points())
    }

    /// Returns an option containing the reference to the last simulation results.
    pub fn get_simulation_results(&self) -> Option<&SimulationResults> {
        self.state.simulation_results()
    }

    /// Calculates a single simulation with a given angle of attack [rad], and stores the results
    /// in the state.
    pub fn single_run(&mut self, alpha: f64) -> anyhow::Result<()> {
        if let Some(airfoil) = self.state.curr_airfoil() {
            let gammas = self.panel_method_solver.solve(airfoil.panels(), alpha);

            // This shouldn't return an error
            let properties =
                self.simulation_analyzer
                    .calculate_coefficients(airfoil, gammas.as_ref(), alpha)?;

            let results =
                SimulationResults::from_single(airfoil.points(), airfoil.panels(), alpha, properties, gammas);

            // Store results
            self.state.set_simulation_results(Some(results));

            return Ok(());
        }

        anyhow::bail!("No airfoil created.")
    }

    /// Executes a simulation for various angles of attack [rad] from alpha_min to alpha_max
    /// with num_alphas values.
    pub fn batch_run(
        &mut self,
        alpha_min: f64,
        alpha_max: f64,
        num_alphas: usize,
    ) -> anyhow::Result<()> {
        if let Some(airfoil) = self.state.curr_airfoil() {
            let mut results = SimulationResults::new(airfoil.points(), airfoil.panels(), num_alphas);

            // linspace
            let step = (alpha_max - alpha_min) / (num_alphas - 1) as f64;
            for i in 0..num_alphas {
                let alpha = alpha_min + step * (i as f64);

                let gammas = self.panel_method_solver.solve(airfoil.panels(), alpha);

                // This shouldn't return an error
                let properties = self.simulation_analyzer.calculate_coefficients(
                    airfoil,
                    gammas.as_ref(),
                    alpha,
                )?;

                // Fill results
                results.set(i, alpha, properties, gammas.as_ref());
            }

            // Store results
            self.state.set_simulation_results(Some(results));

            return Ok(());
        }

        anyhow::bail!("No airfoil created.")
    }

    /// Saves the results of the last simulation to a memory buffer.
    /// This can be used to save to a file.
    pub fn save_results_to_buffer(&self, buffer: &mut Vec<u8>) -> anyhow::Result<()> {
        if let Some(result) = self.state.simulation_results() {
            self.program_parser.write_results(buffer, result)?;

            return Ok(());
        }

        anyhow::bail!("No simulation ran yet.")
    }

    pub fn create_pressure_coefficient_field(
        &self,
        run: usize,
        x_lim: std::ops::RangeInclusive<f64>,
        y_lim: std::ops::RangeInclusive<f64>,
        width: usize,
    ) -> anyhow::Result<SimulationField> {
        if let Some(airfoil) = self.state.curr_airfoil() {
            if let Some(results) = self.state.simulation_results() {
                if run >= results.num_runs() {
                    anyhow::bail!("Non-existent run index");
                }

                // Get a discretized grid
                let (xs, ys) = self.simulation_analyzer.create_grid(x_lim, y_lim, width);

                // Evaluate the pressure coefficient at this grid
                let cps = self.simulation_analyzer.calculate_pressure_coefficient(
                    airfoil,
                    results.gamma_slice(run),
                    results.alpha(run),
                    xs.as_ref(),
                    ys.as_ref(),
                )?;

                return Ok(SimulationField::new(width, width, xs, ys, cps));
            }

            anyhow::bail!("No simulation ran yet.")
        }

        anyhow::bail!("No airfoil created.")
    }
}
