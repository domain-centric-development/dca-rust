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
