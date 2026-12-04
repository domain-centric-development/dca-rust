use dca_building_blocks::ddd::tactical::*;

use super::SlotId;
use crate::ThingEvent;

/// DCA-TAC-028: two roots in one aggregate module; DCA-TAC-029: `Slot` sits in another one.
pub struct Rack {
    id: SlotId,
    slots: Vec<super::bin::Slot>,
}
impl Entity for Rack {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
impl AggregateRoot for Rack {
    type Event = ThingEvent;
    fn domain_events(&self) -> &[ThingEvent] { &[] }
    fn take_domain_events(&mut self) -> Vec<ThingEvent> { vec![] }
}

pub struct Shelf {
    id: SlotId,
}
impl Entity for Shelf {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
impl AggregateRoot for Shelf {
    type Event = ThingEvent;
    fn domain_events(&self) -> &[ThingEvent] { &[] }
    fn take_domain_events(&mut self) -> Vec<ThingEvent> { vec![] }
}

/// DCA-TAC-032: the rack raises `Noted` too.
impl Rack {
    pub fn note(&self) -> super::Noted { super::Noted::Down }
}

/// DCA-TAC-033: a specification over the bin aggregate, in the rack's module.
pub struct EmptyBinSpecification;
impl Specification<super::bin::Bin> for EmptyBinSpecification {
    fn is_satisfied_by(&self, candidate: &super::bin::Bin) -> bool { true }
}
