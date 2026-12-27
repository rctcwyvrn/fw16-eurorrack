use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::math::exp2;
use rackkit_dsp::oscillator::{Lfo as Oscillator, LfoShape};

use crate::gate::{Edge, Gate};

#[derive(Variants, Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Sine,
    Triangle,
    Saw,
    Square,
    Random,
}

#[derive(Params)]
pub struct LfoParams {
    #[param(
        key = "rate",
        name = "Rate",
        default = 2.0,
        min = 0.01,
        max = 50.0,
        unit = "Hz",
        scale = "log"
    )]
    pub rate: ParamF32,
    #[param(key = "shape", name = "Shape", default = Shape::Sine)]
    pub shape: ParamEnum<Shape>,
    /// 1 V doubles the rate
    #[param(key = "rate_cv", name = "Rate CV", min = -5.0, max = 5.0)]
    pub rate_cv: CvInput,
    /// Starts a new cycle
    #[param(key = "reset", name = "Reset", min = 0.0, max = 5.0)]
    pub reset: CvInput,
}

/// A slow wave from -5 V to 5 V, to move other modules.
#[derive(Init)]
pub struct Lfo {
    #[init(with = Oscillator::new(sample_rate))]
    oscillator: Oscillator,
    reset: Gate,
}

impl Processor for Lfo {
    type Params = LfoParams;
    const NAME: &'static str = "LFO";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &LfoParams) {
        self.oscillator.set_shape(match params.shape.get() {
            Shape::Sine => LfoShape::Sine,
            Shape::Triangle => LfoShape::Triangle,
            Shape::Saw => LfoShape::Saw,
            Shape::Square => LfoShape::Square,
            Shape::Random => LfoShape::Random,
        });
        // once per block is enough for a wave this slow
        let octaves = block.cv(&params.rate_cv).first();
        self.oscillator.set_rate(params.rate.unsmoothed() * exp2(octaves));
        let reset = block.cv(&params.reset);
        let Some(output) = block.output(0) else { return };
        for (sample, volts) in output.iter_mut().zip(reset.values()) {
            if self.reset.read(volts) == Edge::Rise {
                self.oscillator.reset();
            }
            *sample = self.oscillator.next() * UNIT_VOLTS;
        }
    }
}

impl RackModule for Lfo {
    const KEY: &'static str = "lfo";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
