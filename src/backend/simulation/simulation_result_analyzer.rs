use crate::backend::simulation::airfoil_simulation_properties::AirfoilSimulationProperties;
use crate::backend::structs::airfoil::Airfoil;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SimulationResultAnalyzerError {
    #[error("Number of panels doesn't match length of gamma vector + 1.")]
    MismatchedDimensions,
}

#[derive(Default, Debug)]
pub struct SimulationResultAnalyzer;

impl SimulationResultAnalyzer {
    pub fn calculate_properties(
        &self,
        airfoil: &Airfoil,
        gammas: &[f64],
        alpha: f64,
    ) -> Result<AirfoilSimulationProperties, SimulationResultAnalyzerError> {
        let panels = airfoil.panels();
        if panels.len() + 1 != gammas.len() {
            return Err(SimulationResultAnalyzerError::MismatchedDimensions);
        }

        let mut cx = 0.0;
        let mut cy = 0.0;
        let mut cm = 0.0;

        // Quarter chord point reference
        let x_ref = 0.25 * airfoil.chord_length();
        let y_ref = 0.0;

        // Iterate through all the panels
        for (i, panel) in panels.iter().enumerate() {
            let mid = panel.midpoint();
            let n = panel.normal();

            // Tangential velocity is given by the mean of the circulations
            let vt = (gammas[i] + gammas[i + 1]) * 0.5;

            // Cp = 1 - vt^2/v_inf^2
            let cp = 1.0 - vt * vt;

            // Normalized pressure force
            let fx = -cp * n.x * panel.length();
            let fy = -cp * n.y * panel.length();

            cx += fx;
            cy += fy;

            // Corresponding torque
            cm += (mid.y - y_ref) * fx - (mid.x - x_ref) * fy;
        }

        // Final step is divide by the chord length
        cx /= airfoil.chord_length();
        cy /= airfoil.chord_length();
        cm /= airfoil.chord_length() * airfoil.chord_length();

        // Rotate to the flow reference axis
        let cl = cy * alpha.cos() - cx * alpha.sin();
        let cd = cy * alpha.sin() + cx * alpha.cos();

        Ok(AirfoilSimulationProperties::new(cl, cd, cm))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::airfoil_generation::airfoil_generator::AirfoilGenerator;
    use crate::backend::simulation::panel_method_solver::PanelMethodSolver;
    use crate::backend::structs::vector2::Vector2;
    use std::f64::consts::PI;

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

        let airfoil = Airfoil::new(POINTS).unwrap();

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

        let res = SimulationResultAnalyzer::default()
            .calculate_properties(&airfoil, &PRE_CALC_X, 3.0_f64.to_radians())
            .unwrap();

        // D'Alembert's paradox, drag should be vanishing for potential flow
        assert!(res.cd.abs() < 0.05);

        // at this angle of attack, a pitching coefficient of 0.8 is expected
        assert!((res.cl - 0.8).abs() < 0.1);

        // at this angle of attack, a pitching coefficient of -0.11 is expected
        assert!((res.cm + 0.11).abs() < 0.05);
    }

    #[test]
    fn general_test() {
        let generator_service = AirfoilGenerator::default();
        let solver_service = PanelMethodSolver::default();
        let analyzer_service = SimulationResultAnalyzer::default();

        for i in -3..=3 {
            let alpha_rad = (i as f64).to_radians();
            for code in 0..=9999 {
                // Joukowski-theory
                let tc = (code % 100) as f64 / 100.0; // t/c
                let fc = ((code / 1000) % 10) as f64 / 100.0; // f/c
                let p = ((code / 100) % 10) as f64 / 10.0; // p/c

                // Valid domain for testing the theory
                if (0.06 < tc && tc < 0.2) && (fc < 0.06) && (0.4 < p && p < 0.6) {
                    if let Ok(airfoil) = generator_service.generate_from_naca(code, 200) {
                        let gammas = solver_service.solve(airfoil.panels(), alpha_rad);
                        let res = analyzer_service
                            .calculate_properties(&airfoil, &gammas, alpha_rad)
                            .unwrap();

                        // D'Alembert's paradox, drag should be vanishing for potential flow
                        // Only apply here where there is no weird geometry
                        assert!(res.cd.abs() < 0.05);

                        let beta = 2.0 * fc;

                        let cl = 2.0 * PI * (1.0 + 0.77 * tc) * (alpha_rad + beta).sin();

                        // Theory isn't the best formula so a wider interval is considered
                        assert!((res.cl - cl).abs() < 0.1);
                    }
                }
            }
        }
    }
}
