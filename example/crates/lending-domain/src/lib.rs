//! Lending: copies on the shelf or on loan, the members who borrow them, their reservations.

pub mod copy;
pub mod failure;
pub mod member;
pub mod reservation;

use dca_building_blocks::ddd::tactical::{Id, Value};

/// A reservation. Shared by two aggregates - a copy on loan names the reservation it fulfils - so it
/// sits at the crate root, the model level, above both.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReservationId(u128);

impl ReservationId {
    /// The identity from its 128 bits.
    pub const fn from_u128(bits: u128) -> ReservationId {
        ReservationId(bits)
    }

    /// The 128 bits.
    pub const fn as_u128(&self) -> u128 {
        self.0
    }
}

impl Value for ReservationId {}
impl Id for ReservationId {}
