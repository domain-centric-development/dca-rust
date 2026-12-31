use std::collections::HashMap;

use alpha_application::add_part::AddPartUnit;
use alpha_application::remove_thing::RemoveThingUnit;
use alpha_application::shared::ThingRepository;
use dca_building_blocks::application::TransactionUnit;
use alpha_domain::thing::{KeeperId, Label, PartCatalog, Thing, ThingEvent, ThingId};
use dca_building_blocks::ddd::tactical::DomainGateway;
use dca_building_blocks::ddd::tactical::Entity;
use dca_building_blocks::hexagonal::port_out::{DomainEventPublisher, OutputPort, PortError, Repository};

mod thing_repository;
mod thing_events;
mod things_view;
mod part_catalog;
mod shared_things;
pub use thing_repository::*;
pub use thing_events::*;
pub use things_view::*;
pub use part_catalog::*;
pub use shared_things::*;


/// The unit adding a part works with: the in-memory things and the events of the transaction.
#[derive(Default)]
pub struct InMemoryAddPartUnit {
    things: InMemoryThingRepository,
    events: InMemoryThingEvents,
}

impl TransactionUnit for InMemoryAddPartUnit {}

impl AddPartUnit for InMemoryAddPartUnit {
    type Things<'a> = &'a mut InMemoryThingRepository;
    type Events<'a> = &'a mut InMemoryThingEvents;
    fn things(&mut self) -> &mut InMemoryThingRepository {
        &mut self.things
    }
    fn events(&mut self) -> &mut InMemoryThingEvents {
        &mut self.events
    }
}

/// The unit removing a thing works with: it owns the things for the transaction's length.
#[derive(Default)]
pub struct InMemoryRemoveThingUnit {
    things: HashMap<ThingId, Thing>,
}

impl TransactionUnit for InMemoryRemoveThingUnit {}

impl RemoveThingUnit for InMemoryRemoveThingUnit {
    type Things<'a> = InMemoryThings<'a>;
    fn things(&mut self) -> InMemoryThings<'_> {
        InMemoryThings { things: &mut self.things }
    }
}

/// The unit removing a thing works with over an adapter without state between calls: it shares the
/// one adapter with every other open transaction (DCA-RS-009).
pub struct SharedRemoveThingUnit {
    pub things: std::sync::Arc<SharedThings>,
}

impl TransactionUnit for SharedRemoveThingUnit {}

impl RemoveThingUnit for SharedRemoveThingUnit {
    type Things<'a> = &'a SharedThings;
    fn things(&mut self) -> &SharedThings {
        &self.things
    }
}

/// Reacts inside the publishing transaction and reaches an output port of that transaction through
/// the unit the publisher hands it - no input port (DCA-HEX-017).
pub mod reaction {
    use alpha_application::shared::ThingRepository;
    use alpha_domain::thing::ThingEvent;
    use dca_building_blocks::application::{BoxFuture, EventListener};
    use dca_building_blocks::hexagonal::port_out::PortError;

    pub struct CheckThingStored;

    impl<U: ThingRepository + Send> EventListener<ThingEvent, U> for CheckThingStored {
        fn on<'a>(&'a self, event: &'a ThingEvent, things: &'a mut U) -> BoxFuture<'a, Result<(), PortError>> {
            Box::pin(async move {
                let _ = (event, things);
                Ok(())
            })
        }
    }
}

/// The archive in a file: the adapter reads and writes the medium - a path, the file system, the
/// I/O failure, its lines - and hands the port the model (DCA-HEX-023).
pub mod archive {
    use std::io::Write;
    use std::path::{Path, PathBuf};

    use alpha_application::shared::LabelArchive;
    use alpha_domain::thing::Label;
    use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError};

    pub struct FileLabelArchive {
        file: PathBuf,
    }

    impl FileLabelArchive {
        pub fn at(dir: &Path) -> FileLabelArchive {
            FileLabelArchive { file: dir.join("labels.txt") }
        }

        fn append(&self, text: &str) -> std::io::Result<()> {
            let mut file = std::fs::OpenOptions::new().append(true).create(true).open(&self.file)?;
            writeln!(file, "{text}")
        }
    }

    impl OutputPort for FileLabelArchive {}

    impl LabelArchive for FileLabelArchive {
        fn keep(&self, label: &Label) -> Result<(), PortError> {
            self.append(&format!("{label:?}")).map_err(|e| PortError::new(e.to_string()))
        }

        fn kept(&self) -> Result<Vec<Label>, PortError> {
            let text = std::fs::read_to_string(&self.file).map_err(|e| PortError::new(e.to_string()))?;
            Ok(text.lines().filter_map(|line| Label::new(line).ok()).collect())
        }
    }
}
