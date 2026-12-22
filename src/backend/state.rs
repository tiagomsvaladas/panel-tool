use crate::backend::simulation::simulation_results::SimulationResults;
use crate::backend::structs::airfoil::Airfoil;

#[derive(Debug, Default)]
pub(super) struct State {
    curr_airfoil: Option<Airfoil>,

    sim_run_results: Option<SimulationResults>,
}

impl State {
    // region Getters
    pub fn curr_airfoil(&self) -> Option<&Airfoil> {
        self.curr_airfoil.as_ref()
    }

    pub fn sim_run_results(&self) -> Option<&SimulationResults> {
        self.sim_run_results.as_ref()
    }
    // endregion

    // region Setters
    pub fn set_curr_airfoil(&mut self, airfoil: Option<Airfoil>) {
        self.curr_airfoil = airfoil;
    }

    pub fn set_sim_run_results(&mut self, sim_run_results: Option<SimulationResults>) {
        self.sim_run_results = sim_run_results;
    }
    // endregion
}
