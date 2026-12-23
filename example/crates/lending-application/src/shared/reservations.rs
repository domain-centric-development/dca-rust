use std::future::Future;

use dca_building_blocks::hexagonal::port_out::{PortError, Repository};
use lending_domain::member::MemberId;
use lending_domain::reservation::{Reservation, ReservationId};

/// The reservations: each belongs to its member and is looked up through them.
pub trait ReservationRepository: Repository<Reservation> {
    /// The member's reservation with this id; another member's is not found.
    fn find_by_id_for_member(
        &mut self,
        id: &ReservationId,
        member: &MemberId,
    ) -> impl Future<Output = Result<Option<Reservation>, PortError>> + Send;
}
