use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};
use super::*;

/// A thing belongs to its keeper: the scoped lookup takes the keeper first, the position is free.
pub trait ThingRepository: Repository<Thing> {
    fn find_by_id_for_keeper(
        &mut self,
        keeper: &KeeperId,
        id: &ThingId,
    ) -> impl std::future::Future<Output = Result<Option<Thing>, PortError>> + Send;
}
