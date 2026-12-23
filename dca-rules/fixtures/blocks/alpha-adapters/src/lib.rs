mod split;
mod together;
mod decorator;
mod one;
mod two_types;
mod two_events;

use alpha_application::Clock;
use dca_building_blocks::hexagonal::port_out::OutputPort;

pub struct SystemClock;
impl OutputPort for SystemClock {}
impl Clock for SystemClock {}
