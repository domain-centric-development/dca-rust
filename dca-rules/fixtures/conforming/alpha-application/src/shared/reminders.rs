use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};
use super::*;

/// DCA-TAC-035: a gateway takes the root's id only.
pub trait Reminders: OutputPort {
    fn remind(&self, thing: &ThingId);
}
