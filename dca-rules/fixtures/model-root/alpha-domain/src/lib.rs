//! The crate root is the model level: an aggregate is a module at the crate root - `bin` a file,
//! `rack` a folder - `sizes` is a concept module, `service` lies outside the model, and what several
//! aggregates share sits here.

use dca_building_blocks::ddd::tactical::*;

pub mod bin;
pub mod rack;
pub mod service;
pub mod sizes;

/// `pub mod` and `pub use` only declare and pass names on: DCA-TAC-031 does not report them.
pub use bin::Bin;
pub use rack::Rack;

/// Shared by both aggregates, at the crate root.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SlotId(u128);
impl Value for SlotId {}
impl Id for SlotId {}

/// DCA-TAC-028: a root loose at the crate root.
pub struct Loose {
    id: SlotId,
}
impl Entity for Loose {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
impl AggregateRoot for Loose {
    type Event = Loosened;
    fn domain_events(&self) -> &[Loosened] { &[] }
    fn take_domain_events(&mut self) -> Vec<Loosened> { vec![] }
}

/// An event no aggregate module raises: not checked.
#[derive(Debug, Clone)]
pub struct Loosened;
impl DomainEvent for Loosened {
    fn event_id(&self) -> EventId { todo!() }
    fn occurred_on(&self) -> Timestamp { todo!() }
}

/// DCA-TAC-031: the crate root names a type of an aggregate module by a private path; the
/// module outside the model passes.
pub fn first_bin(bins: &[bin::Bin], _planner: &service::Planner) -> Option<&bin::Bin> {
    bins.first()
}
