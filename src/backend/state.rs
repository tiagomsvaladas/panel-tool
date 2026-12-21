use crate::backend::structs::airfoil::Airfoil;

#[derive(Debug, Default)]
pub struct State {
    pub(super) current_airfoil: Option<Airfoil>,
}

