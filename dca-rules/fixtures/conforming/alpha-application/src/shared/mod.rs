use dca_building_blocks::ddd::tactical::{EventId, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};
use alpha_domain::thing::{KeeperId, PartId, Thing, ThingId};

mod thing_repository;
mod clock;
mod id_source;
mod part_names;
mod reminders;
mod thing_overviews;
mod label_archive;
pub use thing_repository::*;
pub use clock::*;
pub use id_source::*;
pub use part_names::*;
pub use reminders::*;
pub use thing_overviews::*;
pub use label_archive::*;


/// Declared by the repository port beside it: a number only the store can see is taken. The adapter
/// returns it, the use case matches it.
#[derive(Debug)]
pub struct ThingNumberTaken {
    pub number: u64,
}

impl core::fmt::Display for ThingNumberTaken {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("thing number taken")
    }
}

impl std::error::Error for ThingNumberTaken {}
impl dca_building_blocks::application::OutputPortFailure for ThingNumberTaken {}

/// A use-case failure that keeps its cause, the usual way: a boxed error, an io error, a duration
/// (DCA-ERR-007).
#[derive(Debug)]
pub struct StorageFailed {
    pub source: Box<dyn std::error::Error + Send + Sync>,
}
impl core::fmt::Display for StorageFailed {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("storage failed")
    }
}
impl std::error::Error for StorageFailed {}
impl dca_building_blocks::application::UseCaseFailure for StorageFailed {}

#[derive(Debug)]
pub struct TooLate {
    pub waited: std::time::Duration,
    pub cause: std::io::Error,
}
impl core::fmt::Display for TooLate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("too late")
    }
}
impl std::error::Error for TooLate {}
impl dca_building_blocks::application::UseCaseFailure for TooLate {}

pub fn direct<N: PartNames>(names: &N, part: &PartId) -> u8 {
    match names.name_of(part) {
        Some(_) => 1,
        None => 0,
    }
}

pub fn aliased<N: PartNames>(names: &N, part: &PartId) -> u8 {
    let found = names.name_of(part);
    match found {
        Some(_) => 1,
        None => 0,
    }
}

/// A port call's result bound to `found` and propagated; closure parameters, loop, arm and
/// `if let` bindings of the same name are other values (DCA-ERR-010).
pub async fn count_found<R: ThingRepository>(
    things: &mut R,
    keeper: &KeeperId,
    id: &ThingId,
    others: &[Result<u8, u8>],
) -> Result<usize, PortError> {
    let found = things.find_by_id_for_keeper(keeper, id).await;
    let mut count = others.iter().filter(|found| found.is_ok()).count();
    for found in others {
        count += usize::from(found.unwrap_or(0));
    }
    if let Some(found) = others.first() {
        count += usize::from(found.is_ok());
    }
    match others.last() {
        Some(found) => count += usize::from(found.is_err()),
        None => {}
    }
    Ok(count + usize::from(found?.is_some()))
}

/// A catch-all arm that only cleans up and hands what it caught on unchanged does not answer the
/// failure (DCA-ERR-010): every exit, the tail and each `return`, is the binding itself.
pub async fn look_up_or_undo<R: ThingRepository>(
    things: &mut R,
    keeper: &KeeperId,
    id: &ThingId,
    undo: impl Fn(),
) -> Result<Option<Thing>, PortError> {
    let first = match things.find_by_id_for_keeper(keeper, id).await {
        Ok(Some(thing)) => Some(thing),
        other => {
            undo();
            return other;
        }
    };
    match things.find_by_id_for_keeper(keeper, id).await {
        Ok(found) => Ok(found.or(first)),
        caught => {
            if first.is_some() {
                return caught;
            }
            undo();
            caught
        }
    }
}

/// DCA-TAC-035: a read model is no root; its store passes.
pub struct ThingOverview {
    pub count: u64,
}
