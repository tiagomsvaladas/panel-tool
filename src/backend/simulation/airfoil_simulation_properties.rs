#[derive(Debug, Default, Clone)]
pub struct AirfoilSimulationProperties {
    pub cl : f64,
    pub cd : f64,
    pub cm : f64,
}

impl AirfoilSimulationProperties {
    pub fn new(cl : f64, cd : f64, cm : f64) -> Self {
        Self {cl, cd, cm }
    }
}