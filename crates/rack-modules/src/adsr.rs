use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::envelope::{CurveAdsr, EnvelopeSettings};

use crate::gate::{Edge, Gate};

#[derive(Params)]
pub struct AdsrParams {
    #[param(
        key = "attack",
        name = "Attack",
        default = 5.0,
        min = 1.0,
        max = 5000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub attack: ParamF32,
    #[param(
        key = "decay",
        name = "Decay",
        default = 200.0,
        min = 1.0,
        max = 5000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub decay: ParamF32,
    #[param(key = "sustain", name = "Sustain", default = 70.0, min = 0.0, max = 100.0, unit = "%")]
    pub sustain: ParamF32,
    #[param(
        key = "release",
        name = "Release",
        default = 300.0,
        min = 1.0,
        max = 5000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub release: ParamF32,
    #[param(key = "gate", name = "Gate", min = 0.0, max = 5.0)]
    pub gate: CvInput,
}

/// An envelope from 0 V to 5 V that follows a gate.
#[derive(Init)]
pub struct Adsr {
    #[init(with = CurveAdsr::new(sample_rate))]
    envelope: CurveAdsr,
    gate: Gate,
}

impl Processor for Adsr {
    type Params = AdsrParams;
    const NAME: &'static str = "ADSR";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 1);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &AdsrParams) {
        self.envelope.apply(&EnvelopeSettings {
            attack: params.attack.unsmoothed() / 1000.0,
            decay: params.decay.unsmoothed() / 1000.0,
            sustain: params.sustain.unsmoothed() / 100.0,
            release: params.release.unsmoothed() / 1000.0,
            // fast first, then slow: the shape of a discharging capacitor
            attack_curve: 0.0,
            decay_curve: 0.6,
            release_curve: 0.6,
        });
        let gate = block.cv(&params.gate);
        let Some(output) = block.output(0) else { return };
        for (sample, volts) in output.iter_mut().zip(gate.values()) {
            match self.gate.read(volts) {
                Edge::Rise => self.envelope.trigger(),
                Edge::Fall => self.envelope.release(),
                Edge::None => {}
            }
            *sample = self.envelope.next() * UNIT_VOLTS;
        }
    }
}

impl RackModule for Adsr {
    const KEY: &'static str = "adsr";
    const OUTPUTS: &'static [&'static str] = &["out"];
}
