//! An aggregate that grew into a folder.

mod slot;

pub use slot::Slot;

use dca_building_blocks::ddd::tactical::*;

use crate::SlotId;
use crate::sizes::Racked;

pub struct Rack {
    id: SlotId,
    slots: Vec<Slot>,
}
impl Entity for Rack {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
impl AggregateRoot for Rack {
    type Event = Racked;
    fn domain_events(&self) -> &[Racked] { &[] }
    fn take_domain_events(&mut self) -> Vec<Racked> { vec![] }
}
impl Rack {
    /// DCA-TAC-032: the rack raises `Racked`, which sits in a concept module.
    pub fn rack(&self) -> Racked { Racked(self.id.clone()) }
}
