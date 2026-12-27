use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;
use rackkit_dsp::oscillator::Phase;

#[derive(Variants, Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    Quarter,
    Eighth,
    Sixteenth,
}

#[derive(Params)]
pub struct ClockParams {
    #[param(key = "run", name = "Run", default = true)]
    pub run: ParamBool,
    #[param(key = "tempo", name = "Tempo", default = 120.0, min = 20.0, max = 300.0, unit = "BPM")]
    pub tempo: ParamF32,
    #[param(key = "beat", name = "Beat", default = Beat::Eighth)]
    pub beat: ParamEnum<Beat>,
}

/// A steady pulse. While it stops, `reset` is high, so a sequencer starts again at its first step.
#[derive(Init)]
pub struct Clock {
    #[init(with = Phase::ZERO)]
    phase: Phase,
}

impl Processor for Clock {
    type Params = ClockParams;
    const NAME: &'static str = "Clock";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 2);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &ClockParams) {
        let run = params.run.get();
        if let Some(reset) = block.output(1) {
            reset.fill(if run { 0.0 } else { UNIT_VOLTS });
        }
        let pulses_per_beat = match params.beat.get() {
            Beat::Quarter => 1.0,
            Beat::Eighth => 2.0,
            Beat::Sixteenth => 4.0,
        };
        let rate = params.tempo.unsmoothed() / 60.0 * pulses_per_beat;
        let step = Phase::step(rate, block.sample_rate());
        let Some(clock) = block.output(0) else { return };
        if !run {
            self.phase = Phase::ZERO;
            clock.fill(0.0);
            return;
        }
        for sample in clock {
            *sample = if self.phase.to_cycles() < 0.5 { UNIT_VOLTS } else { 0.0 };
            self.phase.advance(step);
        }
    }
}

impl RackModule for Clock {
    const KEY: &'static str = "clock";
    const OUTPUTS: &'static [&'static str] = &["clock", "reset"];
}
