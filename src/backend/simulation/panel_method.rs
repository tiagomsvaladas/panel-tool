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

    /// Joined psi1 and psi2 function, extremely optimized.
    pub fn norm_psi(p: Vector2) -> (Vector2, Vector2) {
        let r1_sq = p.squared_norm();
        let r2_sq = p.squared_distance(Vector2::new(1.0, 0.0));

        // ln(x^2) = 2 ln(x)
        let ln_r = 0.5 * (r1_sq / r2_sq).ln();

        // d theta = atan2(r1 cross r2, r1 dot r2)
        let dtheta = p.y.atan2(p.x * (p.x - 1.0) + p.y * p.y);

        let cst = 1.0 / (2.0 * PI);

        let psi1 = Vector2::new(
            -cst * (p.y * ln_r + (1.0 - p.x) * dtheta),
            cst * ((1.0 - p.x) * ln_r - p.y * dtheta + 1.0),
        );

        let psi2 = Vector2::new(
            cst * (p.y * ln_r - p.x * dtheta),
            cst * (p.x * ln_r + p.y * dtheta - 1.0),
        );

        (psi1, psi2)
    }

    /// Auxiliary function for computing the transformations needed and the velocity all at once
    /// that a panel contributes to a given point.
    pub fn panel_eval(panel: &Panel, point: Vector2, gamma1: f64, gamma2: f64) -> (Vector2, f64) {
        let p = panel.point_global_to_local(point);

        // Distance to edges squared
        let r1 = p.squared_norm();
        let r2 = p.squared_distance(Vector2::new(1.0, 0.0));

        // ln(x^2) = 2 ln(x)
        let ln_r = 0.5 * (r1 / r2).ln();

        // Angle to edges
        // let theta1 = p.y.atan2(p.x);
        // let theta2 = p.y.atan2(p.x - 1.0);

        // d theta = atan2(r1 cross r2, r1 dot r2)
        let dtheta = p.y.atan2(p.x * (p.x - 1.0) + p.y * p.y);

        let c1 = gamma1 / (2.0 * PI);
        let c2 = gamma2 / (2.0 * PI);



        let u = -c1 * (p.y * ln_r + (1.0 - p.x) * dtheta)
            - c2 * (-p.y * ln_r + p.x * dtheta);
        let v = c1 * (-(p.x - 1.0) * ln_r - p.y * dtheta + 1.0)
            + c2 * (p.x * ln_r + p.y * dtheta - 1.0);

        (panel.vector_local_to_global(Vector2::new(u, v)), dtheta)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_self_influence() {
            assert_eq!(norm_psi(Vector2::new(0.5, 0.0)).0.y, 1.0 / (2.0 * PI));
            assert_eq!(norm_psi(Vector2::new(0.5, 0.0)).1.y, -1.0 / (2.0 * PI));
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
            assert!((local_eval_point.x - 0.5769).abs() < 1e-4 && (local_eval_point.y - 0.3846).abs() < 1e-4);

            // Access local velocity calculation
            let res = norm_psi(local_eval_point);
            let local_velocity = res.0 + res.1;
            assert!((local_velocity.x + 0.2890).abs() < 1e-4 && (local_velocity.y - 0.0307).abs() < 1e-4);
        }
    }
}
