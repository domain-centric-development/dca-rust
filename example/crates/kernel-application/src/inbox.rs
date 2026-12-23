use std::future::Future;

use dca_building_blocks::hexagonal::port_out::{PortError, Store};

use crate::{Delivery, Received};

/// The record of the deliveries each listener received, kept in the listener's transaction so a
/// rolled-back reaction is received again. Delivery is at least once; this is how a repeat is
/// passed over. It appends and reads, so it is a store.
pub trait Inbox: Store {
    /// Records the delivery and answers whether it is new.
    fn receive(
        &mut self,
        received: Received,
    ) -> impl Future<Output = Result<Delivery, PortError>> + Send;
}
