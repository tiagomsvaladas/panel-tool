use crate::backend::airfoil_generator::AirfoilGenerator;
use crate::backend::state::State;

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
}