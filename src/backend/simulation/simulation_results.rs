use crate::backend::simulation::airfoil_simulation_properties::AirfoilSimulationProperties;
use crate::backend::structs::vector2::Vector2;
use std::iter::{Map, Zip};
use std::slice::Iter;

#[derive(Debug)]
pub struct SimulationResults {
    // Store Cl, Cd and Cm as functions of Alpha
    pub alphas: Box<[f64]>,
    pub props: Box<[AirfoilSimulationProperties]>,

    // Store all circulations as functions of Alpha
    pub gammas: Box<[f64]>,

    // Store all collocation points used in the entire simulation
    pub points: Box<[Vector2]>,
}

impl SimulationResults {
    pub fn new(points: &[Vector2], num_runs: usize) -> Self {
        Self {
            alphas: vec![0.0; num_runs].into_boxed_slice(),
            props: vec![AirfoilSimulationProperties::default(); num_runs].into_boxed_slice(),
            gammas: vec![0.0; num_runs * points.len()].into_boxed_slice(),
            points: Box::from(points),
        }
    }

    pub fn from_single(
        points: &[Vector2],
        alpha: f64,
        props: AirfoilSimulationProperties,
        gammas: Box<[f64]>,
    ) -> Self {
        Self {
            alphas: vec![alpha].into_boxed_slice(),
            props: vec![props].into_boxed_slice(),
            gammas,
            points: Box::from(points),
        }
    }

    pub fn num_runs(&self) -> usize {
        self.alphas.len()
    }

    pub fn num_points(&self) -> usize {
        self.points.len()
    }

    /// Get the gamma value for a specific node index with a specific run index.
    pub fn gamma(&self, run: usize, node: usize) -> f64 {
        self.gammas[run * self.alphas.len() + node]
    }

    // Get the whole gamma slice for a run.
    pub fn gamma_slice(&self, run: usize) -> &[f64] {
        &self.gammas[run..run + self.alphas.len()]
    }

    pub fn set(
        &mut self,
        run: usize,
        alpha: f64,
        props: AirfoilSimulationProperties,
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
    type Item = (f64, &'a AirfoilSimulationProperties);
    type IntoIter = Map<
        Zip<Iter<'a, f64>, Iter<'a, AirfoilSimulationProperties>>,
        fn((&'a f64, &'a AirfoilSimulationProperties)) -> (f64, &'a AirfoilSimulationProperties),
    >;

    fn into_iter(self) -> Self::IntoIter {
        self.alphas
            .iter()
            .zip(self.props.iter())
            .map(|(alpha, prop)| (*alpha, prop))
    }
}
