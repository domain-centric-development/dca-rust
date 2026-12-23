use std::collections::HashMap;
use alpha_application::add_part::AddPartUnit;
use alpha_application::remove_thing::RemoveThingUnit;
use alpha_application::shared::ThingRepository;
use dca_building_blocks::application::TransactionUnit;
use alpha_domain::thing::{KeeperId, Label, PartCatalog, Thing, ThingEvent, ThingId};
use dca_building_blocks::ddd::tactical::DomainGateway;
use dca_building_blocks::ddd::tactical::Entity;
use dca_building_blocks::hexagonal::port_out::{DomainEventPublisher, OutputPort, PortError, Repository};
use super::*;

/// The things as the transaction sees them, borrowed from the unit.
pub struct InMemoryThings<'a> {
    things: &'a mut HashMap<ThingId, Thing>,
}

impl OutputPort for InMemoryThings<'_> {}

impl Repository<Thing> for InMemoryThings<'_> {
    async fn find_by_id(&mut self, id: &ThingId) -> Result<Option<Thing>, PortError> {
        Ok(self.things.get(id).cloned())
    }
    async fn save(&mut self, thing: &Thing) -> Result<(), PortError> {
        let _ = thing;
        Ok(())
    }
    async fn delete_by_id(&mut self, id: &ThingId) -> Result<(), PortError> {
        self.things.remove(id);
        Ok(())
    }
}
