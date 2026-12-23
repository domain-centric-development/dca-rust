use std::collections::HashMap;

use dca_building_blocks::ddd::tactical::Entity;
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use lending_application::shared::ReservationRepository;
use lending_domain::member::MemberId;
use lending_domain::reservation::{Reservation, ReservationId};

/// The reservations as a transaction sees them.
pub struct MemoryReservations<'a> {
    pub(super) reservations: &'a mut HashMap<ReservationId, Reservation>,
}

impl OutputPort for MemoryReservations<'_> {}

impl Repository<Reservation> for MemoryReservations<'_> {
    async fn find_by_id(&mut self, id: &ReservationId) -> Result<Option<Reservation>, PortError> {
        Ok(self.reservations.get(id).cloned())
    }

    async fn save(&mut self, reservation: &Reservation) -> Result<(), PortError> {
        self.reservations
            .insert(*reservation.id(), reservation.clone());
        Ok(())
    }

    async fn delete_by_id(&mut self, id: &ReservationId) -> Result<(), PortError> {
        self.reservations.remove(id);
        Ok(())
    }
}

impl ReservationRepository for MemoryReservations<'_> {
    async fn find_by_id_for_member(
        &mut self,
        id: &ReservationId,
        member: &MemberId,
    ) -> Result<Option<Reservation>, PortError> {
        Ok(self
            .reservations
            .get(id)
            .filter(|reservation| reservation.member() == member)
            .cloned())
    }
}
