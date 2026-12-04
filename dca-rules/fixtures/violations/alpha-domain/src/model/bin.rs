use dca_building_blocks::ddd::tactical::*;

use super::SlotId;
use crate::ThingEvent;

pub struct Bin {
    id: SlotId,
}
impl Entity for Bin {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
impl AggregateRoot for Bin {
    type Event = ThingEvent;
    fn domain_events(&self) -> &[ThingEvent] { &[] }
    fn take_domain_events(&mut self) -> Vec<ThingEvent> { vec![] }
}

/// The entity `Rack` holds, in the module of another aggregate (DCA-TAC-029).
pub struct Slot {
    id: SlotId,
}
impl Entity for Slot {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}

/// DCA-TAC-030: one aggregate module names a type of another.
pub fn shelf_of(_bin: &Bin) -> Option<super::rack::Shelf> {
    None
}

/// DCA-TAC-032: the bin raises `Emptied` and `Noted`, and `Filled`, which sits beside it and passes.
#[derive(Debug, Clone)]
pub struct Filled;
impl DomainEvent for Filled {
    fn event_id(&self) -> EventId { todo!() }
    fn occurred_on(&self) -> Timestamp { todo!() }
}
impl Bin {
    pub fn empty(&self, at: Timestamp) -> (super::Emptied, super::Noted, Filled) {
        (super::Emptied { at }, super::Noted::now(), Filled)
    }
}

/// DCA-TAC-034: a factory of the rack aggregate, in the bin's module.
pub struct RackFactory;
impl Factory for RackFactory {}
impl RackFactory {
    pub fn build(&self) -> Option<super::rack::Rack> { None }
}
