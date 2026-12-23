use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};
use super::*;

/// DCA-HEX-023: a port that speaks the model - the label it keeps, the labels it answers with, its
/// own failure; the adapter behind it holds the file.
pub trait LabelArchive: OutputPort {
    fn keep(&self, label: &alpha_domain::thing::Label) -> Result<(), PortError>;
    fn kept(&self) -> Result<Vec<alpha_domain::thing::Label>, PortError>;
}
