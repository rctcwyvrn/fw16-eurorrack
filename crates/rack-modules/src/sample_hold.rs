use rack_graph::RackModule;
use rackkit_core::prelude::*;

use crate::gate::{Edge, Gate};

#[derive(Params)]
pub struct SampleHoldParams {
    /// Each rise takes a new value
    #[param(key = "trigger", name = "Trigger", min = 0.0, max = 5.0)]
    pub trigger: CvInput,
}

/// Keeps the voltage that the input had at the last trigger. With noise at the input, it makes
/// random steps.
#[derive(Init)]
pub struct SampleHold {
    trigger: Gate,
    volts: f32,
}

impl Processor for SampleHold {
    type Params = SampleHoldParams;
    const NAME: &'static str = "Sample & Hold";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &SampleHoldParams) {
        let trigger = block.cv(&params.trigger);
        let Some((input, output)) = block.pair(0) else { return };
        for ((sample, volts), trigger) in output.iter_mut().zip(input).zip(trigger.values()) {
            if self.trigger.read(trigger) == Edge::Rise {
                self.volts = *volts;
            }
            *sample = self.volts;
        }
    }
}

impl RackModule for SampleHold {
    const KEY: &'static str = "sample-hold";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
