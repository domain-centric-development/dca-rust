//! The model module, cut wrongly: a root loose in it, two roots in one aggregate module, an entity
//! outside the module of its root, an aggregate module that names another, and the model module
//! reaching down into a sub-module.

use dca_building_blocks::ddd::tactical::*;

use crate::ThingEvent;

pub mod bin;
pub mod rack;

/// A re-export only passes a name on: DCA-TAC-031 does not report it.
pub use rack::Rack;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SlotId(u128);
impl Value for SlotId {}
impl Id for SlotId {}

/// DCA-TAC-028: a root directly in the model module.
pub struct Loose {
    id: SlotId,
}
impl Entity for Loose {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
impl AggregateRoot for Loose {
    type Event = ThingEvent;
    fn domain_events(&self) -> &[ThingEvent] { &[] }
    fn take_domain_events(&mut self) -> Vec<ThingEvent> { vec![] }
}

/// DCA-TAC-029: an entity no root holds, outside every aggregate module.
pub struct Stray {
    id: SlotId,
}
impl Entity for Stray {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}

/// DCA-TAC-031: the model module names a type of a sub-module.
pub fn first_bin(bins: &[bin::Bin]) -> Option<&bin::Bin> {
    bins.first()
}

/// DCA-TAC-032: an event only `bin` raises, declared at the model level.
#[derive(Debug, Clone)]
pub struct Emptied {
    at: Timestamp,
}
impl DomainEvent for Emptied {
    fn event_id(&self) -> EventId { todo!() }
    fn occurred_on(&self) -> Timestamp { self.at }
}

/// DCA-TAC-032: an event `bin` and `rack` both raise - through an associated function and a
/// variant. Its own constructor does not count.
#[derive(Debug, Clone)]
pub enum Noted {
    Up,
    Down,
}
impl Noted {
    pub fn now() -> Self { Noted::Up }
}
impl DomainEvent for Noted {
    fn event_id(&self) -> EventId { todo!() }
    fn occurred_on(&self) -> Timestamp { todo!() }
}

/// DCA-TAC-033/034: over two aggregates - a domain service in review, not checked.
pub struct PairSpecification;
impl PairSpecification {
    pub fn holds(&self, bin: &bin::Bin, rack: &rack::Rack) -> bool { true }
}
pub struct PairFactory;
impl Factory for PairFactory {}
impl PairFactory {
    pub fn build(&self) -> (bin::Bin, rack::Rack) { todo!() }
}
