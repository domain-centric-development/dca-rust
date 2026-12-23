use dca_building_blocks::ddd::tactical::DomainGateway;
use dca_building_blocks::hexagonal::port_out::OutputPort;

pub trait Clock: OutputPort {}

/// An inline module shares its file.
pub mod rates {
    use super::DomainGateway;

    pub trait Rates: DomainGateway {}
}
