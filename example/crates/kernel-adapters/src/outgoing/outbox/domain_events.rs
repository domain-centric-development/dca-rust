use std::sync::Mutex;

use dca_building_blocks::application::EventListener;
use dca_building_blocks::ddd::tactical::DomainEvent;
use dca_building_blocks::hexagonal::port_out::{DomainEventPublisher, OutputPort, PortError};
use kernel_application::{ListenerId, OrderingKey};

use super::{OutboxTable, Subscriptions, TransactionOutbox};

/// The domain event publisher a transaction unit hands out: it calls the listeners that react
/// inside the transaction, handing each the transaction's ports `U`, then registers one outbox entry
/// per listener that reacts after the commit, ordered by the key `ordering` reads from the event.
pub struct TransactionEvents<'a, E, U = ()> {
    outbox: TransactionOutbox<'a>,
    unit: U,
    reacting: Vec<&'a (dyn EventListener<E, U> + Send + Sync)>,
    after_commit: &'a [ListenerId],
    ordering: fn(&E) -> Option<OrderingKey>,
}

impl<'a, E: DomainEvent, U> TransactionEvents<'a, E, U> {
    /// The publisher over the transaction's outbox, for the listeners subscribed to `E`; the
    /// listeners that react inside the transaction reach its ports through `unit`.
    pub fn new(
        table: &'a Mutex<OutboxTable>,
        subscriptions: &'a Subscriptions,
        ordering: fn(&E) -> Option<OrderingKey>,
        unit: U,
    ) -> Self {
        Self {
            outbox: TransactionOutbox::new(table),
            unit,
            reacting: Vec::new(),
            after_commit: subscriptions.of::<E>(),
            ordering,
        }
    }

    /// Adds a listener that reacts inside the transaction. It is built once and serves every
    /// transaction; the publisher only borrows it.
    pub fn reacting_with(mut self, listener: &'a (dyn EventListener<E, U> + Send + Sync)) -> Self {
        self.reacting.push(listener);
        self
    }
}

impl<E, U> OutputPort for TransactionEvents<'_, E, U> {}

impl<E: DomainEvent, U: Send> DomainEventPublisher<E> for TransactionEvents<'_, E, U> {
    async fn publish(&mut self, event: E) -> Result<(), PortError> {
        for listener in &self.reacting {
            listener.on(&event, &mut self.unit).await?;
        }
        for listener in self.after_commit {
            self.outbox
                .register(&event, *listener, (self.ordering)(&event));
        }
        Ok(())
    }
}
