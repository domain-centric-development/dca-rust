//! A concept module: no root.

use dca_building_blocks::ddd::tactical::*;

use crate::SlotId;

#[derive(Debug, Clone, PartialEq)]
pub struct Width(u32);
impl Value for Width {}

/// DCA-TAC-032: raised by the rack only, declared outside its module.
#[derive(Debug, Clone)]
pub struct Racked(pub SlotId);
impl DomainEvent for Racked {
    fn event_id(&self) -> EventId { todo!() }
    fn occurred_on(&self) -> Timestamp { todo!() }
}
