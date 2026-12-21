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
mod panel_method_helpers {
    use std::f64::consts::PI;
    use crate::backend::structs::vector2::Vector2;

    /// u/γ1(x, y) and v/γ1(x, y) in local space. Returns (u, v).
    fn norm_psi1(p : Vector2) -> Vector2 {
        // Distance to edges
        let r1 = p.norm();
        let r2 = p.distance(Vector2::new(1.0, 0.0));

        // Angle to edges
        let theta1 = p.y.atan2(p.x);
        let theta2 = p.y.atan2(p.x-1.0);

        let cst = 1.0 / (2.0 * PI);

        let u = -cst * (p.y * (r1/r2).ln() + (1.0-p.x) * (theta2 - theta1));
        let v = cst * ((p.x-1.0) * (r2/r1).ln() - p.y * (theta2 - theta1) + 1.0);

        Vector2::new(u, v)
    }

    /// u/γ2(x, y) and v/γ2(x, y) in local space. Returns (u, v).
    fn norm_psi2(p : Vector2) -> Vector2 {
        // Distance to edges
        let r1 = p.norm();
        let r2 = p.distance(Vector2::new(1.0, 0.0));

        // Angle to edges
        let theta1 = p.y.atan2(p.x);
        let theta2 = p.y.atan2(p.x-1.0);

        let cst = 1.0 / (2.0 * PI);

        let u = -cst * (p.y * (r2/r1).ln() + p.x * (theta2 - theta1));
        let v = cst * (p.x * (r1/r2).ln() + p.y * (theta2 - theta1) - 1.0);

        Vector2::new(u, v)
    }

    /// Transform a point from global space to local space [(0, 0) to (1, 0)]
    /// Returns (x, y) in local space.
    fn point_global_to_local(p : Vector2, p1 : Vector2, p2 : Vector2) -> Vector2 {
        let length = p1.distance(p2);
        let (c, s) = p1.angle_cos_sin(p2);

        // Offset
        let pt = p - p1;

        // Inverse rotation by theta
        let x = pt.y * s + pt.x * c;
        let y = pt.y * c - pt.x * s;

        // Scale
        Vector2::new(x / length, y / length)
    }

    /// Transform a vector from local space to global space [(0, 0) to (1, 0)]
    /// Returns (x, y) in global space.
    fn vector_local_to_global(v : Vector2, p1 : Vector2, p2 : Vector2) -> Vector2 {
        let (c, s) = p1.angle_cos_sin(p2);

        Vector2::new(v.x * c - v.y * s, v.x * s + v.y * c)
    }

    fn panel_normal(pts : &[Vector2], i : usize) -> Vector2 {
        let diff = pts[i+1] - pts[i];

        // Normalize and rotate by 90º
        diff.normalize().perpendicular()
    }

    /// Calculate influence γj in panel i's upstream
    fn upwash(pts : &[Vector2], i : usize, j : usize) -> f64 {
        // Mid-point
        let mid = (pts[i] + pts[i + 1]) * 0.5;

        let mut vel = Vector2::new(0.0, 0.0);

        // If it is the first circulation, there is no panel before to evaluate/influence
        if j != 0 {
            // Evaluate the midpoint of panel i in panel j-1 in local space
            let p = point_global_to_local(mid,pts[j-1], pts[j]);

            // Evaluate only the contribution of γ2 = γj
            let v = norm_psi2(p);

            vel += vector_local_to_global(v, pts[j-1], pts[j]);
        }

        // If it is the last circulation, there is no panel after to evaluate/influence
        if j != pts.len() - 1 {
            // Evaluate the midpoint of panel i in panel j in local space
            let p = point_global_to_local(mid, pts[j], pts[j+1]);

            // Evaluate only the contribution of γ1 = γj
            let v = norm_psi1(p);

            vel += vector_local_to_global(v, pts[j], pts[j+1]);
        }

        // Upwash (global space)
        let n = panel_normal(pts, i);
        vel.dot(n)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_generator() {
            assert_eq!(norm_psi1(Vector2::new(0.5, 0.0)).y, 1.0 / (2.0 * PI));
            assert_eq!(norm_psi2(Vector2::new(0.5, 0.0)).y, -1.0 / (2.0 * PI));

            // Test if normals are computed as expected
            let n = panel_normal(&[Vector2::new(0.0, 0.0), Vector2::new(1.0, 0.0)], 0);
            assert!(n.approx_eq(Vector2::new(0.0, 1.0), 1e-4));

            let n = panel_normal(&[Vector2::new(-1.0, 0.0), Vector2::new(0.0, 0.0), Vector2::new(1.0, 1.0)], 1);
            assert!(n.approx_eq(Vector2::new(-std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2), 1e-4));

            // Global coordinate points
            let points = [
                Vector2::new(0.0, 1.0),
                Vector2::new(1.0, 1.2),
                Vector2::new(0.5, 1.4),
            ];

            // These values were compared with my MATLAB prototype
            let eval_point = Vector2::new(0.5, 1.5);

            // Assert global to local transformation
            let local_eval_point = point_global_to_local(eval_point, points[0], points[1]);
            assert!(local_eval_point.approx_eq(Vector2::new(0.5769, 0.3846), 1e-4));

            // Access local velocity calculation
            let local_velocity = norm_psi1(local_eval_point) + norm_psi2(local_eval_point);
            assert!(local_velocity.approx_eq(Vector2::new(-0.2890, 0.0307), 1e-4));

            // Test upwash
            assert!((upwash(points.as_slice(), 0, 0) - 0.1592).abs() < 1e-3);
            assert!((upwash(points.as_slice(), 0, 1) + 0.2610).abs() < 1e-3);
        }
    }
}

