use alpha_application::AddPartInputPort;
use dca_building_blocks::hexagonal::port_in::{InputPort, UseCase};

/// A decorator over its input port, written for every command: with the port it answers, one block.
pub struct Logged<P>(P);
impl<P> InputPort for Logged<P> {}
impl<Q, P: UseCase<Q>> UseCase<Q> for Logged<P> {}
impl<P: AddPartInputPort> AddPartInputPort for Logged<P> {}
