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

/// The part catalogue, answered from a fixed list.
pub struct FixedPartCatalog {
    labels: Vec<Label>,
}

impl DomainGateway for FixedPartCatalog {}

impl PartCatalog for FixedPartCatalog {
    async fn lists(&self, label: &Label) -> bool {
        self.labels.contains(label)
    }
}
