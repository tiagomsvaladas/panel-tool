use crate::backend::airfoil_generator::AirfoilGenerator;
use crate::backend::state::State;
use crate::backend::structs::vector2::Vector2;

#[derive(Debug, Default)]
pub struct Application {
    state : State
}

impl Application {
    /// Calls the generator service to generate an airfoil with the desired parameters
    /// and, if successful, stores it in state, else, propagate error.
    pub fn airfoil_from_naca_code(&mut self, code : u16, num_points : usize) -> anyhow::Result<()> {
        let airfoil = AirfoilGenerator::from_naca(code, num_points)?;

        self.state.current_airfoil = Some(airfoil);

        Ok(())
    }

    /// Drops the stored airfoil in state.
    pub fn clear_airfoil(&mut self) {
        self.state.current_airfoil = None;
    }

    /// Returns a mutable slice for the current airfoil, if there is one, else, returns an empty
    /// slice.
    pub fn get_curr_airfoil_points(&self) -> &[Vector2] {
        self.state
            .current_airfoil
            .as_ref()
            .map(|airfoil| airfoil.points())
            .unwrap_or(&[])
    }
}