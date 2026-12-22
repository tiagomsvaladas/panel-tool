use ndarray::{Array1, Array2};

#[derive(Debug)]
pub struct SimulationFields {
    pub x : Array1<f64>,
    pub y : Array1<f64>,
    pub u : Array2<f64>,
    pub v : Array2<f64>,

    pub cp : Array2<f64>,
}

impl SimulationFields {
    pub fn new(x : Array1<f64>, y : Array1<f64>, u : Array2<f64>, v : Array2<f64>) -> Self {

        let cp = 1.0 - (u.pow2() + v.pow2());
        Self {
            x,
            y,
            u,
            v,
            cp
        }
    }
}