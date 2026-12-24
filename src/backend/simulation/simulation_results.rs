use crate::backend::simulation::airfoil_simulation_properties::AirfoilCoefficients;
use crate::backend::structs::vector2::Vector2;
use std::iter::{Map, Zip};
use std::slice::Iter;
use crate::backend::simulation::panel::Panel;

#[derive(Debug)]
pub struct SimulationResults {
    // Store Cl, Cd and Cm as functions of Alpha
    alphas: Box<[f64]>,
    props: Box<[AirfoilCoefficients]>,

    // Store all circulations as functions of Alpha
    gammas: Box<[f64]>,

    // Store all collocation points used in the entire simulation
    points: Box<[Vector2]>,
    panels: Box<[Panel]>,
}

impl SimulationResults {
    pub fn new(points: &[Vector2], panels: &[Panel], num_runs: usize) -> Self {
        Self {
            alphas: vec![0.0; num_runs].into_boxed_slice(),
            props: vec![AirfoilCoefficients::default(); num_runs].into_boxed_slice(),
            gammas: vec![0.0; num_runs * points.len()].into_boxed_slice(),
            points: Box::from(points),
            panels: Box::from(panels),
        }
    }

    pub fn from_single(
        points: &[Vector2],
        panels: &[Panel],
        alpha: f64,
        props: AirfoilCoefficients,
        gammas: Box<[f64]>,
    ) -> Self {
        Self {
            alphas: vec![alpha].into_boxed_slice(),
            props: vec![props].into_boxed_slice(),
            gammas,
            points: Box::from(points),
            panels: Box::from(panels),
        }
    }

    pub fn num_runs(&self) -> usize {
        self.alphas.len()
    }

    pub fn num_points(&self) -> usize {
        self.points.len()
    }

    pub fn points(&self) -> &[Vector2] {
        &self.points
    }

    pub fn panels(&self) -> &[Panel] {
        &self.panels
    }


    pub fn alpha(&self, run: usize) -> f64 {
        self.alphas[run]
    }

    /// Get the gamma value for a specific node index with a specific run index.
    pub fn gamma(&self, run: usize, node: usize) -> f64 {
        self.gammas[run * self.num_points() + node]
    }

    pub fn cp(&self, run: usize, panel: usize) -> f64 {
        self.props[run].cps[panel]
    }

    /// Get the whole gamma slice for a run.
    pub fn gamma_slice(&self, run: usize) -> &[f64] {
        let start = run * self.num_points();
        &self.gammas[start..start + self.num_points()]
    }

    pub fn set(
        &mut self,
        run: usize,
        alpha: f64,
        props: AirfoilCoefficients,
        gammas: &[f64],
    ) {
        self.alphas[run] = alpha;

        // Set coefficients
        self.props[run] = props;

        // Write the gammas
        let start = run * self.points.len();
        let end = start + self.points.len();

        self.gammas[start..end].copy_from_slice(gammas);
    }
}

impl<'a> IntoIterator for &'a SimulationResults {
    type Item = (f64, &'a AirfoilCoefficients);
    type IntoIter = Map<
        Zip<Iter<'a, f64>, Iter<'a, AirfoilCoefficients>>,
        fn((&'a f64, &'a AirfoilCoefficients)) -> (f64, &'a AirfoilCoefficients),
    >;

    fn into_iter(self) -> Self::IntoIter {
        self.alphas
            .iter()
            .zip(self.props.iter())
            .map(|(alpha, prop)| (*alpha, prop))
    }
}
