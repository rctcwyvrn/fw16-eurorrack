use alloc::boxed::Box;
use rack_graph::{RackModule, UNIT_VOLTS, VOICES, Voicing};
use rackkit_core::prelude::*;
use rackkit_dsp::effects::{Reverb as Room, ReverbSettings};
use rackkit_dsp::stereo::crossfade;

use crate::QUIET;

/// The room works with numbers around 1. It has no limits, so this is only a convention.
const FULL_VOLTS: f32 = UNIT_VOLTS * VOICES as f32;

#[derive(Params)]
pub struct ReverbParams {
    #[param(key = "size", name = "Size", default = 50.0, min = 0.0, max = 100.0, unit = "%")]
    pub size: ParamF32,
    /// Until the sound is 60 dB quieter
    #[param(
        key = "decay",
        name = "Decay",
        default = 2.0,
        min = 0.1,
        max = 30.0,
        unit = "s",
        scale = "log"
    )]
    pub decay: ParamF32,
    #[param(key = "tone", name = "Tone", default = 50.0, min = 0.0, max = 100.0, unit = "%")]
    pub tone: ParamF32,
    /// 0 % is only the input, 100 % only the room
    #[param(key = "mix", name = "Mix", default = 30.0, min = 0.0, max = 100.0, unit = "%")]
    pub mix: ParamF32,
}

/// A stereo room around the sound. It joins the voices of its input. It needs about a quarter of
/// the Daisy, so a patch has space for one.
#[derive(Init)]
pub struct Reverb {
    // a box, so that the knobs of this module do not go to slow memory with it
    #[init(in_place)]
    room: Box<Room>,
}

impl Processor for Reverb {
    type Params = ReverbParams;
    const NAME: &'static str = "Reverb";
    const CHANNELS: ChannelLayout = ChannelLayout::new(1, 2);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &ReverbParams) {
        self.room.apply(&ReverbSettings {
            size: params.size.unsmoothed(),
            decay: params.decay.unsmoothed(),
            tone: params.tone.unsmoothed(),
        });
        let mix = params.mix.smoothed();
        for i in 0..block.len() {
            let sample = block.input(0).map_or(0.0, |input| input[i]);
            let (left, right) = self.room.process(sample / FULL_VOLTS + QUIET);
            for (channel, room) in [left, right].into_iter().enumerate() {
                if let Some(output) = block.output(channel) {
                    output[i] = crossfade(mix.at(i) / 100.0, sample, room * FULL_VOLTS);
                }
            }
        }
    }
}

impl RackModule for Reverb {
    const KEY: &'static str = "reverb";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["left", "right"];
    const VOICING: Voicing = Voicing::Mix;
}
