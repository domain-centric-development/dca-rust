use super::FileThings;
use alpha_application::Reading;
use dca_building_blocks::hexagonal::port_out::OutputPort;

impl OutputPort for FileThings {}
impl Reading for FileThings {}
