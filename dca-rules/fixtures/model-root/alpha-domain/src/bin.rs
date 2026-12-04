use dca_building_blocks::ddd::tactical::*;

use crate::SlotId;
use crate::sizes::{Racked, Width};

pub struct Bin {
    id: SlotId,
    width: Width,
}
impl Entity for Bin {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
impl AggregateRoot for Bin {
    type Event = Racked;
    fn domain_events(&self) -> &[Racked] { &[] }
    fn take_domain_events(&mut self) -> Vec<Racked> { vec![] }
}

/// A factory and a specification of the bin, beside its root.
pub struct BinFactory;
impl Factory for BinFactory {}
impl BinFactory {
    pub fn build(&self, id: SlotId) -> Result<Bin, Width> { todo!() }
}
pub struct WideSpecification;
impl Specification<Bin> for WideSpecification {
    fn is_satisfied_by(&self, candidate: &Bin) -> bool { true }
}
