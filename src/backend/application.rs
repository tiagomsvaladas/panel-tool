use crate::backend::airfoil_generation::airfoil_generator::AirfoilGenerator;
use crate::backend::simulation::panel_method_solver::PanelMethodSolver;
use crate::backend::simulation::simulation_fields::SimulationFields;
use crate::backend::simulation::simulation_result_analyzer::SimulationResultAnalyzer;
use crate::backend::state::State;
use crate::backend::structs::vector2::Vector2;

#[derive(Debug, Default)]
pub struct Application {
    state: State,

    simulation_result_analyzer : SimulationResultAnalyzer,
}

impl Application {
    /// Calls the generator service to generate an airfoil with the desired parameters
    /// and, if successful, stores it in state, else, propagate error.
    pub fn airfoil_from_naca_code(&mut self, code: u16, num_points: usize) -> anyhow::Result<()> {
        let airfoil = AirfoilGenerator::from_naca(code, num_points)?;

        self.state.set_curr_airfoil(Some(airfoil));

        Ok(())
    }

    /// Resets state.
    pub fn reset(&mut self) {
        self.state.set_curr_airfoil(None);
        self.state.set_cached_panels(None);
        self.state.set_sim_run_results(None);
    }

    /// Returns a mutable slice for the current airfoil, if there is one, else, returns an empty
    /// slice.
    pub fn get_curr_airfoil_points(&self) -> &[Vector2] {
        self.state
            .curr_airfoil()
            .map(|airfoil| airfoil.points())
            .unwrap_or(&[])
    }

    /// Calculates a single simulation with a given angle of attack [rad], and stores the results
    /// in the state.
    pub fn run_simulation(&mut self, alpha: f64) -> anyhow::Result<()> {
        if let Some(airfoil) = self.state.curr_airfoil() {
            let panels = PanelMethodSolver::generate_panels(airfoil.points());
            let results = PanelMethodSolver::solve(panels.as_ref(), alpha);

            // Cache results
            self.state.set_cached_panels(Some(panels));
            self.state.set_sim_run_results(Some(results));

            return Ok(());
        }

        anyhow::bail!("No airfoil created.")
    }

    pub fn create_last_sim_vel_field(&mut self) -> anyhow::Result<SimulationFields> {
        if let Some(sim) = self.state.sim_run_results()
        {
            if let Some(panels) = self.state.cached_panels() {
                return Ok(
                    self.simulation_result_analyzer.velocity_field(panels, sim.gammas.as_ref(), sim.alpha)?
                );
            }

            anyhow::bail!("No cached panels for the airfoil.")
        }

        anyhow::bail!("No simulation results.")
    }
}
