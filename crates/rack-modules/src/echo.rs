use alloc::vec::Vec;
use rack_graph::{RackModule, UNIT_VOLTS, VOICES, Voicing};
use rackkit_core::prelude::*;
use rackkit_dsp::delay::{Echo as Tape, TimeChange};
use rackkit_dsp::math::{exp, exp2, millis_to_samples, seconds_to_samples};
use rackkit_dsp::stereo::crossfade;
use rackkit_dsp::waveshaper::soft_limit;

use crate::QUIET;
use crate::pulse_time::PulseTime;

/// The longest echo in seconds.
const LONGEST: f32 = 2.0;

/// Where the feedback saturates: all voices at full scale.
const FULL_VOLTS: f32 = UNIT_VOLTS * VOICES as f32;

#[derive(Params)]
pub struct EchoParams {
    /// Without a clock, the time from one echo to the next
    #[param(
        key = "time",
        name = "Time",
        default = 375.0,
        min = 10.0,
        max = 2000.0,
        unit = "ms",
        decimals = 0,
        scale = "log"
    )]
    pub time: ParamF32,
    /// With a clock, the time in pulses. 3 sixteenths are a dotted eighth.
    #[param(key = "pulses", name = "Pulses", default = 3, min = 1, max = 16)]
    pub pulses: ParamI32,
    #[param(
        key = "feedback",
        name = "Feedback",
        default = 40.0,
        min = 0.0,
        max = 100.0,
        unit = "%"
    )]
    pub feedback: ParamF32,
    /// Below 100 %, each echo is darker than the one before
    #[param(key = "tone", name = "Tone", default = 60.0, min = 0.0, max = 100.0, unit = "%")]
    pub tone: ParamF32,
    /// 0 % is only the input, 100 % only the echoes
    #[param(key = "mix", name = "Mix", default = 35.0, min = 0.0, max = 100.0, unit = "%")]
    pub mix: ParamF32,
    /// Echoes in time with this clock instead of the Time knob
    #[param(key = "clock", name = "Clock", min = 0.0, max = 5.0)]
    pub clock: CvInput,
}

/// A tape echo: the pitch bends while its time changes. It joins the voices of its input.
#[derive(Init)]
pub struct Echo {
    // a `Vec`, so that only the tape is in slow memory on the Daisy and not the rest
    #[init(with = tape(sample_rate))]
    tape: Tape<Vec<f32>>,
    #[init(with = PulseTime::new(sample_rate))]
    pulse: PulseTime,
    /// The state of the low-pass filter in the feedback.
    dark: f32,
}

fn tape(sample_rate: f32) -> Tape<Vec<f32>> {
    let samples = seconds_to_samples(LONGEST, sample_rate) as usize;
    let mut tape = Tape::new(alloc::vec![0.0; samples]);
    // only for the jump to the first time, while the tape is still empty
    tape.set_crossfade_samples(1);
    tape
}

impl Processor for Echo {
    type Params = EchoParams;
    const NAME: &'static str = "Echo";
    const CHANNELS: ChannelLayout = ChannelLayout::MONO;

    fn process_audio(&mut self, block: &mut AudioBlock, params: &EchoParams) {
        let sample_rate = block.sample_rate();
        let clock = block.cv(&params.clock);
        for volts in clock.values() {
            self.pulse.hear(volts);
        }
        self.tape.set_delay(match self.pulse.samples() {
            Some(pulse) => {
                let mut samples = pulse as f32 * params.pulses.get() as f32;
                // half of the time is still in time
                while samples > self.tape.len() as f32 {
                    samples /= 2.0;
                }
                samples
            }
            None => millis_to_samples(params.time.unsmoothed(), sample_rate),
        });
        // five octaves, up to 16 kHz
        let cutoff = 500.0 * exp2(params.tone.unsmoothed() / 20.0);
        let bright = 1.0 - exp(-core::f32::consts::TAU * cutoff / sample_rate);

        let knobs = (params.feedback.smoothed(), params.mix.smoothed());
        block.map_samples_with(knobs, |_channel, sample, (feedback, mix)| {
            let echo = self.tape.read_delayed();
            self.dark += (echo - self.dark) * bright;
            let again = self.dark * feedback / 100.0;
            self.tape.write_and_advance(soft_limit(sample / FULL_VOLTS + again) + QUIET);
            crossfade(mix / 100.0, sample, echo * FULL_VOLTS)
        });
        // from the second block on; otherwise each new patch would start with a slide
        self.tape.set_time_change(TimeChange::Tape);
    }
}

impl RackModule for Echo {
    const KEY: &'static str = "echo";
    const AUDIO_INPUTS: &'static [&'static str] = &["in"];
    const OUTPUTS: &'static [&'static str] = &["out"];
    const VOICING: Voicing = Voicing::Mix;
}
