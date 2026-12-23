use dca_building_blocks::hexagonal::port_out::{Repository, Store};
use kernel_domain::Ledger;
use super::*;

pub trait Archive: Store {}
