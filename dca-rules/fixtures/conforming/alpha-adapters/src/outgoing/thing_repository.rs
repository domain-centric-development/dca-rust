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

#[derive(Default)]
pub struct InMemoryThingRepository {
    things: HashMap<ThingId, Thing>,
}

impl OutputPort for InMemoryThingRepository {}

impl Repository<Thing> for InMemoryThingRepository {
    async fn find_by_id(&mut self, id: &ThingId) -> Result<Option<Thing>, PortError> {
        Ok(self.things.get(id).cloned())
    }
    async fn save(&mut self, thing: &Thing) -> Result<(), PortError> {
        self.things.insert(thing.id().clone(), thing.clone());
        Ok(())
    }
    async fn delete_by_id(&mut self, id: &ThingId) -> Result<(), PortError> {
        self.things.remove(id);
        Ok(())
    }
}

impl ThingRepository for InMemoryThingRepository {
    async fn find_by_id_for_keeper(&mut self, keeper: &KeeperId, id: &ThingId) -> Result<Option<Thing>, PortError> {
        Ok(self.find_by_id(id).await?.filter(|thing| thing.keeper() == keeper))
    }
}

/// The application's own repository trait, for the `&mut` a unit hands out.
impl ThingRepository for &mut InMemoryThingRepository {
    async fn find_by_id_for_keeper(&mut self, keeper: &KeeperId, id: &ThingId) -> Result<Option<Thing>, PortError> {
        (**self).find_by_id_for_keeper(keeper, id).await
    }
}
