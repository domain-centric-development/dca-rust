use dca_building_blocks::ddd::tactical::*;

use crate::SlotId;

/// An entity deeper inside its aggregate module.
pub struct Slot {
    id: SlotId,
}
impl Entity for Slot {
    type Id = SlotId;
    fn id(&self) -> &SlotId { &self.id }
}
