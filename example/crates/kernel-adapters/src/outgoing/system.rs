//! The system's clock and a source of identities.

mod clock;
mod ids;

pub use clock::SystemClock;
pub use ids::SequentialIds;
