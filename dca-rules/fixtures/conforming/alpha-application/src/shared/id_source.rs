use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};
use super::*;

pub trait IdSource: OutputPort {
    fn next_part_id(&self) -> PartId;
    fn next_event_id(&self) -> EventId;
}
