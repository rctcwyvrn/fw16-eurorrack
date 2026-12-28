use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;

use crate::gate::{Edge, Gate};

/// One for each output.
const DIVISIONS: [u8; 4] = [2, 4, 8, 16];

#[derive(Params)]
pub struct DividerParams {
    #[param(key = "clock", name = "Clock", min = 0.0, max = 5.0)]
    pub clock: CvInput,
    /// While it is high, the next pulse is the first
    #[param(key = "reset", name = "Reset", min = 0.0, max = 5.0)]
    pub reset: CvInput,
}

/// Lets every 2nd, 4th, 8th and 16th pulse of a clock through, starting with the first.
#[derive(Init)]
pub struct Divider {
    clock: Gate,
    reset: Gate,
    /// The number of the next pulse, from 0 to 15.
    next: u8,
    /// The number of the pulse now.
    pulse: u8,
}

impl Processor for Divider {
    type Params = DividerParams;
    const NAME: &'static str = "Divider";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 4);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &DividerParams) {
        let (clock, reset) = (block.cv(&params.clock), block.cv(&params.reset));
        for i in 0..block.len() {
            self.reset.read(reset.at(i));
            if self.reset.is_high() {
                self.next = 0;
            }
            if self.clock.read(clock.at(i)) == Edge::Rise {
                self.pulse = self.next;
                self.next = (self.next + 1) % 16;
            }
            for (channel, division) in DIVISIONS.into_iter().enumerate() {
                let high = self.clock.is_high() && self.pulse.is_multiple_of(division);
                if let Some(output) = block.output(channel) {
                    output[i] = if high { UNIT_VOLTS } else { 0.0 };
                }
            }
        }
    }
}

impl RackModule for Divider {
    const KEY: &'static str = "divider";
    const OUTPUTS: &'static [&'static str] = &["div2", "div4", "div8", "div16"];
}
