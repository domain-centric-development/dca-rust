use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};
use super::*;

/// Names a part, if the catalogue knows it: an `Option`, no failure to answer (DCA-ERR-010).
pub trait PartNames: OutputPort {
    fn name_of(&self, part: &PartId) -> Option<ThingId>;
}
