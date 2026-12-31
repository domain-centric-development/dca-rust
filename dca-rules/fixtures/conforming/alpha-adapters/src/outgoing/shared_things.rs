use std::path::PathBuf;

use alpha_domain::thing::{Thing, ThingId};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};

/// The things in files: nothing is kept between calls, so a shared reference to the one adapter is
/// the port.
pub struct SharedThings {
    pub folder: PathBuf,
}

impl OutputPort for &SharedThings {}

impl Repository<Thing> for &SharedThings {
    async fn find_by_id(&mut self, _id: &ThingId) -> Result<Option<Thing>, PortError> {
        Ok(None)
    }
    async fn save(&mut self, _thing: &Thing) -> Result<(), PortError> {
        Ok(())
    }
    async fn delete_by_id(&mut self, _id: &ThingId) -> Result<(), PortError> {
        Ok(())
    }
}
