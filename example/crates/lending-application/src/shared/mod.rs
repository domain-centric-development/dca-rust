//! What more than one use case of lending works with. Lending answers its refusals as variants of a
//! closed result; its one failure is that the store cannot answer.

use core::fmt;

use dca_building_blocks::application::{Refusal, UseCaseFailure};
use dca_building_blocks::hexagonal::port_out::PortError;
use kernel_domain::CopyId;

mod copies;
mod ledger;
mod reservations;

pub use copies::LendableCopyRepository;
pub use ledger::{LoanLedger, LoanRecord};
pub use reservations::ReservationRepository;

/// Lending cannot answer now: its store is unavailable.
#[derive(Debug)]
pub struct LendingUnavailable(pub PortError);

impl fmt::Display for LendingUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("lending is unavailable")
    }
}

impl std::error::Error for LendingUnavailable {}
impl UseCaseFailure for LendingUnavailable {}

impl From<PortError> for LendingUnavailable {
    fn from(failure: PortError) -> Self {
        LendingUnavailable(failure)
    }
}

/// Refused: lending knows no such copy.
#[derive(Debug, Clone)]
pub struct UnknownCopy {
    pub copy: CopyId,
}

impl Refusal for UnknownCopy {}
