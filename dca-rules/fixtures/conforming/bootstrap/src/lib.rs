mod adding_clock;
pub use adding_clock::*;

pub use alpha_adapters::outgoing::InMemoryThingRepository;

/// DCA-ADV-021: the composition root builds the domain service to hand it to a use case.
pub fn sizing() -> alpha_domain::thing::Sizing {
    alpha_domain::thing::Sizing
}

/// DCA-ADV-021: a constructor that returns the type by its name is a constructor too.
pub fn usual_sizing() -> alpha_domain::thing::Sizing {
    alpha_domain::thing::Sizing::usual()
}
