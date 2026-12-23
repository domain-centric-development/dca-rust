use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};
use super::*;

pub trait Clock: OutputPort {
    fn now(&self) -> Timestamp;
}
