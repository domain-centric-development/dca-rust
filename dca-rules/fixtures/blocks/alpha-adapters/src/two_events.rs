use dca_building_blocks::hexagonal::port_out::{DomainEventPublisher, OutputPort};

pub struct Added;
pub struct Removed;

/// One port trait for two event types: one adapter of one port.
pub struct Outbox;
impl OutputPort for Outbox {}
impl DomainEventPublisher<Added> for Outbox {}
impl DomainEventPublisher<Removed> for Outbox {}
