use crate::backend::airfoil_generation::airfoil_generator::AirfoilGenerator;
use crate::backend::simulation::panel_method_solver::PanelMethodSolver;
use crate::backend::state::State;
use crate::backend::structs::vector2::Vector2;

#[derive(Debug, Default)]
pub struct Application {
    state: State,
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
    pub fn single_run(&mut self, alpha: f64) -> anyhow::Result<()> {
        if let Some(airfoil) = self.state.curr_airfoil() {
            let _gammas = PanelMethodSolver::solve(airfoil.panels(), alpha);

            // Store results
            // self.state.set_sim_run_results(Some(results));

            return Ok(());
        }

        anyhow::bail!("No airfoil created.")
    }

    pub fn batch_run(&mut self, alpha_min : f64, alpha_max: f64, num_alphas : usize) -> anyhow::Result<()> {
        if let Some(airfoil) = self.state.curr_airfoil() {
            // linspace
            let step = (alpha_max - alpha_min) / (num_alphas - 1) as f64;
            for i in 0..num_alphas {
                let alpha = alpha_min + step * (i as f64);

                let _gammas = PanelMethodSolver::solve(airfoil.panels(), alpha);
            }

            return Ok(());
        }

        anyhow::bail!("No airfoil created.")
    }
}
