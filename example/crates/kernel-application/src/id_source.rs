use dca_building_blocks::ddd::tactical::EventId;
use dca_building_blocks::hexagonal::port_out::OutputPort;

/// Fresh identities, for aggregates and for events.
pub trait IdSource: OutputPort {
    /// The bits of a new identity; the use case wraps them in the id type it needs.
    fn next_id(&self) -> u128;

    /// A new event identity.
    fn next_event_id(&self) -> EventId;
}
