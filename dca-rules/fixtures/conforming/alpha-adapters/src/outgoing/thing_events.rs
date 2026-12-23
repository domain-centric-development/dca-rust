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

/// The events of the transaction, kept until it commits.
#[derive(Default)]
pub struct InMemoryThingEvents {
    published: Vec<ThingEvent>,
}

impl OutputPort for InMemoryThingEvents {}

impl DomainEventPublisher<ThingEvent> for InMemoryThingEvents {
    async fn publish(&mut self, event: ThingEvent) -> Result<(), PortError> {
        self.published.push(event);
        Ok(())
    }
}
