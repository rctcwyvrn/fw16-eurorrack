use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;

#[derive(Params)]
pub struct VcaParams {
    #[param(key = "gain", name = "Gain", default = 100.0, min = 0.0, max = 100.0, unit = "%")]
    pub gain: ParamF32,
    /// 0 V closes the amplifier and 5 V opens it. Without a cable it is open.
    #[param(key = "level", name = "Level", default = 5.0, min = 0.0, max = 5.0)]
    pub level: CvInput,
}

/// An amplifier whose level follows a CV, usually an envelope.
#[derive(Init)]
pub struct Vca;

impl Processor for Vca {
    type Params = VcaParams;
    const NAME: &'static str = "VCA";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &VcaParams) {
        let level = block.cv(&params.level);
        let gain = params.gain.smoothed();
        block.map_samples_with((level, gain), |_channel, sample, (level, gain)| {
            // a negative CV must not open the amplifier again with the phase turned
            sample * (level / UNIT_VOLTS).clamp(0.0, 1.0) * gain / 100.0
        });
    }
}

impl RackModule for Vca {
    const KEY: &'static str = "vca";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
