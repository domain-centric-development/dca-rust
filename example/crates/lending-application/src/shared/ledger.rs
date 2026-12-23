use std::future::Future;

use dca_building_blocks::ddd::tactical::Timestamp;
use dca_building_blocks::hexagonal::port_out::{PortError, Store};
use kernel_domain::CopyId;
use lending_domain::copy::LoanId;
use lending_domain::member::MemberId;

/// One loan as the ledger records it.
#[derive(Debug, Clone)]
pub struct LoanRecord {
    pub loan: LoanId,
    pub copy: CopyId,
    pub member: MemberId,
    pub lent_on: Timestamp,
}

/// The ledger of every loan made: appended to, never changed.
pub trait LoanLedger: Store {
    /// Records a loan.
    fn append(&mut self, record: LoanRecord) -> impl Future<Output = Result<(), PortError>> + Send;

    /// How many loans the ledger records for the member.
    fn loans_recorded_for(
        &mut self,
        member: &MemberId,
    ) -> impl Future<Output = Result<usize, PortError>> + Send;
}
