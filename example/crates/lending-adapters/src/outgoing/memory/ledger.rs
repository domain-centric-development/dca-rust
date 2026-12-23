use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Store};
use lending_application::shared::{LoanLedger, LoanRecord};
use lending_domain::member::MemberId;

/// The ledger as a transaction sees it.
pub struct MemoryLedger<'a> {
    pub(super) records: &'a mut Vec<LoanRecord>,
}

impl OutputPort for MemoryLedger<'_> {}
impl Store for MemoryLedger<'_> {}

impl LoanLedger for MemoryLedger<'_> {
    async fn append(&mut self, record: LoanRecord) -> Result<(), PortError> {
        self.records.push(record);
        Ok(())
    }

    async fn loans_recorded_for(&mut self, member: &MemberId) -> Result<usize, PortError> {
        Ok(self.records.iter().filter(|r| &r.member == member).count())
    }
}
