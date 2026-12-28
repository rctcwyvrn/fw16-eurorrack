use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::envelope::Decay;
use rackkit_dsp::filter::{Biquad, Coefficients};
use rackkit_dsp::oscillator::Noise;
use rackkit_dsp::stereo::crossfade;
use rackkit_dsp::waveshaper::soft_limit;

use crate::drum_body::DrumBody;
use crate::hit::Hit;

/// Brings the filtered noise to the level of the body.
const NOISE_GAIN: f32 = 1.8;

#[derive(Params)]
pub struct SnareParams {
    #[param(
        key = "tune",
        name = "Tune",
        default = 180.0,
        min = 80.0,
        max = 500.0,
        unit = "Hz",
        decimals = 0,
        scale = "log"
    )]
    pub tune: ParamF32,
    /// 0 % is only the skin, 100 % only the wires under it
    #[param(key = "wires", name = "Wires", default = 55.0, min = 0.0, max = 100.0, unit = "%")]
    pub wires: ParamF32,
    /// The middle of the noise of the wires
    #[param(
        key = "tone",
        name = "Tone",
        default = 3500.0,
        min = 800.0,
        max = 10000.0,
        unit = "Hz",
        decimals = 0,
        scale = "log"
    )]
    pub tone: ParamF32,
    /// Until the wires are 60 dB quieter. The skin takes half as long.
    #[param(
        key = "decay",
        name = "Decay",
        default = 300.0,
        min = 30.0,
        max = 2000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub decay: ParamF32,
    #[param(key = "trigger", name = "Trigger", min = 0.0, max = 5.0)]
    pub trigger: CvInput,
    /// How hard the hit is, for example the velocity. Without a cable it is full.
    #[param(key = "accent", name = "Accent", default = 5.0, min = 0.0, max = 5.0)]
    pub accent: CvInput,
}

/// A snare drum. With all of the wires and a long decay it is also a clap or a splash.
#[derive(Init)]
pub struct Snare {
    hit: Hit,
    #[init(with = DrumBody::new(sample_rate))]
    body: DrumBody,
    #[init(with = Noise::new(sample_rate, 1))]
    noise: Noise,
    #[init(with = Biquad::new(Coefficients::ZERO))]
    filter: Biquad,
    #[init(with = Decay::new(sample_rate))]
    wires: Decay,
}

impl Processor for Snare {
    type Params = SnareParams;
    const NAME: &'static str = "Snare";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &SnareParams) {
        let (trigger, accent) = (block.cv(&params.trigger), block.cv(&params.accent));
        let tone = Coefficients::bandpass(params.tone.unsmoothed(), 0.6, block.sample_rate());
        self.filter.set_coefficients(tone);
        let decay = params.decay.unsmoothed() / 1000.0;
        self.wires.set_decay(decay);
        self.body.set_decay(decay / 2.0);
        let (hz, mix) = (params.tune.unsmoothed(), params.wires.smoothed());
        let Some(output) = block.output(0) else { return };
        for (i, sample) in output.iter_mut().enumerate() {
            if let Some(level) = self.hit.read(trigger.at(i), accent.at(i)) {
                self.body.hit(level);
                self.wires.trigger(level);
            }
            // the filter always runs, so that a hit starts at once
            let noise = self.filter.process(self.noise.next()) * NOISE_GAIN * self.wires.next();
            let body = self.body.next(hz, 1.0);
            *sample = soft_limit(crossfade(mix.at(i) / 100.0, body, noise) * 1.5) * UNIT_VOLTS;
        }
    }
}

impl RackModule for Snare {
    const KEY: &'static str = "snare";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
