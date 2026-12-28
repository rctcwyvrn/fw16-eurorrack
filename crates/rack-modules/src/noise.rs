use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::oscillator::Noise as Generator;

#[derive(Params)]
pub struct NoiseParams {
    /// 0 % is bright hiss, 100 % is a low rumble
    #[param(key = "color", name = "Color", default = 0.0, min = 0.0, max = 100.0, unit = "%")]
    pub color: ParamF32,
}

/// Noise, for drums, wind and random voltages.
#[derive(Init)]
pub struct Noise {
    #[init(with = Generator::new(sample_rate, 1))]
    generator: Generator,
    seeded: bool,
}

impl Processor for Noise {
    type Params = NoiseParams;
    const NAME: &'static str = "Noise";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &NoiseParams) {
        if !self.seeded {
            // two noise modules must differ, and their places in memory do
            let place = core::ptr::from_ref(self).addr() as u32;
            self.generator.reseed(place.wrapping_mul(0x9E37_79B1));
            self.seeded = true;
        }
        self.generator.set_color(params.color.unsmoothed() / 100.0);
        let Some(output) = block.output(0) else { return };
        for sample in output {
            *sample = self.generator.next() * UNIT_VOLTS;
        }
    }
}

impl RackModule for Noise {
    const KEY: &'static str = "noise";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
