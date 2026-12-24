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
    pub(super) fn norm_psi1(p: Vector2) -> Vector2 {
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
    pub(super) fn norm_psi2(p: Vector2) -> Vector2 {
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
    pub fn upwash(panels: &[Panel], i: usize, j: usize) -> f64 {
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

    /// Auxiliary function for computing the transformations needed and the velocity all at once
    /// that a panel contributes to a given point.
    pub fn panel_eval(panel : &Panel, point : Vector2, gamma1 : f64, gamma2 : f64) -> Vector2 {
        let p = panel.point_global_to_local(point);

        // Distance to edges
        let r1 = p.norm();
        let r2 = p.distance(Vector2::new(1.0, 0.0));

        // Angle to edges
        let theta1 = p.y.atan2(p.x);
        let theta2 = p.y.atan2(p.x - 1.0);

        let c1 = gamma1 / (2.0 * PI);
        let c2 = gamma2 / (2.0 * PI);

        let u = -c1 * (p.y * (r1 / r2).ln() + (1.0 - p.x) * (theta2 - theta1))
            -c2 * (p.y * (r2 / r1).ln() + p.x * (theta2 - theta1));
        let v = c1 * ((p.x - 1.0) * (r2 / r1).ln() - p.y * (theta2 - theta1) + 1.0)
            + c2 * (p.x * (r1 / r2).ln() + p.y * (theta2 - theta1) - 1.0);

        panel.vector_local_to_global(Vector2::new(u, v))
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
