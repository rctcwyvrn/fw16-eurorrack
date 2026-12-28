use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::envelope::Decay;
use rackkit_dsp::filter::{Biquad, Coefficients};
use rackkit_dsp::math::exp2;
use rackkit_dsp::oscillator::{HI_HAT_FREQUENCIES, SquareBank};
use rackkit_dsp::waveshaper::soft_limit;

use crate::hit::Hit;

/// Little of the metal is above the filter, so what is left has to be louder.
const GAIN: f32 = 5.0;

#[derive(Params)]
pub struct HatParams {
    #[param(key = "tune", name = "Tune", default = 0.0, min = -12.0, max = 12.0, unit = "st")]
    pub tune: ParamF32,
    /// Only what is above this sounds
    #[param(
        key = "tone",
        name = "Tone",
        default = 7000.0,
        min = 2000.0,
        max = 12000.0,
        unit = "Hz",
        decimals = 0,
        scale = "log"
    )]
    pub tone: ParamF32,
    /// Until a closed hit is 60 dB quieter
    #[param(
        key = "closed_decay",
        name = "Closed",
        default = 80.0,
        min = 20.0,
        max = 500.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub closed_decay: ParamF32,
    /// Until an open hit is 60 dB quieter
    #[param(
        key = "open_decay",
        name = "Open",
        default = 700.0,
        min = 100.0,
        max = 5000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub open_decay: ParamF32,
    #[param(key = "closed", name = "Closed", min = 0.0, max = 5.0)]
    pub closed: CvInput,
    #[param(key = "open", name = "Open", min = 0.0, max = 5.0)]
    pub open: CvInput,
    /// How hard the hit is, for example the velocity. Without a cable it is full.
    #[param(key = "accent", name = "Accent", default = 5.0, min = 0.0, max = 5.0)]
    pub accent: CvInput,
}

/// A hi-hat, closed and open. There is only one pair of cymbals, so each hit ends the one before.
#[derive(Init)]
pub struct Hat {
    closed: Hit,
    open: Hit,
    is_open: bool,
    #[init(with = SquareBank::new(sample_rate, HI_HAT_FREQUENCIES))]
    metal: SquareBank<6>,
    #[init(with = Biquad::new(Coefficients::ZERO))]
    filter: Biquad,
    #[init(with = Decay::new(sample_rate))]
    level: Decay,
}

impl Processor for Hat {
    type Params = HatParams;
    const NAME: &'static str = "Hi-Hat";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &HatParams) {
        let (closed, open) = (block.cv(&params.closed), block.cv(&params.open));
        let accent = block.cv(&params.accent);
        self.metal.set_pitch(exp2(params.tune.unsmoothed() / 12.0));
        let tone = Coefficients::highpass(params.tone.unsmoothed(), 0.7, block.sample_rate());
        self.filter.set_coefficients(tone);
        let decays = [&params.closed_decay, &params.open_decay].map(|ms| ms.unsmoothed() / 1000.0);
        self.level.set_decay(decays[usize::from(self.is_open)]);
        let Some(output) = block.output(0) else { return };
        for (i, sample) in output.iter_mut().enumerate() {
            let hits = [&mut self.closed, &mut self.open]
                .into_iter()
                .zip([closed.at(i), open.at(i)])
                .map(|(hit, trigger)| hit.read(trigger, accent.at(i)));
            // if both hit at once, the open one sounds
            for (number, hit) in hits.enumerate() {
                if let Some(level) = hit {
                    self.is_open = number == 1;
                    self.level.set_decay(decays[number]);
                    self.level.trigger(level);
                }
            }
            let metal = self.filter.process(self.metal.next());
            *sample = soft_limit(metal * GAIN) * self.level.next() * UNIT_VOLTS;
        }
    }
}

impl RackModule for Hat {
    const KEY: &'static str = "hat";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
