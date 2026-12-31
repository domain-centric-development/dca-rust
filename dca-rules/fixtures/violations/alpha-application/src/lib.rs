use std::cell::Cell;

use alpha_domain::{Part, Thing, ThingEvent};
use dca_building_blocks::application::UseCaseFailure;
use dca_building_blocks::ddd::tactical::{DomainEvent, DomainFailure, DomainService, EventId, Factory, IntegrationEvent, Timestamp};
use dca_building_blocks::hexagonal::port_out::{OutputPort, Repository, Store};

/// DCA-CYC-002: the shared module and a use case name each other.
pub mod shared {
    pub trait Helper {
        fn query(&self) -> crate::lookup::LookupQuery;
    }
}

pub trait InputPort {}

pub trait LooseRepository {}
pub trait ThingsRepositoryPort {}
pub trait CacheStore {}
pub trait Stash: Store {
    fn save(&self);
}
pub struct Bucket;
impl OutputPort for Bucket {}
impl Store for Bucket {}

pub trait WrongRepository: Repository<Thing> {
    fn part(&self) -> Option<Part>;
}
pub trait PartRepository: Repository<Part> {}

pub struct OpenSpecification;

#[derive(Debug)]
pub struct LostFailure;
impl std::error::Error for LostFailure {}
impl DomainFailure for LostFailure {}

#[derive(Debug)]
pub struct Oops;
impl std::error::Error for Oops {}

pub struct Planner;
impl DomainService for Planner {}

pub struct OutsideFactory;
impl Factory for OutsideFactory {}

#[derive(Debug, Clone)]
pub struct Happened {
    at: Timestamp,
}
impl DomainEvent for Happened {
    fn event_id(&self) -> EventId { todo!() }
    fn occurred_on(&self) -> Timestamp { todo!() }
}

#[derive(Debug, Clone)]
pub struct Published {
    schema_version: u32,
}
impl IntegrationEvent for Published {
    const TYPE: &'static str = "published";
    const VERSION: u32 = 1;
    fn event_id(&self) -> EventId { todo!() }
    fn occurred_on(&self) -> Timestamp { todo!() }
}
impl Published {
    pub fn touch(&mut self) {}
}

pub struct RootUseCase;
impl dca_building_blocks::hexagonal::port_in::InputPort for RootUseCase {}

pub mod do_thing {
    use std::cell::Cell;

    use alpha_domain::{Thing, ThingEvent};
    use dca_building_blocks::hexagonal::port_in::InputPort;
    use dca_building_blocks::hexagonal::port_out::DomainEventPublisher;

    use crate::WrongRepository;

    pub trait DoThingPort: InputPort {}

    pub struct RunCommand {
        cache: Cell<u8>,
    }
    impl RunCommand {
        pub fn bump(&mut self) {}
    }

    pub struct RunQuery {
        cache: Cell<u8>,
    }

    pub struct RunResult {
        thing: Thing,
        cache: Cell<u8>,
    }

    pub struct RunDto;

    pub struct Runner<R: WrongRepository, P: DomainEventPublisher<ThingEvent>> {
        things: R,
        events: P,
        other: Box<dyn crate::other::OtherInputPort>,
    }
    impl<R: WrongRepository, P: DomainEventPublisher<ThingEvent>> InputPort for Runner<R, P> {}
    impl<R: WrongRepository, P: DomainEventPublisher<ThingEvent>> Runner<R, P> {
        pub fn run(&self, thing: &Thing) {
            self.things.save(thing);
        }
    }
}

pub mod other {
    use dca_building_blocks::hexagonal::port_in::InputPort;

    use super::do_thing::RunCommand;

    pub trait OtherInputPort: InputPort {}

    pub struct OnArrivalUseCase;
    impl InputPort for OnArrivalUseCase {}

    pub struct SetLimitUseCase;
    impl InputPort for SetLimitUseCase {}

    /// DCA-USE-021: a use case that counts its calls in itself.
    pub struct CountingUseCase {
        calls: std::cell::Cell<u32>,
    }
    impl InputPort for CountingUseCase {}

    /// DCA-USE-022: a use case that answers with a bare number.
    pub trait CountInputPort:
        dca_building_blocks::hexagonal::port_in::UseCase<RunCommand, Output = Result<u32, String>>
    {
    }
}

pub mod lookup {
    use dca_building_blocks::hexagonal::port_in::InputPort;

    use crate::WrongRepository;

    pub struct LookupQuery;

    pub fn helped(helper: &dyn crate::shared::Helper) -> LookupQuery {
        helper.query()
    }

    pub struct LookupUseCase<R: WrongRepository> {
        things: R,
    }
    impl<R: WrongRepository> InputPort for LookupUseCase<R> {}
    impl<R: WrongRepository> LookupUseCase<R> {
        pub fn lookup(&self, query: LookupQuery) {
            self.things.delete_by_id(todo!());
        }
    }
}

/// DCA-ERR-008: a closed result whose refusing variant carries no Refusal.
pub mod hold_thing {
    use dca_building_blocks::hexagonal::port_in::InputPort;

    pub struct HoldThingCommand {
        pub thing: u64,
    }

    pub enum HoldThingResult {
        Held(u64),
        AlreadyHeld(u64),
    }

    pub trait HoldThingInputPort: InputPort {
        fn hold(&self, command: HoldThingCommand) -> HoldThingResult;
    }
}

/// DCA-ERR-003: implements the classification instead of a leaf.
#[derive(Debug)]
pub struct QuotaExceeded;
impl std::error::Error for QuotaExceeded {}
impl dca_building_blocks::application::InputPortFailure for QuotaExceeded {}

/// DCA-ERR-009: a use case that invents a domain failure for what the repository did not find.
pub mod remove_thing {
    use alpha_domain::{Thing, ThingRefused};

    pub struct RemoveThingUseCase;

    impl RemoveThingUseCase {
        pub fn remove(&self, id: u128, found: Option<Thing>) -> Result<(), ThingRefused> {
            let _thing = found.ok_or_else(|| ThingRefused::Unknown(id))?;
            Err(ThingRefused::Gone)
        }
    }
}

/// DCA-USE-018: two features, each with a command port.
pub mod tidy {
    pub mod sweep {
        pub struct SweepCommand;
        pub trait SweepInputPort: dca_building_blocks::hexagonal::port_in::InputPort {
            fn sweep(&self, command: SweepCommand);
        }
    }
}

pub mod mend {
    pub mod patch {
        pub struct PatchCommand;
        pub trait PatchInputPort: dca_building_blocks::hexagonal::port_in::InputPort {
            fn patch(&self, command: PatchCommand);
        }
    }
}

/// DCA-ERR-010: a port's failure answered without naming it.
pub mod keep_thing {
    use alpha_domain::Thing;
    use dca_building_blocks::hexagonal::port_out::PortError;

    use crate::WrongRepository;

    pub struct KeepThingUseCase<R: WrongRepository> {
        things: R,
    }

    impl<R: WrongRepository> KeepThingUseCase<R> {
        pub async fn keep(&mut self, thing: &Thing) -> bool {
            let _ = self.things.save(thing).await;
            match self.things.save(thing).await {
                Ok(()) => true,
                Err(_) => false,
            }
        }

        pub async fn keep_or_drop(&mut self, thing: &Thing) -> bool {
            match self.things.save(thing).await {
                Ok(()) => true,
                other => {
                    drop(other);
                    false
                }
            }
        }

        /// Cleans up, then hands on something else than what it caught: the failure is answered.
        pub async fn keep_or_wrap(&mut self, thing: &Thing) -> Result<(), String> {
            match self.things.save(thing).await {
                Ok(()) => Ok(()),
                other => {
                    drop(thing.clone());
                    other.map_err(|e| e.to_string())
                }
            }
        }

        /// Hands it on in one exit, swallows it in the other.
        pub async fn keep_or_pretend(&mut self, thing: &Thing, strict: bool) -> Result<(), PortError> {
            match self.things.save(thing).await {
                Ok(()) => Ok(()),
                other => {
                    if strict {
                        return other;
                    }
                    Ok(())
                }
            }
        }

        pub async fn try_keep(&mut self, thing: &Thing) -> bool {
            self.things.save(thing).await.is_ok()
        }

        pub fn keep_anyway(&mut self, thing: &Thing) {
            let _ = std::panic::catch_unwind(|| self.things.save(thing));
        }

        pub async fn keep_named(&mut self, thing: &Thing) -> Result<(), String> {
            self.things.save(thing).await.map_err(|e| e.to_string())?;
            match self.things.save(thing).await {
                Ok(()) => Ok(()),
                Err(e) => Err(e.to_string()),
            }
        }
    }
}

/// DCA-RS-007: a unit shared by every use case, at the crate root, that hands out a helper besides
/// the repository.
pub trait SharedUnit: dca_building_blocks::application::TransactionUnit {
    type Things: WrongRepository;
    type Helper: shared::Helper;
    fn things(&mut self) -> &mut Self::Things;
    fn helper(&mut self) -> &mut Self::Helper;
}

/// DCA-USE-009 and DCA-ERR-010 through a transaction unit: the save is dropped and the events are
/// never handed on.
pub mod store_thing {
    use core::marker::PhantomData;

    use alpha_domain::Thing;
    use dca_building_blocks::application::{ScopedFutureExt, TransactionBoundary, TransactionUnit};
    use dca_building_blocks::hexagonal::port_in::InputPort;
    use dca_building_blocks::hexagonal::port_out::PortError;

    pub trait StoreThingUnit: TransactionUnit {
        type Things<'a>: crate::WrongRepository
        where
            Self: 'a;
        fn things(&mut self) -> Self::Things<'_>;
    }

    pub struct StoreThingUseCase<T, U> {
        transactions: T,
        unit: PhantomData<U>,
    }

    impl<T, U> InputPort for StoreThingUseCase<T, U> {}

    impl<T: TransactionBoundary<U>, U: StoreThingUnit> StoreThingUseCase<T, U> {
        pub async fn store(&self, thing: &Thing) -> Result<(), PortError> {
            self.transactions
                .in_transaction(|unit| {
                    async move {
                        let _ = unit.things().save(thing).await;
                        Ok(())
                    }
                    .scope_boxed()
                })
                .await
        }
    }
}

/// DCA-RS-007 and DCA-ERR-010 through a unit whose accessors borrow it: a helper handed out, and a
/// removal whose failure is dropped.
pub mod purge_thing {
    use core::marker::PhantomData;
    use std::future::Future;

    use alpha_domain::{Thing, ThingId};
    use dca_building_blocks::application::{ScopedFutureExt, TransactionBoundary, TransactionUnit};
    use dca_building_blocks::hexagonal::port_in::InputPort;
    use dca_building_blocks::hexagonal::port_out::{OutputPort, PortError, Repository};

    /// Also extends a helper and hands out a bare output port, which takes no part in the transaction.
    pub trait PurgeThingUnit: TransactionUnit + Send + crate::shared::Helper {
        type Things<'a>: Repository<Thing> + Send
        where
            Self: 'a;
        type Helper<'a>: crate::shared::Helper
        where
            Self: 'a;
        type Pending<'a>: OutputPort + Send
        where
            Self: 'a;
        fn things(&mut self) -> Self::Things<'_>;
        fn helper(&mut self) -> Self::Helper<'_>;
        fn pending(&mut self) -> Self::Pending<'_>;
    }

    pub struct PurgeThingUseCase<T, U> {
        transactions: T,
        unit: PhantomData<fn() -> U>,
    }

    impl<T, U> InputPort for PurgeThingUseCase<T, U> {}

    impl<T: TransactionBoundary<U> + Sync, U: PurgeThingUnit> PurgeThingUseCase<T, U> {
        pub fn purge(&self, id: ThingId) -> impl Future<Output = Result<(), PortError>> + Send {
            self.transactions.in_transaction(move |unit| {
                async move {
                    let _ = unit.things().delete_by_id(&id).await;
                    Ok(())
                }
                .scope_boxed()
            })
        }
    }
}

/// DCA-USE-017: a use case exposes the operation of a workspace trait that is no input port - in
/// the impl and as the trait's default. Its own input port's method and `Clone` are not counted.
pub mod sort_parts {
    use dca_building_blocks::hexagonal::port_in::InputPort;

    pub trait SortPartsInputPort: InputPort {
        fn sort(&self);
    }

    pub trait Peek {
        fn peek(&self);
        fn glance(&self) {}
    }

    #[derive(Clone)]
    pub struct SortPartsUseCase;
    impl InputPort for SortPartsUseCase {}
    impl SortPartsInputPort for SortPartsUseCase {
        fn sort(&self) {}
    }
    impl Peek for SortPartsUseCase {
        fn peek(&self) {}
    }
}

use thiserror::Error as ThisError;

/// DCA-ERR-003: a derived error in the application that is no port failure.
#[derive(Debug, ThisError)]
pub struct Blocked;

/// DCA-ERR-004: a use-case failure that answers the web itself.
#[derive(Debug)]
pub struct Overdue;
impl std::error::Error for Overdue {}
impl UseCaseFailure for Overdue {}
impl axum::response::IntoResponse for Overdue {
    fn into_response(self) -> axum::response::Response { todo!() }
}

/// DCA-USE-016: a use case that holds another through a bound on its impl block, and one that
/// takes another as a parameter. DCA-NAM-012/013: types named as use cases without the role.
pub mod chain {
    use dca_building_blocks::hexagonal::port_in::InputPort;

    use crate::other::OtherInputPort;

    pub struct ChainUseCase<P> {
        next: P,
    }
    impl<P> InputPort for ChainUseCase<P> {}
    impl<P: OtherInputPort> ChainUseCase<P> {
        pub fn run(&self) {}
    }

    pub struct RelayUseCase;
    impl InputPort for RelayUseCase {}
    impl RelayUseCase {
        fn relay(&self, next: &dyn OtherInputPort) { let _ = next; }
    }

    pub struct WhenDueUseCase;
    pub struct UpdateLimitUseCase;
}

/// DCA-USE-009, DCA-USE-012, DCA-USE-019 and DCA-ERR-010 through locals: a port reached through a
/// local bound to the field or to the unit's accessor, and a port call's result bound first and
/// answered later. `settle` binds the result, then shadows it with what `?` left - the later
/// `let _ =` drops nothing.
pub mod alias_thing {
    use core::marker::PhantomData;

    use alpha_domain::Thing;
    use dca_building_blocks::application::{ScopedFutureExt, TransactionBoundary};
    use dca_building_blocks::hexagonal::port_in::InputPort;
    use dca_building_blocks::hexagonal::port_out::PortError;

    use crate::WrongRepository;

    pub struct AliasQuery;

    pub struct AliasThingUseCase<R: WrongRepository, T, U> {
        things: R,
        transactions: T,
        unit: PhantomData<U>,
    }

    impl<R: WrongRepository, T, U> InputPort for AliasThingUseCase<R, T, U> {}

    impl<R: WrongRepository, T: TransactionBoundary<U>, U: crate::store_thing::StoreThingUnit>
        AliasThingUseCase<R, T, U>
    {
        pub fn find(&self, query: AliasQuery) {
            let _ = query;
        }

        pub async fn stash(&self, thing: &Thing) -> bool {
            let things = &self.things;
            let saved = things.save(thing).await;
            match saved {
                Ok(()) => true,
                Err(_) => false,
            }
        }

        pub async fn peek(&self, thing: &Thing) -> bool {
            let saved = self.things.save(thing).await;
            if let Ok(()) = saved { true } else { false }
        }

        pub async fn settle(&self, thing: &Thing) -> Result<(), PortError> {
            let settled = self.things.save(thing).await;
            let settled = settled.map_err(|e| e)?;
            let _ = settled;
            Ok(())
        }

        pub async fn tuck(&self, thing: &Thing) -> Result<(), PortError> {
            self.transactions
                .in_transaction(|unit| {
                    async move {
                        let tucked = unit.things();
                        let _ = tucked.save(thing).await;
                        Ok(())
                    }
                    .scope_boxed()
                })
                .await
        }
    }
}

/// DCA-CYC-005: two use cases of one feature, below the configured container `usecases`, that name
/// each other - a cycle inside one feature.
pub mod usecases {
    pub mod sorting {
        pub mod sort_one {
            pub struct SortOneUseCase;
            impl dca_building_blocks::hexagonal::port_in::InputPort for SortOneUseCase {}
            pub fn next() -> Option<super::sort_two::SortTwoUseCase> {
                None
            }
        }

        pub mod sort_two {
            pub struct SortTwoUseCase;
            impl dca_building_blocks::hexagonal::port_in::InputPort for SortTwoUseCase {}
            pub fn back() -> Option<super::sort_one::SortOneUseCase> {
                None
            }
        }
    }
}

/// DCA-USE-023: a port declared in one use case's module and used by another; a port of the use
/// case's own passes.
pub mod install {
    use dca_building_blocks::hexagonal::port_in::InputPort;
    use dca_building_blocks::hexagonal::port_out::OutputPort;

    pub trait Source: OutputPort {
        fn read(&self) -> u32;
    }

    pub trait OwnLog: OutputPort {
        fn note(&self);
    }

    pub struct InstallUseCase<S: Source, L: OwnLog> {
        pub source: S,
        pub log: L,
    }

    impl<S: Source, L: OwnLog> InputPort for InstallUseCase<S, L> {}
}

pub mod check {
    use dca_building_blocks::hexagonal::port_in::InputPort;

    use crate::install::Source; // DCA-USE-023

    pub struct CheckUseCase<S: Source> {
        pub source: S,
    }

    impl<S: Source> InputPort for CheckUseCase<S> {}
}

/// DCA-RS-008: a store that answers synchronously, beside the two asynchronous forms that pass, and
/// a hand-built waker inside the application.
pub mod sync_store {
    use dca_building_blocks::application::BoxFuture;
    use dca_building_blocks::hexagonal::port_out::Store;

    pub trait Files: Store {
        fn files(&self, name: &str) -> std::io::Result<Vec<u8>>; // DCA-RS-008
        async fn later(&self) -> u32;
        fn boxed(&self) -> BoxFuture<'_, u32>;
    }

    pub fn drive() {
        let _waker = std::task::Waker::noop(); // DCA-RS-008
    }
}

/// DCA-RS-009: a use case that copies itself per call and builds an adapter in its body.
pub mod per_call {
    use dca_building_blocks::hexagonal::port_in::InputPort;
    use dca_building_blocks::hexagonal::port_out::Store;

    pub struct Shelf;

    impl Store for Shelf {}

    #[derive(Clone)]
    pub struct PerCallUseCase;

    impl InputPort for PerCallUseCase {}

    impl PerCallUseCase {
        pub fn run(&self) -> Self {
            let _shelf = Shelf; // DCA-RS-009
            self.clone() // DCA-RS-009
        }
    }
}

/// DCA-RS-009: a use case that holds its ports as fields and copies the adapter behind one for every
/// call - as a method, through the trait, through a local, out of a container. A copied handle, a
/// copied value and the copy of what a port answers pass.
pub mod copied_port {
    use std::sync::Arc;

    use dca_building_blocks::hexagonal::port_in::InputPort;
    use dca_building_blocks::hexagonal::port_out::{OutputPort, Store};

    use crate::per_call::Shelf;

    pub trait Records: Store {
        fn note(&mut self, text: &str);
    }

    pub trait Names: OutputPort {
        fn name(&self) -> String;
    }

    #[derive(Clone)]
    pub struct CopyCommand {
        pub text: String,
    }

    pub struct CopyingUseCase<R, N, P> {
        pub records: R,
        pub names: N,
        pub spare: Option<P>,
        pub shelf: Shelf,
    }

    impl<R, N, P> InputPort for CopyingUseCase<R, N, P> {}

    impl<R: Records + Clone, N: Names + Clone, P> CopyingUseCase<R, N, P>
    where
        P: Records + Clone,
    {
        pub fn method(&self) {
            let write = move || self.records.clone().note("a"); // DCA-RS-009
            write();
        }

        pub fn through_the_trait(&self) {
            Clone::clone(&self.names).name(); // DCA-RS-009
        }

        pub fn through_a_local(&self) {
            let records = &self.records;
            records.clone().note("b"); // DCA-RS-009
        }

        pub fn out_of_a_container(&self) {
            let _spare = self.spare.clone(); // DCA-RS-009
        }

        pub fn concrete(&self) {
            let _shelf = (*self).shelf.clone(); // DCA-RS-009
        }
    }

    pub struct SharingUseCase<R, N> {
        pub records: Arc<R>,
        pub names: N,
        pub title: String,
    }

    impl<R, N> InputPort for SharingUseCase<R, N> {}

    impl<R: Records, N: Names> SharingUseCase<R, N> {
        pub fn run(&self, command: &CopyCommand) -> (Arc<R>, String) {
            let _again = Arc::clone(&self.records);
            let _command = command.clone();
            let _name = self.names.name().clone();
            let names = command.text.clone();
            (self.records.clone(), self.title.clone() + &names.clone())
        }
    }

    /// No use case: a plain type of the application, which this rule does not read.
    pub struct Spares<R> {
        pub records: R,
    }

    impl<R: Records + Clone> Spares<R> {
        pub fn take(&self) -> R {
            self.records.clone()
        }
    }
}

pub mod split_port {
    use alpha_domain::{CarrierId, KeeperId, Other, OtherId, Parcel, Parcels, Thing, ThingId};
    use dca_building_blocks::hexagonal::port_out::OutputPort;

    /// DCA-HEX-022: two concepts in one port - the things and the others share no domain type;
    /// `count` names none and is in no group.
    pub trait Ledger: OutputPort {
        fn keep(&self, thing: &Thing);
        fn fetch(&self, id: &ThingId) -> Option<Thing>;
        fn other(&self, id: &OtherId) -> Option<Other>;
        fn count(&self) -> u64;
    }

    /// One aggregate's persistence: every method names the thing.
    pub trait Things: OutputPort {
        fn save(&self, thing: &Thing);
        fn find(&self, id: &ThingId) -> Option<Thing>;
        fn all(&self) -> Vec<Thing>;
        fn of_keeper(&self, keeper: &KeeperId) -> Vec<Thing>;
    }

    /// One carrier among several: its own identity neither links nor splits, and the collection
    /// of parcels links with the parcel.
    pub trait Carrier: OutputPort {
        fn carrier_id(&self) -> CarrierId;
        fn hand(&self, parcel: &Parcel);
        fn handed_today(&self) -> Parcels;
    }

    /// A method naming no domain type neither links nor splits.
    pub trait Notice: OutputPort {
        fn send(&self, thing: &Thing);
        fn pending(&self) -> u64;
    }

    /// One method, no domain type: nothing to split.
    pub trait Clock: OutputPort {
        fn now(&self) -> u64;
    }
}

pub mod root_ports {
    use alpha_domain::model::rack::{Rack, Shelf};
    use dca_building_blocks::hexagonal::port_out::{Repository, Store};

    /// DCA-TAC-035: two repositories for one root.
    pub trait ShelfRepository: Repository<Shelf> {}
    pub trait ShelfArchive: Repository<Shelf> {
        fn archived(&self) -> Vec<Shelf>;
    }

    /// DCA-TAC-035: a store saving the root its repository saves.
    pub trait RackRepository: Repository<Rack> {}
    pub trait RackSnapshots: Store {
        fn record(&self, rack: &Rack);
    }
}

/// DCA-HEX-023: output ports that hand over the medium - a path, a file, a reader, the I/O failure,
/// a socket address - through `use`, generic arguments, a future's output and a generic bound; the
/// port it extends is read too. A type of the project's own named `Path` is no medium.
pub mod medium {
    use std::io;
    use std::io::BufRead;
    use std::path::PathBuf;

    use dca_building_blocks::hexagonal::port_out::OutputPort;

    pub struct Path;

    pub trait Opener {
        fn open(&self, at: &std::path::Path) -> std::fs::File;
    }

    pub trait Documents: OutputPort + Opener {
        fn locate(&self) -> Option<Vec<PathBuf>>;
        fn read(&self) -> impl std::future::Future<Output = io::Result<String>> + Send;
        fn lines<R: BufRead>(&self, from: R) -> Vec<String>;
        fn sink(&self) -> Box<dyn std::io::Write>;
        fn peer(&self) -> (u8, std::net::SocketAddr);
        fn route(&self) -> Path;
        fn count(&self) -> u64;
    }
}

/// DCA-RS-011 and DCA-RS-012: a store records and is read. What it hands out judges no change, and a
/// state is not read from it and handed back to it.
pub mod recorded {
    use dca_building_blocks::ddd::tactical::{DomainFailure, Id, Value};
    use dca_building_blocks::application::Refusal;
    use dca_building_blocks::hexagonal::port_out::Store;
    use dca_building_blocks::PortError;

    #[derive(Debug)]
    pub struct Full;
    impl std::error::Error for Full {}
    impl DomainFailure for Full {}

    pub type Judged<T> = Result<T, Full>;

    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct SheetId;
    impl Value for SheetId {}
    impl Id for SheetId {}

    pub struct Sheet {
        last: Option<Full>,
    }
    impl Sheet {
        pub fn blank() -> Judged<Self> {
            todo!()
        }
        pub fn parse(text: &str) -> Result<Self, Full> {
            todo!()
        }
        pub fn filled(&self) -> bool {
            todo!()
        }
        pub fn last_failure(&self) -> Option<&Full> {
            self.last.as_ref()
        }
        pub fn failure_of(&self, row: u8) -> Option<&Full> {
            todo!()
        }
        pub fn width(&self) -> Result<u8, Full> {
            todo!()
        }
        pub fn seal(&self) -> Result<(), Full> {
            todo!()
        }
        pub fn release(&self, by: u8) -> Release {
            todo!()
        }
        pub fn fill(&self, row: u8) -> Result<Self, Full> {
            todo!()
        }
        pub fn close(self) -> Judged<Self> {
            todo!()
        }
        pub fn objection(&self, row: u8) -> Option<Full> {
            todo!()
        }
        fn checked(&self) -> Result<(), Full> {
            todo!()
        }
    }

    pub struct NotHolder;
    impl Refusal for NotHolder {}

    pub enum Release {
        Released,
        Refused(NotHolder),
    }

    pub struct Line;

    /// Loaded, changed and written back.
    pub trait Sheets: Store {
        fn sheet(
            &self,
            id: &SheetId,
        ) -> impl std::future::Future<Output = Result<Option<(Sheet, u64)>, PortError>> + Send;
        fn put(
            &self,
            sheet: &Sheet,
        ) -> impl std::future::Future<Output = Result<(), PortError>> + Send;
    }

    /// Appended and queried: many are read, one is added.
    pub trait Lines: Store {
        fn lines(&self) -> Vec<Line>;
        fn add(&self, line: &Line);
        fn knows(&self, line: &Line) -> bool;
    }

    /// A pointer by identity is no state.
    pub trait Current: Store {
        fn current(&self) -> Option<SheetId>;
        fn point_at(&self, id: SheetId);
    }
}
