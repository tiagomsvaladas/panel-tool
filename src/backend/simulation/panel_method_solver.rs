use std::f64::consts::PI;
use crate::backend::simulation::panel::Panel;
use crate::backend::simulation::panel_method::panel_method_helpers::norm_psi;
use crate::backend::structs::vector2::Vector2;
use faer::Mat;
use faer::linalg::solvers::Solve;

#[derive(Default, Debug)]
pub struct PanelMethodSolver;

impl PanelMethodSolver {
    /// Solve the system of equations.
    /// The angle of attack describe the freestream velocity, as the system is linear in its intensity.
    /// The result is a vector of circulations that enforce the no penetration condition of the panels
    /// and the Kutta condition.
    /// The first point and last point should be the trailing edge for the Kutta condition.
    #[must_use]
    pub fn solve(&self, panels: &[Panel], alpha: f64) -> Box<[f64]> {
        let v_inf = Vector2::new(alpha.cos(), alpha.sin());

        let num_points = panels.len() + 1;
        let num_panels = panels.len();

        // Initialize matrix system
        let mut a: Mat<f64> = Mat::zeros(num_points, num_points);
        let mut b: Mat<f64> = Mat::zeros(num_points, 1);

        // Loop over panels
        for i in 0..num_panels {
            let mid = panels[i].midpoint();
            let normal = panels[i].normal();

            // Upwash due to the freestream: -V_inf dot n
            b[(i, 0)] = -v_inf.dot(normal);

            // Iterate through all the circulations
            for k in 0..num_panels {
                let (psi1, psi2) = if i == k {
                    (
                        Vector2::new(0.25, 1.0 / (2.0 * PI)),
                        Vector2::new(0.25, -1.0 / (2.0 * PI)),
                    )
                } else {
                    let p = panels[k].point_global_to_local(mid);
                    norm_psi(p)
                };

                // Write the contribution for the 2 gammas directly
                a[(i, k)] += panels[k].vector_local_to_global(psi1).dot(normal);
                a[(i, k + 1)] += panels[k].vector_local_to_global(psi2).dot(normal);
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
        vec.into_boxed_slice()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::structs::airfoil::NormalizedAirfoil;

    #[test]
    fn prototype_test() {
        // NACA4412
        const POINTS: [Vector2; 21] = [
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

        let airfoil = NormalizedAirfoil::new(POINTS);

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

        let x = PanelMethodSolver::default().solve(airfoil.panels(), 3.0_f64.to_radians());

        for i in 0..PRE_CALC_X.len() {
            assert!((x[i] - PRE_CALC_X[i]).abs() < 1e-1);
        }
    }
}
