mod adding_clock;
pub use adding_clock::*;

pub use alpha_adapters::outgoing::InMemoryThingRepository;

/// DCA-RS-009: the composition root builds the adapter once and hands its shared handle on.
pub fn sharing(things: &std::sync::Arc<alpha_adapters::outgoing::SharedThings>) -> alpha_adapters::outgoing::SharedRemoveThingUnit {
    alpha_adapters::outgoing::SharedRemoveThingUnit { things: things.clone() }
}

/// DCA-ADV-021: the composition root builds the domain service to hand it to a use case.
pub fn sizing() -> alpha_domain::thing::Sizing {
    alpha_domain::thing::Sizing
}

/// DCA-ADV-021: a constructor that returns the type by its name is a constructor too.
pub fn usual_sizing() -> alpha_domain::thing::Sizing {
    alpha_domain::thing::Sizing::usual()
}
