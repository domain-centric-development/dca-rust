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
