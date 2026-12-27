use rack_graph::{RackModule, UNIT_VOLTS};
use rackkit_core::prelude::*;

use crate::gate::{Edge, Gate};

/// The pitch of a step is in semitones from C4.
#[derive(Params)]
pub struct SequencerParams {
    #[param(key = "length", name = "Length", default = 8, min = 1, max = 8)]
    pub length: ParamI32,
    #[param(key = "step1", name = "Step 1", default = 0, min = -24, max = 24)]
    pub step1: ParamI32,
    #[param(key = "on1", name = "On 1", default = true)]
    pub on1: ParamBool,
    #[param(key = "step2", name = "Step 2", default = 0, min = -24, max = 24)]
    pub step2: ParamI32,
    #[param(key = "on2", name = "On 2", default = true)]
    pub on2: ParamBool,
    #[param(key = "step3", name = "Step 3", default = 0, min = -24, max = 24)]
    pub step3: ParamI32,
    #[param(key = "on3", name = "On 3", default = true)]
    pub on3: ParamBool,
    #[param(key = "step4", name = "Step 4", default = 0, min = -24, max = 24)]
    pub step4: ParamI32,
    #[param(key = "on4", name = "On 4", default = true)]
    pub on4: ParamBool,
    #[param(key = "step5", name = "Step 5", default = 0, min = -24, max = 24)]
    pub step5: ParamI32,
    #[param(key = "on5", name = "On 5", default = true)]
    pub on5: ParamBool,
    #[param(key = "step6", name = "Step 6", default = 0, min = -24, max = 24)]
    pub step6: ParamI32,
    #[param(key = "on6", name = "On 6", default = true)]
    pub on6: ParamBool,
    #[param(key = "step7", name = "Step 7", default = 0, min = -24, max = 24)]
    pub step7: ParamI32,
    #[param(key = "on7", name = "On 7", default = true)]
    pub on7: ParamBool,
    #[param(key = "step8", name = "Step 8", default = 0, min = -24, max = 24)]
    pub step8: ParamI32,
    #[param(key = "on8", name = "On 8", default = true)]
    pub on8: ParamBool,
    /// Each rise plays the next step
    #[param(key = "clock", name = "Clock", min = 0.0, max = 5.0)]
    pub clock: CvInput,
    /// While it is high, the next step is step 1
    #[param(key = "reset", name = "Reset", min = 0.0, max = 5.0)]
    pub reset: CvInput,
}

impl SequencerParams {
    /// The semitones of step `index`, or `None` for a rest.
    fn step(&self, index: usize) -> Option<i32> {
        let (semitones, on) = match index {
            0 => (&self.step1, &self.on1),
            1 => (&self.step2, &self.on2),
            2 => (&self.step3, &self.on3),
            3 => (&self.step4, &self.on4),
            4 => (&self.step5, &self.on5),
            5 => (&self.step6, &self.on6),
            6 => (&self.step7, &self.on7),
            _ => (&self.step8, &self.on8),
        };
        on.get().then(|| semitones.get())
    }
}

/// Plays up to eight notes in a loop. The gate is as long as the pulse of the clock.
#[derive(Init)]
pub struct Sequencer {
    clock: Gate,
    reset: Gate,
    next: usize,
    /// Whether the step now is a note, not a rest.
    playing: bool,
    volts: f32,
}

impl Processor for Sequencer {
    type Params = SequencerParams;
    const NAME: &'static str = "Sequencer";
    const CHANNELS: ChannelLayout = ChannelLayout::new(0, 2);

    fn process_audio(&mut self, block: &mut AudioBlock, params: &SequencerParams) {
        let (clock, reset) = (block.cv(&params.clock), block.cv(&params.reset));
        let length = params.length.get() as usize;
        let Some((pitch, gate)) = block.stereo_output() else { return };
        for (i, (pitch, gate)) in pitch.iter_mut().zip(gate).enumerate() {
            self.reset.read(reset.at(i));
            if self.reset.is_high() {
                self.next = 0;
            }
            if self.clock.read(clock.at(i)) == Edge::Rise {
                let step = params.step(self.next % length);
                self.next = (self.next + 1) % length;
                self.playing = step.is_some();
                // a rest keeps the old pitch, so the note before it can fade out in tune
                if let Some(semitones) = step {
                    self.volts = semitones as f32 / 12.0;
                }
            }
            *pitch = self.volts;
            *gate = if self.playing && self.clock.is_high() { UNIT_VOLTS } else { 0.0 };
        }
    }
}

impl RackModule for Sequencer {
    const KEY: &'static str = "sequencer";
    const OUTPUTS: &'static [&'static str] = &["pitch", "gate"];
}
