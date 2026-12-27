/// Reads a gate or trigger CV: high from 1 V up, low again below 0.5 V. The gap keeps a noisy or
/// slow signal from triggering twice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gate {
    high: bool,
}

/// What a gate did at one sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Rise,
    Fall,
    None,
}

impl Gate {
    pub fn read(&mut self, volts: f32) -> Edge {
        let high = volts >= if self.high { 0.5 } else { 1.0 };
        let edge = match (self.high, high) {
            (false, true) => Edge::Rise,
            (true, false) => Edge::Fall,
            _ => Edge::None,
        };
        self.high = high;
        edge
    }

    pub fn is_high(&self) -> bool {
        self.high
    }
}
