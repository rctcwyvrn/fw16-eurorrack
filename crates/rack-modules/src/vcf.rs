use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::filter::Ladder;
use rackkit_dsp::math::exp2;

/// The cutoff is exact once in this many samples and moves in a straight line between. Its `tan`
/// is too expensive for every sample of every voice.
const STEP: usize = 16;

#[derive(Params)]
pub struct VcfParams {
    #[param(
        key = "cutoff",
        name = "Cutoff",
        default = 1000.0,
        min = 20.0,
        max = 20000.0,
        unit = "Hz",
        decimals = 0,
        scale = "log"
    )]
    pub cutoff: ParamF32,
    #[param(
        key = "resonance",
        name = "Resonance",
        default = 0.0,
        min = 0.0,
        max = 100.0,
        unit = "%"
    )]
    pub resonance: ParamF32,
    /// How far the cutoff CV moves the cutoff. At 100 %, 1 V is one octave.
    #[param(key = "amount", name = "CV amount", default = 100.0, min = -100.0, max = 100.0, unit = "%")]
    pub amount: ParamF32,
    #[param(key = "cv", name = "Cutoff CV", min = -5.0, max = 5.0)]
    pub cv: CvInput,
}

/// A low-pass filter with 24 dB per octave. It sings by itself at full resonance.
#[derive(Init)]
pub struct Vcf {
    #[init(with = Ladder::new())]
    ladder: Ladder,
    /// The coefficient at the end of the last step. Below 0 before the first.
    #[init(with = -1.0)]
    gain: f32,
}

impl Processor for Vcf {
    type Params = VcfParams;
    const NAME: &'static str = "VCF";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &VcfParams) {
        let cv = block.cv(&params.cv);
        let (cutoff, resonance) = (params.cutoff.smoothed(), params.resonance.smoothed());
        let amount = params.amount.smoothed();
        let sample_rate = block.sample_rate();
        let Some((input, output)) = block.pair(0) else { return };
        for start in (0..input.len()).step_by(STEP) {
            let end = (start + STEP).min(input.len());
            let last = end - 1;
            let octaves = cv.at(last) * amount.at(last) / 100.0;
            let target = Ladder::pole_gain(cutoff.at(last) * exp2(octaves), sample_rate);
            if self.gain < 0.0 {
                self.gain = target;
            }
            let step = (target - self.gain) / (end - start) as f32;
            let feedback = resonance.at(last) / 100.0 * 4.0;
            for i in start..end {
                self.gain += step;
                output[i] =
                    self.ladder.process(input[i] / UNIT_VOLTS, self.gain, feedback) * UNIT_VOLTS;
            }
            self.gain = target;
        }
    }
}

impl RackModule for Vcf {
    const KEY: &'static str = "vcf";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
}
