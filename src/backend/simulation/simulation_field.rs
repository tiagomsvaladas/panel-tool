pub struct SimulationField {
    pub xs : Box<[f64]>,
    pub ys : Box<[f64]>,
    pub zs : Box<[f64]>,
}

impl SimulationField {
    pub fn new<T>(xs : T, ys : T, zs : T) -> Self where T: Into<Box<[f64]>> {
        Self {
            xs : xs.into(),
            ys : ys.into(),
            zs : zs.into(),
        }
    }
}