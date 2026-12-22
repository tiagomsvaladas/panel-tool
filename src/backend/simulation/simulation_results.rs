#[derive(Debug)]
pub struct SimulationResults {
    pub gammas : Box<[f64]>,
}

impl SimulationResults {
    pub fn new(gammas : Box<[f64]>) -> Self {
        Self { gammas }
    }
}