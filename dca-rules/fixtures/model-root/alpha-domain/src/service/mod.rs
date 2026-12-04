//! Outside the model (`outside-model-modules`): the cut does not read it. It may name every
//! aggregate, and a root or an entity here is not selected.

use crate::bin::Bin;
use crate::rack::Rack;

pub struct Planner;
impl dca_building_blocks::ddd::tactical::DomainService for Planner {}
impl Planner {
    pub fn plan(&self, bin: &Bin, rack: &Rack) {}
}
