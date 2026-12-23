use dca_building_blocks::ddd::tactical::Timestamp;
use dca_building_blocks::hexagonal::port_out::OutputPort;

/// What time it is: the domain never reads a clock, the use case asks this port.
pub trait Clock: OutputPort {
    /// Now.
    fn now(&self) -> Timestamp;
}
