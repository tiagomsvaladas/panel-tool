use crate::backend::airfoil_generator::AirfoilGenerator;
use crate::backend::state::State;

#[derive(Debug, Default)]
pub struct Application {
    state : State
}

impl Application {
    pub fn airfoil_from_naca_code(&mut self, code : u16, num_points : usize) -> anyhow::Result<()> {
        let airfoil = AirfoilGenerator::from_naca(code, num_points)?;

        self.state.current_airfoil = Some(airfoil); 
        
        Ok(())
    }
}