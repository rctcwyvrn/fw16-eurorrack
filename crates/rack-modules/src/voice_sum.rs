use rack_graph::{RackModule, Voicing};
use rackkit_core::prelude::*;

#[derive(Params)]
pub struct VoiceSumParams {}

/// Joins all voices of a cable into one. What comes after it runs once, not once per voice.
#[derive(Init)]
pub struct VoiceSum;

impl Processor for VoiceSum {
    type Params = VoiceSumParams;
    const NAME: &'static str = "Voice Sum";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, _params: &VoiceSumParams) {
        // the engine has already added the voices
        block.map_samples(|_channel, sample| sample);
    }
}

impl RackModule for VoiceSum {
    const KEY: &'static str = "voice-sum";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
    const VOICING: Voicing = Voicing::Mix;
}
