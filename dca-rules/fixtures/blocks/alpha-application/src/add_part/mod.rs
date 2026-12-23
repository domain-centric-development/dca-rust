use dca_building_blocks::application::TransactionUnit;
use dca_building_blocks::hexagonal::port_in::{InputPort, UseCase};

pub struct AddPartCommand;
pub struct AddPartResult;
pub enum AddPartError {
    Unavailable,
}

pub trait AddPartInputPort: UseCase<AddPartCommand, Output = AddPartResult> {}
impl<P> AddPartInputPort for P where P: UseCase<AddPartCommand, Output = AddPartResult> {}

pub trait AddPartUnit: TransactionUnit {}

pub struct AddPartUseCase;
impl InputPort for AddPartUseCase {}
