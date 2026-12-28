use rackkit_dsp::math::seconds_to_samples;

use crate::gate::{Edge, Gate};

/// A clock that is slower than this, in seconds, has stopped.
const SLOWEST: f32 = 4.0;

/// Measures the time between the pulses of a clock.
pub struct PulseTime {
    gate: Gate,
    /// Samples since the last pulse.
    since: u32,
    pulse: Option<u32>,
    slowest: u32,
}

impl PulseTime {
    pub fn new(sample_rate: f32) -> Self {
        let slowest = seconds_to_samples(SLOWEST, sample_rate) as u32;
        // as if the clock had stopped long ago
        Self { gate: Gate::default(), since: slowest, pulse: None, slowest }
    }

    pub fn hear(&mut self, volts: f32) {
        self.since = (self.since + 1).min(self.slowest);
        let running = self.since < self.slowest;
        if self.gate.read(volts) == Edge::Rise {
            self.pulse = running.then_some(self.since);
            self.since = 0;
        } else if !running {
            self.pulse = None;
        }
    }

    /// The time of one pulse, or `None` without a running clock.
    pub fn samples(&self) -> Option<u32> {
        self.pulse
    }
}
