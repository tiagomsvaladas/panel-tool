use crate::backend::simulation::simulation_results::SimulationResults;
use crate::backend::structs::airfoil::NormalizedAirfoil;

#[derive(Debug, Default)]
pub(super) struct State {
    curr_airfoil: Option<NormalizedAirfoil>,

    simulation_results: Option<SimulationResults>,
}

impl State {
    // region Getters
    pub fn curr_airfoil(&self) -> Option<&NormalizedAirfoil> {
        self.curr_airfoil.as_ref()
    }

    pub fn simulation_results(&self) -> Option<&SimulationResults> {
        self.simulation_results.as_ref()
    }
    // endregion

    // region Setters
    pub fn set_curr_airfoil(&mut self, airfoil: Option<NormalizedAirfoil>) {
        self.curr_airfoil = airfoil;
    }

    pub fn set_simulation_results(&mut self, results: Option<SimulationResults>) {
        self.simulation_results = results;
    }
    // endregion
}
