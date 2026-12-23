use std::time::SystemTime;

use dca_building_blocks::ddd::tactical::Timestamp;
use dca_building_blocks::hexagonal::port_out::OutputPort;
use kernel_application::Clock;

/// The operating system's clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl OutputPort for SystemClock {}

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::from(SystemTime::now())
    }
}
