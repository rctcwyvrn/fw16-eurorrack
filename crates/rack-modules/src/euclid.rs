use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;

use crate::gate::{Edge, Gate};

#[derive(Params)]
pub struct EuclidParams {
    #[param(key = "steps", name = "Steps", default = 8, min = 1, max = 16)]
    pub steps: ParamI32,
    #[param(key = "hits", name = "Hits", default = 3, min = 0, max = 16)]
    pub hits: ParamI32,
    /// Starts this many steps later in the pattern
    #[param(key = "rotate", name = "Rotate", default = 0, min = 0, max = 15)]
    pub rotate: ParamI32,
    /// Each rise plays the next step
    #[param(key = "clock", name = "Clock", min = 0.0, max = 5.0)]
    pub clock: CvInput,
    /// While it is high, the next step is the first
    #[param(key = "reset", name = "Reset", min = 0.0, max = 5.0)]
    pub reset: CvInput,
}

/// Spreads a number of hits as evenly as possible over the steps, which gives many well-known
/// rhythms: 3 hits in 8 steps are x..x..x. A hit is as long as the pulse of the clock.
#[derive(Init)]
pub struct Euclid {
    clock: Gate,
    reset: Gate,
    next: i32,
    hit: bool,
}

impl Processor for Euclid {
    type Params = EuclidParams;
    const NAME: &'static str = "Euclid";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &EuclidParams) {
        let (clock, reset) = (block.cv(&params.clock), block.cv(&params.reset));
        let (steps, hits, rotate) = (params.steps.get(), params.hits.get(), params.rotate.get());
        let Some(output) = block.output(0) else { return };
        for (i, sample) in output.iter_mut().enumerate() {
            self.reset.read(reset.at(i));
            if self.reset.is_high() {
                self.next = 0;
            }
            if self.clock.read(clock.at(i)) == Edge::Rise {
                self.hit = (self.next + rotate) % steps * hits % steps < hits;
                self.next = (self.next + 1) % steps;
            }
            *sample = if self.hit && self.clock.is_high() { UNIT_VOLTS } else { 0.0 };
        }
    }
}

impl RackModule for Euclid {
    const KEY: &'static str = "euclid";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
