use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::math::exp2;
use rackkit_dsp::waveshaper::soft_limit;

use crate::drum_body::DrumBody;
use crate::hit::Hit;

#[derive(Params)]
pub struct KickParams {
    #[param(
        key = "tune",
        name = "Tune",
        default = 50.0,
        min = 25.0,
        max = 200.0,
        unit = "Hz",
        scale = "log"
    )]
    pub tune: ParamF32,
    /// How much higher the pitch starts
    #[param(key = "punch", name = "Punch", default = 50.0, min = 0.0, max = 100.0, unit = "%")]
    pub punch: ParamF32,
    /// Until the sound is 60 dB quieter
    #[param(
        key = "decay",
        name = "Decay",
        default = 600.0,
        min = 50.0,
        max = 5000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub decay: ParamF32,
    #[param(key = "drive", name = "Drive", default = 20.0, min = 0.0, max = 100.0, unit = "%")]
    pub drive: ParamF32,
    #[param(key = "trigger", name = "Trigger", min = 0.0, max = 5.0)]
    pub trigger: CvInput,
    /// How hard the hit is, for example the velocity. Without a cable it is full.
    #[param(key = "accent", name = "Accent", default = 5.0, min = 0.0, max = 5.0)]
    pub accent: CvInput,
    /// 1 V per octave, 0 V is the Tune knob. It makes toms and bass lines.
    #[param(key = "pitch", name = "V/Oct", min = -5.0, max = 5.0)]
    pub pitch: CvInput,
}

/// A bass drum.
#[derive(Init)]
pub struct Kick {
    hit: Hit,
    #[init(with = DrumBody::new(sample_rate))]
    body: DrumBody,
}

impl Processor for Kick {
    type Params = KickParams;
    const NAME: &'static str = "Kick";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &KickParams) {
        let (trigger, accent) = (block.cv(&params.trigger), block.cv(&params.accent));
        // once per block is enough: the pitch of a drum does not vibrate
        let hz = params.tune.unsmoothed() * exp2(block.cv(&params.pitch).first());
        // up to three octaves
        let punch = params.punch.unsmoothed() / 100.0 * 7.0;
        self.body.set_decay(params.decay.unsmoothed() / 1000.0);
        let drive = params.drive.smoothed();
        let Some(output) = block.output(0) else { return };
        for (i, sample) in output.iter_mut().enumerate() {
            if let Some(level) = self.hit.read(trigger.at(i), accent.at(i)) {
                self.body.hit(level);
            }
            let gain = 1.0 + drive.at(i) / 100.0 * 7.0;
            *sample = soft_limit(self.body.next(hz, punch) * gain) * UNIT_VOLTS;
        }
    }
}

impl RackModule for Kick {
    const KEY: &'static str = "kick";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
