use std::collections::HashMap;

use dca_building_blocks::ddd::tactical::Entity;
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use kernel_domain::CopyId;
use lending_application::shared::LendableCopyRepository;
use lending_domain::copy::LendableCopy;

/// The copies as a transaction sees them.
pub struct MemoryCopies<'a> {
    pub(super) copies: &'a mut HashMap<CopyId, LendableCopy>,
}

impl OutputPort for MemoryCopies<'_> {}

impl Repository<LendableCopy> for MemoryCopies<'_> {
    async fn find_by_id(&mut self, id: &CopyId) -> Result<Option<LendableCopy>, PortError> {
        Ok(self.copies.get(id).cloned())
    }

    async fn save(&mut self, copy: &LendableCopy) -> Result<(), PortError> {
        self.copies.insert(*copy.id(), copy.clone());
        Ok(())
    }

    async fn delete_by_id(&mut self, id: &CopyId) -> Result<(), PortError> {
        self.copies.remove(id);
        Ok(())
    }
}

impl LendableCopyRepository for MemoryCopies<'_> {}
