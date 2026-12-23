use alpha_application::Reading;
use dca_building_blocks::hexagonal::port_out::OutputPort;

pub struct Real;
impl OutputPort for Real {}
impl Reading for Real {}

pub struct Fake;
impl OutputPort for Fake {}
impl Reading for Fake {}
