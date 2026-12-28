use rack_graph::RackModule;
use rackkit_core::prelude::*;
use rackkit_dsp::math::{exp, millis_to_samples};

#[derive(Params)]
pub struct GlideParams {
    /// Until 99 % of a step is done
    #[param(
        key = "time",
        name = "Time",
        default = 100.0,
        min = 1.0,
        max = 5000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub time: ParamF32,
}

/// Slides to each new voltage: portamento for a pitch, softer edges for any other CV.
#[derive(Init)]
pub struct Glide {
    /// The input at the last sample. Not a number at the start: the first voltage does not slide.
    #[init(with = f32::NAN)]
    target: f32,
    /// How far the output is behind. It shrinks to 0, so the glide always ends exactly in tune.
    behind: f32,
}

impl Processor for Glide {
    type Params = GlideParams;
    const NAME: &'static str = "Glide";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &GlideParams) {
        let samples = millis_to_samples(params.time.unsmoothed(), block.sample_rate());
        // ln(100) = 4.605
        let keep = exp(-4.605 / samples);
        let Some((input, output)) = block.pair(0) else { return };
        for (sample, volts) in output.iter_mut().zip(input) {
            if !self.target.is_nan() {
                self.behind += volts - self.target;
            }
            self.target = *volts;
            self.behind *= keep;
            // stops before the numbers get so small that some processors slow down
            if self.behind.abs() < 1e-6 {
                self.behind = 0.0;
            }
            *sample = volts - self.behind;
        }
    }
}

impl RackModule for Glide {
    const KEY: &'static str = "glide";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
