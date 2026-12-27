use rack_graph::{RackModule, UNIT_VOLTS, Voicing};
use rackkit_core::prelude::*;

#[derive(Params)]
pub struct OutputParams {
    #[param(key = "volume", name = "Volume", default = 25.0, min = 0.0, max = 100.0, unit = "%")]
    pub volume: ParamF32,
}

/// The speakers: sums all voices and turns volts into samples from -1 to 1.
///
/// The default volume leaves room for four voices at full level.
#[derive(Init)]
pub struct Output;

impl Processor for Output {
    type Params = OutputParams;
    const NAME: &'static str = "Output";
    const CHANNELS: ChannelLayout = ChannelLayout::STEREO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &OutputParams) {
        let volume = params.volume.smoothed();
        block.map_samples_with(volume, |_channel, sample, volume| {
            let sample = sample * volume / (100.0 * UNIT_VOLTS);
            // a broken patch can make NaN or infinity, and neither may reach someone's ears
            if sample.is_finite() { sample.clamp(-1.0, 1.0) } else { 0.0 }
        });
    }
}

impl RackModule for Output {
    const KEY: &'static str = "output";
    const AUDIO_INPUTS: &'static [&'static str] = &["left", "right"];
    const OUTPUTS: &'static [&'static str] = &["left", "right"];
    const VOICING: Voicing = Voicing::Mix;
    const MAIN_OUT: bool = true;
}
