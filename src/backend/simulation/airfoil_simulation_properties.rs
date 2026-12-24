#[derive(Debug, Default, Clone)]
pub struct AirfoilCoefficients {
    pub cps: Box<[f64]>,
    pub cl: f64,
    pub cd: f64,
    pub cm: f64,
}

impl AirfoilCoefficients {
    pub fn new(cps : Box<[f64]>, cl: f64, cd: f64, cm: f64) -> Self {
        Self { cps, cl, cd, cm }
    }
}
