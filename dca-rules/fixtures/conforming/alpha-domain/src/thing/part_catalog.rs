use std::future::Future;
use dca_building_blocks::ddd::tactical::{
    AggregateRoot, DomainGateway, DomainService, Entity, EventId, Factory, Id, Owned, Specification,
    Timestamp, Value,
};
use super::*;

/// The catalogue of the parts there are: a domain gateway, read-only, answered from outside.
pub trait PartCatalog: DomainGateway {
    fn lists(&self, label: &Label) -> impl Future<Output = bool> + Send;
}
