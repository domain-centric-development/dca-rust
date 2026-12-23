use alpha_application::Writing;
use dca_building_blocks::hexagonal::port_out::{OutputPort, Store};

pub struct Ledger;
impl OutputPort for Ledger {}
impl Store for Ledger {}
impl Writing for Ledger {}
impl Writing for &mut Ledger {}
