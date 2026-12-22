use crate::backend::simulation::panel::Panel;
use crate::backend::simulation::simulation_results::SimulationResults;
use crate::backend::structs::airfoil::Airfoil;

#[derive(Debug, Default)]
pub(super) struct State {
    curr_airfoil: Option<Airfoil>,

    cached_panels: Option<Box<[Panel]>>,

    sim_run_results: Option<SimulationResults>,
}

impl State {
    // region Getters
    pub fn curr_airfoil(&self) -> Option<&Airfoil> {
        self.curr_airfoil.as_ref()
    }

    pub fn cached_panels(&self) -> Option<&[Panel]> {
        self.cached_panels.as_ref().map(|x| x.as_ref())
    }

    pub fn sim_run_results(&self) -> Option<&SimulationResults> {
        self.sim_run_results.as_ref()
    }
    // endregion

    // region Setters
    pub fn set_curr_airfoil(&mut self, airfoil: Option<Airfoil>) {
        self.curr_airfoil = airfoil;
    }

    pub fn set_cached_panels(&mut self, panels: Option<Box<[Panel]>>) {
        self.cached_panels = panels;
    }

    pub fn set_sim_run_results(&mut self, sim_run_results: Option<SimulationResults>) {
        self.sim_run_results = sim_run_results;
    }
    // endregion
}
