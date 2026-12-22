use crate::backend::simulation::panel::Panel;
use crate::backend::simulation::panel_method::panel_method_helpers::upwash;
use crate::backend::structs::vector2::Vector2;
use faer::Mat;
use faer::linalg::solvers::Solve;

/// The panel method consists of forming a linear system equations Ax + b = 0,
/// where in this case, x is the vector of circulation at every node, A is the upwash matrix,
/// where A i,j is the upwash influence of γ i at the panel j, b is the upwash influence vector
/// of the freestream at every panel. To make the system determined, the last row of A and last
/// element of b form the Kutta condition, γ0 + γn = 0.
///
/// To calculate the upwash, the following method is used:
///
/// Consider a linearly varying panel, from (0, 0) to (1,0), with γ1 at the first point and
/// γ2 at the second point. The velocity of a point due to the panel is the sum of the 2
/// contributions, where the panel only has γ1 != 0 and where the panel only has γ2 != 0.
/// ψ = ψ1 + ψ2.
/// To form the matrix, the γ needs be factored so the upwash can be written as Ax, meaning,
/// to calculate the upwash, it's only needed to have ψ/γ1 = ψ1/γ1 + ψ2/γ2,
/// where, in this case ψ1/γ1 and ψ2/γ1 are just functions of the point of evaluation (x, y)
/// as the velocity is in local space, and γ1 is considered to be 1 in ψ1 and 0 in ψ2, and
/// vice versa.
pub(super) mod panel_method_helpers {
    use crate::backend::simulation::panel::Panel;
    use crate::backend::structs::vector2::Vector2;
    use std::f64::consts::PI;

    /// u/γ1(x, y) and v/γ1(x, y) in local space. Returns (u, v).
    fn norm_psi1(p: Vector2) -> Vector2 {
        // Distance to edges
        let r1 = p.norm();
        let r2 = p.distance(Vector2::new(1.0, 0.0));

        // Angle to edges
        let theta1 = p.y.atan2(p.x);
        let theta2 = p.y.atan2(p.x - 1.0);

        let cst = 1.0 / (2.0 * PI);

        let u = -cst * (p.y * (r1 / r2).ln() + (1.0 - p.x) * (theta2 - theta1));
        let v = cst * ((p.x - 1.0) * (r2 / r1).ln() - p.y * (theta2 - theta1) + 1.0);

        Vector2::new(u, v)
    }

    /// u/γ2(x, y) and v/γ2(x, y) in local space. Returns (u, v).
    fn norm_psi2(p: Vector2) -> Vector2 {
        // Distance to edges
        let r1 = p.norm();
        let r2 = p.distance(Vector2::new(1.0, 0.0));

        // Angle to edges
        let theta1 = p.y.atan2(p.x);
        let theta2 = p.y.atan2(p.x - 1.0);

        let cst = 1.0 / (2.0 * PI);

        let u = -cst * (p.y * (r2 / r1).ln() + p.x * (theta2 - theta1));
        let v = cst * (p.x * (r1 / r2).ln() + p.y * (theta2 - theta1) - 1.0);

        Vector2::new(u, v)
    }

    /// Calculate influence γj in panel i's upstream
    pub(super) fn upwash(panels: &[Panel], i: usize, j: usize) -> f64 {
        let mut vel = Vector2::new(0.0, 0.0);

        // If it is the first circulation, there is no panel before to evaluate/influence
        if j > 0 {
            // Evaluate the midpoint of panel i in panel j-1 in local space
            let v = if i == j - 1 {
                // Self influence case, the normal velocity is already a fixed case
                Vector2::new(0.25, -1.0 / (2.0 * PI))
            } else {
                let p = panels[j - 1].point_global_to_local(panels[i].midpoint());

                // Evaluate only the contribution of γ2 = γj
                norm_psi2(p)
            };

            vel += panels[j - 1].vector_local_to_global(v);
        }

        // If it is the last circulation, there is no panel after to evaluate/influence
        if j < panels.len() {
            // Evaluate the midpoint of panel i in panel j in local space
            let v = if i == j {
                // Self influence case, the normal velocity is already a fixed case
                Vector2::new(0.25, 1.0 / (2.0 * PI))
            } else {
                let p = panels[j].point_global_to_local(panels[i].midpoint());

                // Evaluate only the contribution of γ1 = γj
                norm_psi1(p)
            };

            vel += panels[j].vector_local_to_global(v);
        }

        // Upwash (global space)
        vel.dot(panels[i].normal())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_self_influence() {
            assert_eq!(norm_psi1(Vector2::new(0.5, 0.0)).y, 1.0 / (2.0 * PI));
            assert_eq!(norm_psi2(Vector2::new(0.5, 0.0)).y, -1.0 / (2.0 * PI));
        }

        #[test]
        fn prototype_test() {
            // These values were compared with my MATLAB prototype
            let eval_point = Vector2::new(0.5, 1.5);

            // Global coordinate panels
            let panels = [
                Panel::new(Vector2::new(0.0, 1.0), Vector2::new(1.0, 1.2)),
                Panel::new(Vector2::new(1.0, 1.2), Vector2::new(0.5, 1.4)),
            ];

            // Assert global to local transformation
            let local_eval_point = panels[0].point_global_to_local(eval_point);
            assert!(local_eval_point.approx_eq(Vector2::new(0.5769, 0.3846), 1e-4));

            // Access local velocity calculation
            let local_velocity = norm_psi1(local_eval_point) + norm_psi2(local_eval_point);
            assert!(local_velocity.approx_eq(Vector2::new(-0.2890, 0.0307), 1e-4));

            // Test upwash
            assert!((upwash(panels.as_slice(), 0, 0) + 0.1592).abs() < 1e-3);
            assert!((upwash(panels.as_slice(), 0, 1) - 0.2610).abs() < 1e-3);
        }
    }
}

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
    pub fn solve(panels: &[Panel], alpha: f64) -> Box<[f64]> {
        let v_inf = Vector2::new(alpha.cos(), alpha.sin());

        let num_points = panels.len() + 1;
        let num_panels = panels.len();

        // Initialize matrix system
        let mut a: Mat<f64> = Mat::zeros(num_points, num_points);
        let mut b: Mat<f64> = Mat::zeros(num_points, 1);

        for i in 0..num_panels {
            // upwash due to the freestream: V_inf dot n
            b[(i, 0)] = v_inf.dot(panels[i].normal());

            for j in 0..num_points {
                a[(i, j)] = upwash(panels, i, j);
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
            0.235255735983326,
            0.915106278931551,
            1.048111001567855,
            1.145842153653364,
            1.230724127666119,
            1.312073392952124,
            1.406656459748022,
            1.453470063250669,
            1.455337877982636,
            1.441096323012965,
            0.456818210490459,
            -0.826731600250075,
            -0.928776828838698,
            -0.923953266765196,
            -0.907562897692639,
            -0.909998011149350,
            -0.901560051420955,
            -0.894202934712265,
            -0.881680721697775,
            -0.837643125243684,
            -0.235255735983326,
        ];

        let x = PanelMethodSolver::solve(panels.as_ref(), 0.052);

        for i in 0..PRE_CALC_X.len() {
            assert!((x[i] - PRE_CALC_X[i]).abs() < 1e-1);
        }
    }
}
