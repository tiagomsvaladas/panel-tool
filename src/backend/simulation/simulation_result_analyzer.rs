use ndarray::{Array1, Array2};
use thiserror::Error;
use crate::backend::simulation::panel::Panel;
use crate::backend::simulation::panel_method::eval_panel;
use crate::backend::simulation::simulation_fields::SimulationFields;
use crate::backend::structs::vector2::Vector2;

#[derive(Debug, Error)]
pub enum SimulationResultAnalyzerError {
    #[error("Number of panels doesn't match length of gamma vector + 1.")]
    MismatchedDimensions,
}

#[derive(Debug)]
pub(in crate::backend) struct SimulationResultAnalyzer {
    // Evaluation limits
    x_min: f64,
    x_max: f64,
    y_min: f64,
    y_max: f64,

    // Discretization grid length
    n : usize,
}

impl Default for SimulationResultAnalyzer {
    fn default() -> Self {
        Self {
            x_min: -0.5,
            x_max: 1.5,
            y_min: -1.0,
            y_max: 1.0,
            n: 100,
        }
    }
}

impl SimulationResultAnalyzer {
    /// Generate the velocity field for the panel method given the panels, their gammas, and the
    /// freestream angle of attack.
    #[allow(non_snake_case)]
    pub fn velocity_field(&self, panels: &[Panel], gammas: &[f64], alpha : f64)
        -> Result<SimulationFields, SimulationResultAnalyzerError> {
        if panels.len() + 1 != gammas.len() {return Err(SimulationResultAnalyzerError::MismatchedDimensions)}

        let xs = Array1::linspace(self.x_min, self.x_max, self.n);
        let ys = Array1::linspace(self.y_min, self.y_max, self.n);

        // Start already with the freestream velocity
        let (v_inf, u_inf) = alpha.sin_cos();

        // Final velocity field
        let mut U : Array2<f64> = Array2::zeros((self.n, self.n));
        let mut V : Array2<f64> = Array2::zeros((self.n, self.n));

        // Since potential flow follows Laplace's equation, the contributions of the vortex sheets
        // can be added individually
        // Iterate through both matrices with mut refs to their values
        ndarray::azip!((index (i, j), u in &mut U, v in &mut V) {
            let point = Vector2::new(xs[i], ys[j]);

            // Accumulate the velocity of each panel
            let (vx, vy) = panels
                .iter()
                .zip(gammas.windows(2))
                .fold((u_inf, v_inf), |(acc_u, acc_y), (panel, g)| {
                    let vel = eval_panel(panel, point, g[0], g[1]);
                    (acc_u + vel.x, acc_y + vel.y)
                });

            *u = vx;
            *v = vy;
        });

        Ok(SimulationFields::new(xs, ys, U, V))
    }
}