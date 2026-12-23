use dca_building_blocks::hexagonal::port_in::InputPort;
use dca_building_blocks::hexagonal::port_out::OutputPort;

pub trait Loader: OutputPort {}

pub struct LoadUseCase;
impl InputPort for LoadUseCase {}
