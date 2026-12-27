use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::math::exp2;
use rackkit_dsp::oscillator::{PolyBlep, Waveform};

/// The frequency at 0 V: C4.
const C4_HZ: f32 = 261.625_58;

#[derive(Variants, Clone, Copy, Debug, PartialEq)]
pub enum Wave {
    Saw,
    Square,
    Triangle,
    Sine,
}

#[derive(Params)]
pub struct VcoParams {
    #[param(key = "wave", name = "Wave", default = Wave::Saw)]
    pub wave: ParamEnum<Wave>,
    #[param(key = "tune", name = "Tune", default = 0.0, min = -24.0, max = 24.0, unit = "st")]
    pub tune: ParamF32,
    /// 1 V per octave, 0 V = C4
    #[param(key = "pitch", name = "V/Oct", min = -5.0, max = 5.0)]
    pub pitch: CvInput,
}

/// An oscillator without aliasing at its edges.
#[derive(Init)]
pub struct Vco {
    #[init(with = PolyBlep::new(sample_rate, Waveform::Saw))]
    oscillator: PolyBlep,
    /// The pitch that the oscillator has now, in octaves from C4. Not a number at the start, so the
    /// first sample always sets it.
    #[init(with = f32::NAN)]
    octaves: f32,
}

impl Processor for Vco {
    type Params = VcoParams;
    const NAME: &'static str = "VCO";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &VcoParams) {
        self.oscillator.set_waveform(match params.wave.get() {
            Wave::Saw => Waveform::Saw,
            Wave::Square => Waveform::Square,
            Wave::Triangle => Waveform::Triangle,
            Wave::Sine => Waveform::Sine,
        });
        let tune = params.tune.unsmoothed() / 12.0;
        let pitch = block.cv(&params.pitch);
        let Some(output) = block.output(0) else { return };
        for (sample, volts) in output.iter_mut().zip(pitch.values()) {
            // a held note costs one comparison; a moving pitch is exact at every sample
            let octaves = volts + tune;
            if octaves != self.octaves {
                self.octaves = octaves;
                self.oscillator.set_frequency(C4_HZ * exp2(octaves));
            }
            *sample = self.oscillator.next() * UNIT_VOLTS;
        }
    }
}

impl RackModule for Vco {
    const KEY: &'static str = "vco";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
