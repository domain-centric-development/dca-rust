use alpha_application::{Reading, Writing};
use dca_building_blocks::hexagonal::port_out::{OutputPort, Store};

pub struct Both;
impl OutputPort for Both {}
impl Store for Both {}
impl Reading for Both {}
impl Writing for Both {}
