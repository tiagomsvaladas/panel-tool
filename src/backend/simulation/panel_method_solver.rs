use faer::linalg::solvers::Solve;
use faer::Mat;
use crate::backend::simulation::panel::Panel;
use crate::backend::simulation::simulation_results::SimulationResults;
use crate::backend::structs::vector2::Vector2;

pub struct PanelMethodSolver;

impl PanelMethodSolver {
    /// Auxiliary function to create the panel array for storing and reuse.
    #[must_use]
    pub fn generate_panels(pts: &[Vector2]) -> Box<[Panel]> {
        let num_panels = pts.len() - 1;
        let mut panels: Vec<Panel> = Vec::with_capacity(num_panels);

        let ptr = panels.as_mut_ptr();

        // Create panels
        (0..num_panels).for_each(|i| unsafe {
            *ptr.add(i) = Panel::new(pts[i], pts[i + 1])
        });

        unsafe { panels.set_len(num_panels); }

        panels.into_boxed_slice()
    }

    #[must_use]
    pub fn solve(panels: &[Panel], alpha: f64) -> SimulationResults {
        let v_inf = Vector2::new(alpha.cos(), alpha.sin());

        let num_points = panels.len() + 1;
        let num_panels = panels.len();

        // Initialize matrix system
        let mut a: Mat<f64> = Mat::zeros(num_points, num_points);
        let mut b: Mat<f64> = Mat::zeros(num_points, 1);

        for i in 0..num_panels {
            // upwash due to the freestream: V_inf dot n
            b[(i, 0)] = -v_inf.dot(panels[i].normal());

            for j in 0..num_points {
                a[(i, j)] = crate::backend::simulation::panel_method::panel_method_helpers::upwash(panels, i, j);
            }
        }

        // Kutta condition
        b[(num_points - 1, 0)] = 0.0;
        a[(num_points - 1, 0)] = 1.0;
        a[(num_points - 1, num_points - 1)] = 1.0;

        // Solve with LU partial decomposition, good method for non-singular square matrices
        let plu = a.partial_piv_lu();
        let x = plu.solve(&b);

        // Convert to box
        let vec: Vec<f64> = (0..x.nrows()).map(|i| x[(i, 0)]).collect();
        SimulationResults::new(alpha, vec.into_boxed_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prototype_test() {
        // NACA4412
        const POINTS : [Vector2; 21] = [
            Vector2::new(1.000000000000000, -0.000000000000000),
            Vector2::new(0.975972447358991, 0.006669430878125),
            Vector2::new(0.905964796345150, 0.024708585164396),
            Vector2::new(0.796195066321611, 0.049065029459526),
            Vector2::new(0.656805932225007, 0.073424092184280),
            Vector2::new(0.501174410102445, 0.091737343498912),
            Vector2::new(0.343868930454965, 0.098791863511140),
            Vector2::new(0.200538530575680, 0.088043960752438),
            Vector2::new(0.088560250691998, 0.062342838903176),
            Vector2::new(0.019693407908321, 0.030193230389623),
            Vector2::new(0.0, 0.0),
            Vector2::new(0.029250075796526, -0.020703966723300),
            Vector2::new(0.102422754933055, -0.028705551332863),
            Vector2::new(0.211676217131847, -0.026841135989380),
            Vector2::new(0.347114075170088, -0.020277451643959),
            Vector2::new(0.498825589897555, -0.013959565721135),
            Vector2::new(0.652211062149941, -0.007818442215530),
            Vector2::new(0.791590185970862, -0.003543118555610),
            Vector2::new(0.903052198029797, -0.001270545994254),
            Vector2::new(0.975084068936163, -0.000276714417322),
            Vector2::new(1.000000000000000, 0.000000000000000),
        ];

        let panels = PanelMethodSolver::generate_panels(&POINTS);

        // Calculated in MATLAB solver for 3º angle of attack
        const PRE_CALC_X: [f64; 21] = [
            -0.235255735983326,
            -0.915106278931551,
            -1.048111001567855,
            -1.145842153653364,
            -1.230724127666119,
            -1.312073392952124,
            -1.406656459748022,
            -1.453470063250669,
            -1.455337877982636,
            -1.441096323012965,
            -0.456818210490459,
            0.826731600250075,
            0.928776828838698,
            0.923953266765196,
            0.907562897692639,
            0.909998011149350,
            0.901560051420955,
            0.894202934712265,
            0.881680721697775,
            0.837643125243684,
            0.235255735983326,
        ];

        let gammas = PanelMethodSolver::solve(panels.as_ref(), 0.052).gammas;

        for i in 0..PRE_CALC_X.len() {
            assert!((gammas[i] - PRE_CALC_X[i]).abs() < 1e-1);
        }
    }
}