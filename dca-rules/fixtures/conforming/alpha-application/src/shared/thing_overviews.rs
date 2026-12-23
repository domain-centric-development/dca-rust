use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};
use super::*;

pub trait ThingOverviews: dca_building_blocks::hexagonal::port_out::Store {
    fn overview(&self) -> impl std::future::Future<Output = Option<ThingOverview>> + Send;
}
