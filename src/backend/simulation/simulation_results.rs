#[derive(Debug)]
pub struct SimulationResults {
    pub alpha : f64,
    pub gammas : Box<[f64]>,
}

impl SimulationResults {
    pub fn new(alpha : f64, gammas : Box<[f64]>) -> Self {
        Self { alpha, gammas }
    }
}