use std::sync::Mutex;

use dca_building_blocks::ddd::tactical::IntegrationEvent;
use dca_building_blocks::hexagonal::port_out::{IntegrationEventPublisher, OutputPort, PortError};

use super::{OutboxTable, Subscriptions, TransactionOutbox};

/// Publishes integration events through the transaction's outbox, one delivery per subscribed
/// listener of another context: they leave the context only if the transaction commits.
pub struct IntegrationOutbox<'a> {
    outbox: TransactionOutbox<'a>,
    subscriptions: &'a Subscriptions,
}

impl<'a> IntegrationOutbox<'a> {
    /// The publisher over the transaction's table.
    pub fn new(table: &'a Mutex<OutboxTable>, subscriptions: &'a Subscriptions) -> Self {
        Self {
            outbox: TransactionOutbox::new(table),
            subscriptions,
        }
    }
}

impl OutputPort for IntegrationOutbox<'_> {}

impl<E: IntegrationEvent> IntegrationEventPublisher<E> for IntegrationOutbox<'_> {
    async fn publish(&mut self, event: E) -> Result<(), PortError> {
        for listener in self.subscriptions.of::<E>() {
            self.outbox.register(&event, *listener, None);
        }
        Ok(())
    }
}
