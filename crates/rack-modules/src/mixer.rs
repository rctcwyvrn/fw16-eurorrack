use rack_graph::RackModule;
use rackkit_core::prelude::*;

#[derive(Params)]
pub struct MixerParams {
    #[param(key = "level1", name = "Level 1", default = 100.0, min = 0.0, max = 100.0, unit = "%")]
    pub level1: ParamF32,
    #[param(key = "level2", name = "Level 2", default = 100.0, min = 0.0, max = 100.0, unit = "%")]
    pub level2: ParamF32,
    #[param(key = "level3", name = "Level 3", default = 100.0, min = 0.0, max = 100.0, unit = "%")]
    pub level3: ParamF32,
    #[param(key = "level4", name = "Level 4", default = 100.0, min = 0.0, max = 100.0, unit = "%")]
    pub level4: ParamF32,
}

/// Adds four signals. Each voice is mixed on its own, so chords stay separate: use it for two
/// oscillators before one filter. [`VoiceSum`](crate::VoiceSum) joins the voices.
#[derive(Init)]
pub struct Mixer;

impl Processor for Mixer {
    type Params = MixerParams;
    const NAME: &'static str = "Mixer";
    const CHANNELS: ChannelLayout = ChannelLayout::new(4, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &MixerParams) {
        let levels = [&params.level1, &params.level2, &params.level3, &params.level4]
            .map(|level| level.smoothed());
        for (channel, level) in levels.iter().enumerate() {
            for i in 0..block.len() {
                let sample = block.input(channel).map_or(0.0, |input| input[i]);
                if let Some(output) = block.output(0) {
                    output[i] += sample * level.at(i) / 100.0;
                }
            }
        }
    }
}

impl RackModule for Mixer {
    const KEY: &'static str = "mixer";
    const AUDIO_INPUTS: &'static [&'static str] = &["in1", "in2", "in3", "in4"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
